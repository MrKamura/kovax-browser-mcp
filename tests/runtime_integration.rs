//! Servo + BrowserRuntime checks (opt-in).
//!
//! In-process Servo teardown SIGSEGVs via C++ atexit. Default `cargo test`
//! skips this file's tests; CI covers Servo via `http_smoke` and the cookie spike.

use kovax_mcp::browser::ServoBackend;
use kovax_mcp::cookie_store::CookieStore;
use kovax_mcp::policy::{PolicyConfig, PolicyGuard};
use kovax_mcp::session::BrowserRuntime;
use std::sync::Arc;

#[tokio::test]
#[ignore = "Servo in-process teardown SIGSEGVs; covered by http_smoke"]
async fn runtime_tabs_and_focus() {
    let policy = Arc::new(PolicyGuard::new(PolicyConfig::default()));
    let backend = Arc::new(ServoBackend::new(policy.clone()).expect("ServoBackend"));
    let runtime = BrowserRuntime::new(
        policy,
        backend.clone(),
        Arc::new(CookieStore::new("")),
        None,
    )
    .await
    .expect("BrowserRuntime");

    let (_backend, tab_id) = runtime.require_active_tab().await.unwrap();
    assert!(!tab_id.is_empty());

    let tabs_before = runtime.backend().list_tabs().await.unwrap();
    assert!(!tabs_before.is_empty());

    let tab2 = runtime.backend().create_tab(None).await.unwrap();
    let info = runtime.set_active_tab(&tab2.id).await.unwrap();
    assert_eq!(info.id, tab2.id);

    let (_backend, active) = runtime.require_active_tab().await.unwrap();
    assert_eq!(active, tab2.id);

    // Skip Rust locals and C++ atexit (Servo static destructors SIGSEGV).
    std::mem::forget(runtime);
    std::mem::forget(backend);
    unsafe {
        libc::_exit(0);
    }
}
