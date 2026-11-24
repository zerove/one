#!/usr/bin/env bash
# 一键验证：格式、Lint、测试、三端构建
set -euo pipefail

cd "$(dirname "$0")"

./scripts/test.sh
./scripts/build.sh

echo "✅ 构建与质量验证全部通过"
