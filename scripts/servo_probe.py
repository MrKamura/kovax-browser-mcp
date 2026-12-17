"""Minimal MCP stdio handshake probe: does the binary speak JSON-RPC at all?"""

import json
import subprocess
import sys
import threading
import time

# Windows console defaults to cp1251 and chokes on server responses.
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")


def main() -> int:
    binary = sys.argv[1]
    proc = subprocess.Popen(
        [binary],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
        bufsize=1,
    )

    stderr_lines = []

    def drain():
        for line in proc.stderr:
            stderr_lines.append(line.rstrip())
            print(f"[stderr] {line.rstrip()[:200]}", flush=True)

    threading.Thread(target=drain, daemon=True).start()

    def send(payload: dict, label: str) -> None:
        proc.stdin.write(json.dumps(payload) + "\n")
        proc.stdin.flush()
        print(f"[sent] {label}")

    send(
        {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "probe", "version": "0"},
            },
        },
        "initialize",
    )

    start = time.time()
    line = proc.stdout.readline()
    print(f"[read] after {time.time() - start:.1f}s: {line[:300]!r}")

    if line:
        proc.stdin.write(
            json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n"
        )
        proc.stdin.flush()

        send({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}, "tools/list")
        start = time.time()
        line = proc.stdout.readline()
        print(f"[read] tools/list after {time.time() - start:.1f}s: {line[:200]!r}")

        send(
            {
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {"name": "status", "arguments": {}},
            },
            "status",
        )
        start = time.time()
        line = proc.stdout.readline()
        print(f"[read] status after {time.time() - start:.1f}s: {line[:300]!r}")

        send(
            {
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {"name": "goto", "arguments": {"url": "https://example.com"}},
            },
            "goto example.com",
        )
        start = time.time()
        line = proc.stdout.readline()
        print(f"[read] goto after {time.time() - start:.1f}s: {line[:300]!r}")

    proc.terminate()
    try:
        proc.communicate(timeout=10)
    except subprocess.TimeoutExpired:
        proc.kill()
    return 0


if __name__ == "__main__":
    sys.exit(main())