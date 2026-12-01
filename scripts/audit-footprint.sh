#!/usr/bin/env bash
set -e

echo "==> Auditing binary sizes and WASM footprint..."

# Build release server
echo "Building server (release)..."
cargo build -p server --release

# Build desktop app release if target is available
if cargo metadata --format-version 1 | grep -q "desktop-app"; then
  echo "Building desktop-app (release)..."
  cargo build -p desktop-app --release || true
fi

# Audit sizes
echo "--- Binary Size Report ---"
if [ -f "target/release/server" ]; then
  SERVER_SIZE=$(du -h target/release/server | cut -f1)
  echo "server binary size: $SERVER_SIZE"
fi

if [ -f "target/release/desktop-app" ]; then
  DESKTOP_SIZE=$(du -h target/release/desktop-app | cut -f1)
  echo "desktop-app binary size: $DESKTOP_SIZE"
fi

# If wasm32 target is installed, check web client build
if rustup target list --installed | grep -q "wasm32-unknown-unknown"; then
  echo "Building web-client (release wasm)..."
  cd apps/web-client
  dx build --release --platform web || cargo build -p web-client --target wasm32-unknown-unknown --release || true
  cd ../..
  
  # Find wasm files
  find target -name "*.wasm" -exec du -h {} \;
else
  echo "wasm32-unknown-unknown target not installed, skipping WASM size audit."
fi

echo "==> Footprint audit complete!"
