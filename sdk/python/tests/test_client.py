"""Unit tests for KovaxClient."""

import base64
import json
import os
import stat
import subprocess
import sys
from pathlib import Path

import pytest

from kovax_sdk import KovaxClient
from kovax_sdk import client as kovax_client

# Minimal 1x1 PNG header + bytes for testing PNG magic and exact round-trip.
PNG_BYTES = (
    b"\x89PNG\r\n\x1a\n"
    b"\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x02\x00\x00\x00\x90wS\xde"
    b"\x00\x00\x00\x0cIDATx\x9cc\xf8\xcf\xc0\x00\x00\x03\x01\x01\x00\xc9\xfe\x92\xef"
    b"\x00\x00\x00\x00IEND\xaeB`\x82"
)


def _make_mock_server(tmp_path: Path) -> Path:
    """Create an executable mock MCP stdio server script."""
    script = tmp_path / "mock_kovax_mcp.py"
    script.write_text(
        f"#!{sys.executable}\n"
        r'''
import base64
import json
import sys

PNG_B64 = ''' + repr(base64.b64encode(PNG_BYTES).decode("ascii")) + r'''

def read_msg():
    headers = {}
    while True:
        line = sys.stdin.buffer.readline()
        if not line:
            return None
        text = line.decode("utf-8").strip()
        if not text:
            break
        if ":" in text:
            k, v = text.split(":", 1)
            headers[k.strip()] = v.strip()
    length = int(headers.get("Content-Length", 0))
    if length <= 0:
        return None
    body = sys.stdin.buffer.read(length)
    return json.loads(body.decode("utf-8"))

def write_msg(payload):
    body = json.dumps(payload).encode("utf-8")
    header = f"Content-Length: {len(body)}\r\n\r\n".encode("utf-8")
    sys.stdout.buffer.write(header + body)
    sys.stdout.buffer.flush()

while True:
    msg = read_msg()
    if msg is None:
        break
    if "id" not in msg:
        continue
    req_id = msg["id"]
    method = msg.get("method")
    if method == "initialize":
        write_msg({"jsonrpc": "2.0", "id": req_id, "result": {"protocolVersion": "2024-11-05"}})
    elif method == "tools/call":
        name = msg["params"]["name"]
        args = msg["params"].get("arguments", {})
        if name == "screenshot":
            write_msg({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "content": [
                        {"type": "image", "data": PNG_B64, "mimeType": "image/png"},
                    ]
                },
            })
        elif name == "goto":
            write_msg({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "content": [
                        {
                            "type": "text",
                            "text": json.dumps({
                                "tab_id": "tab-1",
                                "url": args.get("url", ""),
                                "title": "Example Domain",
                                "status": 200,
                            }),
                        }
                    ]
                },
            })
        elif name == "snapshot":
            write_msg({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "content": [{"type": "text", "text": "heading Example Domain"}]
                },
            })
        else:
            write_msg({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {"content": [{"type": "text", "text": "ok"}]},
            })
''',
        encoding="utf-8",
    )
    script.chmod(script.stat().st_mode | stat.S_IXUSR)
    return script


@pytest.mark.asyncio
async def test_screenshot_and_text_tools_over_stdio(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    server = _make_mock_server(tmp_path)
    binary = str(server)
    if os.name == "nt":
        # Windows cannot exec a .py file through Popen([path]).
        real_popen = subprocess.Popen

        def popen_python(args, *rest, **kwargs):
            if isinstance(args, (list, tuple)) and args and os.path.abspath(str(args[0])) == os.path.abspath(binary):
                args = [sys.executable, binary, *list(args)[1:]]
            return real_popen(args, *rest, **kwargs)

        monkeypatch.setattr(kovax_client.subprocess, "Popen", popen_python)

    async with KovaxClient(binary_path=binary) as kovax:
        nav = await kovax.goto("https://example.com")
        assert nav["url"] == "https://example.com"
        assert nav["status"] == 200

        snap = await kovax.snapshot()
        assert snap == "heading Example Domain"

        png = await kovax.screenshot()
        assert isinstance(png, bytes)
        assert png.startswith(b"\x89PNG\r\n\x1a\n")
        assert png == PNG_BYTES


@pytest.mark.asyncio
async def test_113_wrappers_call_matching_tools(monkeypatch: pytest.MonkeyPatch) -> None:
    client = KovaxClient()
    calls: list[dict] = []

    async def fake_send(message: dict) -> dict:
        assert message["method"] == "tools/call"
        params = message["params"]
        calls.append(params)
        name = params["name"]
        if name in {"back", "forward", "reload"}:
            text = json.dumps(
                {
                    "tab_id": "tab-1",
                    "url": "https://example.com",
                    "title": "Example Domain",
                    "status": 200,
                }
            )
        elif name == "new_tab":
            text = json.dumps(
                {
                    "id": "tab-2",
                    "url": params["arguments"].get("url", "about:blank"),
                    "title": "Example Domain",
                    "active": True,
                }
            )
        else:
            text = "ok"
        return {"result": {"content": [{"type": "text", "text": text}]}}

    monkeypatch.setattr(client, "_send", fake_send)

    back = await client.back()
    assert back["url"] == "https://example.com"
    await client.forward()
    await client.reload()
    assert await client.scroll("down") == "ok"
    assert await client.scroll("up", 240) == "ok"
    assert await client.hover("e3") == "ok"
    assert await client.select_option("e4", "ru") == "ok"
    assert await client.press_key("Enter") == "ok"
    assert await client.press_key("Tab", "e5") == "ok"
    tab = await client.new_tab("https://example.com")
    assert tab["id"] == "tab-2"
    assert await client.close_tab("tab-2") == "ok"

    assert calls == [
        {"name": "back", "arguments": {}},
        {"name": "forward", "arguments": {}},
        {"name": "reload", "arguments": {}},
        {"name": "scroll", "arguments": {"direction": "down"}},
        {"name": "scroll", "arguments": {"direction": "up", "amount": 240}},
        {"name": "hover", "arguments": {"ref_id": "e3"}},
        {"name": "select_option", "arguments": {"ref_id": "e4", "value": "ru"}},
        {"name": "press_key", "arguments": {"key": "Enter"}},
        {"name": "press_key", "arguments": {"key": "Tab", "ref_id": "e5"}},
        {"name": "new_tab", "arguments": {"url": "https://example.com"}},
        {"name": "close_tab", "arguments": {"tab_id": "tab-2"}},
    ]


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("response", "match"),
    [
        ({"result": {"content": []}}, "No image block in screenshot response"),
        (
            {"result": {"content": [{"type": "text", "text": "No active tab"}], "isError": True}},
            "No image block in screenshot response: No active tab",
        ),
        (
            {"result": {"content": [{"type": "image", "data": ""}]}},
            "No image block in screenshot response",
        ),
        (
            {"result": {"content": [{"type": "image", "data": None}]}},
            "No image block in screenshot response",
        ),
        (
            {"result": None},
            "No image block in screenshot response",
        ),
        (
            {"result": {"content": [{"type": "image", "data": "!!!not-base64!!!"}]}},
            "Invalid base64 image data in screenshot response",
        ),
    ],
)
async def test_screenshot_missing_or_invalid_image_raises(
    monkeypatch: pytest.MonkeyPatch,
    response: dict,
    match: str,
) -> None:
    client = KovaxClient()

    async def fake_send(message: dict) -> dict:
        assert message["method"] == "tools/call"
        assert message["params"] == {"name": "screenshot", "arguments": {}}
        return response

    monkeypatch.setattr(client, "_send", fake_send)

    with pytest.raises(RuntimeError, match=match):
        await client.screenshot()
