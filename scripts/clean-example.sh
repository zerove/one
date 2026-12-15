#!/usr/bin/env bash
# 安全守卫版（原「一键净化示例」脚本已废弃该承诺）：
# service-mesh 是三端唯一产品业务层，不可直接删除；直接删目录会断裂 apps/*。
# 口径以 docs/architecture.md 为准。替换业务请按 README「如何替换业务层」推进。
set -euo pipefail

FORCE_FLAG="--force-i-understand-apps-break"

usage() {
  cat <<EOF
用法: $0 [--force-i-understand-apps-break]

默认拒绝执行，不删除任何文件。

背景: examples/service-mesh (crate service-mesh) 是 web/desktop/mobile 三端
唯一的产品业务层，不可直接删除。详见 docs/architecture.md。

若确已按 README「如何替换业务层」完成替换并解除三端对 service-mesh 的依赖，
可显式传入 $FORCE_FLAG 继续。执行前仍会检查 apps/*/Cargo.toml：
只要任一应用仍依赖 service-mesh，脚本会明确报错并退出，不会删除任何文件。
EOF
}

# 默认拒绝：未显式传参时只说明并退出 1（在真实仓库验证守卫时可直接运行此路径）。
if [ "$#" -eq 0 ]; then
  echo "==> 拒绝执行：service-mesh 是产品业务层，不可直接删除（见 docs/architecture.md）。" >&2
  usage >&2
  exit 1
fi

if [ "$1" != "$FORCE_FLAG" ] || [ "$#" -ne 1 ]; then
  echo "==> 拒绝执行：未知参数 '$*', 仅接受显式参数 $FORCE_FLAG。" >&2
  usage >&2
  exit 1
fi

# 显式传参后依次执行前检查：apps/* 依赖未解除则明确报错退出。
echo "==> 已收到显式参数 $FORCE_FLAG，开始执行前检查..."
deps_found=0
for manifest in apps/*/Cargo.toml; do
  [ -f "$manifest" ] || continue
  if grep -q 'service-mesh' "$manifest"; then
    echo "错误: $manifest 仍依赖 service-mesh，依赖未解除，退出且不删除任何文件。" >&2
    deps_found=1
  fi
done
if [ "$deps_found" -ne 0 ]; then
  echo "错误: service-mesh 是三端产品层。请先按 README「如何替换业务层」替换并解除上述依赖后再运行本脚本。" >&2
  exit 1
fi

# === 以下为依赖确实已解除时才到达的删除逻辑 ===
# 注意：根 Cargo.toml 若仍引用 examples/service-mesh 需同步移除。
echo "==> apps/* 已无 service-mesh 依赖，开始删除 examples/service-mesh ..."

if [ -d "examples/service-mesh" ]; then
  rm -rf examples/service-mesh
  echo "已删除 examples/service-mesh。"
fi

if grep -q "examples/service-mesh" Cargo.toml; then
  python3 -c '
with open("Cargo.toml", "r") as f:
    content = f.read()
lines = content.splitlines()
new_lines = [l for l in lines if "examples/service-mesh" not in l]
with open("Cargo.toml", "w") as f:
    f.write("\n".join(new_lines) + "\n")
'
  echo "已从根 Cargo.toml workspace members 移除 examples/service-mesh。"
fi

echo "==> 清理完成。请运行 bash scripts/test.sh 和三端构建确认无断裂。"
