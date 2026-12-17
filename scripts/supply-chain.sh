#!/usr/bin/env bash
# 供应链门禁（离线结构检查 + cargo-deny；deny 需要 advisory-db，CI 首次运行会拉取）
# 离线部分不依赖网络：锁文件入库、deny.toml 豁免为空、workflow actions 固定大版本且无浮动引用、
# 直接 curl 下载的工件必须在同一步骤带 sha256sum -c 校验、顶层 permissions 最小化。
# 另对 Cargo.lock 做独立兜底：无 git/路径来源依赖、每包必有 checksum（workspace 本地包除外）。
#
# 用法：
#   bash scripts/supply-chain.sh            # 离线结构检查 + cargo-deny/audit
#   bash scripts/supply-chain.sh --offline  # 只跑不依赖网络的离线结构检查（CI 结构门禁步骤）
# 也支持 SUPPLY_CHAIN_OFFLINE=1。
set -euo pipefail

cd "$(dirname "$0")/.."

offline="${SUPPLY_CHAIN_OFFLINE:-0}"
for arg in "$@"; do
  case "$arg" in
    --offline) offline=1 ;;
    *) echo "用法: bash scripts/supply-chain.sh [--offline]" >&2; exit 2 ;;
  esac
done

fail=0
err() { echo "供应链门禁失败: $*" >&2; fail=1; }

command -v python3 >/dev/null || { echo "需要 python3" >&2; exit 1; }

echo "==> 锁文件必须入库（CI 才能 --locked / npm ci 复现）"
for f in Cargo.lock apps/web-client/package-lock.json e2e/package-lock.json deny.toml; do
  git ls-files --error-unmatch "$f" >/dev/null 2>&1 || err "$f 未被 git 跟踪"
done

echo "==> deny.toml 不许静默豁免已知问题（licenses.exceptions 须为空；advisories.ignore 只许带 id+reason 的逐条豁免，且须在 CONSTRAINTS.md 第 5 节登记）"
grep -Eq '^[[:space:]]*exceptions[[:space:]]*=[[:space:]]*\[\]' deny.toml \
  || err "deny.toml licenses.exceptions 必须为空数组"
python3 - <<'PY' || fail=1
import re, sys
t = open("deny.toml", encoding="utf-8").read()
m = re.search(r"(?ms)^ignore = \[(.*?)\]", t)
bad = []
if m:
    ids = re.findall(r'id = "(RUSTSEC-[0-9-]+)"', m.group(1))
    entries = re.findall(r"\{[^}]*\}", m.group(1))
    if len(ids) != len(entries):
        bad.append("advisories.ignore 每项必须是 { id = \"...\", reason = \"...\" } 结构")
    cons = open("CONSTRAINTS.md", encoding="utf-8").read()
    for i in ids:
        if i not in cons:
            bad.append(f"{i} 未在 CONSTRAINTS.md 第 5 节登记")
for b in bad:
    print(f"供应链门禁失败: {b}", file=sys.stderr)
sys.exit(1 if bad else 0)
PY

echo "==> workflow 结构：actions 固定版本、最小 permissions、下载工件带校验和"
python3 - <<'PY' || fail=1
import re, sys
from pathlib import Path

fail = []
# actions/checkout 这类第一方 action 允许 @vN；其余（含浮动分支名 @stable/@main）一律拒绝。
first_party = {"actions/checkout", "actions/setup-node", "actions/setup-python",
               "actions/upload-artifact", "actions/download-artifact", "actions/cache"}
for wf in sorted(Path(".github/workflows").glob("*.yml")):
    text = wf.read_text(encoding="utf-8")
    if not re.search(r"(?m)^permissions:\s*\n\s+contents:\s*read\s*$", text):
        fail.append(f"{wf}: 顶层 permissions 必须是 contents: read")
    for m in re.finditer(r"uses:\s*([^\s#]+)", text):
        ref = m.group(1)
        name, _, ver = ref.partition("@")
        if name in first_party:
            if not re.fullmatch(r"v\d+", ver):
                fail.append(f"{wf}: 第一方 action {ref} 必须固定到 @vN 大版本")
        elif not re.fullmatch(r"[0-9a-f]{40}", ver):
            fail.append(f"{wf}: 第三方 action {ref} 必须固定到完整 commit SHA（40 位十六进制）")
    # 每个含 curl 下载的 step 块内必须有 sha256sum -c 或 sha1sum -c 校验
    for block in re.split(r"(?m)(?=^\s*-\s+(?:name|uses):)", text):
        if "curl " in block and "sum -c" not in block:
            first = block.strip().splitlines()[0] if block.strip() else "?"
            fail.append(f"{wf}: 含 curl 下载的步骤缺少校验和校验（{first.strip()}）")
for f in fail:
    print(f"供应链门禁失败: {f}", file=sys.stderr)
sys.exit(1 if fail else 0)
PY

echo "==> Cargo.lock 兜底检查：无 git/路径来源、registry 包必有 checksum"
python3 - <<'PY' || fail=1
import re, sys
text = open("Cargo.lock", encoding="utf-8").read()
fails = []
for m in re.finditer(r"\[\[package\]\](.*?)(?=\n\[\[package\]\]|\Z)", text, re.S):
    block = m.group(1)
    name = re.search(r'name = "([^"]+)"', block)
    name = name.group(1) if name else "?"
    src = re.search(r'source = "([^"]+)"', block)
    if src and not src.group(1).startswith("registry+https://github.com/rust-lang/crates.io-index"):
        fails.append(f"{name}: 非 crates.io 来源 {src.group(1)}")
    if src and 'checksum = ' not in block:
        fails.append(f"{name}: registry 包缺少 checksum")
for f in fails:
    print(f"供应链门禁失败: {f}", file=sys.stderr)
sys.exit(1 if fails else 0)
PY

if [ "$offline" = "1" ]; then
  echo "==> --offline：跳过需要 advisory-db/网络的 cargo deny / cargo audit"
else
  echo "==> cargo deny check（licenses/bans/advisories/sources）"
  if command -v cargo-deny >/dev/null 2>&1; then
    cargo deny check || err "cargo deny check 失败"
  elif command -v cargo-audit >/dev/null 2>&1; then
    echo "未找到 cargo-deny，尝试 cargo audit 兜底漏洞检查" >&2
    cargo audit || err "cargo audit 失败"
  else
    err "cargo-deny 与 cargo-audit 均未安装（CI 用 EmbarkStudios/cargo-deny-action 的预编译二进制，本地先 cargo install cargo-deny）"
  fi
fi

[ "$fail" -eq 0 ] || exit 1
if [ "$offline" = "1" ]; then
  echo "供应链离线结构检查通过（未执行 cargo-deny）。"
else
  echo "供应链门禁通过。"
fi
