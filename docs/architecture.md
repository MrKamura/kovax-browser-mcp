# Kovax MCP — Architecture

Agent-native browser runtime. Not a human browser shell — an MCP tool surface
optimized for LLM agents: cheap observations, hard policy defaults, multi-session.

```
┌─────────────┐  MCP (stdio / HTTP)     ┌──────────────────────────────┐
│  AI Agent   │ ──────────────────────► │  kovax-mcp                   │
│ Cursor/LLM  │ ◄────────────────────── │  tools + policy + sessions   │
└─────────────┘  a11y / markdown / refs └──────────────┬───────────────┘
                                                       │
                           ┌───────────────────────────┼──────────────────┐
                           ▼                           ▼                  ▼
                      SessionStore               PolicyGuard         Extractors
                           │                           │
                           └────────────► BrowserBackend ◄───────────────┘
                                          (trait)
                                ┌──────────┼──────────┐
                                ▼          ▼          ▼
                              Stub       CDP       Servo
                           (dev/tests) (Chromium) (future)
```

## Crates / modules

| Module | Role |
|--------|------|
| `browser` | `BrowserBackend` trait, page model, stub + CDP backends |
| `session` | Tab + session lifecycle |
| `policy` | URL allow/deny, private net block, JS eval gate |
| `config` | TOML config loading, env var overrides |
| `mcp` | MCP tools (`goto`, `snapshot`, `click`, …) |
| `error` | Shared error types |

## MCP tool surface

| Tool | Purpose |
|------|---------|
| `session_new` / `session_list` / `session_close` | Isolate agent work |
| `goto` | Navigate (policy-checked) |
| `snapshot` | Accessibility tree with stable `ref`s |
| `markdown` | Token-cheap page extract |
| `click` / `fill` | Act by `ref` (not brittle CSS) |
| `screenshot` | Capture PNG of current page |
| `tabs` / `tab_focus` | List / focus tabs |
| `status` | Backend + policy summary |

Intentionally **no** `evaluate_js` by default.

## Transports

| Transport | Env var | Use case |
|-----------|---------|----------|
| **stdio** | `KOVAX_TRANSPORT=stdio` (default) | Local IDE integration (Zed, Cursor, Claude) |
| **HTTP** | `KOVAX_TRANSPORT=http` | Remote access, multi-client, Docker |

HTTP endpoint: `POST /mcp` (Streamable HTTP per MCP spec).

## Backends

Same MCP tools on every backend. The host sets `KOVAX_BACKEND` (or `backend.kind`); agents do not choose the engine by name.

| Backend | Env var | Description |
|---------|---------|-------------|
| **Stub** | `KOVAX_BACKEND=stub` | In-memory fake for tests and CI. No Chrome and no real pages. |
| **CDP** | `KOVAX_BACKEND=cdp` (default) | Local Chrome or Chromium via the Chrome DevTools Protocol. Optional: `KOVAX_CDP_URL` / `connect_url` attaches to an already running CDP endpoint (for example Lightpanda). That is still CDP, not a separate cloud backend. |
| **Servo** | `KOVAX_BACKEND=servo` | Not implemented: no session isolation. `servo` 0.1.0 exposes only process-wide public/private jars via `SiteDataManager`; `WebViewBuilder` has no user context. Startup bails (same contract as a shared cookie jar). Optional cargo feature `servo`. |

CDP options:
- `KOVAX_HEADLESS=false` — show the Chrome window (default: headless)
- `chrome_path` in config — explicit Chrome binary path
- `KOVAX_CDP_URL` — skip launching Chrome and talk to an existing CDP server

```
Stub (tests) → CDP (Chrome today) → Servo (blocked: no session isolation in 0.1.0)
```

## Design rules

1. **Observations over pixels** — a11y / markdown first; screenshots optional.
2. **Policy before navigate** — every URL goes through `PolicyGuard`.
3. **Backend-agnostic** — agents never see Stub vs CDP vs Servo.
4. **One binary** — `kovax-mcp` speaks MCP; host spawns it.
5. **Deterministic tools** — no LLM inside the runtime; planning stays in the agent.

## Roadmap

1. ~~Stub backend + MCP stdio~~ ✅
2. ~~CDP backend (Chrome)~~ ✅
3. ~~Streamable HTTP transport~~ ✅
4. ~~Audit log~~ ✅ shipped, off until configured (`KOVAX_AUDIT_LOG` / `[audit]`)
5. ~~Proxy support~~ ✅ HTTP and SOCKS5 (`KOVAX_PROXY` / `[backend.cdp] proxy`)
6. ~~Content blocking~~ ✅ shipped, off until configured (`[content_block]`)
7. ~~Rate limiting and cookie persistence~~ ✅ shipped, off until configured
8. ~~Pre-request blocking (`Fetch.enable`) for Document navigations~~ ✅ redirects and link clicks checked before send; non-Document subresources not gated
9. Servo embed experiment — stopped: Ubuntu spike (`examples/servo_cookie_spike`) printed `RESULT=LEAKED` (cookie set in WebView A visible in B); no per-session jar API; backend refuses to start
10. Fetch-gate non-Document subresources (scripts, images, XHR)
11. RBAC — not started
12. Network summary tools — not started