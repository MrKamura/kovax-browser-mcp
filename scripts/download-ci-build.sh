#!/usr/bin/env bash
# Download latest successful Artifacts workflow binaries from GitHub Actions.
# Usage:
#   ./scripts/download-ci-build.sh              # auto-detect OS
#   ./scripts/download-ci-build.sh windows      # force platform: linux|windows|macos
#   INSTALL_DIR=~/.local/kovax-mcp ./scripts/download-ci-build.sh
#
# Requires: gh (authenticated), jq
set -euo pipefail

REPO="${REPO:-MrKamura/kovax-mcp}"
WORKFLOW="${WORKFLOW:-artifacts.yml}"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/kovax-mcp}"
PLATFORM="${1:-}"

if [[ -z "$PLATFORM" ]]; then
  case "$(uname -s)" in
    Linux*) PLATFORM=linux ;;
    Darwin*) PLATFORM=macos ;;
    MINGW*|MSYS*|CYGWIN*) PLATFORM=windows ;;
    *)
      echo "Cannot detect OS; pass: linux | windows | macos" >&2
      exit 1
      ;;
  esac
fi

case "$PLATFORM" in
  linux) ARTIFACT="kovax-mcp-linux-x86_64"; BIN_NAME="kovax-mcp-linux-x86_64"; LOCAL_BIN="kovax-mcp" ;;
  windows) ARTIFACT="kovax-mcp-windows-x86_64"; BIN_NAME="kovax-mcp-windows-x86_64.exe"; LOCAL_BIN="kovax-mcp.exe" ;;
  macos) ARTIFACT="kovax-mcp-macos-aarch64"; BIN_NAME="kovax-mcp-macos-aarch64"; LOCAL_BIN="kovax-mcp" ;;
  *)
    echo "Unknown platform: $PLATFORM (use linux|windows|macos)" >&2
    exit 1
    ;;
esac

echo "Repo=$REPO workflow=$WORKFLOW platform=$PLATFORM"
echo "Fetching latest successful Artifacts run..."
RUN_ID=$(gh run list --repo "$REPO" --workflow "$WORKFLOW" --status success --limit 1 --json databaseId -q '.[0].databaseId')
if [[ -z "$RUN_ID" || "$RUN_ID" == "null" ]]; then
  echo "No successful Artifacts run found." >&2
  exit 1
fi
echo "Using run #$RUN_ID"
echo "https://github.com/$REPO/actions/runs/$RUN_ID"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
gh run download "$RUN_ID" --repo "$REPO" -n "$ARTIFACT" -D "$TMP"

mkdir -p "$INSTALL_DIR"
# Unpack may be flat or nested; copy everything next to the binary.
find "$TMP" -type f \( -name "$BIN_NAME" -o -name '*.dll' -o -name '*.sha256' -o -name 'kovax-mcp*' \) -print0 |
  while IFS= read -r -d '' f; do
    cp -f "$f" "$INSTALL_DIR/"
  done

# Canonical local name for MCP clients
if [[ -f "$INSTALL_DIR/$BIN_NAME" ]]; then
  cp -f "$INSTALL_DIR/$BIN_NAME" "$INSTALL_DIR/$LOCAL_BIN"
  chmod +x "$INSTALL_DIR/$LOCAL_BIN" 2>/dev/null || true
fi

echo ""
echo "Installed into $INSTALL_DIR:"
ls -lah "$INSTALL_DIR"

if [[ "$PLATFORM" == "windows" ]]; then
  if [[ ! -f "$INSTALL_DIR/libEGL.dll" || ! -f "$INSTALL_DIR/libGLESv2.dll" ]]; then
    echo "WARN: ANGLE DLLs missing next to the exe (libEGL.dll / libGLESv2.dll)." >&2
    echo "      Re-download a newer Artifacts zip that stages mozangle DLLs." >&2
  fi
fi

CMD_PATH="$INSTALL_DIR/$LOCAL_BIN"
# Prefer forward slashes in printed JSON (Zed/Cursor on Windows accept them).
CMD_JSON=${CMD_PATH//\\//}

cat <<EOF

Zed / Cursor env example:

  "kovax": {
    "command": "$CMD_JSON",
    "env": {
      "KOVAX_BACKEND": "servo",
      "KOVAX_SHOW_WINDOW": "1",
      "RUST_LOG": "info"
    }
  }

Optional local Vite / HTTP:
  KOVAX_CONFIG pointing at a TOML with allow_http=true and block_private_networks=false
  (see examples/local-dev.toml).
EOF
