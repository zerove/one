#!/usr/bin/env bash
# 测试与质量检查脚本
# 本地门禁唯一入口就是本脚本：本地与 CI 的质量检查都以 `bash scripts/test.sh` 为准。
# 禁止手敲 fmt/clippy/test 子集命令代替本脚本（子集通过不等于门禁通过）。
set -euo pipefail

cd "$(dirname "$0")/.."

JUSTRUST="${JUSTRUST:-justrust}"

echo "==> cargo fmt --check"
cargo fmt --all -- --check

echo "==> clippy (-D warnings)"
"$JUSTRUST" clippy --workspace --all-targets -- -D warnings

echo "==> 单元测试与集成测试"
"$JUSTRUST" test --workspace

echo "==> demo feature 检查"
"$JUSTRUST" clippy -p service-mesh --all-targets --features demo -- -D warnings
"$JUSTRUST" test -p service-mesh --features demo

echo "所有检查通过。"
