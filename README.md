# Kovax MCP

[![M8ven Score](https://m8ven.ai/badge/mcp/mrkamura-kovax-mcp-84v8ad?v=02227eb3ade8463397289ae1d12d7b36)](https://m8ven.ai/mcp/mrkamura-kovax-mcp-84v8ad?s=readme)
[![Listed on Best MCP](https://bestmcp.it/badge/github/MrKamura/kovax-mcp.svg)](https://bestmcp.it/browser-automation/kovax/?utm_source=github&utm_medium=readme_badge&utm_campaign=badge)

![Kovax MCP 1.0 — agent, transport, policy](./docs-site/cover.jpg)

**[mrkamura.github.io/kovax-mcp](https://mrkamura.github.io/kovax-mcp)** — Landing page & docs

Agent-native browser runtime for AI agents — exposed over [MCP](https://modelcontextprotocol.io).

Embeds **Servo** (no Chrome). One process = one cookie jar (**single-agent**). Cheap observations (a11y / markdown), stable element refs, hard policy defaults (no private hosts, no `file://`, no JS eval by default).

## Status

| Layer | State |
|-------|--------|
| MCP stdio server (`rmcp`) | ✅ |
| Streamable HTTP transport | ✅ |
| Single-agent tabs / policy | ✅ |
| Stub browser backend | ✅ in-memory fake for tests |
| Servo embed | ✅ default; one process-wide cookie jar |
| Cookie persistence | ✅ shipped, off until configured (one profile) |
| Audit log | ✅ shipped, off until configured |
| Rate limiting | ✅ shipped, off until configured |
| Content blocking | ✅ shipped, off until configured |
| Python / TypeScript SDK | ✅ single-agent (no session tools) |
| Docker deployment | ✅ (build on Linux) |
| Chrome / CDP | ❌ removed |

## Download

Supported build target is **Linux x86_64** (Servo). Build from source — see [`docs/build-from-source.md`](docs/build-from-source.md). Older Chrome-based release assets are obsolete for this line of development.

## Quick start

Build the MCP server on Linux, then point your MCP client at the binary.

### 1. Build (Linux)

```bash
cargo build --release
```

Servo system packages are listed in [`docs/build-from-source.md`](docs/build-from-source.md).

### 2. Point the MCP client at the binary

Use the full path to `target/release/kovax-mcp`. Restart the client. Tools such as `goto`, `snapshot`, `click`, and `fill` appear in the agent chat.

**Cursor / Claude Desktop** — project `.cursor/mcp.json`, or the client's MCP settings:

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/home/YOU/path/to/kovax-mcp/target/release/kovax-mcp"
    }
  }
}
```

**Zed** — `~/.config/zed/settings.json` (Linux):

```json
{
  "context_servers": {
    "kovax": {
      "command": "/home/YOU/path/to/kovax-mcp/target/release/kovax-mcp",
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

See `examples/zed-settings.json` for a complete example.

To build from source, see [`docs/build-from-source.md`](docs/build-from-source.md).

## Backend selection

| Backend | Role |
|---------|------|
| **Servo** | Default. Embedded browser engine. One cookie jar per process (single-agent). |
| **Stub** | In-memory fake for tests. |

```bash
# Servo (default)
KOVAX_BACKEND=servo kovax-mcp

# Stub: tests without Servo runtime pages
KOVAX_BACKEND=stub kovax-mcp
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
- Supported build target is Linux x86_64 (Servo).

Docs: [`architecture`](docs/architecture.md) · [`servo`](docs/servo-implementation.md) · [`build`](docs/build-from-source.md) · [`deploy`](docs/deployment.md) · [`comparison`](docs/COMPARISON.md).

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
| `KOVAX_BACKEND` | `servo` | Browser backend: `servo` or `stub` |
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
Agent ──MCP──► kovax-mcp ──► PolicyGuard ──► BrowserBackend
                 │                              │
            RateLimiter                      Stub | Servo
            AuditLog
            ContentBlocker
            CookieStore
```

Servo is the default embed. Stub is the test fake.

## Try it before you install

The server is listed on [Glama](https://glama.ai/mcp/servers/MrKamura/kovax-mcp). You can browse its tools and quality score there. For the current Servo path, build from source on Linux rather than relying on older Chrome-era release assets.

## License

MIT

Author [MrKamura](https://github.com/MrKamura/kovax-mcp/commits?author=MrKamura)