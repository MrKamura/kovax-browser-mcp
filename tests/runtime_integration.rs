//! Single-agent BrowserRuntime with the Servo backend.

use kovax_mcp::browser::ServoBackend;
use kovax_mcp::cookie_store::CookieStore;
use kovax_mcp::policy::{PolicyConfig, PolicyGuard};
use kovax_mcp::session::BrowserRuntime;
use std::sync::Arc;

#[tokio::test]
async fn runtime_creates_active_tab() {
    let policy = Arc::new(PolicyGuard::new(PolicyConfig::default()));
    let backend = Arc::new(ServoBackend::new(policy.clone()).expect("ServoBackend"));
    let runtime = BrowserRuntime::new(policy, backend, Arc::new(CookieStore::new("")), None)
        .await
        .unwrap();

    let (_backend, tab_id) = runtime.require_active_tab().await.unwrap();
    assert!(!tab_id.is_empty());

    let tabs = runtime.backend().list_tabs().await.unwrap();
    assert_eq!(tabs.len(), 1);
}

#[tokio::test]
async fn runtime_focus_tab() {
    let policy = Arc::new(PolicyGuard::new(PolicyConfig::default()));
    let backend = Arc::new(ServoBackend::new(policy.clone()).expect("ServoBackend"));
    let runtime = BrowserRuntime::new(policy, backend, Arc::new(CookieStore::new("")), None)
        .await
        .unwrap();

    let tab2 = runtime.backend().create_tab(None).await.unwrap();
    let info = runtime.set_active_tab(&tab2.id).await.unwrap();
    assert_eq!(info.id, tab2.id);

    let (_backend, active) = runtime.require_active_tab().await.unwrap();
    assert_eq!(active, tab2.id);
}
