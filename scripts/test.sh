#!/usr/bin/env bash
# 测试与质量检查脚本
# 本地全量门禁唯一入口就是本脚本：本地与 CI 的质量检查都以 `bash scripts/test.sh` 为准。
# 禁止手敲 fmt/clippy/test 子集命令代替本脚本（子集通过不等于门禁通过）。
# 分级口径见 CONSTRAINTS.md 第 1 节：窄验证只算开发迭代，本地全量是第 2 级，
# 跨平台/web/供应链/E2E 等由远端 CI 该提交全绿做第 3 级最终验收。
# 本脚本四阶段依次为：fmt --check、clippy -D warnings、workspace 测试、service-mesh demo（clippy+test）。
# 本机负载极高时处置：窄验证串行跑（JUSTRUST_TEST_PARALLEL=0 justrust test -p <crate>）；
# 核查进程树再下结论，勿把构建进程被饿死误判为脚本卡死；exit 143 多为外力终止（SIGTERM），
# 不是测试失败信号，按 CONSTRAINTS.md 第 1 节负载例外以远端 CI 全绿验收并如实说明。
set -euo pipefail

cd "$(dirname "$0")/.."

JUSTRUST="${JUSTRUST:-justrust}"

echo "==> cargo fmt --check"
cargo fmt --all -- --check

echo "==> clippy (-D warnings)"
"$JUSTRUST" clippy --workspace --all-targets --locked -- -D warnings

echo "==> 单元测试与集成测试"
"$JUSTRUST" test --workspace --locked

echo "==> demo feature 检查"
"$JUSTRUST" clippy -p service-mesh --all-targets --features demo --locked -- -D warnings
"$JUSTRUST" test -p service-mesh --features demo --locked

echo "所有检查通过。"
