#!/usr/bin/env bash
# 构建 release 并运行 Web E2E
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

echo "==> 构建 server (release)"
"$JUSTRUST" build -p server --release --locked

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
# 并行 4 worker 时偶发 page.goto ERR_NETWORK_CHANGED（Chromium 网络栈抖动，非断言失败）；
# retries=1 只重试一次：真回归会连败两次仍红，瞬时抖动自动恢复。视觉段保持串行无重试。
E2E_RETRIES="${E2E_RETRIES:-1}"
(
    cd e2e
    npx playwright test \
        auth.spec.ts dashboard.spec.ts responsive.spec.ts stitch-pages.spec.ts \
        stitch-datax.spec.ts stitch-dynamic.spec.ts stitch-feedbackx.spec.ts \
        stitch-formx.spec.ts stitch-gaps.spec.ts stitch-last-variants.spec.ts \
        stitch-overlay.spec.ts stitch-static.spec.ts \
        --workers="$E2E_PARALLEL_WORKERS" \
        --retries="$E2E_RETRIES" \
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
