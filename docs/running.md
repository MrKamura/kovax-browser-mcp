# Other ways to run Kovax

The README [quick start](../README.md#quick-start) is one command: it downloads the latest Release, checks SHA-256, and prints MCP JSON. This page is every other way to start the same binary.

Quality gate: **Linux x86_64**. Tagged releases also publish Windows x86_64 and macOS Apple silicon. Windows packs include ANGLE DLLs. Prefer a GitHub Release over an Actions artifact link. Chrome Safe Browsing often blocks unsigned `.exe` zips from the Actions CDN. Details: [`download-and-trust.md`](download-and-trust.md).

## Pin a version or choose a directory

```bash
curl -fsSL https://raw.githubusercontent.com/MrKamura/kovax-mcp/master/scripts/install.sh | bash -s -- v1.1.2
```

```powershell
$env:KOVAX_VERSION = "v1.1.2"
$env:KOVAX_INSTALL_DIR = "$env:USERPROFILE\.local\kovax-mcp"
irm https://raw.githubusercontent.com/MrKamura/kovax-mcp/master/scripts/install.ps1 | iex
```

`KOVAX_INSTALL_DIR` works for the shell script too.

## Download a release yourself

```bash
./scripts/download-release.sh v1.1.2
```

```powershell
pwsh scripts/download-release.ps1 -Tag v1.1.2
```

On Windows, keep `libEGL.dll` and `libGLESv2.dll` next to the `.exe`. Verify SHA-256 against the `.sha256` file on the Release page.

Dev snapshots from CI are unsigned and may trip Chrome:

```bash
./scripts/download-ci-build.sh
```

```powershell
pwsh scripts/download-ci-build.ps1
```

## Build from source

[`build-from-source.md`](build-from-source.md). The binary is `target/release/kovax-mcp`. Point the MCP client at that path instead of `~/.local/kovax-mcp/kovax-mcp`.

## Zed

Zed uses `context_servers`, not `mcpServers`.

- Linux: [`examples/zed-settings-linux.json`](../examples/zed-settings-linux.json)
- Windows: [`examples/zed-settings.json`](../examples/zed-settings.json)

`KOVAX_CONFIG` in those examples is optional and is for local Vite.

## Rendering

Servo always renders offscreen (`SoftwareRenderingContext`). Use the MCP `screenshot` tool when the agent needs a PNG.

## Local HTTP pages (Vite)

Defaults block `http://` and loopback. Copy [`examples/local-dev.toml`](../examples/local-dev.toml) and set `KOVAX_CONFIG` to that path.

## Backend

Only **Servo** is supported (embedded engine, one cookie jar per process).

```bash
KOVAX_BACKEND=servo kovax-mcp
```

Any other value refuses to start. `servo` is already the default.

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

## Docker

Build the image on Linux.

```bash
docker build -t kovax-mcp .
# The image binds 0.0.0.0 and refuses to start without a token.
token=$(openssl rand -hex 32)
docker run -p 3000:3000 -e KOVAX_HTTP_TOKEN=$token kovax-mcp
```

Compose and the full environment table: [`deployment.md`](deployment.md).
