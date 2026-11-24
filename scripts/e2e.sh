#!/usr/bin/env bash
# 构建 release 并运行 Web E2E
set -euo pipefail

cd "$(dirname "$0")/.."

echo "==> 构建 server (release)"
justrust build -p server --release

echo "==> 构建 web client (release)"
(cd apps/web-client && dx build --release --platform web)

echo "==> 安装 E2E 依赖"
(cd e2e && npm ci)

echo "==> 安装 Chromium"
(cd e2e && npx playwright install chromium)

echo "==> 运行 E2E"
(cd e2e && npm test -- --reporter=line)

echo "E2E 通过。"
