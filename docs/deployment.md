# Deployment

**Servo-only**, single-agent (one process = one cookie jar). Quality gate: **Linux x86_64**. CI workflow **Artifacts** also publishes native **Windows** (MSVC + ANGLE DLLs) and **macOS aarch64** binaries from Actions (no Release tag required).

See [`build-from-source.md`](build-from-source.md), [`download-and-trust.md`](download-and-trust.md), and:

- Releases: [`scripts/download-release.sh`](../scripts/download-release.sh) / [`download-release.ps1`](../scripts/download-release.ps1)
- CI snapshots: [`scripts/download-ci-build.sh`](../scripts/download-ci-build.sh) / [`download-ci-build.ps1`](../scripts/download-ci-build.ps1)

## Local MCP (stdio)

Point the client at the binary (Linux build or CI artifact):

```json
{
  "mcpServers": {
    "kovax": {
      "command": "/absolute/path/to/kovax-mcp",
      "env": {
        "KOVAX_BACKEND": "servo",
        "KOVAX_SHOW_WINDOW": "1"
      }
    }
  }
}
```

Windows artifact: keep `kovax-mcp.exe`, `libEGL.dll`, and `libGLESv2.dll` in the same folder. See `examples/zed-settings.json`.

One process = one cookie jar. There are no multi-session tools.

### Visible window

Default rendering is offscreen (`SoftwareRenderingContext`). Releases ship **slim** (no winit) and **window** (`*-window`, built with `--features window`) binaries.

Set `KOVAX_SHOW_WINDOW=1` only with a **window** binary for a `winit` OS window (`WindowRenderingContext`). Closing the window hides it; the MCP process keeps running. Slim binaries log a warning and stay offscreen.

### Local Vite / HTTP

Defaults block `http://` and loopback. For local apps copy [`examples/local-dev.toml`](../examples/local-dev.toml) and set `KOVAX_CONFIG` to that file (`allow_http=true`, `block_private_networks=false`).

## HTTP

```bash
KOVAX_TRANSPORT=http KOVAX_PORT=3000 ./kovax-mcp

KOVAX_TRANSPORT=http KOVAX_BIND=0.0.0.0 KOVAX_HTTP_TOKEN=$(openssl rand -hex 32) \
  ./kovax-mcp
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
| `KOVAX_SHOW_WINDOW` | off | `1` / `true` — visible OS window |
| `KOVAX_TRANSPORT` | `stdio` | `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP port |
| `KOVAX_BIND` | `127.0.0.1` | HTTP bind |
| `KOVAX_HTTP_TOKEN` | — | Bearer token (required for non-loopback) |
| `KOVAX_CONFIG` | — | Config TOML path |
| `KOVAX_COOKIES_DIR` | — | Cookie persistence directory |
| `KOVAX_COOKIE_PROFILE` | — | Single-agent cookie profile label |
| `KOVAX_AUDIT_LOG` | — | Audit log path |
| `LIBGL_ALWAYS_SOFTWARE` | — | Useful on CI / weak GPUs |
| `RUST_LOG` | `info` | Log level |

Removed: `KOVAX_BACKEND=stub` / `cdp` / `firefox`, `KOVAX_CDP_URL`, `KOVAX_PROXY`, `KOVAX_HEADLESS`.

## Configuration file

```bash
KOVAX_CONFIG=/path/to/my-config.toml kovax-mcp
```

See [`config/default.toml`](../config/default.toml) and [`examples/local-dev.toml`](../examples/local-dev.toml).
