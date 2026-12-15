# Build from source

Primary / best-supported target: **Linux x86_64** with embedded Servo (single-agent).

CI also attempts **native** Windows (MSVC) and macOS (aarch64) Servo builds and uploads Actions artifacts (workflow `Artifacts`) — not cargo-cross from Linux. Those jobs may still fail until Servo deps on the runner are stable; Linux remains the quality gate in `CI`.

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

## Build

```bash
cargo build --release
```

Binary: `target/release/kovax-mcp`.

On **Windows**, `servo/no-wgl` builds ANGLE (`libEGL.dll`, `libGLESv2.dll`) under `target/release/build/mozangle-*/out/`. Copy both next to the `.exe` (or use the Artifacts zip, which stages them). Without them Surfman panics with `egl function was not loaded`.

## Run

```bash
./target/release/kovax-mcp
```

Point the MCP client `command` at the full path of that binary.

## Tests

```bash
cargo test
python3 scripts/http_smoke.py --binary target/debug/kovax-mcp
```

CI runs on `ubuntu-24.04` with LLVM 20 (see `.github/workflows/ci.yml`).
