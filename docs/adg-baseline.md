# ADG baseline 与组件库检查

## 目标

`adg check` 本身没有 baseline diff。仓库脚本 `scripts/adg_baseline.py`
把当前 **非 ERROR** findings 按 `file + rule_id + severity` 统计数量，
和 `.adg-baseline/ui-components.json` 比较：

- **`error`：永远失败，不能写入 baseline。**
- **新增 findings / 数量增加：失败。**
- **基线只减不增**。运行 `snapshot` 时，若 current 非 ERROR findings 总数超过既有
  baseline 总数，脚本会拒绝写入、输出明确 stderr 信息并返回非 0（不改写 baseline 文件）。
  这仅防误运行 snapshot 扩大基线；不做 CI 侧的 baseline 计数比较（CI 仍跑 `check` 按 fingerprint 比较）。
- **本地门禁唯一入口：`bash scripts/test.sh`**（fmt + clippy `-D warnings` + workspace 测试 + service-mesh demo）。禁止手敲 fmt/clippy/test 子集代替。
- 已有 findings：可以冻结，但不能把“重新 snapshot”当作修复。
- 数量减少：报告改善；定期重新生成 baseline 应由人工确认。
- fingerprint 不含行号 / 列号，避免普通代码移动造成噪声；
  代价是同一文件同一 rule 的一条修掉 + 一条新增可能相互抵消，
  因此仍需要 `adg check` 全量输出和 review。

## 常用命令

```bash
# 检查 ui-components：无 ERROR + 不超过 baseline
bash scripts/adg-check.sh crates/ui-components

# 等价形式
python3 scripts/adg_baseline.py check crates/ui-components \
  --baseline .adg-baseline/ui-components.json

# 仅检查 ERROR（不需要 baseline）
adg check crates/ui-components --severity error
```

`ADG` 环境变量可指定 `adg` 可执行文件；
`ADG_BASELINE` 可让 `adg-check.sh` 使用其它 baseline。

## 创建 / 更新 baseline

```bash
python3 scripts/adg_baseline.py snapshot crates/ui-components \
  --baseline .adg-baseline/ui-components.json
```

**只允许在当前 scope 没有 ERROR 时 snapshot；且 current 总数超过既有 baseline 总数时会被拒绝写入（见上“基线只减不增”）。**
更新 baseline 前必须：

1. 先运行 `adg check <scope>` 查看完整 findings；
2. 确认减少是真实修复；
3. 不能为了 CI 变绿把新 findings 写入 baseline；
4. 如果 snapshot 只是为了掩盖新增问题，拒绝提交。

## `adg` wrapper

当前环境下 `adg check` 需要 `~/.jcode/governance/adg`：

```bash
PYTHONPATH="$HOME/dev/ai_developer_growth${PYTHONPATH:+:$PYTHONPATH}" \
  "$HOME/dev/ai_developer_growth/.venv/bin/python" \
  -m tools.scripts.adg_cli check <path>
```

如果系统 `python3` 已安装 `adg_cli`、`loguru` 等依赖，可用
`ADG_PYTHON` / `ADG_SOURCE_DIR` 调整；脚本 `adg` wrapper 支持这些覆盖。

## 分批清理已有 findings

当前 `ui-components` baseline 共 **51 条** findings，其中 src 存量 17 条（2026-12-10 的 `1c920e1` 已将 clone findings 从 217 收敛：stitch 原语事件回调改 `Rc<str>`/`Rc<…>` 共享捕获、冗余 clone 改借用；余为 Rc 引用计数 clone 的共享语义本身）与 round23 测试误报认领 34 条（逐行核实：`common-type-any` 26 为 Dioxus `Has*Data::as_any` trait 签名强制 `&dyn Any`、`rs-missing-error-context` 6 为 `Option` 的 `?` 或断言消息含 `Err(` 子串、`rs-n-plus-one` 2 为事件日志含 `query:` 子串，均为规则正则误报）。后续以防止新增真实 findings 为主。CI 入口为独立的 `.github/workflows/adg.yml`（sparse-checkout ADG 规则源并设 `ADG_RULES_DIR`，运行 `bash scripts/adg-check.sh crates/ui-components`）。

1. `rs-unwrap` / `common-*` ERROR：直接修，不进 baseline；
2. `rs-clone-overuse` / `rs-clone-abuse`：先看热路径，改借用 / `Cow` /
   ownership，不要全局 `clone()` → `Arc`；
3. `rs-missing-doc-comments`：公开 API 逐条补中文文档；
4. `rs-missing-error-context`：错误返回补 `map_err` / `.context`；
5. `render_contract` 测试中常见 clone / `?` findings：保持测试可读也可降；
如后续确有新的真实修复使计数再下降，再按上面 1-5 步人工确认后更新 baseline（运行 `scripts/test.sh`、`adg check` 和 baseline diff，只在确认数量减少后更新）；日常只跑检查、拒绝新增。
