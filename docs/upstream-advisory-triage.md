# 传递依赖 advisory triage

本轮 `cargo audit` 已修复 4 个 vulnerabilities：

- `libsqlite3-sys` → `0.40.0`
- `serde_json` → `1.0.157`
- 相关 serde / pin-project lockfile 更新

`cargo audit` 当前仍可能报告 **5 条 warnings**（上表 3 条 `unmaintained` + 2 条 `unsound`）；其中 `deny.toml` 只豁免了 **3 条 `unmaintained`**（`RUSTSEC-2024-0370` / `RUSTSEC-2024-0436` / `RUSTSEC-2025-0057`），并已在 `CONSTRAINTS.md` 第 5 节登记到期日期与回填任务；`RUSTSEC-2024-0429`（glib unsound）与 `RUSTSEC-2026-0097`（rand unsound）**不在** `deny.toml` ignore 中，需在具备 advisory-db 的环境持续用 `cargo deny check` / `cargo audit` 核实。它们都不能在本仓库内仅靠 `cargo update` 安全清零。

## 已确认来源与建议

| Finding | 当前版本 | 来源 | 建议 |
|---|---:|---|---|
| `RUSTSEC-2025-0057` `fxhash` unmaintained | `fxhash 0.2.1` | `selectors → kuchikiki → wry → dioxus-desktop` | 等 Wry / kuchikiki / selectors 上游迁移到 `rustc-hash` / `foldhash` 或其它维护中 hash；不要只在 lockfile 偷换类型。 |
| `RUSTSEC-2024-0436` `paste` unmaintained | `paste 1.0.15` | `rav1e → ravif → image → dioxus-desktop` | 跟踪 rav1e 迁移 `paste` → `pastey` 或移除 macro；也可先禁用不需要的 Dioxus image / AVIF feature，需评估功能影响。 |
| `RUSTSEC-2024-0370` `proc-macro-error` unmaintained | `proc-macro-error 1.0.4` | `glib-macros → glib → gtk → dioxus-desktop` | 等 gtk-rs `glib-macros` 迁移 `proc-macro-error` → `proc-macro-error2`；不要 patch 第三方 macro。 |
| `RUSTSEC-2024-0429` `glib` unsound | `glib 0.18.5` | `gtk 0.18.2 → dioxus-desktop` | 先查 `glib` 0.18.x patched release；否则等 Dioxus 桌面后端迁移到维护中的 `gtk4` / `webkit6` 或 Wry 更新的 GTK 栈。`glib 0.22` 不能只升级单个 crate。 |
| `RUSTSEC-2026-0097` `rand` unsound | `rand 0.7.3` | `phf_generator → selectors → kuchikiki → wry`（及 build-dependency 链） | 跟踪 `phf` / `phf_generator` 迁移 `rand 0.7` → `rand 0.9` / `0.10`；该 advisory需要自定义 logger 场景，仍应尽快上游修。 |

## 框架版本检查（截至本轮）

- 当前 `dioxus`：`0.7.10`
- `cargo search dioxus` 显示 `0.8.0-alpha.4`；**不直接升级 alpha**。等 `0.8` stable + Dioxus 官方迁移说明。
- 当前 `wry`：`0.53.5`
- `cargo search wry` 显示 `0.58.2`，但 `wry` 不能脱离 Dioxus 的 `dioxus-desktop` 单独升级；  
  需等 Dioxus 放宽 / 升级其 `wry` 依赖，再整链测试 webview。
- 当前 `gtk`：`0.18.2`，`glib`：`0.18.5`
- `cargo search gtk` 显示 `gtk 0.19`，`cargo search glib` 显示 `glib 0.22.11`；  
  这是 breaking-change 路线，需改 GTK3/WebKit4 → GTK4/WebKit6 或使用上游 patched `glib`，不能只改版本号。

## 处理原则

1. **不要用 `cargo audit --ignore` / 扩大 `cargo deny advisories.ignore` 做临时全绿。**
   当前仅 `deny.toml` 已登记的 3 条 `unmaintained` 进入豁免（`id` + `reason` + 到期日期 + 回填任务见 `CONSTRAINTS.md` 第 5 节）；新增豁免必须先登记再改配置。
   `cargo-audit` `--ignore` 不提供登记与到期信息，不能作为豁免机制。
2. 剩余 warnings 不等于风险已被证明不存在；`glib` 与 `rand` 的 `unsound` 未豁免，应优先跟踪上游修复。
3. 每次尝试升级都要运行：
   ```bash
   bash scripts/test.sh
   cargo audit
   cargo deny check -c deny.toml licenses bans advisories
   ```
   并单独跑 desktop / mobile / web 构建；Dioxus 桌面栈在 web-only checks 下不足够。
4. **没有用户确认，不更新 E2E screenshots。**
