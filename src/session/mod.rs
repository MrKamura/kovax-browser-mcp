//! Single-agent browser runtime — one backend and one active tab per process.

use crate::browser::{BrowserBackend, TabInfo};
use crate::cookie_store::CookieStore;
use crate::error::{KovaxError, Result};
use crate::policy::PolicyGuard;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Holds the single browser backend for this process.
pub struct BrowserRuntime {
    backend: Arc<dyn BrowserBackend>,
    policy: Arc<PolicyGuard>,
    cookie_store: Arc<CookieStore>,
    cookie_profile: Option<String>,
    active_tab: Mutex<Option<String>>,
}

impl BrowserRuntime {
    pub async fn new(
        policy: Arc<PolicyGuard>,
        backend: Arc<dyn BrowserBackend>,
        cookie_store: Arc<CookieStore>,
        cookie_profile: Option<String>,
    ) -> Result<Self> {
        let tab = backend.create_tab(None).await?;

        if let Some(ref profile) = cookie_profile {
            if cookie_store.enabled() {
                match cookie_store.load(profile) {
                    Ok(cookies) if !cookies.is_empty() => {
                        tracing::info!("loaded {} cookies for profile '{profile}'", cookies.len());
                        if let Err(e) = backend.set_cookies(&tab.id, &cookies).await {
                            tracing::warn!("failed to restore cookies: {e}");
                        }
                    }
                    Ok(_) => {}
                    Err(e) => tracing::warn!("failed to load cookies: {e}"),
                }
            }
        }

        Ok(Self {
            backend,
            policy,
            cookie_store,
            cookie_profile,
            active_tab: Mutex::new(Some(tab.id)),
        })
    }

    pub fn policy(&self) -> &PolicyGuard {
        &self.policy
    }

    pub fn backend(&self) -> Arc<dyn BrowserBackend> {
        self.backend.clone()
    }

    pub async fn health(&self) -> Result<()> {
        self.backend.health().await
    }

    pub fn backend_running(&self) -> bool {
        self.backend.running()
    }

    pub async fn require_active_tab(&self) -> Result<(Arc<dyn BrowserBackend>, String)> {
        let mut active = self.active_tab.lock().await;
        if let Some(tab_id) = active.clone() {
            return Ok((self.backend.clone(), tab_id));
        }
        let tabs = self.backend.list_tabs().await?;
        let tab = tabs
            .into_iter()
            .next()
            .ok_or_else(|| KovaxError::Backend("no tabs open".into()))?;
        *active = Some(tab.id.clone());
        Ok((self.backend.clone(), tab.id))
    }

    pub async fn set_active_tab(&self, tab_id: &str) -> Result<TabInfo> {
        let info = self.backend.focus_tab(tab_id).await?;
        *self.active_tab.lock().await = Some(tab_id.to_string());
        Ok(info)
    }

    /// Create a new tab and make it the active tab.
    pub async fn new_tab(&self, url: Option<&str>) -> Result<TabInfo> {
        let info = self.backend.create_tab(url).await?;
        *self.active_tab.lock().await = Some(info.id.clone());
        Ok(info)
    }

    /// Close a tab. If it was the active tab, clear the active pointer so the
    /// next [`require_active_tab`] falls back to a remaining tab.
    pub async fn close_tab(&self, tab_id: &str) -> Result<()> {
        self.backend.close_tab(tab_id).await?;
        let mut active = self.active_tab.lock().await;
        if active.as_deref() == Some(tab_id) {
            *active = None;
        }
        Ok(())
    }

    /// Persist cookies for the configured profile (if any) and shut down.
    pub async fn shutdown(&self) -> Result<()> {
        if let Some(ref profile) = self.cookie_profile {
            if self.cookie_store.enabled() {
                if let Ok((_, tab_id)) = self.require_active_tab().await {
                    match self.backend.get_cookies(&tab_id).await {
                        Ok(cookies) if !cookies.is_empty() => {
                            if let Err(e) = self.cookie_store.save(profile, &cookies) {
                                tracing::warn!("failed to save cookies: {e}");
                            }
                        }
                        Ok(_) => {}
                        Err(e) => tracing::warn!("failed to extract cookies: {e}"),
                    }
                }
            }
        }
        self.backend.shutdown().await
    }
}
