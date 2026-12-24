# kovax-browser-sdk

Python client for [Kovax](https://github.com/MrKamura/kovax-browser-mcp), a local browser for scripts and agents.

Kovax embeds Servo. It does not launch Chrome and it does not call a cloud browser. One process keeps one cookie jar. This package starts the `kovax-mcp` binary and talks to it over [MCP](https://modelcontextprotocol.io) on stdin/stdout.

The binary is a separate download. `pip install kovax-browser-sdk` does not install the browser.

## Install the client

```bash
pip install kovax-browser-sdk
```

From a checkout of this repo:

```bash
pip install -e sdk/python/
```

Python 3.10 or newer.

## Install the browser

Linux x86_64 and macOS Apple silicon:

```bash
curl -fsSL https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.sh | bash
```

Windows x86_64, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.ps1 | iex
```

The binary lands on `PATH` as `kovax-mcp` (`kovax-mcp.exe` on Windows, with `libEGL.dll` and `libGLESv2.dll` beside it). Pass `binary_path` if it lives somewhere else.

Linux on ARM, Intel Macs, and Windows on ARM have no published build.

## Use it

```python
import asyncio
from kovax_sdk import KovaxClient

async def main():
    async with KovaxClient(backend="servo") as kovax:
        result = await kovax.goto("https://example.com")
        print(f"Navigated to {result['url']}: {result['title']}")

        snap = await kovax.snapshot()
        print(snap)

        md = await kovax.markdown()
        print(md)

        png = await kovax.screenshot()
        print(f"Captured {len(png)} PNG bytes")

asyncio.run(main())
```

`snapshot()` returns an accessibility tree. Element refs in that tree (`e3`, `e5`) are what `click` and `fill` accept. `screenshot()` returns PNG bytes when you need pixels. Rendering is offscreen: there is no window.

```python
KovaxClient(
    binary_path="/absolute/path/to/kovax-mcp",
    backend="servo",
    env={"KOVAX_CONFIG": "/absolute/path/to/kovax.toml"},
)
```

`backend` only accepts `"servo"`. `env` adds variables for the browser process. Use `KOVAX_CONFIG` when a page is plain `http://` on localhost: that is blocked unless the config allows it.

## What you can call

| Method | What it does |
| --- | --- |
| `start()` / `stop()` | Start and stop the browser process (or use `async with`) |
| `goto(url)` | Open a URL after the policy check |
| `snapshot(format="a11y")` | Accessibility tree with element refs |
| `markdown()` | Shorter text of the current page |
| `click(ref_id)` / `fill(ref_id, text)` | Act on a ref from the last snapshot |
| `back()` / `forward()` / `reload()` | Move through the active tab's history or reload it |
| `scroll(direction, amount=None)` | Scroll the active page (`up`, `down`, `left`, `right`, `top`, `bottom`; `amount` in pixels) |
| `hover(ref_id)` | Hover over a ref from the last snapshot |
| `select_option(ref_id, value)` | Pick an option in a select element by ref |
| `press_key(key, ref_id=None)` | Press a key on the focused element or a given ref |
| `tabs()` / `tab_focus(tab_id)` | Tabs in this process |
| `new_tab(url=None)` / `close_tab(tab_id)` | Open or close a tab in this process |
| `screenshot()` | PNG of the current page |
| `status()` | Backend and the policy that is in effect |

There is no multi-session API (`session_new` / `session_list` / `session_close`). A second `KovaxClient` is a second process and a separate cookie jar.

## Links

- Landing page: https://mrkamura.github.io/kovax-browser-mcp
- Browser and MCP server: https://github.com/MrKamura/kovax-browser-mcp
- License: MIT
