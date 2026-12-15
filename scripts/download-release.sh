#!/usr/bin/env bash
# Download a GitHub Release asset (preferred for end users).
# Usage:
#   ./scripts/download-release.sh v1.1.1 [linux|windows|macos]
#   WINDOW=1 ./scripts/download-release.sh v1.1.1   # visible-window build
set -euo pipefail

TAG="${1:?tag required, e.g. v1.1.1}"
PLATFORM="${2:-}"
REPO="${REPO:-MrKamura/kovax-mcp}"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/kovax-mcp}"
WINDOW="${WINDOW:-0}"

if [[ -z "$PLATFORM" ]]; then
  case "$(uname -s)" in
    Linux*) PLATFORM=linux ;;
    Darwin*) PLATFORM=macos ;;
    MINGW*|MSYS*|CYGWIN*) PLATFORM=windows ;;
    *) echo "pass platform: linux|windows|macos" >&2; exit 1 ;;
  esac
fi

case "$PLATFORM" in
  linux)
    if [[ "$WINDOW" == "1" ]]; then PATTERN="*linux*window*"; else PATTERN="*linux-x86_64"; fi
    ;;
  windows)
    if [[ "$WINDOW" == "1" ]]; then PATTERN="*windows*window*"; else PATTERN="*windows-x86_64.zip"; fi
    ;;
  macos)
    if [[ "$WINDOW" == "1" ]]; then PATTERN="*macos*window*"; else PATTERN="*macos-aarch64"; fi
    ;;
  *) echo "bad platform" >&2; exit 1 ;;
esac

mkdir -p "$INSTALL_DIR"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
gh release download "$TAG" -R "$REPO" -p "$PATTERN" -D "$TMP"
# Slim linux/macos patterns may need a second pass without -window files if glob was too broad
find "$TMP" -type f -exec cp -f {} "$INSTALL_DIR/" \;
if compgen -G "$INSTALL_DIR"/*windows*.zip > /dev/null; then
  (cd "$INSTALL_DIR" && unzip -o ./*windows*.zip)
fi
echo "Installed into $INSTALL_DIR"
ls -lah "$INSTALL_DIR"
if [[ "$WINDOW" == "1" ]]; then
  echo "Variant: window (set KOVAX_SHOW_WINDOW=1)"
else
  echo "Variant: slim (offscreen). WINDOW=1 for visible OS window support."
fi
echo "Verify SHA-256 — see docs/download-and-trust.md"
