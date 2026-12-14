# Deployment

Supported runtime: **Linux x86_64** with embedded Servo (single-agent). See [`build-from-source.md`](build-from-source.md).

## Local MCP (stdio)

Build on Linux, then:

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/absolute/path/to/target/release/kovax-mcp"
    }
  }
}
```

One process = one cookie jar. There are no multi-session tools.

## HTTP

```bash
KOVAX_TRANSPORT=http KOVAX_PORT=3000 ./target/release/kovax-mcp

KOVAX_TRANSPORT=http KOVAX_BIND=0.0.0.0 KOVAX_HTTP_TOKEN=$(openssl rand -hex 32) \
  ./target/release/kovax-mcp
```

- `POST /mcp` — MCP (token required when non-loopback)
- `GET /health` — process up
- `GET /ready` — Servo backend healthy

Still one agent / one browser per process.

## Docker

Build the image on Linux (Servo system deps). Default backend is `servo`. `docker-compose.yml` requires `KOVAX_HTTP_TOKEN` because the container binds `0.0.0.0`.

```bash
token=$(openssl rand -hex 32)
KOVAX_HTTP_TOKEN=$token docker compose up --build
```

## Environment variables

| Variable | Default | Description |
|----------|---------|-------------|
| `KOVAX_BACKEND` | `servo` | Must be `servo` |
| `KOVAX_TRANSPORT` | `stdio` | `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP port |
| `KOVAX_BIND` | `127.0.0.1` | HTTP bind |
| `KOVAX_HTTP_TOKEN` | — | Bearer token (required for non-loopback) |
| `KOVAX_CONFIG` | — | Config TOML path |
| `KOVAX_COOKIES_DIR` | — | Cookie persistence directory |
| `KOVAX_COOKIE_PROFILE` | — | Single-agent cookie profile label |
| `KOVAX_AUDIT_LOG` | — | Audit log path |
| `RUST_LOG` | `info` | Log level |

Removed: `KOVAX_BACKEND=stub` / `cdp` / `firefox`, `KOVAX_CDP_URL`, `KOVAX_PROXY`, `KOVAX_HEADLESS`.

## Configuration file

```bash
KOVAX_CONFIG=/path/to/my-config.toml kovax-mcp
```

See [`config/default.toml`](../config/default.toml).
