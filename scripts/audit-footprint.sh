#!/usr/bin/env bash
# 体积审计脚本：只报告二进制/WASM 体积，不是第二套质量门禁。
# 构建统一走 JUSTRUST（与 scripts/test.sh 一致），失败以非零退出，不吞错。
set -euo pipefail

cd "$(dirname "$0")/.."

JUSTRUST="${JUSTRUST:-justrust}"

echo "==> Auditing binary sizes and WASM footprint..."

# Build release server（失败即非零退出）
echo "Building server (release)..."
"$JUSTRUST" build -p server --release

# Build desktop app release if present in workspace（失败即非零退出）
if cargo metadata --format-version 1 2>/dev/null | grep -q "desktop-app"; then
  echo "Building desktop-app (release)..."
  "$JUSTRUST" build -p desktop-app --release
fi

# Audit sizes
echo "--- Binary Size Report ---"
if [ -f "target/release/server" ]; then
  SERVER_SIZE=$(du -h target/release/server | cut -f1)
  echo "server binary size: $SERVER_SIZE"
else
  echo "WARNING: target/release/server not found after build" >&2
  exit 1
fi

if [ -f "target/release/desktop-app" ]; then
  DESKTOP_SIZE=$(du -h target/release/desktop-app | cut -f1)
  echo "desktop-app binary size: $DESKTOP_SIZE"
fi

# If wasm32 target is installed, check web client build
if rustup target list --installed 2>/dev/null | grep -q "wasm32-unknown-unknown"; then
  echo "Building web-client (release wasm)..."
  if command -v dx >/dev/null 2>&1; then
    (cd apps/web-client && dx build --release --platform web)
  else
    "$JUSTRUST" build -p web-client --target wasm32-unknown-unknown --release
  fi

  # Find wasm files
  find target -name "*.wasm" -exec du -h {} \;
else
  echo "wasm32-unknown-unknown target not installed, skipping WASM size audit."
fi

echo "==> Footprint audit complete!"
