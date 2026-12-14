# Build from source

The usual install path is a [release binary](https://github.com/MrKamura/kovax-mcp/releases/tag/v1.0.1). Use this page when you want to compile Kovax yourself.

## Requirements

- Rust stable
- Chrome or Chromium installed for the default CDP backend
- On Windows with the GNU toolchain: MinGW and a static CRT, as in the commands below

## Build

```bash
cargo build --release
```

The binary lands at `target/release/kovax-mcp` (or `kovax-mcp.exe` on Windows).

Windows GNU example:

```powershell
$env:Path = "C:\Users\$env:USERNAME\.cargo\bin;C:\Users\$env:USERNAME\.local\mingw\mingw64\bin;" + $env:Path
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo +stable-x86_64-pc-windows-gnu build --release
```

## Run

```bash
# CDP (default). Chrome or Chromium must be installed.
./target/release/kovax-mcp

# Stub backend for tests without a browser
KOVAX_BACKEND=stub ./target/release/kovax-mcp

# Visible Chrome window
KOVAX_HEADLESS=false ./target/release/kovax-mcp
```

Point the MCP client `command` at the full path of that binary. Client config examples are in the [README](../README.md#mcp-client-config) and in [`deployment.md`](deployment.md).

## Tests

```bash
cargo test
```

Token benchmark without a full Rust rebuild:

```bash
python benchmarks/token_benchmark.py
```
