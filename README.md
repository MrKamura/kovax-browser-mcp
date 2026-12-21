# Kovax MCP

[![M8ven Score](https://m8ven.ai/badge/mcp/mrkamura-kovax-mcp-84v8ad?v=02227eb3ade8463397289ae1d12d7b36)](https://m8ven.ai/mcp/mrkamura-kovax-mcp-84v8ad?s=readme)
[![Listed on Best MCP](https://bestmcp.it/badge/github/MrKamura/kovax-browser-mcp.svg)](https://bestmcp.it/browser-automation/kovax/?utm_source=github&utm_medium=readme_badge&utm_campaign=badge)

![Kovax MCP — Servo, offscreen, single-agent](./docs-site/cover.jpg)

**[mrkamura.github.io/kovax-browser-mcp](https://mrkamura.github.io/kovax-browser-mcp)** — Landing page

Agent-native browser runtime for AI agents, exposed over [MCP](https://modelcontextprotocol.io).

Embeds **Servo** (no Chrome). One process = one cookie jar (**single-agent**). Cheap observations (a11y / markdown), stable element refs, hard policy defaults (no private hosts, no `file://`, no JS eval by default).

## Quick start

```bash
curl -fsSL https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.sh | bash
```

```powershell
irm https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.ps1 | iex
```

The command downloads the latest Release for this machine, checks the published SHA-256, and installs to `~/.local/kovax-mcp/`. It prints JSON for Cursor or Claude Desktop. Paste that into `.cursor/mcp.json` or the client's MCP settings, then restart. A copy is also written to `~/.local/kovax-mcp/mcp.json`.

On Windows the binary is `kovax-mcp.exe`, with `libEGL.dll` and `libGLESv2.dll` beside it. After the client restarts, `goto`, `snapshot`, `click`, and `fill` show up in the agent chat. Rendering is offscreen; use `screenshot` for a PNG.

Typical loop: `goto` → `snapshot` → `click`/`fill` → `markdown`.

Supported machines, Zed, HTTP, and Docker: [`docs/running.md`](docs/running.md). Example client files: [`examples/mcp.json`](examples/mcp.json), [`examples/mcp-windows.json`](examples/mcp-windows.json).

## Docs

| Topic | Page |
|-------|------|
| Install paths, clients, HTTP, Docker | [`docs/running.md`](docs/running.md) |
| Tools and process layout | [`docs/architecture.md`](docs/architecture.md) |
| Policy, config, optional features | [`docs/configuration.md`](docs/configuration.md) |
| Built-in and custom extractors | [`docs/extractors.md`](docs/extractors.md) |
| Servo embed | [`docs/servo-implementation.md`](docs/servo-implementation.md) |
| Build from source | [`docs/build-from-source.md`](docs/build-from-source.md) |
| Deploy | [`docs/deployment.md`](docs/deployment.md) |
| Download and trust | [`docs/download-and-trust.md`](docs/download-and-trust.md) |
| Comparison and measurements | [`docs/COMPARISON.md`](docs/COMPARISON.md) |
| Token and latency benchmarks | [`benchmarks/README.md`](benchmarks/README.md) |
| Site compatibility | [`docs/compatibility/README.md`](docs/compatibility/README.md) |

Known limits: one cookie jar per process, redirects checked after load, DNS rebinding not prevented. Details are in the comparison and architecture pages.

The server is listed on [Glama](https://glama.ai/mcp/servers/MrKamura/kovax-mcp). Install the current GitHub Release rather than an Actions artifact.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md). Open pull requests against `dev`. Starter tasks are labeled [good first issue](https://github.com/MrKamura/kovax-browser-mcp/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22).

## License

MIT

Author [MrKamura](https://github.com/MrKamura/kovax-browser-mcp/commits?author=MrKamura)
