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
                                     │   offscreen (software)      │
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
| `back` / `forward` / `reload` | History and reload (final URL re-checked after load) |
| `snapshot` / `markdown` / `screenshot` | Observations |
| `click` / `fill` / `hover` | Actions by snapshot ref |
| `select_option` / `press_key` | Form and keyboard actions |
| `scroll` | Scroll the page (up/down/left/right/top/bottom) |
| `tabs` / `tab_focus` / `new_tab` / `close_tab` | Tabs in this process |
| `extract` / `extract_list` | Page extractors. Details: [`extractors.md`](extractors.md) |
| `status` | Backend + policy summary |

There are **no** `session_new` / `session_list` / `session_close` tools.

Typical agent loop: `goto` → `snapshot` → `click`/`fill` → `markdown`.

`press_key` dispatches synthetic events: JS handlers fire, but native form submission does not. For a search box, `fill` the query then `press_key` Enter works when the site listens for keydown.

Policy defaults and optional controls: [`configuration.md`](configuration.md).

## Transports

| Transport | When |
|-----------|------|
| **stdio** | Default MCP client spawn |
| **HTTP** | `KOVAX_TRANSPORT=http` — single agent / remote; still one browser |

## Backend

**Servo** only (`KOVAX_BACKEND=servo`). Details: [`servo-implementation.md`](servo-implementation.md).

| Mode | How |
|------|-----|
| Offscreen (always) | `SoftwareRenderingContext`; PNGs via MCP `screenshot` |

Redirect policy is post-load (and optional `NavigationRequest` pass-through).

## Platforms

| Target | Role |
|--------|------|
| Linux x86_64 | Quality gate (`CI`) and GitHub Release |
| Windows MSVC | Release + Artifacts; ANGLE `libEGL` / `libGLESv2` beside the exe |
| macOS aarch64 | Release + Artifacts (`macos-15`, Homebrew `llvm@20`) |

One offscreen binary per platform. No window build and no `KOVAX_SHOW_WINDOW`.

Download: GitHub **Releases**, or Actions **Artifacts** via `scripts/download-release.sh` / `download-ci-build.sh` (and the `.ps1` variants).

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
6. ~~Optional visible window~~ — removed in 1.1.1 (agent-only offscreen; one binary per platform)
7. ~~Native CI artifacts (Linux / Windows / macOS)~~
8. Upstream Servo session jars (optional future) if multi-agent returns
