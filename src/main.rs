use anyhow::Result;
use kovax_mcp::{
    browser::{BrowserBackend, ServoBackend, StubBackend},
    AppConfig, AuditLog, ContentBlocker, CookieStore, KovaxServer, RateLimiter,
};
use rmcp::{
    transport::{
        stdio,
        streamable_http_server::{
            session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
        },
    },
    ServiceExt,
};
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    // MCP hosts speak on stdout — keep logs on stderr only.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    tracing::info!("starting kovax-mcp {}", env!("CARGO_PKG_VERSION"));

    // Load config: KOVAX_CONFIG env → config/default.toml → built-in defaults.
    let config = AppConfig::load();
    let policy = config.to_policy_config();
    let backend_kind = config.resolve_backend_kind();

    tracing::info!("backend kind: {backend_kind}");

    // Phase 2: audit, rate limiting, content blocking, cookie persistence
    let cookies_dir = config.resolve_cookies_dir();
    let cookie_store = CookieStore::new(&cookies_dir);
    if cookie_store.enabled() {
        tracing::info!("cookie persistence enabled: {cookies_dir}");
    }
    let cookie_profile = config.resolve_cookie_profile();

    let audit_path = config.resolve_audit_path();
    let audit = AuditLog::new(audit_path.as_deref());
    if audit.enabled() {
        tracing::info!("audit log enabled: {:?}", audit_path);
    }

    let rate_limit_config = config.to_rate_limit_config();
    if rate_limit_config.max_navigations_per_min > 0 {
        tracing::info!("rate limiting enabled");
    }
    let rate_limiter = RateLimiter::new(rate_limit_config);

    let content_block_config = config.to_content_block_config();
    let content_blocker = ContentBlocker::new(&content_block_config);
    if content_blocker.enabled() {
        tracing::info!(
            "content blocking enabled ({} domains)",
            content_blocker.blocked_count()
        );
    }

    let extractor_defs = config.to_extractor_defs();
    if !extractor_defs.is_empty() {
        tracing::info!("loaded {} custom extractors", extractor_defs.len());
    }

    let policy_for_backend =
        std::sync::Arc::new(kovax_mcp::policy::PolicyGuard::new(policy.clone()));

    let backend: Arc<dyn BrowserBackend> = match backend_kind.as_str() {
        "stub" => {
            tracing::info!("using stub backend");
            Arc::new(StubBackend::new())
        }
        "cdp" | "firefox" => {
            anyhow::bail!(
                "Chrome/CDP and Firefox backends were removed. \
                 Kovax is Servo-only (single-agent). Use KOVAX_BACKEND=servo or stub."
            );
        }
        _ => {
            tracing::info!("using Servo backend (single-agent, shared cookie jar)");
            Arc::new(ServoBackend::new(policy_for_backend)?)
        }
    };

    let server = KovaxServer::with_backend(
        policy,
        backend,
        cookie_store,
        cookie_profile,
        audit,
        rate_limiter,
        content_blocker,
        extractor_defs,
    )
    .await?;

    let transport_kind = config.resolve_transport_kind();

    match transport_kind.as_str() {
        "http" => {
            let port = config.resolve_port();
            let bind = config.resolve_bind();
            let token = config.resolve_http_token();

            // Security: refuse to bind to a non-loopback address without a token.
            if !AppConfig::is_loopback_bind(&bind) && token.is_none() {
                anyhow::bail!(
                    "refusing to bind to non-loopback address {bind} without KOVAX_HTTP_TOKEN. \
                     Set KOVAX_HTTP_TOKEN or use KOVAX_BIND=127.0.0.1"
                );
            }

            tracing::info!("transport: streamable HTTP on {bind}:{port}");
            if token.is_some() {
                tracing::info!("HTTP auth: bearer token required");
            } else {
                tracing::info!("HTTP auth: disabled (loopback only)");
            }

            let ct = tokio_util::sync::CancellationToken::new();
            let server_clone = server.clone();

            let service = StreamableHttpService::new(
                move || Ok(server_clone.clone()),
                LocalSessionManager::default().into(),
                StreamableHttpServerConfig::default().with_cancellation_token(ct.child_token()),
            );

            // Bearer token auth middleware for /mcp
            let auth_token = token.clone();
            let mcp_route = axum::Router::new().route_service("/mcp", service).layer(
                axum::middleware::from_fn(
                    move |req: axum::extract::Request, next: axum::middleware::Next| {
                        let token = auth_token.clone();
                        async move {
                            // If no token is configured (loopback-only mode), skip auth.
                            let expected = match token {
                                Some(ref t) => t,
                                None => return next.run(req).await,
                            };

                            let auth_header = req
                                .headers()
                                .get("authorization")
                                .and_then(|v| v.to_str().ok());

                            match auth_header {
                                Some(value) if value == format!("Bearer {expected}") => {
                                    next.run(req).await
                                }
                                _ => axum::response::IntoResponse::into_response((
                                    axum::http::StatusCode::UNAUTHORIZED,
                                    "missing or invalid bearer token",
                                )),
                            }
                        }
                    },
                ),
            );

            // /health is process liveness. /ready fails when the browser handler has stopped.
            let ready_server = server.clone();
            let health_router = axum::Router::new()
                .route(
                    "/health",
                    axum::routing::get(|| async { (axum::http::StatusCode::OK, "ok".to_string()) }),
                )
                .route(
                    "/ready",
                    axum::routing::get(move || {
                        let ready_server = ready_server.clone();
                        async move {
                            match ready_server.health().await {
                                Ok(()) => (axum::http::StatusCode::OK, "ok".to_string()),
                                Err(err) => {
                                    (axum::http::StatusCode::SERVICE_UNAVAILABLE, err.to_string())
                                }
                            }
                        }
                    }),
                );

            let router = axum::Router::new()
                .merge(health_router)
                .merge(mcp_route)
                .layer(axum::extract::DefaultBodyLimit::max(10 * 1024 * 1024)); // 10 MB

            let listener = tokio::net::TcpListener::bind(format!("{bind}:{port}")).await?;

            axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    tokio::signal::ctrl_c().await.ok();
                    ct.cancel();
                })
                .await?;
        }
        _ => {
            tracing::info!("transport: stdio");
            let service = server.serve(stdio()).await.inspect_err(|err| {
                tracing::error!("failed to serve MCP: {err:?}");
            })?;
            service.waiting().await?;
        }
    }

    Ok(())
}
