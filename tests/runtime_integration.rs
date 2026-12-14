//! Single-agent BrowserRuntime with the Servo backend.
//!
//! Servo process opts initialize once. Teardown is not process-safe
//! (SIGSEGV / pthread_mutex_destroy), so a successful run exits the
//! test process after assertions.

use kovax_mcp::browser::ServoBackend;
use kovax_mcp::cookie_store::CookieStore;
use kovax_mcp::policy::{PolicyConfig, PolicyGuard};
use kovax_mcp::session::BrowserRuntime;
use std::sync::Arc;

#[tokio::test]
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

    // Skip Servo destructor — it SIGSEGVs on process exit.
    std::mem::forget(runtime);
    std::mem::forget(backend);
    std::process::exit(0);
}
