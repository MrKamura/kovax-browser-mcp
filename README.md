# Kovax MCP

[![M8ven Score](https://m8ven.ai/badge/mcp/mrkamura-kovax-mcp-84v8ad?v=02227eb3ade8463397289ae1d12d7b36)](https://m8ven.ai/mcp/mrkamura-kovax-mcp-84v8ad?s=readme)
[![Listed on Best MCP](https://bestmcp.it/badge/github/MrKamura/kovax-mcp.svg)](https://bestmcp.it/browser-automation/kovax/?utm_source=github&utm_medium=readme_badge&utm_campaign=badge)

![Kovax MCP 1.1.0 — Servo architecture and advantages](./docs-site/cover.jpg)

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
# After v1.1.1 is published — Linux / macOS (slim / offscreen)
./scripts/download-release.sh v1.1.1
# Visible window build:
WINDOW=1 ./scripts/download-release.sh v1.1.1

# Windows (PowerShell) — bypasses Chrome download UI
pwsh scripts/download-release.ps1 -Tag v1.1.1
pwsh scripts/download-release.ps1 -Tag v1.1.1 -Window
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
        "KOVAX_SHOW_WINDOW": "1",
        "RUST_LOG": "info"
      }
    }
  }
}
```

**Zed** — see [`examples/zed-settings-linux.json`](examples/zed-settings-linux.json) or Windows [`examples/zed-settings.json`](examples/zed-settings.json) (`KOVAX_SHOW_WINDOW`, optional `KOVAX_CONFIG` for local Vite).

### 3. Optional: see the page

Default is offscreen. Releases ship **slim** (no winit) and **window** (`*-window`, `--features window`) binaries. Only the window build honors `KOVAX_SHOW_WINDOW=1`. Use `screenshot` if you only need a PNG in the agent.

### 4. Optional: local HTTP (Vite)

Defaults block `http://` and loopback. Copy [`examples/local-dev.toml`](examples/local-dev.toml) and set `KOVAX_CONFIG` to that path.

## Backend

Only **Servo** is supported (embedded engine, one cookie jar per process).

```bash
KOVAX_BACKEND=servo kovax-mcp   # default; other values refuse to start
KOVAX_SHOW_WINDOW=1 kovax-mcp   # needs --features window / *-window binary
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
| `snapshot` | Accessibility tree with `ref`s |
| `markdown` | Shorter text of the current page |
| `click` / `fill` | Act on a `ref` from the last snapshot |
| `screenshot` | PNG of the current page |
| `tabs` / `tab_focus` | Tabs in this process |
| `extract` | A built-in extractor, or a custom one if `evaluate_js` is enabled |
| `extract_list` | Names the extractors the server will run |
| `status` | Backend and the policy that is actually in effect |

Typical agent loop: `goto` → `snapshot` → `click`/`fill` → `markdown`.

## Comparison

| | **Kovax** | Browser Use | Firecrawl | Playwright MCP |
|---|---------|-------------|-----------|----------------|
| Shape | Local MCP binary | Python library | Cloud API | MCP server |
| Observations | A11y tree and markdown | Screenshots | Cloud extract | Screenshots |
| Policy on navigation | On by default | No | Basic filters | No |
| Runs on your machine | Yes | Yes | No | Yes |

Token counts versus raw HTML and a screenshot workflow are in the table below. Reproduce with `python benchmarks/token_benchmark.py`.

**Known limitations:**
- Single-agent: one process shares one cookie jar (no multi-session isolation).
- DNS rebinding is not prevented.
- Redirects are checked after load (post-load / `NavigationRequest`). Scripts/images/XHR are not gated.
- Content blocking applies to the `goto` URL only, not to subresources.
- Quality gate is Linux x86_64; Windows/macOS come from CI Artifacts (Windows needs ANGLE DLLs beside the exe).

Docs: [`architecture`](docs/architecture.md) · [`servo`](docs/servo-implementation.md) · [`build`](docs/build-from-source.md) · [`deploy`](docs/deployment.md) · [`download & trust`](docs/download-and-trust.md) · [`comparison`](docs/COMPARISON.md).

## How big an observation is

Same page, different formats. This is the token benchmark, not a latency comparison with another agent framework.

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
| `KOVAX_SHOW_WINDOW` | off | `1` / `true` — OS window on **window** builds only (`*-window` / `--features window`); slim stays offscreen |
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

The server is listed on [Glama](https://glama.ai/mcp/servers/MrKamura/kovax-mcp). You can browse its tools and quality score there. Prefer a fresh **Artifacts** CI binary (or a Linux source build) over older Chrome-era release assets.

## License

MIT

Author [MrKamura](https://github.com/MrKamura/kovax-mcp/commits?author=MrKamura)