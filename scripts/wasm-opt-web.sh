#!/usr/bin/env bash
set -euo pipefail

# 可选：对 web release wasm 做体积优化（不改变功能语义）。
# 用法：./scripts/wasm-opt-web.sh [path/to/web-client.wasm]
# 若未安装 wasm-opt，打印提示并退出 0（不破坏现有流程）。

WASM_PATH="${1:-target/wasm32-unknown-unknown/wasm-release/web-client.wasm}"

if ! command -v wasm-opt >/dev/null 2>&1; then
  echo "wasm-opt not found; skip (install binaryen to enable)" >&2
  exit 0
fi

if [ ! -f "$WASM_PATH" ]; then
  echo "wasm not found: $WASM_PATH" >&2
  exit 1
fi

BEFORE=$(wc -c < "$WASM_PATH")
TMP="${WASM_PATH}.opt"
wasm-opt -Oz --strip-debug "$WASM_PATH" -o "$TMP"
mv "$TMP" "$WASM_PATH"
AFTER=$(wc -c < "$WASM_PATH")
echo "wasm-opt ok: $WASM_PATH before=$BEFORE after=$AFTER"
