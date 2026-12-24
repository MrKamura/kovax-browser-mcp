# Configuration

The binary embeds the same defaults as [`config/default.toml`](../config/default.toml). Install and launch paths are in [`running.md`](running.md). Deployment-oriented env and Docker notes are in [`deployment.md`](deployment.md).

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

Known limits:

- Single-agent: one process shares one cookie jar (no multi-session isolation).
- DNS rebinding is not prevented.
- Redirects are checked after load. Scripts, images, and XHR are not gated.
- Content blocking applies to the `goto` URL only, not to subresources.
- Servo does not expose the navigation HTTP status through its WebView API. `goto` returns `PerformanceNavigationTiming.responseStatus` when the page provides it. Otherwise a completed load is reported as `200`. A Servo error document or a navigation timeout is returned as an error.

Local HTTP pages such as Vite need a config that allows `http://` and loopback. Copy [`examples/local-dev.toml`](../examples/local-dev.toml) and set `KOVAX_CONFIG` to that path.

## Load order

1. `KOVAX_CONFIG` if set and the file opens
2. otherwise `config/default.toml` relative to the process working directory
3. otherwise the built-in defaults

Cursor usually does not start the process in this repository, so without `KOVAX_CONFIG` the binary will not see `config/default.toml` from the checkout and will use the built-ins. Restart the MCP client after changing `env` or the TOML file.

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

Environment variables in the MCP client `env` block override both the built-in defaults and any config file.

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/home/YOU/.local/kovax-mcp/kovax-mcp",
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

## Your own TOML file

Use a file when you need host allowlists, rate limits, content blocking, or custom extractors. Copy the sample from the repo, edit it, and point `KOVAX_CONFIG` at the absolute path:

```bash
curl -fsSL -o /etc/kovax/kovax.toml \
  https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/config/default.toml
```

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/home/YOU/.local/kovax-mcp/kovax-mcp",
      "env": {
        "KOVAX_CONFIG": "/etc/kovax/kovax.toml"
      }
    }
  }
}
```

## Optional features

These stay off until set in a config file or with the matching environment variables.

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

Custom extractors: [`extractors.md`](extractors.md).
