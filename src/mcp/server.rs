use crate::audit::AuditLog;
use crate::browser::{format_a11y_tree, BrowserBackend, StubBackend};
use crate::content_block::ContentBlocker;
use crate::cookie_store::CookieStore;
use crate::error::KovaxError;
use crate::extractor::{ExtractResult, ExtractorRegistry};
use crate::policy::{PolicyConfig, PolicyGuard};
use crate::ratelimit::RateLimiter;
use crate::session::BrowserRuntime;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler,
};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Instant;

const RATE_KEY: &str = "agent";

fn tool_err(err: KovaxError) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(err.to_mcp_message())])
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn text_ok(text: impl Into<String>) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text.into())])
}

fn json_ok<T: serde::Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    let pretty = serde_json::to_string_pretty(value)
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    Ok(text_ok(pretty))
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GotoParams {
    #[schemars(description = "Absolute URL to open (https by default)")]
    pub url: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SnapshotParams {
    #[serde(default)]
    #[schemars(description = "a11y | markdown | both (default a11y)")]
    pub format: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ClickParams {
    #[schemars(description = "Element ref from the last snapshot, for example e3.")]
    pub ref_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FillParams {
    #[schemars(
        description = "Element ref from the last snapshot, for example e3. The element must be a textbox or searchbox."
    )]
    pub ref_id: String,
    #[schemars(description = "Text that replaces the current value of the field.")]
    pub text: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FocusTabParams {
    #[schemars(description = "Tab id returned by tabs.")]
    pub tab_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ExtractParams {
    #[schemars(description = "Extractor name (e.g. 'links', 'forms', 'meta', or custom name)")]
    pub extractor: String,
}

#[derive(Clone)]
pub struct KovaxServer {
    runtime: Arc<BrowserRuntime>,
    audit: Arc<AuditLog>,
    rate_limiter: Arc<RateLimiter>,
    content_blocker: Arc<ContentBlocker>,
    extractors: Arc<ExtractorRegistry>,
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

impl KovaxServer {
    pub fn new(policy: PolicyConfig) -> Self {
        Self::with_extractors(policy, Vec::new())
    }

    pub fn with_extractors(
        policy: PolicyConfig,
        extractor_defs: Vec<crate::extractor::ExtractorDef>,
    ) -> Self {
        let policy = Arc::new(PolicyGuard::new(policy));
        let backend: Arc<dyn BrowserBackend> = Arc::new(StubBackend::new());
        let runtime = futures::executor::block_on(BrowserRuntime::new(
            policy,
            backend,
            Arc::new(CookieStore::new("")),
            None,
        ))
        .expect("stub BrowserRuntime");
        Self {
            runtime: Arc::new(runtime),
            audit: Arc::new(AuditLog::new(None)),
            rate_limiter: Arc::new(RateLimiter::new(crate::ratelimit::RateLimitConfig {
                max_navigations_per_min: 0,
                max_snapshots_per_min: 0,
                max_clicks_per_min: 0,
                max_fills_per_min: 0,
            })),
            content_blocker: Arc::new(ContentBlocker::new(
                &crate::content_block::ContentBlockConfig::default(),
            )),
            extractors: Arc::new(ExtractorRegistry::with_custom(&extractor_defs)),
            tool_router: Self::tool_router(),
        }
    }

    /// Fully configured single-agent server (Servo or Stub backend).
    pub async fn with_backend(
        policy: PolicyConfig,
        backend: Arc<dyn BrowserBackend>,
        cookie_store: CookieStore,
        cookie_profile: Option<String>,
        audit: AuditLog,
        rate_limiter: RateLimiter,
        content_blocker: ContentBlocker,
        extractor_defs: Vec<crate::extractor::ExtractorDef>,
    ) -> Result<Self, KovaxError> {
        let policy = Arc::new(PolicyGuard::new(policy));
        let runtime =
            BrowserRuntime::new(policy, backend, Arc::new(cookie_store), cookie_profile).await?;
        Ok(Self {
            runtime: Arc::new(runtime),
            audit: Arc::new(audit),
            rate_limiter: Arc::new(rate_limiter),
            content_blocker: Arc::new(content_blocker),
            extractors: Arc::new(ExtractorRegistry::with_custom(&extractor_defs)),
            tool_router: Self::tool_router(),
        })
    }

    pub async fn health(&self) -> crate::error::Result<()> {
        self.runtime.health().await
    }
}

#[tool_router]
impl KovaxServer {
    #[tool(
        description = "Navigate the active tab to a URL (policy-checked)",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn goto(
        &self,
        Parameters(params): Parameters<GotoParams>,
    ) -> Result<CallToolResult, McpError> {
        if let Err(err) = self.rate_limiter.check(RATE_KEY, "navigate") {
            self.audit
                .log_denied(RATE_KEY, "navigate", &params.url, &err.to_string());
            return Ok(tool_err(err));
        }

        let url = match self
            .runtime
            .policy()
            .check_navigation_resolved(&params.url)
            .await
        {
            Ok(url) => url,
            Err(err) => {
                self.audit
                    .log_denied(RATE_KEY, "navigate", &params.url, &err.to_string());
                return Ok(tool_err(err));
            }
        };

        if self.content_blocker.should_block(url.as_str()) {
            let msg = format!("content blocked: {}", url);
            self.audit
                .log_denied(RATE_KEY, "navigate", &params.url, &msg);
            return Ok(tool_err(KovaxError::PolicyDenied(msg)));
        }

        let (backend, tab_id) = match self.runtime.require_active_tab().await {
            Ok(v) => v,
            Err(err) => return Ok(tool_err(err)),
        };

        let start = Instant::now();
        match backend.navigate(&tab_id, url.as_str()).await {
            Ok(result) => {
                if let Err(_err) = self
                    .runtime
                    .policy()
                    .check_navigation_resolved(&result.url)
                    .await
                {
                    let msg = format!("redirect to blocked host: {}", result.url);
                    self.audit
                        .log_denied(RATE_KEY, "navigate", &params.url, &msg);
                    let _ = backend.navigate(&tab_id, "about:blank").await;
                    return Ok(tool_err(KovaxError::PolicyDenied(msg)));
                }

                let duration = start.elapsed().as_millis() as u64;
                self.audit
                    .log_ok(RATE_KEY, "navigate", &params.url, duration);
                json_ok(&serde_json::json!({
                    "tab_id": tab_id,
                    "url": result.url,
                    "title": result.title,
                    "status": result.status,
                }))
            }
            Err(err) => {
                let duration = start.elapsed().as_millis() as u64;
                self.audit.log_error(
                    RATE_KEY,
                    "navigate",
                    &params.url,
                    &err.to_string(),
                    duration,
                );
                Ok(tool_err(err))
            }
        }
    }

    #[tool(
        description = "Return an accessibility snapshot with stable element refs for click/fill",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn snapshot(
        &self,
        Parameters(params): Parameters<SnapshotParams>,
    ) -> Result<CallToolResult, McpError> {
        if let Err(err) = self.rate_limiter.check(RATE_KEY, "snapshot") {
            return Ok(tool_err(err));
        }

        let (backend, tab_id) = match self.runtime.require_active_tab().await {
            Ok(v) => v,
            Err(err) => return Ok(tool_err(err)),
        };

        let start = Instant::now();
        let snap = match backend.snapshot(&tab_id).await {
            Ok(s) => {
                let duration = start.elapsed().as_millis() as u64;
                self.audit.log_ok(RATE_KEY, "snapshot", &tab_id, duration);
                s
            }
            Err(err) => return Ok(tool_err(err)),
        };
        let format = params.format.unwrap_or_else(|| "a11y".into());

        let body = match format.as_str() {
            "markdown" => match backend.markdown(&tab_id).await {
                Ok(md) => md,
                Err(err) => return Ok(tool_err(err)),
            },
            "both" => {
                let md = match backend.markdown(&tab_id).await {
                    Ok(md) => md,
                    Err(err) => return Ok(tool_err(err)),
                };
                format!(
                    "URL: {}\nTitle: {}\n\n## Markdown\n\n{}\n\n## Accessibility tree\n\n{}",
                    snap.url,
                    snap.title,
                    md,
                    format_a11y_tree(&snap.tree, 0)
                )
            }
            _ => format!(
                "URL: {}\nTitle: {}\n\n{}",
                snap.url,
                snap.title,
                format_a11y_tree(&snap.tree, 0)
            ),
        };

        Ok(text_ok(body))
    }

    #[tool(
        description = "Read the active tab as markdown and change nothing. Use it for page text. Use snapshot instead when the next step is click or fill, because markdown has no element refs.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn markdown(&self) -> Result<CallToolResult, McpError> {
        let (backend, tab_id) = match self.runtime.require_active_tab().await {
            Ok(v) => v,
            Err(err) => return Ok(tool_err(err)),
        };
        match backend.markdown(&tab_id).await {
            Ok(md) => Ok(text_ok(md)),
            Err(err) => Ok(tool_err(err)),
        }
    }

    #[tool(
        description = "Click an element by ref from snapshot",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn click(
        &self,
        Parameters(params): Parameters<ClickParams>,
    ) -> Result<CallToolResult, McpError> {
        if let Err(err) = self.rate_limiter.check(RATE_KEY, "click") {
            return Ok(tool_err(err));
        }

        let (backend, tab_id) = match self.runtime.require_active_tab().await {
            Ok(v) => v,
            Err(err) => return Ok(tool_err(err)),
        };

        let start = Instant::now();
        match backend.click(&tab_id, &params.ref_id).await {
            Ok(()) => {
                let duration = start.elapsed().as_millis() as u64;
                self.audit
                    .log_ok(RATE_KEY, "click", &params.ref_id, duration);
                Ok(text_ok(format!("clicked {}", params.ref_id)))
            }
            Err(err) => {
                let duration = start.elapsed().as_millis() as u64;
                self.audit.log_error(
                    RATE_KEY,
                    "click",
                    &params.ref_id,
                    &err.to_string(),
                    duration,
                );
                Ok(tool_err(err))
            }
        }
    }

    #[tool(
        description = "Replace the text in a textbox or searchbox from the last snapshot. Call snapshot first. A ref that is not a text field returns an error.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn fill(
        &self,
        Parameters(params): Parameters<FillParams>,
    ) -> Result<CallToolResult, McpError> {
        if let Err(err) = self.rate_limiter.check(RATE_KEY, "fill") {
            return Ok(tool_err(err));
        }

        let (backend, tab_id) = match self.runtime.require_active_tab().await {
            Ok(v) => v,
            Err(err) => return Ok(tool_err(err)),
        };

        let start = Instant::now();
        match backend.fill(&tab_id, &params.ref_id, &params.text).await {
            Ok(()) => {
                let duration = start.elapsed().as_millis() as u64;
                self.audit
                    .log_ok(RATE_KEY, "fill", &params.ref_id, duration);
                Ok(text_ok(format!("filled {}", params.ref_id)))
            }
            Err(err) => {
                let duration = start.elapsed().as_millis() as u64;
                self.audit
                    .log_error(RATE_KEY, "fill", &params.ref_id, &err.to_string(), duration);
                Ok(tool_err(err))
            }
        }
    }

    #[tool(
        description = "List open tabs",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn tabs(&self) -> Result<CallToolResult, McpError> {
        let backend = self.runtime.backend();
        match backend.list_tabs().await {
            Ok(tabs) => json_ok(&serde_json::json!({ "tabs": tabs })),
            Err(err) => Ok(tool_err(err)),
        }
    }

    #[tool(
        description = "Make one existing tab the active tab for later snapshot, markdown, click, and fill. Take tab_id from tabs.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn tab_focus(
        &self,
        Parameters(params): Parameters<FocusTabParams>,
    ) -> Result<CallToolResult, McpError> {
        match self.runtime.set_active_tab(&params.tab_id).await {
            Ok(info) => json_ok(&info),
            Err(err) => Ok(tool_err(err)),
        }
    }

    #[tool(
        description = "Return a PNG of the active tab and change nothing. Use it to check layout. For text or a ref to click, use markdown or snapshot.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn screenshot(&self) -> Result<CallToolResult, McpError> {
        let (backend, tab_id) = match self.runtime.require_active_tab().await {
            Ok(v) => v,
            Err(err) => return Ok(tool_err(err)),
        };
        match backend.screenshot(&tab_id).await {
            Ok(png_bytes) => {
                let b64 = base64_encode(&png_bytes);
                Ok(CallToolResult::success(vec![ContentBlock::Image(
                    ImageContent::new(b64, "image/png"),
                )]))
            }
            Err(err) => Ok(tool_err(err)),
        }
    }

    #[tool(
        description = "List all available extractors (built-in and custom)",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn extract_list(&self) -> Result<CallToolResult, McpError> {
        let list = self.extractors.list();
        json_ok(&list)
    }

    #[tool(
        description = "Run a custom extractor on the current page. Built-in extractors: links, forms, tables, meta, headings, images, scripts.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn extract(
        &self,
        Parameters(params): Parameters<ExtractParams>,
    ) -> Result<CallToolResult, McpError> {
        let extractor = match self.extractors.get(&params.extractor) {
            Some(e) => e,
            None => {
                return Ok(tool_err(KovaxError::InvalidArgument(format!(
                    "unknown extractor: {}. Use extract_list to see available extractors.",
                    params.extractor
                ))));
            }
        };

        let (backend, tab_id) = match self.runtime.require_active_tab().await {
            Ok(v) => v,
            Err(err) => return Ok(tool_err(err)),
        };

        let snap = match backend.snapshot(&tab_id).await {
            Ok(s) => s,
            Err(err) => return Ok(tool_err(err)),
        };

        if !self.extractors.url_matches(&params.extractor, &snap.url) {
            return Ok(tool_err(KovaxError::InvalidArgument(format!(
                "extractor '{}' does not match URL: {}",
                params.extractor, snap.url
            ))));
        }

        if !self.extractors.is_builtin(&params.extractor) {
            if let Err(err) = self.runtime.policy().check_evaluate_js() {
                self.audit
                    .log_denied(RATE_KEY, "extract", &params.extractor, &err.to_string());
                return Ok(tool_err(err));
            }
        }

        let data = match backend.evaluate_js(&tab_id, extractor.script()).await {
            Ok(val) => val,
            Err(err) => return Ok(tool_err(err)),
        };

        let result = ExtractResult {
            extractor: params.extractor.clone(),
            url: snap.url.clone(),
            data,
        };

        json_ok(&result)
    }

    #[tool(
        description = "Show backend kind and policy defaults",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn status(&self) -> Result<CallToolResult, McpError> {
        let cfg = self.runtime.policy().config();
        let backend_kind = format!("{:?}", self.runtime.backend().kind()).to_lowercase();

        json_ok(&serde_json::json!({
            "name": "kovax-mcp",
            "version": env!("CARGO_PKG_VERSION"),
            "backend": backend_kind,
            "model": "single-agent",
            "policy": {
                "block_private_networks": cfg.block_private_networks,
                "allow_http": cfg.allow_http,
                "allow_file": cfg.allow_file,
                "allow_evaluate_js": cfg.allow_evaluate_js,
                "max_tabs_per_session": cfg.max_tabs_per_session,
                "allow_hosts": cfg.allow_hosts,
            }
        }))
    }
}

#[tool_handler]
impl ServerHandler for KovaxServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("kovax-mcp", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Kovax is an agent-native browser runtime (Servo, single-agent). \
                 Prefer snapshot → click/fill by ref. \
                 One process shares one cookie jar. \
                 JS eval and private hosts are blocked by default. \
                 Redirects are checked after load (not Fetch.enable).",
            )
    }
}
