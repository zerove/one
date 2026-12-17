#!/usr/bin/env bash
# 真实鉴权浏览器 E2E：自启 AUTH_ENABLED=1 服务端(3100) + 前端静态托管(9110），
# 只跑 e2e/tests/production-auth.spec.ts，退出 trap 删除临时数据库。
# 不改默认门禁 scripts/e2e.sh（其 playwright.config.ts 仍为 AUTH_ENABLED=0）。
# 前置：target/release/server 与 target/dx/web-client/release/web/public 已存在
# （缺失请先跑 scripts/e2e.sh 的构建段或 dx build，本脚本不构建、不碰其他进程）。
set -euo pipefail
cd "$(dirname "$0")/.."

for p in target/release/server target/dx/web-client/release/web/public/index.html e2e/node_modules/.bin/playwright; do
  if [ ! -e "$p" ]; then
    echo "错误: 缺少 $p。请先构建（justrust build -p server --release --locked；cd apps/web-client && dx build --release --platform web；cd e2e && npm ci）。" >&2
    exit 1
  fi
done

TMP_DB="$(mktemp /tmp/one-auth-e2e-XXXXXX.db)"
cleanup() { rm -f "$TMP_DB" "$TMP_DB-wal" "$TMP_DB-shm"; }
trap cleanup EXIT

echo "==> 真实鉴权 E2E（AUTH_ENABLED=1, 后端3100, 前端9110, 临时库 $TMP_DB）"
(
  cd e2e
  PRODUCTION_AUTH=1 AUTH_E2E_DATABASE_PATH="$TMP_DB" \
    npx playwright test -c playwright.auth.config.ts production-auth.spec.ts --workers=1 --reporter=line
)
echo "==> 通过（临时库已由 trap 清理）"
