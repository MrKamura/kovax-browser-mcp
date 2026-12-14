# Kovax Python SDK

Python client for the Kovax MCP browser runtime (Servo, single-agent).

## Install

```bash
pip install -e sdk/python/
```

## Usage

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

asyncio.run(main())
```

## Requirements

- Python 3.10+
- `kovax-mcp` binary in PATH (or specify `binary_path`)
- Linux Servo build for the default backend (`backend="stub"` for tests)

There are no multi-session APIs (`session_new` / `session_list` / `session_close`).
