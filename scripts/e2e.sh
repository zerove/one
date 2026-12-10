#!/usr/bin/env bash
# 构建 release 并运行 Web E2E
set -euo pipefail

cd "$(dirname "$0")/.."

JUSTRUST="${JUSTRUST:-justrust}"

echo "==> 构建 server (release)"
"$JUSTRUST" build -p server --release

echo "==> 构建 web client (release)"
(cd apps/web-client && dx build --release --platform web)

echo "==> 安装 E2E 依赖"
(cd e2e && npm ci)

echo "==> 安装 Chromium"
(cd e2e && npx playwright install chromium)

# E2E 服务端关闭鉴权，保留匿名 beforeAll POST；植入 admin 供 auth.spec 登录用。
export AUTH_ENABLED=0
export SEED_ADMIN_USERNAME=admin
export SEED_ADMIN_PASSWORD=admin-password

echo "==> 运行 E2E（responsive / stitch / auth / dashboard，可并行）"
E2E_PARALLEL_WORKERS="${E2E_PARALLEL_WORKERS:-4}"
E2E_REPORTER="${E2E_REPORTER:-line}"
(
    cd e2e
    npx playwright test \
        auth.spec.ts dashboard.spec.ts responsive.spec.ts stitch-pages.spec.ts \
        --workers="$E2E_PARALLEL_WORKERS" \
        --reporter="$E2E_REPORTER"
)

echo "==> 运行视觉回归（串行）"
(
    cd e2e
    npx playwright test visual-regression.spec.ts \
        --workers=1 \
        --reporter="$E2E_REPORTER"
)

echo "E2E 通过。"
