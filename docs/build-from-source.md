# Build from source

Primary / best-supported target: **Linux x86_64** with embedded Servo (single-agent).

CI workflow **Artifacts** builds **native** Windows (MSVC) and macOS (aarch64) Servo binaries and uploads them from the Actions run — not cargo-cross from Linux. Linux remains the quality gate in `CI`.

To install a CI binary without building: [`scripts/download-ci-build.sh`](../scripts/download-ci-build.sh) or [`scripts/download-ci-build.ps1`](../scripts/download-ci-build.ps1).

## Requirements

- Rust stable
- LLVM/Clang **20** (matches Servo/`mozangle` bindgen needs)
- System packages (Ubuntu 24.04 example):

```bash
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential ca-certificates cmake curl g++ git gperf \
  libdbus-1-dev libegl1-mesa-dev libfreetype6-dev libgl1-mesa-dri \
  libgles2-mesa-dev libglib2.0-dev libharfbuzz-dev liblzma-dev \
  libudev-dev libunwind-dev libvulkan1 libx11-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-x11-0 libxkbcommon0 \
  libxmu-dev libxmu6 m4 xorg-dev \
  gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
  libgstreamer-plugins-base1.0-dev libgstreamer-plugins-good1.0-dev
```

### Windows (MSVC)

- Visual Studio Build Tools (C++), LLVM 20 (`LIBCLANG_PATH`), GStreamer MSVC (see `.github/workflows/artifacts.yml`)
- Cargo enables `servo/no-wgl` so mozangle builds `libEGL.dll` / `libGLESv2.dll`

### macOS (Apple Silicon)

- Homebrew `llvm@20` (keg-only) — set `LIBCLANG_PATH=$(brew --prefix llvm@20)/lib`
- GStreamer via Homebrew (optional for media)

## Build

```bash
cargo build --release
```

Binary: `target/release/kovax-mcp` (`.exe` on Windows).

On **Windows**, copy ANGLE DLLs next to the exe (Artifacts pack already does this):

```text
target/release/build/mozangle-*/out/libEGL.dll
target/release/build/mozangle-*/out/libGLESv2.dll
```

Without them Surfman panics with `egl function was not loaded`.

## Run

```bash
./target/release/kovax-mcp
```

Optional:

```bash
cargo build --release --features window
KOVAX_SHOW_WINDOW=1 ./target/release/kovax-mcp   # visible Servo window
KOVAX_CONFIG=examples/local-dev.toml ./target/release/kovax-mcp  # local HTTP / loopback
```

Point the MCP client `command` at the full path of that binary. Examples: [`examples/zed-settings.json`](../examples/zed-settings.json), [`examples/zed-settings-linux.json`](../examples/zed-settings-linux.json).

## Tests

```bash
cargo test
python3 scripts/http_smoke.py --binary target/debug/kovax-mcp
python3 benchmarks/token_benchmark.py
# optional latency/RSS vs Playwright Chromium:
python3 benchmarks/servo_vs_chrome.py --binary target/release/kovax-mcp --runs 3
```

CI runs on `ubuntu-24.04` with LLVM 20 (see `.github/workflows/ci.yml`).
