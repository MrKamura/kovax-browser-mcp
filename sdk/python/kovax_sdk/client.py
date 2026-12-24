"""Kovax MCP Python SDK — spawn kovax-mcp and call its tools (Servo, single-agent)."""

import asyncio
import base64
import json
import subprocess
from typing import Any, Optional


class KovaxClient:
    """Client for Kovax MCP browser runtime.

    Spawns a kovax-mcp process and communicates via MCP stdio transport.
    One process = one cookie jar (no multi-session tools).

    Usage:
        async with KovaxClient(backend="servo") as kovax:
            await kovax.goto("https://example.com")
            snap = await kovax.snapshot()
            print(snap)
    """

    def __init__(
        self,
        binary_path: str = "kovax-mcp",
        backend: str = "servo",
        env: Optional[dict[str, str]] = None,
    ):
        self._binary = binary_path
        self._backend = backend
        self._env = env or {}
        self._process: Optional[subprocess.Popen] = None
        self._request_id = 0

    async def start(self):
        """Start the kovax-mcp process."""
        import os
        env = os.environ.copy()
        env["KOVAX_BACKEND"] = self._backend
        env.update(self._env)

        self._process = subprocess.Popen(
            [self._binary],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env=env,
        )
        await self._initialize()

    async def stop(self):
        """Stop the kovax-mcp process."""
        if self._process:
            self._process.stdin.close()
            self._process.wait(timeout=5)
            self._process = None

    async def __aenter__(self):
        await self.start()
        return self

    async def __aexit__(self, *args):
        await self.stop()

    async def _send(self, message: dict) -> dict:
        """Send a JSON-RPC message and read the response."""
        if not self._process or not self._process.stdin or not self._process.stdout:
            raise RuntimeError("Not connected. Call start() first.")

        body = json.dumps(message).encode()
        header = f"Content-Length: {len(body)}\r\n\r\n".encode()
        self._process.stdin.write(header + body)
        self._process.stdin.flush()

        # Notifications have no id and no response.
        if "id" not in message:
            return {}
        return await self._read_response()

    async def _read_response(self) -> dict:
        """Read a JSON-RPC response from stdout."""
        if not self._process or not self._process.stdout:
            raise RuntimeError("Not connected.")

        headers = {}
        while True:
            line = self._process.stdout.readline().decode().strip()
            if not line:
                break
            if ":" in line:
                key, value = line.split(":", 1)
                headers[key.strip()] = value.strip()

        content_length = int(headers.get("Content-Length", 0))
        if content_length == 0:
            raise RuntimeError("No Content-Length header")

        body = self._process.stdout.read(content_length).decode()
        return json.loads(body)

    async def _initialize(self):
        """Send MCP initialize request."""
        self._request_id += 1
        await self._send({
            "jsonrpc": "2.0",
            "id": self._request_id,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "kovax-sdk", "version": "0.1.0"},
            },
        })
        await self._send({
            "jsonrpc": "2.0",
            "method": "notifications/initialized",
        })

    async def _call_tool_raw(self, name: str, arguments: dict) -> dict:
        """Call an MCP tool and return the raw result dictionary."""
        self._request_id += 1
        response = await self._send({
            "jsonrpc": "2.0",
            "id": self._request_id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments},
        })
        result = response.get("result")
        return result if isinstance(result, dict) else {}

    async def _call_tool(self, name: str, arguments: dict) -> Any:
        """Call an MCP tool and return the result."""
        result = await self._call_tool_raw(name, arguments)
        content = result.get("content") or []

        for block in content:
            if isinstance(block, dict) and block.get("type") == "text":
                text = block.get("text", "")
                try:
                    return json.loads(text)
                except (json.JSONDecodeError, ValueError):
                    return text
        return result

    async def goto(self, url: str) -> dict:
        return await self._call_tool("goto", {"url": url})

    async def snapshot(self, format: str = "a11y") -> str:
        return await self._call_tool("snapshot", {"format": format})

    async def markdown(self) -> str:
        return await self._call_tool("markdown", {})

    async def click(self, ref_id: str) -> str:
        return await self._call_tool("click", {"ref_id": ref_id})

    async def fill(self, ref_id: str, text: str) -> str:
        return await self._call_tool("fill", {"ref_id": ref_id, "text": text})

    async def back(self) -> dict:
        """Go back in the active tab's history. Returns the landed url and title."""
        return await self._call_tool("back", {})

    async def forward(self) -> dict:
        """Go forward in the active tab's history. Returns the landed url and title."""
        return await self._call_tool("forward", {})

    async def reload(self) -> dict:
        """Reload the active tab's current page. Returns the reloaded url and title."""
        return await self._call_tool("reload", {})

    async def scroll(self, direction: str, amount: Optional[int] = None) -> Any:
        """Scroll the active page. Omit amount to scroll by one viewport."""
        args: dict[str, Any] = {"direction": direction}
        if amount is not None:
            args["amount"] = amount
        return await self._call_tool("scroll", args)

    async def hover(self, ref_id: str) -> str:
        """Hover over an element by ref from the last snapshot."""
        return await self._call_tool("hover", {"ref_id": ref_id})

    async def select_option(self, ref_id: str, value: str) -> str:
        """Select an option in a select element by ref. Value matches the option's
        value attribute or visible text."""
        return await self._call_tool("select_option", {"ref_id": ref_id, "value": value})

    async def press_key(self, key: str, ref_id: Optional[str] = None) -> str:
        """Press a key (Enter, Tab, Escape, ArrowDown, etc.) on the focused element
        or a given ref."""
        args: dict[str, Any] = {"key": key}
        if ref_id is not None:
            args["ref_id"] = ref_id
        return await self._call_tool("press_key", args)

    async def tabs(self) -> dict:
        return await self._call_tool("tabs", {})

    async def tab_focus(self, tab_id: str) -> dict:
        return await self._call_tool("tab_focus", {"tab_id": tab_id})

    async def new_tab(self, url: Optional[str] = None) -> dict:
        """Open a new tab, optionally at a policy-checked URL. The new tab becomes active."""
        args: dict[str, Any] = {}
        if url is not None:
            args["url"] = url
        return await self._call_tool("new_tab", args)

    async def close_tab(self, tab_id: str) -> str:
        """Close a tab by id from tabs()."""
        return await self._call_tool("close_tab", {"tab_id": tab_id})

    async def screenshot(self) -> bytes:
        """Capture a screenshot of the active tab and return PNG bytes."""
        result = await self._call_tool_raw("screenshot", {})
        content = result.get("content") or []

        for block in content:
            if isinstance(block, dict) and block.get("type") == "image":
                data = block.get("data")
                if isinstance(data, str) and data.strip():
                    try:
                        return base64.b64decode("".join(data.split()), validate=True)
                    except (ValueError, TypeError) as exc:
                        raise RuntimeError(
                            f"Invalid base64 image data in screenshot response: {exc}"
                        ) from exc

        error_texts = [
            block.get("text", "")
            for block in content
            if isinstance(block, dict) and block.get("type") == "text" and block.get("text")
        ]
        if error_texts:
            raise RuntimeError(
                f"No image block in screenshot response: {error_texts[0]}"
            )
        raise RuntimeError("No image block in screenshot response")

    async def status(self) -> dict:
        return await self._call_tool("status", {})
