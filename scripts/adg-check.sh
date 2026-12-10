#!/usr/bin/env bash
# ADG ERROR + baseline diff；不得通过重新 snapshot 掩盖新增 findings。
set -euo pipefail

cd "$(dirname "$0")/.."

SCOPE="${1:-crates/ui-components}"
BASELINE="${ADG_BASELINE:-.adg-baseline/ui-components.json}"

python3 scripts/adg_baseline.py check "$SCOPE" --baseline "$BASELINE"
