#!/usr/bin/env bash
# 真实鉴权 smoke：AUTH_ENABLED=1 启动 release server，curl 逐项断言鉴权路径。
# 依据（代码）：
#   无/无效 token -> 401 unauthorized        crates/api-server/src/auth.rs:42-53, error.rs:119
#   viewer 写 -> 403 forbidden               crates/api-server/src/auth.rs:61-65, error.rs:122
#   非 admin 管用户 -> 403 forbidden          crates/api-server/src/auth.rs:56-59
#   登录失败 -> 401 unauthorized             crates/api-server/src/auth.rs:161-164
#   建用户成功 -> 201                        crates/api-server/src/auth.rs:225-232
#   登出成功 -> 204，登出后 /me -> 401        crates/api-server/src/auth.rs:173-181, 195-197
#   LoginResponse{token,user,expires_at}    crates/shared-types/src/auth.rs:68-73
#   CreateUserRequest{username,password,role} crates/shared-types/src/auth.rs:75-80
#   Role viewer/admin                        crates/shared-types/src/auth.rs:8-12
#   env BIND_ADDR/DATABASE_PATH/SEED_ADMIN_* crates/server/src/lib.rs:28-38
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="${SERVER_BIN:-target/release/server}"
BASE="${AUTH_SMOKE_BASE:-http://127.0.0.1:31999}"
BIND_ADDR="${BIND_ADDR:-127.0.0.1:31999}"
ADMIN_USER="${SEED_ADMIN_USERNAME:-admin}"
ADMIN_PASS="${SEED_ADMIN_PASSWORD:-admin-smoke-pass-123}"
VIEWER_USER="smoke-viewer"
VIEWER_PASS="viewer-smoke-pass-123"

declare -a PASS_LIST=()
pass() { PASS_LIST+=("$1"); echo "PASS: $1"; }
fail() {
    echo "FAIL: $1" >&2
    echo "  期望: $2" >&2
    echo "  实际: $3" >&2
    [ -n "${4:-}" ] && echo "  响应体: $4" >&2
    exit 1
}

if [ ! -x "$BIN" ]; then
    if [ "${AUTH_SMOKE_NO_BUILD:-}" = "1" ]; then
        fail "0-binary" "存在可执行 $BIN" "缺失（AUTH_SMOKE_NO_BUILD=1，跳过构建）"
    fi
    echo "==> 二进制缺失，构建 release server: $BIN" >&2
    justrust build -p server --release --locked
fi
command -v python3 >/dev/null 2>&1 || fail "0-python3" "python3 可用（解析 JSON）" "未找到 python3"

TMP_DIR="$(mktemp -d)"
SERVER_LOG="$TMP_DIR/server.log"
SERVER_PID=""
cleanup() {
    if [ -n "$SERVER_PID" ] && kill -0 "$SERVER_PID" 2>/dev/null; then
        kill "$SERVER_PID" 2>/dev/null || true
        wait "$SERVER_PID" 2>/dev/null || true
    fi
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT

BODY=""
CODE=""
req() { # method path token|- body|-
    local method="$1" path="$2" token="$3" data="$4"
    local args=(-sS --noproxy '*' -o "$TMP_DIR/body.json" -w '%{http_code}' -X "$method")
    [ "$token" != "-" ] && args+=(-H "Authorization: Bearer $token")
    if [ "$data" != "-" ]; then args+=(-H 'Content-Type: application/json' -d "$data"); fi
    CODE="$(curl "${args[@]}" "$BASE$path")" || CODE="curl-failed"
    BODY="$(cat "$TMP_DIR/body.json" 2>/dev/null || true)"
}
json_get() { # python3 解析 dotted path（仅标量键），失败输出 FAIL 哨兵
    python3 - "$TMP_DIR/body.json" "$1" "$2" <<'PY'
import json, sys
try:
    obj = json.load(open(sys.argv[1]))
    for k in sys.argv[2].split("."):
        obj = obj[k]
    print(obj if not isinstance(obj, bool) else ("true" if obj else "false"))
except Exception:
    print("__json_missing__")
PY
}
expect() { # step expected actual
    [ "$2" = "$3" ] || fail "$1" "$2" "$3" "$BODY"
}

export AUTH_ENABLED=1
export DATABASE_PATH="$TMP_DIR/smoke.db"
export BIND_ADDR="$BIND_ADDR"
export SEED_ADMIN_USERNAME="$ADMIN_USER"
export SEED_ADMIN_PASSWORD="$ADMIN_PASS"
"$BIN" >"$SERVER_LOG" 2>&1 &
SERVER_PID=$!

for _ in $(seq 1 50); do
    req GET /health - - || true
    [ "$CODE" = "200" ] && break
    kill -0 "$SERVER_PID" 2>/dev/null || { cat "$SERVER_LOG" >&2; fail "0-startup" "server 启动并监听 $BASE" "进程退出，日志见上"; }
    sleep 0.2
done
[ "$CODE" = "200" ] || { cat "$SERVER_LOG" >&2; fail "0-startup" "GET /health -> 200" "$CODE" "$BODY"; }

# a. 无 token 受保护接口
req GET /api/services - -
expect "a-no-token-status" "401" "$CODE"
expect "a-no-token-code" "unauthorized" "$(json_get error.code x)"
pass "a 无 token GET /api/services -> 401 unauthorized"

# d. 登录失败（同用户名只打 1 次错误，远低于 5 分钟 10 次限流阈值）
req POST /api/auth/login - "{\"username\":\"$ADMIN_USER\",\"password\":\"wrong-once-only\"}"
expect "d-bad-login-status" "401" "$CODE"
expect "d-bad-login-code" "unauthorized" "$(json_get error.code x)"
pass "d 错误密码登录 -> 401 unauthorized（仅试 1 次错误）"

# b. seed admin 登录
req POST /api/auth/login - "{\"username\":\"$ADMIN_USER\",\"password\":\"$ADMIN_PASS\"}"
expect "b-admin-login-status" "200" "$CODE"
ADMIN_TOKEN="$(json_get token x)"
[ "$ADMIN_TOKEN" != "__json_missing__" ] && [ -n "$ADMIN_TOKEN" ] || fail "b-admin-token" "非空 token" "$ADMIN_TOKEN" "$BODY"
[ "$(json_get expires_at x)" != "__json_missing__" ] || fail "b-expires_at" "LoginResponse 含 expires_at（shared-types/src/auth.rs:72）" "缺失" "$BODY"
pass "b seed admin 登录 -> 200 含 token 与 expires_at"

# c. /me
req GET /api/auth/me "$ADMIN_TOKEN" -
expect "c-me-status" "200" "$CODE"
expect "c-me-username" "$ADMIN_USER" "$(json_get username x)"
pass "c 带 token GET /api/auth/me -> 200 username=$ADMIN_USER"

# e1. admin 建 viewer
req POST /api/users "$ADMIN_TOKEN" "{\"username\":\"$VIEWER_USER\",\"password\":\"$VIEWER_PASS\",\"role\":\"viewer\"}"
{ [ "$CODE" = "201" ] || [ "$CODE" = "200" ]; } || fail "e-create-viewer" "200 或 201" "$CODE" "$BODY"
expect "e-create-viewer-role" "viewer" "$(json_get role x)"
pass "e1 admin 创建 viewer -> $CODE role=viewer"

# viewer 登录
req POST /api/auth/login - "{\"username\":\"$VIEWER_USER\",\"password\":\"$VIEWER_PASS\"}"
expect "e-viewer-login-status" "200" "$CODE"
VIEWER_TOKEN="$(json_get token x)"
[ "$VIEWER_TOKEN" != "__json_missing__" ] && [ -n "$VIEWER_TOKEN" ] || fail "e-viewer-token" "非空 token" "$VIEWER_TOKEN" "$BODY"
pass "e2 viewer 登录 -> 200"

# e3. viewer 写 -> 403 forbidden（auth.rs:63-64 + error.rs:122；中间件在体校验前拦截）
req POST /api/services "$VIEWER_TOKEN" '{"id":"smoke-svc","name":"Smoke","category":"Security","platforms":["web"],"status":"healthy","latency_ms":1,"description":"auth smoke"}'
expect "e-viewer-write-status" "403" "$CODE"
expect "e-viewer-write-code" "forbidden" "$(json_get error.code x)"
pass "e3 viewer POST /api/services -> 403 forbidden"

# f. viewer 用 admin 专用接口
req POST /api/users "$VIEWER_TOKEN" '{"username":"smoke-evil","password":"evil-pass-123","role":"admin"}'
expect "f-viewer-users-status" "403" "$CODE"
expect "f-viewer-users-code" "forbidden" "$(json_get error.code x)"
pass "f viewer POST /api/users -> 403 forbidden"

# g. logout 后同一 token 调 /me
req POST /api/auth/logout "$ADMIN_TOKEN" '{}'
expect "g-logout-status" "204" "$CODE"
req GET /api/auth/me "$ADMIN_TOKEN" -
expect "g-after-logout-status" "401" "$CODE"
expect "g-after-logout-code" "unauthorized" "$(json_get error.code x)"
pass "g logout -> 204 后同一 token /me -> 401 unauthorized"

echo "全部 PASS (${#PASS_LIST[@]}):"
printf '  %s\n' "${PASS_LIST[@]}"
