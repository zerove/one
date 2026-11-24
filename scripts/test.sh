#!/usr/bin/env bash
# 测试与质量检查脚本
set -euo pipefail

cd "$(dirname "$0")/.."

echo "==> cargo fmt --check"
cargo fmt --all -- --check

echo "==> clippy (-D warnings)"
justrust clippy --workspace --all-targets -- -D warnings

echo "==> 单元测试与集成测试"
justrust test --workspace

echo "==> demo feature 检查"
justrust clippy -p service-mesh --all-targets --features demo -- -D warnings
justrust test -p service-mesh --features demo

echo "所有检查通过。"
