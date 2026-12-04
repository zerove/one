#!/usr/bin/env bash
# 构建流水线脚本
set -euo pipefail

cd "$(dirname "$0")/.."

JUSTRUST="${JUSTRUST:-justrust}"

echo "==> 构建后端 server"
"$JUSTRUST" build -p server --release

echo "==> 构建桌面端 desktop-app"
"$JUSTRUST" build -p desktop-app --release

echo "==> 构建 Web 端 web-client (WASM)"
if ! command -v dx >/dev/null 2>&1; then
    echo "错误: 未找到 dx。请安装 dioxus-cli 0.7.10：cargo install dioxus-cli --version 0.7.10 --locked" >&2
    exit 1
fi

(
    cd apps/web-client
    dx build --release --platform web
)

echo "构建完成。"
echo "  server:  target/release/server"
echo "  desktop: target/release/desktop-app"
echo "  web:     target/dx/web-client/release/web/public"
