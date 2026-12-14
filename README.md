# Kovax MCP

[![M8ven Score](https://m8ven.ai/badge/mcp/mrkamura-kovax-mcp-84v8ad?v=02227eb3ade8463397289ae1d12d7b36)](https://m8ven.ai/mcp/mrkamura-kovax-mcp-84v8ad?s=readme)
[![Listed on Best MCP](https://bestmcp.it/badge/github/MrKamura/kovax-mcp.svg)](https://bestmcp.it/browser-automation/kovax/?utm_source=github&utm_medium=readme_badge&utm_campaign=badge)

![Kovax MCP 1.0 — agent, transport, policy, one Chrome](./docs-site/cover.jpg)

**[mrkamura.github.io/kovax-mcp](https://mrkamura.github.io/kovax-mcp)** — Landing page & docs

Agent-native browser runtime for AI agents — exposed over [MCP](https://modelcontextprotocol.io).

Not a human Chrome replacement. Kovax gives agents **cheap observations** (a11y tree / markdown), **stable element refs**, and **hard policy defaults** (no private hosts, no `file://`, no JS eval by default).

## Status

| Layer | State |
|-------|--------|
| MCP stdio server (`rmcp`) | ✅ |
| Streamable HTTP transport | ✅ |
| Sessions / tabs / policy | ✅ |
| Stub browser backend | ✅ in-memory fake for tests; no Chrome |
| CDP (Chrome / Chromium) | ✅ default; drives local Chrome, or an existing CDP endpoint |
| Cookie persistence | ✅ shipped, off until configured |
| Audit log | ✅ shipped, off until configured |
| Rate limiting | ✅ shipped, off until configured |
| Content blocking | ✅ shipped, off until configured |
| Python SDK | ✅ |
| Docker deployment | ✅ |
| Servo embed | ❌ not implemented: no session isolation (servo 0.1.0 shares one cookie jar; no per-WebView user context API) |

## Download

Pre-built binaries are attached to every [GitHub Release](https://github.com/MrKamura/kovax-mcp/releases):

| Platform | File |
|----------|------|
| **Windows** x86_64 | `kovax-mcp-1.0.1-windows-x86_64.exe` |
| **Linux** x86_64 | `kovax-mcp-1.0.1-linux-x86_64` |
| **macOS** Apple Silicon | `kovax-mcp-1.0.1-macos-aarch64` |

The version in the filename matches the release tag. Each binary has a `.sha256` checksum file next to it.

**Version:** [`1.0.1`](https://github.com/MrKamura/kovax-mcp/releases/tag/v1.0.1)

## Quick start

The release file is an MCP server. You do not open it like a normal app. An MCP client (Cursor, Claude Desktop, or Zed) starts it and talks to it over stdio. There is no compile step.

### 1. Install Chrome or Chromium

The default backend drives a real browser. Without Chrome or Chromium the server will not browse pages.

### 2. Download the binary

Put the file somewhere permanent and use its full path in the next step. Each release also has a `.sha256` next to the binary.

**Windows**

```powershell
mkdir C:\Tools -Force
curl.exe -fsSL -o C:\Tools\kovax-mcp.exe https://github.com/MrKamura/kovax-mcp/releases/download/v1.0.1/kovax-mcp-1.0.1-windows-x86_64.exe
```

**Linux**

```bash
mkdir -p ~/bin
curl -fsSL -o ~/bin/kovax-mcp https://github.com/MrKamura/kovax-mcp/releases/download/v1.0.1/kovax-mcp-1.0.1-linux-x86_64
chmod +x ~/bin/kovax-mcp
```

**macOS (Apple Silicon)**

```bash
mkdir -p ~/bin
curl -fsSL -o ~/bin/kovax-mcp https://github.com/MrKamura/kovax-mcp/releases/download/v1.0.1/kovax-mcp-1.0.1-macos-aarch64
chmod +x ~/bin/kovax-mcp
```

### 3. Point the MCP client at that file

Replace the path with the full path from step 2. Then restart the client. It will spawn `kovax-mcp` itself. Tools such as `goto`, `snapshot`, `click`, and `fill` appear in the agent chat. You do not need to start the binary in a terminal for normal use.

**Cursor / Claude Desktop** — project `.cursor/mcp.json`, or the client's MCP settings:

```json
{
  "mcpServers": {
    "kovax": {
      "command": "C:/Tools/kovax-mcp.exe"
    }
  }
}
```

On Linux or macOS use `"command": "/home/YOU/bin/kovax-mcp"` (your real home path).

**Zed** — `%APPDATA%\zed\settings.json` (Windows) or `~/.config/zed/settings.json` (Linux/macOS):

```json
{
  "context_servers": {
    "kovax": {
      "command": "C:/Tools/kovax-mcp.exe",
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

See `examples/zed-settings.json` for a complete example.

To show the Chrome window while the agent works, add `"env": { "KOVAX_HEADLESS": "false" }` next to `command`.

To build from source instead, see [`docs/build-from-source.md`](docs/build-from-source.md).

## Backend selection

Backends are the browser engine behind the same MCP tools. Agents never pick Stub vs CDP vs Servo by name; you set `KOVAX_BACKEND` (or `backend.kind` in the config file).

| Backend | Role |
|---------|------|
| **Stub** | In-memory fake for tests and CI. No Chrome process and no real pages. |
| **CDP** | Default. Drives local Chrome or Chromium over the Chrome DevTools Protocol. Optional: connect to an already running CDP endpoint with `KOVAX_CDP_URL` (for example Lightpanda). That is still the CDP backend, not a separate cloud product. |
| **Servo** | Not implemented: no session isolation. `servo` 0.1.0 has no per-session cookie jar / user context API, so `KOVAX_BACKEND=servo` exits at startup (optional `--features servo` only gates the dependency). |

```bash
# CDP (default). Chrome or Chromium must be installed.
KOVAX_BACKEND=cdp kovax-mcp

# Stub: tests without a browser
KOVAX_BACKEND=stub kovax-mcp
```

## Visual browser mode

By default Kovax runs Chrome in **headless** mode (no visible window). To show the browser:

```bash
KOVAX_HEADLESS=false kovax-mcp
```

Useful for debugging agent interactions, demos, and watching what the agent does.

## Docker

```bash
docker build -t kovax-mcp .
# The image binds 0.0.0.0 and refuses to start without a token.
token=$(openssl rand -hex 32)
docker run -p 3000:3000 -e KOVAX_HTTP_TOKEN=$token kovax-mcp
```

## HTTP transport

For remote access or multi-client setups:

```bash
# Loopback, no token required
KOVAX_TRANSPORT=http KOVAX_PORT=3000 kovax-mcp

# Any other bind address refuses to start unless a bearer token is set
KOVAX_TRANSPORT=http KOVAX_BIND=0.0.0.0 KOVAX_HTTP_TOKEN=$(openssl rand -hex 32) kovax-mcp
```

MCP endpoint: `http://localhost:3000/mcp`

`GET /health` means the process is up. `GET /ready` returns 200 only while the shared browser handler is still running, and 503 after it stops. Neither route requires a token.

## Tools

| Tool | What it does |
|------|----------------|
| `session_new` / `session_list` / `session_close` | A browser context per session. A label reloads saved cookies when persistence is on. |
| `goto` | Navigate the active tab after the policy check |
| `snapshot` | Accessibility tree with `ref`s |
| `markdown` | Shorter text of the current page |
| `click` / `fill` | Act on a `ref` from the last snapshot |
| `screenshot` | PNG of the current page |
| `tabs` / `tab_focus` | Tabs in this session only. Another session's id is rejected. |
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
- DNS rebinding is not prevented. Chrome resolves the hostname again on every navigation, including the first `goto`.
- Document navigations (including redirects and link clicks) are checked with CDP `Fetch.enable` before the request is sent. Scripts, images, and other non-Document subresources are not Fetch-gated.
- Content blocking applies to the `goto` URL only, not to subresources.

See [`docs/COMPARISON.md`](docs/COMPARISON.md) for the detailed comparison.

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
dir = "./cookies"   # saves login sessions per label
```

## Lightpanda (optional CDP endpoint)

[Lightpanda](https://lightpanda.io) is a separate headless browser. It is not a Kovax backend of its own. Kovax stays on **CDP** and connects to Lightpanda's CDP port instead of launching Chrome:

```bash
# Start Lightpanda CDP server
lightpanda serve --host 127.0.0.1 --port 9222

# Tell Kovax to connect to it
KOVAX_CDP_URL=http://127.0.0.1:9222 kovax-mcp
```

Or in `config/default.toml`:

```toml
[backend.cdp]
connect_url = "http://127.0.0.1:9222"
```

When `connect_url` is set, Kovax skips Chrome launch and connects directly via CDP.

## Proxy support

Route all browser traffic through an HTTP or SOCKS5 proxy:

```bash
# HTTP proxy
KOVAX_PROXY=http://proxy:8080 kovax-mcp

# SOCKS5 proxy
KOVAX_PROXY=socks5://proxy:1080 kovax-mcp
```

Or in `config/default.toml`:

```toml
[backend.cdp]
proxy = "http://proxy:8080"
proxy_bypass = "localhost,127.0.0.1"
```

## Environment variables

| Variable | Default | Description |
|----------|---------|-------------|
| `KOVAX_BACKEND` | `cdp` | Browser backend: `stub` or `cdp` |
| `KOVAX_HEADLESS` | `true` | `false` to show browser window |
| `KOVAX_TRANSPORT` | `stdio` | Transport: `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP transport port |
| `KOVAX_BIND` | `127.0.0.1` | HTTP transport bind address (loopback by default) |
| `KOVAX_HTTP_TOKEN` | — | Bearer token for HTTP auth (required for non-loopback bind) |
| `KOVAX_PROXY` | — | Proxy URL (http/socks5) |
| `KOVAX_CDP_URL` | — | Connect to existing CDP endpoint (e.g. Lightpanda) |
| `KOVAX_CONFIG` | — | Path to config file |
| `KOVAX_AUDIT_LOG` | — | Audit log file path |
| `KOVAX_COOKIES_DIR` | — | Cookie persistence directory |
| `RUST_LOG` | `info` | Log level |

## Configuration

The release binary already embeds the same defaults as [`config/default.toml`](config/default.toml). You do not need that file next to the `.exe` for a normal install. Change settings in one of two ways.

### Environment variables in the MCP client

For headless mode, proxy, audit path, cookie dir, and most other switches, put them in the client's `env` block. They override both the built-in defaults and any config file.

```json
{
  "mcpServers": {
    "kovax": {
      "command": "C:/Tools/kovax-mcp.exe",
      "env": {
        "KOVAX_HEADLESS": "false",
        "KOVAX_PROXY": "http://proxy:8080",
        "KOVAX_AUDIT_LOG": "C:/Tools/kovax-audit.log",
        "KOVAX_COOKIES_DIR": "C:/Tools/kovax-cookies",
        "RUST_LOG": "info"
      }
    }
  }
}
```

The full list is in [Environment variables](#environment-variables).

### Your own TOML file

Use a file when you need host allowlists, rate limits, content blocking, or custom extractors. Download the sample from the repo, edit it, and point `KOVAX_CONFIG` at the absolute path:

```powershell
curl.exe -fsSL -o C:\Tools\kovax.toml https://raw.githubusercontent.com/MrKamura/kovax-mcp/master/config/default.toml
```

```json
{
  "mcpServers": {
    "kovax": {
      "command": "C:/Tools/kovax-mcp.exe",
      "env": {
        "KOVAX_CONFIG": "C:/Tools/kovax.toml"
      }
    }
  }
}
```

Load order at startup:

1. `KOVAX_CONFIG` if set and the file opens
2. otherwise `config/default.toml` relative to the process working directory
3. otherwise the built-in defaults

Cursor usually does not start the process in this repository, so without `KOVAX_CONFIG` the binary will not see `config/default.toml` from GitHub and will use the built-ins. Restart the MCP client after changing `env` or the TOML file.

## Policy defaults

On before you edit a config file:

- HTTPS only (`allow_http = false`)
- Private, loopback, and link-local hosts blocked, including after DNS. A failed lookup is a denial.
- `file://` blocked
- `evaluate_js` off. A custom extractor cannot skip that gate by reusing a built-in name.
- One Chrome browser context per session
- Navigation timeout: 30s
- Session / tab caps from the config defaults

Host allowlists, audit, rate limits, content blocking, and cookie persistence stay off until configured.

## Architecture

See [`docs/architecture.md`](docs/architecture.md) and [`docs/deployment.md`](docs/deployment.md).

```
Agent ──MCP──► kovax-mcp ──► PolicyGuard ──► BrowserBackend
                 │                              │
            RateLimiter                   Stub → CDP → Servo
            AuditLog
            ContentBlocker
            CookieStore
```

Stub is the test fake, CDP is local Chrome today (and optional connect to another CDP endpoint), Servo is gated behind `--features servo` but refuses to start until the crate exposes per-session cookie isolation.

## Try it before you install

The server is listed on [Glama](https://glama.ai/mcp/servers/MrKamura/kovax-mcp). You can browse its tools and quality score there, and test it in the [MCP Inspector](https://glama.ai/mcp/inspector) before you download the binary.

## License

MIT

Author [MrKamura](https://github.com/MrKamura/kovax-mcp/commits?author=MrKamura)