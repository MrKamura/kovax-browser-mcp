# Kovax MCP

[![M8ven Score](https://m8ven.ai/badge/mcp/mrkamura-kovax-mcp-84v8ad?v=02227eb3ade8463397289ae1d12d7b36)](https://m8ven.ai/mcp/mrkamura-kovax-mcp-84v8ad?s=readme)
[![Listed on Best MCP](https://bestmcp.it/badge/github/MrKamura/kovax-mcp.svg)](https://bestmcp.it/browser-automation/kovax/?utm_source=github&utm_medium=readme_badge&utm_campaign=badge)

![Kovax MCP — Servo, offscreen, single-agent](./docs-site/cover.jpg)

**[mrkamura.github.io/kovax-mcp](https://mrkamura.github.io/kovax-mcp)** — Landing page & docs

Agent-native browser runtime for AI agents — exposed over [MCP](https://modelcontextprotocol.io).

Embeds **Servo** (no Chrome). One process = one cookie jar (**single-agent**). Cheap observations (a11y / markdown), stable element refs, hard policy defaults (no private hosts, no `file://`, no JS eval by default).

## Status

| Layer | State |
|-------|--------|
| MCP stdio server (`rmcp`) | ✅ |
| Streamable HTTP transport | ✅ |
| Single-agent tabs / policy | ✅ |
| Servo embed | ✅ only backend; one process-wide cookie jar |
| Cookie persistence | ✅ shipped, off until configured (one profile) |
| Audit log | ✅ shipped, off until configured |
| Rate limiting | ✅ shipped, off until configured |
| Content blocking | ✅ shipped, off until configured |
| Python / TypeScript SDK | ✅ single-agent (no session tools) |
| Docker deployment | ✅ (build on Linux) |
| Stub / Chrome / CDP | ❌ removed |

## Download

Quality gate: **Linux x86_64**. Tagged releases publish **Linux / Windows / macOS** binaries. Windows packs include ANGLE DLLs.

**Prefer GitHub Releases** (not Actions artifact links) — Chrome Safe Browsing often blocks unsigned `.exe` zips from the Actions CDN. Details: [`docs/download-and-trust.md`](docs/download-and-trust.md).

```bash
# Linux or macOS
./scripts/download-release.sh v1.1.2

# Windows (PowerShell) — bypasses Chrome download UI
pwsh scripts/download-release.ps1 -Tag v1.1.2
```

Dev snapshots from CI (unsigned, may trip Chrome): `./scripts/download-ci-build.sh` / `download-ci-build.ps1`.

On Windows, keep `libEGL.dll` and `libGLESv2.dll` next to the `.exe`. Build from source: [`docs/build-from-source.md`](docs/build-from-source.md).

## Quick start

### 1. Get a binary

Build on Linux (`cargo build --release`) or install a CI artifact (scripts above).

### 2. Point the MCP client at the binary

Restart the client. Tools such as `goto`, `snapshot`, `click`, and `fill` appear in the agent chat.

**Cursor / Claude Desktop** — project `.cursor/mcp.json`, or the client's MCP settings:

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/home/YOU/.local/kovax-mcp/kovax-mcp",
      "env": {
        "KOVAX_BACKEND": "servo",
        "RUST_LOG": "info"
      }
    }
  }
}
```

**Zed** — see [`examples/zed-settings-linux.json`](examples/zed-settings-linux.json) or Windows [`examples/zed-settings.json`](examples/zed-settings.json) (optional `KOVAX_CONFIG` for local Vite).

### 3. Rendering

Servo always renders offscreen (`SoftwareRenderingContext`). Use the MCP `screenshot` tool when the agent needs a PNG.

### 4. Optional: local HTTP (Vite)

Defaults block `http://` and loopback. Copy [`examples/local-dev.toml`](examples/local-dev.toml) and set `KOVAX_CONFIG` to that path.

## Backend

Only **Servo** is supported (embedded engine, one cookie jar per process).

```bash
KOVAX_BACKEND=servo kovax-mcp   # default; other values refuse to start
```

## Docker

```bash
docker build -t kovax-mcp .
# The image binds 0.0.0.0 and refuses to start without a token.
token=$(openssl rand -hex 32)
docker run -p 3000:3000 -e KOVAX_HTTP_TOKEN=$token kovax-mcp
```

## HTTP transport

For remote access (still one browser / one agent):

```bash
# Loopback, no token required
KOVAX_TRANSPORT=http KOVAX_PORT=3000 kovax-mcp

# Any other bind address refuses to start unless a bearer token is set
KOVAX_TRANSPORT=http KOVAX_BIND=0.0.0.0 KOVAX_HTTP_TOKEN=$(openssl rand -hex 32) kovax-mcp
```

MCP endpoint: `http://localhost:3000/mcp`

`GET /health` means the process is up. `GET /ready` returns 200 while the Servo backend is healthy. Neither route requires a token.

## Tools

| Tool | What it does |
|------|----------------|
| `goto` | Navigate the active tab after the policy check |
| `back` / `forward` | Step through session history |
| `reload` | Reload the current page |
| `snapshot` | Accessibility tree with `ref`s |
| `markdown` | Shorter text of the current page |
| `click` / `fill` | Act on a `ref` from the last snapshot |
| `hover` | Dispatch mouse events on a `ref` (menus, tooltips) |
| `select_option` | Choose a `<select>` option by value or text |
| `press_key` | Send a key event (Enter, Tab, Escape, …) |
| `scroll` | Scroll up / down / left / right / top / bottom |
| `screenshot` | PNG of the current page |
| `tabs` / `tab_focus` | Tabs in this process |
| `new_tab` / `close_tab` | Open or close a tab |
| `extract` | A built-in extractor, or a custom one if `evaluate_js` is enabled |
| `extract_list` | Names the extractors the server will run |
| `status` | Backend and the policy that is actually in effect |

Typical agent loop: `goto` → `snapshot` → `click`/`fill` → `markdown`.

`press_key` dispatches synthetic events: JS handlers fire, but native form submission does not. For a search box, `fill` the query then `press_key` Enter works when the site listens for keydown.

## Comparison

| | **Kovax** | Browser Use | Firecrawl | Playwright MCP |
|---|---------|-------------|-----------|----------------|
| Shape | Local MCP binary | Python library | Cloud API | MCP server |
| Observations | A11y tree and markdown | Screenshots | Cloud extract | Screenshots |
| Policy on navigation | On by default | No | Basic filters | No |
| Runs on your machine | Yes | Yes | No | Yes |

A timed run against Playwright Chromium is in the table further down. The token table under it is a separate synthetic page, not that run.

**Known limitations:**
- Single-agent: one process shares one cookie jar (no multi-session isolation).
- DNS rebinding is not prevented.
- Redirects are checked after load (post-load / `NavigationRequest`). Scripts/images/XHR are not gated.
- Content blocking applies to the `goto` URL only, not to subresources.
- Quality gate is Linux x86_64. Windows and macOS ship in GitHub Releases and CI Artifacts (Windows needs ANGLE DLLs beside the exe).

Docs: [`architecture`](docs/architecture.md) · [`servo`](docs/servo-implementation.md) · [`build`](docs/build-from-source.md) · [`deploy`](docs/deployment.md) · [`download & trust`](docs/download-and-trust.md) · [`comparison`](docs/COMPARISON.md) · [`compatibility`](docs/compatibility/README.md) · [`final report`](docs/compatibility/FINAL_REPORT_EN.md) · [`complete results`](docs/compatibility/COMPLETE_RESULTS.md) · [`VPN notice`](docs/compatibility/VPN_NOTICE.md).

## Measured against Playwright Chromium

Windows, 17 Dec 2026, Servo 0.9.0 (release 1.1.2). Five repeats of one URL, process already running. Figures are medians, including character counts. Kovax observation is `snapshot`. Playwright 1.66 observation is `page.aria_snapshot(mode="ai")`. Model time is not included. Each cell is Kovax / Playwright. Pages: `https://example.com/`, `https://news.ycombinator.com/`, `https://www.rust-lang.org/`, `https://en.wikipedia.org/wiki/Rust_(programming_language)`.

| Page | Open | Observe | Characters | RSS |
|------|------|---------|------------|-----|
| example.com | 29 ms / 15 ms | 25 ms / 25 ms | 118 / 1,189 | 114 / 197 MB |
| news.ycombinator.com | 243 ms / 274 ms | 18 ms / 84 ms | 6,406 / 44,027 | 135 / 234 MB |
| rust-lang.org | 125 ms / 19 ms | 38 ms / 52 ms | 1,518 / 11,490 | 165 / 227 MB |
| Wikipedia: Rust | 215 ms / 282 ms | 291 ms / 648 ms | 65,336 / 524,016 | 349 / 409 MB |

The Kovax tree was shorter on every page: 10× on example.com, 6.9× on Hacker News, 7.6× on rust-lang.org, and 8.0× on the Wikipedia article. Chromium opened example.com and rust-lang.org faster. Kovax opened Hacker News and the article faster. RSS was lower for Kovax on every page. On the Wikipedia article both processes were still growing at the fifth run, so that RSS median is not a plateau. Reproduce with `python benchmarks/servo_vs_chrome.py`.

## How big an observation is

Same synthetic page, different formats. This script does not open a live browser. Screenshot tokens are an estimate of 2,000 per image, not a measured PNG.

<!-- BENCHMARK_RESULTS_START -->
| Format | Tokens | vs Kovax a11y |
|--------|-------:|--------------:|
| Kovax a11y tree | 495 | 1.0x (baseline) |
| Kovax markdown | 138 | 0.3x |
| Raw HTML | 2,496 | 5.0x |
| Screenshot × 3 (workflow) | 6,000 | **12.1x** |
<!-- BENCHMARK_RESULTS_END -->

See [`benchmarks/README.md`](benchmarks/README.md) for full methodology and results.

## Custom Extractors

Extract structured data from pages using JavaScript. Built-in extractors:

| Extractor | Description |
|-----------|-------------|
| `links` | All links with href, text, rel |
| `forms` | All forms with input fields |
| `tables` | All tables as row arrays |
| `meta` | Page metadata (title, OG, description) |
| `headings` | All h1-h6 headings |
| `images` | All images with src, alt, dimensions |
| `scripts` | Script sources and inline count |

Define custom extractors in a config file (see [Configuration](#configuration)):

```toml
[[extractor]]
name = "prices"
description = "Extract product prices"
script = "(() => [...document.querySelectorAll('.price')].map(el => el.textContent.trim()))()"
url_pattern = "*.shop.com/*"
```

Use via MCP:
```
extract_list → see available extractors
extract(extractor="links") → run on current page
```

## Optional features

These stay off until set in a config file or with the matching environment variables:

### Audit log
```toml
[audit]
path = "kovax-audit.log"   # JSON-lines, one event per action
```

### Rate limiting
```toml
[rate_limit]
enabled = true
max_navigations_per_min = 60
max_snapshots_per_min = 120
max_clicks_per_min = 120
max_fills_per_min = 60
```

### Content blocking
```toml
[content_block]
enabled = true
extra_block_domains = ["ads.example.com"]
allow_domains = ["trusted.com"]
```

### Cookie persistence
```toml
[cookies]
dir = "./cookies"
profile = "default"   # single-agent profile label
```

## Environment variables

| Variable | Default | Description |
|----------|---------|-------------|
| `KOVAX_BACKEND` | `servo` | Must be `servo` (stub/cdp/firefox refuse to start) |
| `KOVAX_TRANSPORT` | `stdio` | Transport: `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP transport port |
| `KOVAX_BIND` | `127.0.0.1` | HTTP transport bind address (loopback by default) |
| `KOVAX_HTTP_TOKEN` | — | Bearer token for HTTP auth (required for non-loopback bind) |
| `KOVAX_CONFIG` | — | Path to config file |
| `KOVAX_AUDIT_LOG` | — | Audit log file path |
| `KOVAX_COOKIES_DIR` | — | Cookie persistence directory |
| `KOVAX_COOKIE_PROFILE` | — | Single-agent cookie profile label |
| `RUST_LOG` | `info` | Log level |

## Configuration

The binary embeds the same defaults as [`config/default.toml`](config/default.toml). Change settings in one of two ways.

### Environment variables in the MCP client

For audit path, cookie dir/profile, transport, and most other switches, put them in the client's `env` block. They override both the built-in defaults and any config file.

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/home/YOU/path/to/kovax-mcp/target/release/kovax-mcp",
      "env": {
        "KOVAX_AUDIT_LOG": "/var/log/kovax-audit.log",
        "KOVAX_COOKIES_DIR": "/var/lib/kovax/cookies",
        "KOVAX_COOKIE_PROFILE": "default",
        "RUST_LOG": "info"
      }
    }
  }
}
```

The full list is in [Environment variables](#environment-variables).

### Your own TOML file

Use a file when you need host allowlists, rate limits, content blocking, or custom extractors. Copy the sample from the repo, edit it, and point `KOVAX_CONFIG` at the absolute path:

```bash
curl -fsSL -o /etc/kovax/kovax.toml \
  https://raw.githubusercontent.com/MrKamura/kovax-mcp/master/config/default.toml
```

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/home/YOU/path/to/kovax-mcp/target/release/kovax-mcp",
      "env": {
        "KOVAX_CONFIG": "/etc/kovax/kovax.toml"
      }
    }
  }
}
```

Load order at startup:

1. `KOVAX_CONFIG` if set and the file opens
2. otherwise `config/default.toml` relative to the process working directory
3. otherwise the built-in defaults

Cursor usually does not start the process in this repository, so without `KOVAX_CONFIG` the binary will not see `config/default.toml` from the checkout and will use the built-ins. Restart the MCP client after changing `env` or the TOML file.

## Policy defaults

On before you edit a config file:

- HTTPS only (`allow_http = false`)
- Private, loopback, and link-local hosts blocked, including after DNS. A failed lookup is a denial.
- `file://` blocked
- `evaluate_js` off. A custom extractor cannot skip that gate by reusing a built-in name.
- Navigation timeout: 30s
- Tab caps from the config defaults
- One Servo cookie jar per process

Host allowlists, audit, rate limits, content blocking, and cookie persistence stay off until configured.

## Architecture

See [`docs/architecture.md`](docs/architecture.md), [`docs/deployment.md`](docs/deployment.md), and [`docs/servo-implementation.md`](docs/servo-implementation.md).

```
Agent ──MCP──► kovax-mcp ──► PolicyGuard ──► ServoBackend
                 │
            RateLimiter
            AuditLog
            ContentBlocker
            CookieStore
```

Servo is the only backend.

## Try it before you install

The server is listed on [Glama](https://glama.ai/mcp/servers/MrKamura/kovax-mcp). You can browse its tools and quality score there. Install the current GitHub Release rather than an Actions artifact.

## License

MIT

Author [MrKamura](https://github.com/MrKamura/kovax-mcp/commits?author=MrKamura)