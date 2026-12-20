#!/usr/bin/env bash
# 构建流水线脚本
set -euo pipefail

cd "$(dirname "$0")/.."

JUSTRUST="${JUSTRUST:-justrust}"

echo "==> 生成共享 Web 样式 (Tailwind，三端共用产物)"
if ! command -v npm >/dev/null 2>&1; then
    echo "错误: 未找到 npm。请安装 Node.js (>=18) 后重试。" >&2
    exit 1
fi
(
    cd apps/web-client
    if [ ! -d node_modules ]; then
        npm ci
    fi
    npm run build:css
)
test -s crates/ui-components/assets/one.css

echo "==> 构建后端 server"
"$JUSTRUST" build -p server --release --locked

echo "==> 构建桌面端 desktop-app"
"$JUSTRUST" build -p desktop-app --release --locked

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
echo "  css:     crates/ui-components/assets/one.css"
echo "  server:  target/release/server"
echo "  desktop: target/release/desktop-app"
echo "  web:     target/dx/web-client/release/web/public"
