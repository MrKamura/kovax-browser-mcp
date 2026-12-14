//! Phase 0 cookie isolation spike for the optional Servo backend.
//!
//! Run (Linux/CI preferred):
//!   cargo run --example servo_cookie_spike --features servo
//!
//! One Servo process, two WebViews on the same origin. Sets `document.cookie`
//! in the first and reads it from the second. Prints whether the cookie leaked.
//!
//! There is no per-session user-context API in servo 0.1.0; this only measures
//! whether separate WebViews already isolate cookies.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use dpi::PhysicalSize;
use servo::{
    EventLoopWaker, JSValue, LoadStatus, Servo, ServoBuilder, SoftwareRenderingContext, WebView,
    WebViewBuilder, WebViewDelegate,
};
use url::Url;

const ORIGIN: &str = "https://example.com/";
const BUDGET: Duration = Duration::from_secs(60);

#[derive(Default)]
struct WakeFlag {
    flag: Mutex<bool>,
    cv: Condvar,
}

impl WakeFlag {
    fn wait_and_take(&self, timeout: Duration) -> bool {
        let mut guard = self.flag.lock().unwrap_or_else(PoisonError::into_inner);
        if !*guard {
            let (next, _) = self
                .cv
                .wait_timeout(guard, timeout)
                .unwrap_or_else(PoisonError::into_inner);
            guard = next;
        }
        std::mem::replace(&mut *guard, false)
    }

    fn signal(&self) {
        *self.flag.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.cv.notify_all();
    }
}

#[derive(Clone)]
struct FlagWaker(Arc<WakeFlag>);

impl EventLoopWaker for FlagWaker {
    fn clone_box(&self) -> Box<dyn EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        self.0.signal();
    }
}

struct SpikeDelegate {
    load_status: Cell<LoadStatus>,
}

impl SpikeDelegate {
    fn new() -> Self {
        Self {
            load_status: Cell::new(LoadStatus::Started),
        }
    }
}

impl WebViewDelegate for SpikeDelegate {
    fn notify_load_status_changed(&self, _webview: WebView, status: LoadStatus) {
        self.load_status.set(status);
    }

    fn notify_new_frame_ready(&self, webview: WebView) {
        // Required for SoftwareRenderingContext: paint when Servo asks.
        webview.paint();
    }
}

fn spin_until(servo: &Servo, wake: &WakeFlag, deadline: Instant, mut done: impl FnMut() -> bool) {
    while Instant::now() < deadline {
        servo.spin_event_loop();
        if done() {
            return;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        wake.wait_and_take(remaining.min(Duration::from_millis(50)));
    }
}

fn wait_complete(
    servo: &Servo,
    wake: &WakeFlag,
    delegate: &SpikeDelegate,
    deadline: Instant,
) -> bool {
    spin_until(servo, wake, deadline, || {
        delegate.load_status.get() == LoadStatus::Complete
    });
    delegate.load_status.get() == LoadStatus::Complete
}

fn eval_string(servo: &Servo, wake: &WakeFlag, webview: &WebView, script: &str) -> String {
    let deadline = Instant::now() + BUDGET;
    let slot: Rc<RefCell<Option<Result<JSValue, String>>>> = Rc::new(RefCell::new(None));
    let slot_cb = slot.clone();
    webview.evaluate_javascript(script, move |result| {
        *slot_cb.borrow_mut() = Some(result.map_err(|e| format!("{e:?}")));
    });

    spin_until(servo, wake, deadline, || slot.borrow().is_some());

    let value = match slot.borrow_mut().take() {
        Some(Ok(JSValue::String(s))) => s,
        Some(Ok(JSValue::Undefined | JSValue::Null)) => String::new(),
        Some(Ok(other)) => format!("{other:?}"),
        Some(Err(e)) => format!("<js error: {e}>"),
        None => "<timeout waiting for JS>".into(),
    };
    value
}

fn main() {
    println!(
        "servo_cookie_spike: starting (servo {})",
        env!("CARGO_PKG_VERSION")
    );
    println!("servo_cookie_spike: origin={ORIGIN}");

    let wake = Arc::new(WakeFlag::default());
    let size = PhysicalSize::new(800, 600);
    let ctx_a = Rc::new(SoftwareRenderingContext::new(size).expect("SoftwareRenderingContext A"));
    let ctx_b = Rc::new(SoftwareRenderingContext::new(size).expect("SoftwareRenderingContext B"));

    let servo = ServoBuilder::default()
        .event_loop_waker(Box::new(FlagWaker(wake.clone())))
        .build();

    let url = Url::parse(ORIGIN).expect("origin url");
    let del_a = Rc::new(SpikeDelegate::new());
    let del_b = Rc::new(SpikeDelegate::new());

    let wv_a = WebViewBuilder::new(&servo, ctx_a)
        .delegate(del_a.clone())
        .url(url.clone())
        .build();
    let wv_b = WebViewBuilder::new(&servo, ctx_b)
        .delegate(del_b.clone())
        .url(url)
        .build();

    let deadline = Instant::now() + BUDGET;
    println!("servo_cookie_spike: waiting for WebView A load…");
    if !wait_complete(&servo, &wake, &del_a, deadline) {
        eprintln!(
            "servo_cookie_spike: WebView A load timed out (status={:?})",
            del_a.load_status.get()
        );
        std::process::exit(2);
    }
    println!("servo_cookie_spike: waiting for WebView B load…");
    if !wait_complete(&servo, &wake, &del_b, deadline) {
        eprintln!(
            "servo_cookie_spike: WebView B load timed out (status={:?})",
            del_b.load_status.get()
        );
        std::process::exit(2);
    }

    let _ = eval_string(
        &servo,
        &wake,
        &wv_a,
        "document.cookie = 'kovax=1; path=/'; document.cookie",
    );
    let cookie_a = eval_string(&servo, &wake, &wv_a, "document.cookie");
    let cookie_b = eval_string(&servo, &wake, &wv_b, "document.cookie");

    println!("servo_cookie_spike: WebView A document.cookie = {cookie_a:?}");
    println!("servo_cookie_spike: WebView B document.cookie = {cookie_b:?}");

    let leaked = cookie_b.contains("kovax=1");
    if leaked {
        println!("servo_cookie_spike: RESULT=LEAKED cookie visible in second WebView");
        println!(
            "servo_cookie_spike: conclusion=no isolation (shared jar; no per-session API in 0.1.0)"
        );
    } else {
        println!("servo_cookie_spike: RESULT=ISOLATED cookie not visible in second WebView");
        println!(
            "servo_cookie_spike: note=WebView isolation alone is not enough for Kovax sessions;"
        );
        println!(
            "servo_cookie_spike: note=need an explicit user-context / per-session jar API to proceed"
        );
    }

    // Servo/SpiderMonkey often segfaults on Drop; the spike result is already printed.
    // Leak the handles and exit so CI records RESULT=* without a teardown SIGSEGV.
    std::mem::forget(wv_a);
    std::mem::forget(wv_b);
    std::mem::forget(servo);
    // LEAKED is the expected Phase 0 outcome for servo 0.1.0 (shared jar).
    std::process::exit(0);
}
