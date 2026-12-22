# kovax-browser-sdk

TypeScript client for [Kovax](https://github.com/MrKamura/kovax-browser-mcp), a local browser for scripts and agents.

Kovax embeds Servo. It does not launch Chrome and it does not call a cloud browser. One process keeps one cookie jar. This package starts the `kovax-mcp` binary and talks to it over [MCP](https://modelcontextprotocol.io) on stdin/stdout.

The binary is a separate download. `npm install` does not install the browser.

## Install the client

```bash
npm install kovax-browser-sdk
```

Node.js 18 or newer.

## Install the browser

Linux x86_64 and macOS Apple silicon:

```bash
curl -fsSL https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.sh | bash
```

Windows x86_64, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.ps1 | iex
```

The binary lands on `PATH` as `kovax-mcp` (`kovax-mcp.exe` on Windows, with `libEGL.dll` and `libGLESv2.dll` beside it). Pass `binaryPath` if it lives somewhere else.

Linux on ARM, Intel Macs, and Windows on ARM have no published build.

## Use it

```typescript
import { KovaxClient } from "kovax-browser-sdk";

const kovax = new KovaxClient();
await kovax.start();

const page = await kovax.goto("https://example.com");
console.log(page.title);

const tree = await kovax.snapshot();
console.log(tree);

await kovax.fill("e3", "hello");
await kovax.click("e5");

console.log(await kovax.markdown());

await kovax.stop();
```

`snapshot()` returns an accessibility tree. Element refs in that tree (`e3`, `e5`) are what `click` and `fill` accept. `screenshot()` returns PNG bytes when you need pixels. Rendering is offscreen: there is no window.

```typescript
new KovaxClient({
  binaryPath: "/absolute/path/to/kovax-mcp",
  backend: "servo",
  env: { KOVAX_CONFIG: "/absolute/path/to/kovax.toml" },
});
```

`backend` only accepts `"servo"`. `env` is passed through to the browser process. Use `KOVAX_CONFIG` when a page is plain `http://` on localhost: that is blocked unless the config allows it.

## What you can call

| Method | What it does |
| --- | --- |
| `start()` / `stop()` | Start and stop the browser process |
| `goto(url)` | Open a URL after the policy check |
| `snapshot()` | Accessibility tree with element refs |
| `markdown()` | Shorter text of the current page |
| `click(ref)` / `fill(ref, text)` | Act on a ref from the last snapshot |
| `back()` / `forward()` / `reload()` | Move through the active tab's history or reload it |
| `scroll(direction, amount?)` | Scroll the active page (`up`, `down`, `left`, `right`, `top`, `bottom`; `amount` in pixels) |
| `hover(refId)` | Hover over a ref from the last snapshot |
| `selectOption(refId, value)` | Pick an option in a select element by ref |
| `pressKey(key, refId?)` | Press a key on the focused element or a given ref |
| `tabs()` / `tabFocus(id)` | Tabs in this process |
| `newTab(url?)` / `closeTab(tabId)` | Open or close a tab in this process |
| `screenshot()` | PNG of the current page |
| `status()` | Backend and the policy that is in effect |

There is no multi-session API. A second `KovaxClient` is a second process and a separate cookie jar.

## Links

- Landing page: https://mrkamura.github.io/kovax-browser-mcp
- Browser and MCP server: https://github.com/MrKamura/kovax-browser-mcp
- License: MIT
