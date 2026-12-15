//! Servo embed backend — one process-wide cookie jar (single-agent by design).
//!
//! Redirects are checked after load (and via `NavigationRequest` when the URL is
//! known before commit). This is not CDP `Fetch.enable`.

use super::{
    A11yNode, BackendKind, BrowserBackend, NavigateResult, PersistedCookie, Snapshot, TabInfo,
};
use crate::error::{KovaxError, Result};
use crate::policy::PolicyGuard;
use async_trait::async_trait;
use dpi::PhysicalSize;
#[cfg(feature = "window")]
use servo::WindowRenderingContext;
use servo::{
    EventLoopWaker, JSValue, LoadStatus, NavigationRequest, RenderingContext, Servo, ServoBuilder,
    SoftwareRenderingContext, WebView, WebViewBuilder, WebViewDelegate,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex as StdMutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, oneshot};
use url::Url;
use uuid::Uuid;
#[cfg(feature = "window")]
use winit::application::ApplicationHandler;
#[cfg(feature = "window")]
use winit::event::WindowEvent;
#[cfg(feature = "window")]
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
#[cfg(all(feature = "window", target_os = "windows"))]
use winit::platform::windows::EventLoopBuilderExtWindows;
#[cfg(feature = "window")]
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
#[cfg(feature = "window")]
use winit::window::{Window, WindowId};

const LOOP_BUDGET: Duration = Duration::from_secs(60);

type ScreenshotSlot = Rc<RefCell<Option<std::result::Result<Vec<u8>, String>>>>;
type JsEvalSlot = Rc<RefCell<Option<std::result::Result<JSValue, String>>>>;

/// Servo global options can only be initialized once per process.
static SERVO_TX: OnceLock<std::result::Result<mpsc::UnboundedSender<Cmd>, String>> =
    OnceLock::new();

#[derive(Default)]
struct WakeFlag {
    flag: StdMutex<bool>,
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

struct TabState {
    webview: WebView,
    delegate: Rc<TabDelegate>,
    url: String,
    title: String,
    /// Last visible-element roles/names for fill checks (ref eN → role).
    roles: HashMap<String, String>,
}

struct TabDelegate {
    load_status: Cell<LoadStatus>,
    url: RefCell<String>,
    title: RefCell<String>,
    /// When set (windowed mode), mark dirty instead of painting immediately.
    window_redraw: Option<Rc<Cell<bool>>>,
}

impl TabDelegate {
    fn new(window_redraw: Option<Rc<Cell<bool>>>) -> Self {
        Self {
            load_status: Cell::new(LoadStatus::Complete),
            url: RefCell::new("about:blank".into()),
            title: RefCell::new(String::new()),
            window_redraw,
        }
    }
}

impl WebViewDelegate for TabDelegate {
    fn notify_load_status_changed(&self, _webview: WebView, status: LoadStatus) {
        self.load_status.set(status);
    }

    fn notify_url_changed(&self, _webview: WebView, url: Url) {
        *self.url.borrow_mut() = url.to_string();
    }

    fn notify_page_title_changed(&self, _webview: WebView, title: Option<String>) {
        *self.title.borrow_mut() = title.unwrap_or_default();
    }

    fn notify_new_frame_ready(&self, webview: WebView) {
        // Always paint into the RenderingContext. In windowed mode we also mark
        // dirty so the winit loop can `present()` (event loop may be nested in
        // wait_load and cannot process RedrawRequested until pump returns).
        webview.paint();
        if let Some(flag) = &self.window_redraw {
            flag.set(true);
        }
    }

    fn request_navigation(&self, _webview: WebView, _request: NavigationRequest) {
        // Unhandled NavigationRequest is allowed by Servo. PolicyGuard runs
        // before load (MCP) and again on the final URL after load.
    }
}

fn show_window_requested() -> bool {
    matches!(
        std::env::var("KOVAX_SHOW_WINDOW").as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes") | Ok("YES")
    )
}

fn show_window_enabled() -> bool {
    if !show_window_requested() {
        return false;
    }
    if cfg!(feature = "window") {
        true
    } else {
        tracing::warn!(
            "KOVAX_SHOW_WINDOW set, but this binary is slim (no `--features window`); staying offscreen"
        );
        false
    }
}

enum Cmd {
    Navigate {
        tab_id: String,
        url: String,
        resp: oneshot::Sender<Result<NavigateResult>>,
    },
    Snapshot {
        tab_id: String,
        resp: oneshot::Sender<Result<Snapshot>>,
    },
    Markdown {
        tab_id: String,
        resp: oneshot::Sender<Result<String>>,
    },
    Click {
        tab_id: String,
        ref_id: String,
        resp: oneshot::Sender<Result<()>>,
    },
    Fill {
        tab_id: String,
        ref_id: String,
        text: String,
        resp: oneshot::Sender<Result<()>>,
    },
    CreateTab {
        url: Option<String>,
        resp: oneshot::Sender<Result<TabInfo>>,
    },
    CloseTab {
        tab_id: String,
        resp: oneshot::Sender<Result<()>>,
    },
    ListTabs {
        resp: oneshot::Sender<Result<Vec<TabInfo>>>,
    },
    FocusTab {
        tab_id: String,
        resp: oneshot::Sender<Result<TabInfo>>,
    },
    Screenshot {
        tab_id: String,
        resp: oneshot::Sender<Result<Vec<u8>>>,
    },
    GetCookies {
        tab_id: String,
        resp: oneshot::Sender<Result<Vec<PersistedCookie>>>,
    },
    SetCookies {
        tab_id: String,
        cookies: Vec<PersistedCookie>,
        resp: oneshot::Sender<Result<()>>,
    },
    ClearCookies {
        tab_id: String,
        resp: oneshot::Sender<Result<()>>,
    },
    EvaluateJs {
        tab_id: String,
        script: String,
        resp: oneshot::Sender<Result<serde_json::Value>>,
    },
    Health {
        resp: oneshot::Sender<Result<()>>,
    },
    Shutdown {
        resp: oneshot::Sender<Result<()>>,
    },
}

pub struct ServoBackend {
    tx: mpsc::UnboundedSender<Cmd>,
    policy: Arc<PolicyGuard>,
}

impl ServoBackend {
    pub fn new(policy: Arc<PolicyGuard>) -> Result<Self> {
        let tx = SERVO_TX
            .get_or_init(|| {
                let (tx, rx) = mpsc::unbounded_channel::<Cmd>();
                let wake = Arc::new(WakeFlag::default());
                let wake_thread = wake.clone();
                match thread::Builder::new()
                    .name("kovax-servo".into())
                    .spawn(move || servo_thread(rx, wake_thread))
                {
                    Ok(_) => Ok(tx),
                    Err(e) => Err(format!("failed to start Servo thread: {e}")),
                }
            })
            .as_ref()
            .map_err(|e| KovaxError::Backend(e.clone()))?
            .clone();

        Ok(Self { tx, policy })
    }

    async fn send<T>(&self, build: impl FnOnce(oneshot::Sender<Result<T>>) -> Cmd) -> Result<T> {
        let (resp_tx, resp_rx) = oneshot::channel();
        self.tx
            .send(build(resp_tx))
            .map_err(|_| KovaxError::Backend("Servo thread stopped".into()))?;
        resp_rx
            .await
            .map_err(|_| KovaxError::Backend("Servo thread dropped response".into()))?
    }
}

fn servo_thread(rx: mpsc::UnboundedReceiver<Cmd>, wake: Arc<WakeFlag>) {
    #[cfg(feature = "window")]
    if show_window_enabled() {
        tracing::info!("KOVAX_SHOW_WINDOW enabled — opening Servo OS window");
        servo_thread_windowed(rx, wake);
        return;
    }
    #[cfg(not(feature = "window"))]
    let _ = show_window_enabled();
    servo_thread_software(rx, wake);
}

fn servo_thread_software(mut rx: mpsc::UnboundedReceiver<Cmd>, wake: Arc<WakeFlag>) {
    let size = PhysicalSize::new(1280, 720);
    let ctx: Rc<dyn RenderingContext> = match SoftwareRenderingContext::new(size) {
        Ok(c) => Rc::new(c),
        Err(e) => {
            tracing::error!("SoftwareRenderingContext failed: {e:?}");
            while let Some(cmd) = rx.blocking_recv() {
                reject_cmd(cmd, "SoftwareRenderingContext failed");
            }
            return;
        }
    };
    let servo = ServoBuilder::default()
        .event_loop_waker(Box::new(FlagWaker(wake.clone())))
        .build();

    let mut tabs: HashMap<String, TabState> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut active: Option<String> = None;

    loop {
        while let Ok(cmd) = rx.try_recv() {
            handle_cmd(
                cmd,
                &mut CmdLoop {
                    servo: &servo,
                    ctx: ctx.clone(),
                    wake: &wake,
                    tabs: &mut tabs,
                    order: &mut order,
                    active: &mut active,
                    window_redraw: None,
                    window_size: None,
                },
            );
        }

        match rx.try_recv() {
            Ok(cmd) => handle_cmd(
                cmd,
                &mut CmdLoop {
                    servo: &servo,
                    ctx: ctx.clone(),
                    wake: &wake,
                    tabs: &mut tabs,
                    order: &mut order,
                    active: &mut active,
                    window_redraw: None,
                    window_size: None,
                },
            ),
            Err(mpsc::error::TryRecvError::Empty) => {
                servo.spin_event_loop();
                wake.wait_and_take(Duration::from_millis(10));
            }
            Err(mpsc::error::TryRecvError::Disconnected) => break,
        }
    }
}

#[cfg(feature = "window")]
#[derive(Debug)]
struct WindowWake;

#[cfg(feature = "window")]
#[derive(Clone)]
struct ProxyWaker(EventLoopProxy<WindowWake>);

#[cfg(feature = "window")]
impl EventLoopWaker for ProxyWaker {
    fn clone_box(&self) -> Box<dyn EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        let _ = self.0.send_event(WindowWake);
    }
}

#[cfg(feature = "window")]
struct WindowApp {
    rx: mpsc::UnboundedReceiver<Cmd>,
    wake: Arc<WakeFlag>,
    proxy: EventLoopProxy<WindowWake>,
    needs_redraw: Rc<Cell<bool>>,
    window: Option<Window>,
    servo: Option<Servo>,
    ctx: Option<Rc<dyn RenderingContext>>,
    tabs: HashMap<String, TabState>,
    order: Vec<String>,
    active: Option<String>,
}

#[cfg(feature = "window")]
impl WindowApp {
    fn window_size(&self) -> Option<PhysicalSize<u32>> {
        self.window.as_ref().map(|w| {
            let s = w.inner_size();
            PhysicalSize::new(s.width, s.height)
        })
    }

    /// Paint (if needed) and swap the window backbuffer. Safe to call while the
    /// winit loop is nested inside `wait_load` / `handle_cmd` via `pump`.
    fn present_window(&mut self) {
        if !self.needs_redraw.get() {
            return;
        }
        let Some(ctx) = self.ctx.as_ref() else {
            return;
        };
        let _ = ctx.make_current();
        for tab in self.tabs.values() {
            tab.webview.paint();
        }
        ctx.present();
        self.needs_redraw.set(false);
    }

    fn pump(&mut self) {
        let (Some(servo), Some(ctx)) = (self.servo.as_ref(), self.ctx.clone()) else {
            while let Ok(cmd) = self.rx.try_recv() {
                reject_cmd(cmd, "Servo window not ready");
            }
            return;
        };
        let window_size = self.window_size();
        while let Ok(cmd) = self.rx.try_recv() {
            handle_cmd(
                cmd,
                &mut CmdLoop {
                    servo,
                    ctx: ctx.clone(),
                    wake: &self.wake,
                    tabs: &mut self.tabs,
                    order: &mut self.order,
                    active: &mut self.active,
                    window_redraw: Some(self.needs_redraw.clone()),
                    window_size,
                },
            );
        }
        servo.spin_event_loop();
        self.present_window();
    }
}

#[cfg(feature = "window")]
impl ApplicationHandler<WindowWake> for WindowApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Kovax Servo")
            .with_inner_size(winit::dpi::PhysicalSize::new(1280u32, 720u32));
        let window = match event_loop.create_window(attrs) {
            Ok(w) => w,
            Err(e) => {
                tracing::error!("create_window failed: {e}");
                event_loop.exit();
                return;
            }
        };
        let display = match window.display_handle() {
            Ok(h) => h,
            Err(e) => {
                tracing::error!("display_handle failed: {e}");
                event_loop.exit();
                return;
            }
        };
        let window_handle = match window.window_handle() {
            Ok(h) => h,
            Err(e) => {
                tracing::error!("window_handle failed: {e}");
                event_loop.exit();
                return;
            }
        };
        let win_size = window.inner_size();
        let size = PhysicalSize::new(win_size.width, win_size.height);
        let ctx = match WindowRenderingContext::new(display, window_handle, size) {
            Ok(c) => Rc::new(c) as Rc<dyn RenderingContext>,
            Err(e) => {
                tracing::error!("WindowRenderingContext failed: {e:?}");
                event_loop.exit();
                return;
            }
        };
        let _ = ctx.make_current();
        let servo = ServoBuilder::default()
            .event_loop_waker(Box::new(ProxyWaker(self.proxy.clone())))
            .build();
        self.window = Some(window);
        self.ctx = Some(ctx);
        self.servo = Some(servo);
        tracing::info!("Servo window ready");
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: WindowWake) {
        self.pump();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.pump();
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(10),
        ));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                // Keep MCP alive — just hide the window.
                if let Some(window) = &self.window {
                    window.set_visible(false);
                }
            }
            WindowEvent::RedrawRequested => {
                self.needs_redraw.set(true);
                self.present_window();
            }
            WindowEvent::Resized(new_size) => {
                let size = PhysicalSize::new(new_size.width, new_size.height);
                if let Some(tab_id) = self.active.clone() {
                    if let Some(tab) = self.tabs.get(&tab_id) {
                        tab.webview.resize(size);
                    }
                }
                self.needs_redraw.set(true);
                self.present_window();
            }
            _ => {
                if let Some(servo) = &self.servo {
                    servo.spin_event_loop();
                }
            }
        }
        let _ = event_loop;
    }
}

#[cfg(feature = "window")]
fn servo_thread_windowed(rx: mpsc::UnboundedReceiver<Cmd>, wake: Arc<WakeFlag>) {
    // Servo runs on a dedicated thread; Windows winit defaults forbid that.
    let mut builder = EventLoop::with_user_event();
    #[cfg(target_os = "windows")]
    builder.with_any_thread(true);
    let event_loop = match builder.build() {
        Ok(el) => el,
        Err(e) => {
            tracing::error!("winit EventLoop failed: {e}; falling back to software");
            servo_thread_software(rx, wake);
            return;
        }
    };
    let proxy = event_loop.create_proxy();
    let mut app = WindowApp {
        rx,
        wake,
        proxy,
        needs_redraw: Rc::new(Cell::new(false)),
        window: None,
        servo: None,
        ctx: None,
        tabs: HashMap::new(),
        order: Vec::new(),
        active: None,
    };
    if let Err(e) = event_loop.run_app(&mut app) {
        tracing::error!("winit run_app ended: {e}");
    }
}

fn reject_cmd(cmd: Cmd, msg: &str) {
    let err = KovaxError::Backend(msg.into());
    match cmd {
        Cmd::Navigate { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::Snapshot { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::Markdown { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::Click { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::Fill { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::CreateTab { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::CloseTab { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::ListTabs { resp } => {
            let _ = resp.send(Err(err));
        }
        Cmd::FocusTab { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::Screenshot { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::GetCookies { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::SetCookies { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::ClearCookies { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::EvaluateJs { resp, .. } => {
            let _ = resp.send(Err(err));
        }
        Cmd::Health { resp } => {
            let _ = resp.send(Err(err));
        }
        Cmd::Shutdown { resp } => {
            let _ = resp.send(Ok(()));
        }
    }
}

struct CmdLoop<'a> {
    servo: &'a Servo,
    ctx: Rc<dyn RenderingContext>,
    wake: &'a WakeFlag,
    tabs: &'a mut HashMap<String, TabState>,
    order: &'a mut Vec<String>,
    active: &'a mut Option<String>,
    window_redraw: Option<Rc<Cell<bool>>>,
    /// Windowed: match WebView / RenderingContext to the OS window.
    window_size: Option<PhysicalSize<u32>>,
}

fn handle_cmd(cmd: Cmd, state: &mut CmdLoop<'_>) {
    let servo = state.servo;
    let wake = state.wake;
    let ctx = state.ctx.clone();
    let window_redraw = state.window_redraw.clone();
    let window_size = state.window_size;
    let tabs = &mut *state.tabs;
    let order = &mut *state.order;
    let active = &mut *state.active;
    match cmd {
        Cmd::Shutdown { resp } => {
            tabs.clear();
            order.clear();
            *active = None;
            let _ = resp.send(Ok(()));
            // Leak servo to avoid SpiderMonkey teardown crashes.
            std::mem::forget(servo.clone());
        }
        Cmd::Health { resp } => {
            let _ = resp.send(Ok(()));
        }
        Cmd::CreateTab { url, resp } => {
            let id = Uuid::new_v4().to_string();
            let del = Rc::new(TabDelegate::new(window_redraw.clone()));
            let initial = url.unwrap_or_else(|| "about:blank".into());
            let parsed =
                Url::parse(&initial).unwrap_or_else(|_| Url::parse("about:blank").unwrap());
            let wv = WebViewBuilder::new(servo, ctx)
                .delegate(del.clone())
                .url(parsed)
                .build();
            if let Some(size) = window_size {
                wv.resize(size);
            }
            del.load_status.set(LoadStatus::Started);
            *del.url.borrow_mut() = initial.clone();
            wait_load(servo, wake, &del);
            if let Some(flag) = &window_redraw {
                wv.paint();
                flag.set(true);
            }
            let title = del.title.borrow().clone();
            let info = TabInfo {
                id: id.clone(),
                url: del.url.borrow().clone(),
                title: title.clone(),
                active: true,
            };
            tabs.insert(
                id.clone(),
                TabState {
                    webview: wv,
                    delegate: del,
                    url: info.url.clone(),
                    title,
                    roles: HashMap::new(),
                },
            );
            order.push(id.clone());
            *active = Some(id);
            let _ = resp.send(Ok(info));
        }
        Cmd::CloseTab { tab_id, resp } => {
            if tabs.remove(&tab_id).is_none() {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            }
            order.retain(|id| id != &tab_id);
            if active.as_deref() == Some(tab_id.as_str()) {
                *active = order.last().cloned();
            }
            let _ = resp.send(Ok(()));
        }
        Cmd::ListTabs { resp } => {
            let list = order
                .iter()
                .filter_map(|id| tabs.get(id).map(|t| (id, t)))
                .map(|(id, t)| TabInfo {
                    id: id.clone(),
                    url: t.url.clone(),
                    title: t.title.clone(),
                    active: active.as_deref() == Some(id.as_str()),
                })
                .collect();
            let _ = resp.send(Ok(list));
        }
        Cmd::FocusTab { tab_id, resp } => {
            let Some(t) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            *active = Some(tab_id.clone());
            let _ = resp.send(Ok(TabInfo {
                id: tab_id,
                url: t.url.clone(),
                title: t.title.clone(),
                active: true,
            }));
        }
        Cmd::Navigate { tab_id, url, resp } => {
            let Some(tab) = tabs.get_mut(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            let parsed = match Url::parse(&url) {
                Ok(u) => u,
                Err(e) => {
                    let _ = resp.send(Err(KovaxError::InvalidArgument(format!("bad url: {e}"))));
                    return;
                }
            };
            tab.delegate.load_status.set(LoadStatus::Started);
            tab.webview.load(parsed);
            wait_load(servo, wake, &tab.delegate);
            tab.url = tab.delegate.url.borrow().clone();
            tab.title = tab.delegate.title.borrow().clone();
            if let Some(flag) = &window_redraw {
                tab.webview.paint();
                flag.set(true);
            }
            let _ = resp.send(Ok(NavigateResult {
                url: tab.url.clone(),
                title: tab.title.clone(),
                status: 200,
            }));
        }
        Cmd::Snapshot { tab_id, resp } => {
            let Some(tab) = tabs.get_mut(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            let js = r#"
                (() => {
                    const elements = [];
                    const selectors = 'a, button, input, textarea, select, [role], [onclick], [tabindex]';
                    const els = document.querySelectorAll(selectors);
                    for (const el of els) {
                        const rect = el.getBoundingClientRect();
                        if (rect.width === 0 || rect.height === 0) continue;
                        const role = el.getAttribute('role') || el.tagName.toLowerCase();
                        const name = el.getAttribute('aria-label') ||
                                     el.getAttribute('placeholder') ||
                                     (el.textContent || '').trim().slice(0, 100) ||
                                     el.getAttribute('title') || '';
                        const value = el.value || el.getAttribute('value') || '';
                        elements.push({ role, name, value });
                    }
                    return JSON.stringify({
                        url: location.href,
                        title: document.title || '',
                        elements
                    });
                })()
            "#;
            match eval_js(servo, wake, &tab.webview, js) {
                Ok(JSValue::String(s)) => {
                    let parsed: serde_json::Value =
                        serde_json::from_str(&s).unwrap_or(serde_json::json!({}));
                    let url = parsed
                        .get("url")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&tab.url)
                        .to_string();
                    let title = parsed
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&tab.title)
                        .to_string();
                    tab.url = url.clone();
                    tab.title = title.clone();
                    tab.roles.clear();
                    let mut children = Vec::new();
                    if let Some(arr) = parsed.get("elements").and_then(|v| v.as_array()) {
                        for (idx, el) in arr.iter().enumerate() {
                            let ref_id = format!("e{}", idx + 1);
                            let role = el
                                .get("role")
                                .and_then(|v| v.as_str())
                                .unwrap_or("generic")
                                .to_string();
                            let name = el
                                .get("name")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let value = el
                                .get("value")
                                .and_then(|v| v.as_str())
                                .filter(|s| !s.is_empty())
                                .map(|s| s.to_string());
                            tab.roles.insert(ref_id.clone(), role.clone());
                            children.push(A11yNode {
                                ref_id,
                                role,
                                name,
                                value,
                                children: Vec::new(),
                            });
                        }
                    }
                    let _ = resp.send(Ok(Snapshot {
                        url,
                        title: title.clone(),
                        tree: A11yNode {
                            ref_id: "root".into(),
                            role: "RootWebArea".into(),
                            name: title,
                            value: None,
                            children,
                        },
                    }));
                }
                Ok(other) => {
                    let _ = resp.send(Err(KovaxError::Backend(format!(
                        "snapshot: unexpected JS value {other:?}"
                    ))));
                }
                Err(e) => {
                    let _ = resp.send(Err(e));
                }
            }
        }
        Cmd::Markdown { tab_id, resp } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            let js = r#"
                (() => {
                    const title = document.title || '';
                    const url = location.href;
                    const body = document.body ? document.body.innerText : '';
                    return `# ${title}\n\nURL: ${url}\n\n${body}`;
                })()
            "#;
            match eval_js(servo, wake, &tab.webview, js) {
                Ok(JSValue::String(s)) => {
                    let _ = resp.send(Ok(s));
                }
                Ok(other) => {
                    let _ = resp.send(Ok(format!("{other:?}")));
                }
                Err(e) => {
                    let _ = resp.send(Err(e));
                }
            }
        }
        Cmd::Click {
            tab_id,
            ref_id,
            resp,
        } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            if !tab.roles.contains_key(&ref_id) {
                let _ = resp.send(Err(KovaxError::RefNotFound(ref_id)));
                return;
            }
            let ref_num: usize = match ref_id.trim_start_matches('e').parse() {
                Ok(n) => n,
                Err(_) => {
                    let _ = resp.send(Err(KovaxError::InvalidArgument(format!(
                        "invalid ref: {ref_id}"
                    ))));
                    return;
                }
            };
            let js = format!(
                r#"
                (() => {{
                    const selectors = 'a, button, input, textarea, select, [role], [onclick], [tabindex]';
                    const els = [...document.querySelectorAll(selectors)].filter(el => {{
                        const rect = el.getBoundingClientRect();
                        return rect.width > 0 && rect.height > 0;
                    }});
                    const el = els[{idx}];
                    if (!el) return 'missing';
                    el.click();
                    return 'ok';
                }})()
                "#,
                idx = ref_num - 1
            );
            match eval_js(servo, wake, &tab.webview, &js) {
                Ok(JSValue::String(s)) if s == "ok" => {
                    let _ = resp.send(Ok(()));
                }
                Ok(_) => {
                    let _ = resp.send(Err(KovaxError::RefNotFound(ref_id)));
                }
                Err(e) => {
                    let _ = resp.send(Err(e));
                }
            }
        }
        Cmd::Fill {
            tab_id,
            ref_id,
            text,
            resp,
        } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            let role = match tab.roles.get(&ref_id) {
                Some(r) => r.as_str(),
                None => {
                    let _ = resp.send(Err(KovaxError::RefNotFound(ref_id)));
                    return;
                }
            };
            if role != "textbox" && role != "searchbox" && role != "input" {
                let _ = resp.send(Err(KovaxError::InvalidArgument(format!(
                    "ref `{ref_id}` role `{role}` is not fillable"
                ))));
                return;
            }
            let ref_num: usize = match ref_id.trim_start_matches('e').parse() {
                Ok(n) => n,
                Err(_) => {
                    let _ = resp.send(Err(KovaxError::InvalidArgument(format!(
                        "invalid ref: {ref_id}"
                    ))));
                    return;
                }
            };
            let text_json = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".into());
            let js = format!(
                r#"
                (() => {{
                    const selectors = 'a, button, input, textarea, select, [role], [onclick], [tabindex]';
                    const els = [...document.querySelectorAll(selectors)].filter(el => {{
                        const rect = el.getBoundingClientRect();
                        return rect.width > 0 && rect.height > 0;
                    }});
                    const el = els[{idx}];
                    if (!el) return 'missing';
                    el.focus();
                    el.value = {text};
                    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
                    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
                    return 'ok';
                }})()
                "#,
                idx = ref_num - 1,
                text = text_json
            );
            match eval_js(servo, wake, &tab.webview, &js) {
                Ok(JSValue::String(s)) if s == "ok" => {
                    let _ = resp.send(Ok(()));
                }
                Ok(_) => {
                    let _ = resp.send(Err(KovaxError::RefNotFound(ref_id)));
                }
                Err(e) => {
                    let _ = resp.send(Err(e));
                }
            }
        }
        Cmd::Screenshot { tab_id, resp } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            tab.webview.paint();
            let slot: ScreenshotSlot = Rc::new(RefCell::new(None));
            let slot_cb = slot.clone();
            tab.webview.take_screenshot(None, move |result| {
                *slot_cb.borrow_mut() = Some(match result {
                    Ok(img) => {
                        let mut buf = Vec::new();
                        let enc = image::codecs::png::PngEncoder::new(&mut buf);
                        use image::ImageEncoder;
                        match enc.write_image(
                            img.as_raw(),
                            img.width(),
                            img.height(),
                            image::ExtendedColorType::Rgba8,
                        ) {
                            Ok(()) => Ok(buf),
                            Err(e) => Err(format!("png encode: {e}")),
                        }
                    }
                    Err(e) => Err(format!("{e:?}")),
                });
            });
            let deadline = Instant::now() + LOOP_BUDGET;
            while Instant::now() < deadline && slot.borrow().is_none() {
                servo.spin_event_loop();
                wake.wait_and_take(Duration::from_millis(20));
            }
            let out = match slot.borrow_mut().take() {
                Some(Ok(bytes)) if !bytes.is_empty() => Ok(bytes),
                Some(Ok(_)) => Err(KovaxError::Backend("empty screenshot".into())),
                Some(Err(e)) => Err(KovaxError::Backend(e)),
                None => Err(KovaxError::Backend("screenshot timeout".into())),
            };
            let _ = resp.send(out);
        }
        Cmd::GetCookies { tab_id, resp } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            // No per-context cookie API — read document.cookie for the active page.
            match eval_js(servo, wake, &tab.webview, "document.cookie") {
                Ok(JSValue::String(s)) => {
                    let mut out = Vec::new();
                    let host = Url::parse(&tab.url)
                        .ok()
                        .and_then(|u| u.host_str().map(|h| h.to_string()))
                        .unwrap_or_default();
                    for part in s.split(';') {
                        let part = part.trim();
                        if part.is_empty() {
                            continue;
                        }
                        if let Some((n, v)) = part.split_once('=') {
                            out.push(PersistedCookie {
                                name: n.trim().into(),
                                value: v.trim().into(),
                                domain: host.clone(),
                                path: "/".into(),
                                secure: tab.url.starts_with("https"),
                                http_only: false,
                                expires: None,
                            });
                        }
                    }
                    let _ = resp.send(Ok(out));
                }
                Ok(_) => {
                    let _ = resp.send(Ok(Vec::new()));
                }
                Err(e) => {
                    let _ = resp.send(Err(e));
                }
            }
        }
        Cmd::SetCookies {
            tab_id,
            cookies,
            resp,
        } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            for c in cookies {
                let js = format!(
                    "document.cookie = {}",
                    serde_json::to_string(&format!(
                        "{}={}; path={}",
                        c.name,
                        c.value,
                        if c.path.is_empty() { "/" } else { &c.path }
                    ))
                    .unwrap_or_else(|_| "''".into())
                );
                let _ = eval_js(servo, wake, &tab.webview, &js);
            }
            let _ = resp.send(Ok(()));
        }
        Cmd::ClearCookies { tab_id, resp } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            let js = r#"
                (() => {
                    const cookies = document.cookie.split(';');
                    for (const c of cookies) {
                        const name = c.split('=')[0].trim();
                        if (name) document.cookie = name + '=; Max-Age=0; path=/';
                    }
                    return 'ok';
                })()
            "#;
            let _ = eval_js(servo, wake, &tab.webview, js);
            let _ = resp.send(Ok(()));
        }
        Cmd::EvaluateJs {
            tab_id,
            script,
            resp,
        } => {
            let Some(tab) = tabs.get(&tab_id) else {
                let _ = resp.send(Err(KovaxError::TabNotFound(tab_id)));
                return;
            };
            match eval_js(servo, wake, &tab.webview, &script) {
                Ok(v) => {
                    let _ = resp.send(Ok(jsvalue_to_json(&v)));
                }
                Err(e) => {
                    let _ = resp.send(Err(e));
                }
            }
        }
    }
}

fn wait_load(servo: &Servo, wake: &WakeFlag, del: &TabDelegate) {
    let deadline = Instant::now() + LOOP_BUDGET;
    while Instant::now() < deadline {
        servo.spin_event_loop();
        if del.load_status.get() == LoadStatus::Complete {
            return;
        }
        wake.wait_and_take(Duration::from_millis(20));
    }
}

fn eval_js(servo: &Servo, wake: &WakeFlag, webview: &WebView, script: &str) -> Result<JSValue> {
    let deadline = Instant::now() + LOOP_BUDGET;
    let slot: JsEvalSlot = Rc::new(RefCell::new(None));
    let slot_cb = slot.clone();
    webview.evaluate_javascript(script, move |result| {
        *slot_cb.borrow_mut() = Some(result.map_err(|e| format!("{e:?}")));
    });
    while Instant::now() < deadline {
        servo.spin_event_loop();
        if slot.borrow().is_some() {
            break;
        }
        wake.wait_and_take(Duration::from_millis(20));
    }
    let out = match slot.borrow_mut().take() {
        Some(Ok(v)) => Ok(v),
        Some(Err(e)) => Err(KovaxError::Backend(format!("JS eval failed: {e}"))),
        None => Err(KovaxError::Backend("JS eval timeout".into())),
    };
    out
}

fn jsvalue_to_json(val: &JSValue) -> serde_json::Value {
    match val {
        JSValue::Undefined | JSValue::Null => serde_json::Value::Null,
        JSValue::Boolean(b) => serde_json::json!(b),
        JSValue::Number(n) => serde_json::json!(n),
        JSValue::String(s)
        | JSValue::Element(s)
        | JSValue::ShadowRoot(s)
        | JSValue::Frame(s)
        | JSValue::Window(s) => serde_json::Value::String(s.clone()),
        JSValue::Array(arr) => serde_json::Value::Array(arr.iter().map(jsvalue_to_json).collect()),
        JSValue::Object(map) => {
            let mut obj = serde_json::Map::new();
            for (k, v) in map {
                obj.insert(k.clone(), jsvalue_to_json(v));
            }
            serde_json::Value::Object(obj)
        }
    }
}

#[async_trait]
impl BrowserBackend for ServoBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Servo
    }

    async fn navigate(&self, tab_id: &str, url: &str) -> Result<NavigateResult> {
        // Pre-check is done by MCP layer; post-check final URL here too.
        let result = self
            .send(|resp| Cmd::Navigate {
                tab_id: tab_id.into(),
                url: url.into(),
                resp,
            })
            .await?;
        if let Err(err) = self.policy.check_navigation_resolved(&result.url).await {
            let _ = self
                .send(|resp| Cmd::Navigate {
                    tab_id: tab_id.into(),
                    url: "about:blank".into(),
                    resp,
                })
                .await;
            return Err(err);
        }
        Ok(result)
    }

    async fn snapshot(&self, tab_id: &str) -> Result<Snapshot> {
        self.send(|resp| Cmd::Snapshot {
            tab_id: tab_id.into(),
            resp,
        })
        .await
    }

    async fn markdown(&self, tab_id: &str) -> Result<String> {
        self.send(|resp| Cmd::Markdown {
            tab_id: tab_id.into(),
            resp,
        })
        .await
    }

    async fn click(&self, tab_id: &str, ref_id: &str) -> Result<()> {
        self.send(|resp| Cmd::Click {
            tab_id: tab_id.into(),
            ref_id: ref_id.into(),
            resp,
        })
        .await
    }

    async fn fill(&self, tab_id: &str, ref_id: &str, text: &str) -> Result<()> {
        self.send(|resp| Cmd::Fill {
            tab_id: tab_id.into(),
            ref_id: ref_id.into(),
            text: text.into(),
            resp,
        })
        .await
    }

    async fn create_tab(&self, url: Option<&str>) -> Result<TabInfo> {
        self.send(|resp| Cmd::CreateTab {
            url: url.map(|s| s.to_string()),
            resp,
        })
        .await
    }

    async fn close_tab(&self, tab_id: &str) -> Result<()> {
        self.send(|resp| Cmd::CloseTab {
            tab_id: tab_id.into(),
            resp,
        })
        .await
    }

    async fn list_tabs(&self) -> Result<Vec<TabInfo>> {
        self.send(|resp| Cmd::ListTabs { resp }).await
    }

    async fn focus_tab(&self, tab_id: &str) -> Result<TabInfo> {
        self.send(|resp| Cmd::FocusTab {
            tab_id: tab_id.into(),
            resp,
        })
        .await
    }

    async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>> {
        self.send(|resp| Cmd::Screenshot {
            tab_id: tab_id.into(),
            resp,
        })
        .await
    }

    async fn shutdown(&self) -> Result<()> {
        self.send(|resp| Cmd::Shutdown { resp }).await
    }

    async fn health(&self) -> Result<()> {
        self.send(|resp| Cmd::Health { resp }).await
    }

    async fn get_cookies(&self, tab_id: &str) -> Result<Vec<PersistedCookie>> {
        self.send(|resp| Cmd::GetCookies {
            tab_id: tab_id.into(),
            resp,
        })
        .await
    }

    async fn set_cookies(&self, tab_id: &str, cookies: &[PersistedCookie]) -> Result<()> {
        self.send(|resp| Cmd::SetCookies {
            tab_id: tab_id.into(),
            cookies: cookies.to_vec(),
            resp,
        })
        .await
    }

    async fn clear_cookies(&self, tab_id: &str) -> Result<()> {
        self.send(|resp| Cmd::ClearCookies {
            tab_id: tab_id.into(),
            resp,
        })
        .await
    }

    async fn evaluate_js(&self, tab_id: &str, script: &str) -> Result<serde_json::Value> {
        // Policy for arbitrary JS is enforced by the MCP layer / extractors.
        self.send(|resp| Cmd::EvaluateJs {
            tab_id: tab_id.into(),
            script: script.into(),
            resp,
        })
        .await
    }
}
