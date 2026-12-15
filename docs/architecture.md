# Architecture

Kovax is an agent-native browser runtime: cheap observations, hard policy defaults, **one Servo process / one cookie jar** (single-agent). No Chrome/CDP, no stub, no multi-session tools.

```
┌─────────────┐   MCP (stdio|HTTP)   ┌─────────────────────────────┐
│ Cursor/LLM  │ ◄──────────────────► │  tools + policy             │
└─────────────┘                      │           │                 │
                                     │           ▼                 │
                                     │      BrowserRuntime         │
                                     │           │                 │
                                     │           ▼                 │
                                     │      ServoBackend           │
                                     │   software | windowed UI    │
                                     └─────────────────────────────┘
```

## Crates / modules

| Module | Role |
|--------|------|
| `mcp` | MCP tools (`goto`, `snapshot`, …) |
| `browser` | `BrowserBackend` trait + Servo embed |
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

## Backend

**Servo** only (`KOVAX_BACKEND=servo`). Details: [`servo-implementation.md`](servo-implementation.md).

| Mode | How |
|------|-----|
| Offscreen (default) | `SoftwareRenderingContext` |
| Visible window | `KOVAX_SHOW_WINDOW=1` → `winit` + `WindowRenderingContext` |

Redirect policy is post-load (and optional `NavigationRequest` pass-through).

## Platforms

| Target | Role |
|--------|------|
| Linux x86_64 | Quality gate (`CI` workflow) |
| Windows MSVC | Artifacts (+ ANGLE `libEGL` / `libGLESv2`) |
| macOS aarch64 | Artifacts (`macos-15`, Homebrew `llvm@20`) |

Download: Actions **Artifacts** workflow, or `scripts/download-ci-build.sh` / `.ps1`.

## Design rules

1. Observations over pixels — a11y / markdown first.
2. Policy before navigate; final URL checked again after load.
3. Single-agent — no multi-session isolation promise.
4. One binary embeds Servo; Windows ships ANGLE DLLs next to the exe.

## Roadmap

1. ~~Stub + MCP stdio~~ — stub removed; Servo-only
2. ~~CDP Chrome~~ — removed in favor of Servo
3. ~~HTTP transport~~
4. ~~Audit / rate limit / content block / cookies~~
5. ~~Servo single-agent embed~~
6. ~~Optional visible window (`KOVAX_SHOW_WINDOW`)~~
7. ~~Native CI artifacts (Linux / Windows / macOS)~~
8. Upstream Servo session jars (optional future) if multi-agent returns
