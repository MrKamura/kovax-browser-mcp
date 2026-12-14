# Architecture

Kovax is an agent-native browser runtime: cheap observations, hard policy defaults, **one Servo process / one cookie jar** (single-agent).

```
┌─────────────┐   MCP (stdio|HTTP)   ┌─────────────────────────────┐
│ Cursor/LLM  │ ◄──────────────────► │  tools + policy             │
└─────────────┘                      │           │                 │
                                     │           ▼                 │
                                     │      BrowserRuntime         │
                                     │           │                 │
                                     │           ▼                 │
                                     │      BrowserBackend         │
                                     │       Stub | Servo          │
                                     └─────────────────────────────┘
```

## Crates / modules

| Module | Role |
|--------|------|
| `mcp` | MCP tools (`goto`, `snapshot`, …) |
| `browser` | `BrowserBackend` trait, Stub + Servo |
| `session` | `BrowserRuntime` — one backend, active tab |
| `policy` | URL / SSRF / JS-eval gates |
| `audit` / `ratelimit` / `content_block` / `cookie_store` | Optional ops controls |

## Tools

| Tool | Purpose |
|------|---------|
| `goto` | Navigate (policy-checked; final URL re-checked after load) |
| `snapshot` / `markdown` / `screenshot` | Observations |
| `click` / `fill` | Actions by snapshot ref |
| `tabs` / `tab_focus` | Tabs in this process |
| `extract` / `extract_list` | Page extractors |
| `status` | Backend + policy summary |

There are **no** `session_new` / `session_list` / `session_close` tools.

## Transports

| Transport | When |
|-----------|------|
| **stdio** | Default MCP client spawn |
| **HTTP** | `KOVAX_TRANSPORT=http` — single agent / remote; still one browser |

## Backends

| Backend | Env | Notes |
|---------|-----|-------|
| **Servo** | `KOVAX_BACKEND=servo` (default) | Embedded engine. One process-wide cookie jar. |
| **Stub** | `KOVAX_BACKEND=stub` | In-memory fake for tests |

Chrome/CDP and Firefox are removed. Details: [`servo-implementation.md`](servo-implementation.md).

Redirect policy is post-load (and optional `NavigationRequest` pass-through).

## Design rules

1. Observations over pixels — a11y / markdown first.
2. Policy before navigate; final URL checked again after load.
3. Single-agent — no multi-session isolation promise.
4. One binary embeds Servo (Linux is the supported build target).

## Roadmap

1. ~~Stub + MCP stdio~~
2. ~~CDP Chrome~~ — removed in favor of Servo
3. ~~HTTP transport~~
4. ~~Audit / rate limit / content block / cookies~~
5. ~~Servo single-agent embed~~ (current)
6. Upstream Servo session jars (optional future) if multi-agent returns
