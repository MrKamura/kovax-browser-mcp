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
# CDP (default): local Chrome or Chromium. This is the real-browser path.
./target/release/kovax-mcp

# Stub: in-memory fake for tests. No Chrome, no real pages.
KOVAX_BACKEND=stub ./target/release/kovax-mcp

# Visible Chrome window (still CDP)
KOVAX_HEADLESS=false ./target/release/kovax-mcp
```

### Experimental Servo feature

CDP remains the default. Servo is an optional cargo feature only; it is not part of the normal release build or CI matrix.

```bash
cargo build --release --features servo
```

Even with `--features servo`, `KOVAX_BACKEND=servo` refuses to start: `servo` 0.1.0 has no per-session cookie jar / user context API (`WebViewBuilder` cannot give each session its own jar; `SiteDataManager` is process-wide public/private only). The Ubuntu spike (`examples/servo_cookie_spike`) printed `RESULT=LEAKED` — a cookie set in one WebView was visible in the second. Sessions would share cookies, which violates Kovax's isolation contract. There is no `BrowserBackend` for Servo until the crate exposes real isolation.

Default CI does not build `--features servo` on every push. There is a separate workflow [`.github/workflows/servo.yml`](../.github/workflows/servo.yml) (`workflow_dispatch`, and PRs that touch the Servo spike paths) that runs `cargo check --features servo` and `examples/servo_cookie_spike` on Ubuntu.

Lightpanda, if used, is still the CDP backend via `KOVAX_CDP_URL`.

Point the MCP client `command` at the full path of that binary. Client config examples are in the [README](../README.md#mcp-client-config) and in [`deployment.md`](deployment.md).

## Tests

```bash
cargo test
```

Token benchmark without a full Rust rebuild:

```bash
python benchmarks/token_benchmark.py
```
