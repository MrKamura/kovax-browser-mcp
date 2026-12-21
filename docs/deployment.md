# Deployment

The README [quick start](../README.md#quick-start) installs a Release and prints MCP JSON. Other local launch paths are in [`running.md`](running.md).

**Servo-only**, single-agent (one process = one cookie jar), always offscreen. Quality gate: **Linux x86_64**. Tagged **Releases** and the **Artifacts** workflow both publish native Linux x86_64, Windows (MSVC + ANGLE DLLs), and macOS aarch64. One binary per platform.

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
        "KOVAX_BACKEND": "servo"
      }
    }
  }
}
```

Windows artifact: keep `kovax-mcp.exe`, `libEGL.dll`, and `libGLESv2.dll` in the same folder. See `examples/zed-settings.json`.

One process = one cookie jar. There are no multi-session tools.

### Rendering

Servo always renders offscreen (`SoftwareRenderingContext`). Use the MCP `screenshot` tool for PNGs.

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

Published image (Linux amd64, same binary as the GitHub Release):

```bash
docker pull mrkamura/kovax-mcp:1.1.3
# or
docker pull mrkamura/kovax-mcp:latest

token=$(openssl rand -hex 32)
docker run --rm -p 3000:3000 \
  -e KOVAX_HTTP_TOKEN=$token \
  mrkamura/kovax-mcp:latest
```

Build from source on Linux (Servo system deps) with the root `Dockerfile`. Default backend is `servo`. `docker-compose.yml` requires `KOVAX_HTTP_TOKEN` because the container binds `0.0.0.0`.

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
| `LIBGL_ALWAYS_SOFTWARE` | — | Useful on CI / weak GPUs |
| `RUST_LOG` | `info` | Log level |

Removed: `KOVAX_BACKEND=stub` / `cdp` / `firefox`, `KOVAX_CDP_URL`, `KOVAX_PROXY`, `KOVAX_HEADLESS`, `KOVAX_SHOW_WINDOW`.

## Configuration file

```bash
KOVAX_CONFIG=/path/to/my-config.toml kovax-mcp
```

See [`configuration.md`](configuration.md), [`config/default.toml`](../config/default.toml), and [`examples/local-dev.toml`](../examples/local-dev.toml).
