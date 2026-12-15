# one 质量约束契约（机器可验，冲突时以本文件数字与命令为准）

> 本文件即四角色契约的门禁节与接口节。改阈值或命令须在 PR 说明里写理由并同步 CI；禁止为变绿关检查、删测试或放宽阈值而不登记。

## 1. 唯一门禁入口（本地与 CI 同口径）

```bash
bash scripts/test.sh
```

该脚本依次执行：`cargo fmt --all -- --check` → `justrust clippy --workspace --all-targets -- -D warnings` → `justrust test --workspace` → service-mesh demo 的 clippy + test。全绿才算通过；任一步非零退出即失败，不许跳步。

窄验证（开发中迭代用，不算完成证据）：

```bash
justrust check -p <crate>
justrust test -p <crate>
```

## 2. 数值门禁（当前基线，2026-12-15 实测写入）

| 项 | 当前值 | 守则 |
|---|---|---|
| 测试标记数（`#[test]`/`#[tokio::test]`，排除 target） | 574 | 只增不减；删测试须在 PR 说明并由验证者确认覆盖被等价用例替代 |
| ADG findings 基线 | `.adg-baseline/ui-components.json` 现有计数 | 只减不增；error 级永不进基线（机制见 docs/adg-baseline.md） |
| clippy | `-D warnings`（workspace + demo feature） | 零警告；新增 allow 须限期登记（见第 5 节） |
| rust 版本 | toolchain 钉版 1.100.1，`rust-version = 1.85`（Cargo.toml） | 不得引入高于 1.85 的语言特性 |
| 关键超时 | api-client CONNECT_TIMEOUT=2s（竞速拉开，见提交 14dd375） | 改超时须有竞速/负载测试证据，不许拍脑袋改数 |

覆盖率：本项目 CI 未设行覆盖率阈值（无 cargo-tarpaulin/coverage job），故此处不虚构百分比；以测试标记数、边界矩阵用例数与 ADG 基线作为可验替代。将来引入覆盖率工具时在本节登记工具与阈值后才生效。

## 3. 接口与错误模型契约（设计者与实现者共用）

- REST 错误体：`{"error":{"code","message"}}`，api-server 统一产出，api-client 统一解析；禁止再发明第二种错误体。
- 共享类型唯一来源：`shared-types` 的 DTO 与常量；api-client、app-state、app-shell 只消费不另定义同名 DTO。
- 平台能力：只经 `platform::PlatformHandle` trait 注入（Web localStorage / Desktop 文件 / Mobile 打开链接）；禁止在业务 crate 直接读 `cfg(target_os)` 做行为分支，确需时抽纯函数并补单测（见提交 823fb19 前例）。
- 会话：token 存储键 `app.session`；Session 含 `expires_at`，过期判定在 app-state，禁止各端自判。
- 分层边界：api-client、app-state、shared-types 无 UI；app-shell 只做布局导航通知，不含业务状态；service-mesh 是三端共享的产品业务层（位于 `examples/service-mesh` 仅为布局选择），不可删除，替换见 README「如何替换业务层」；分层以 docs/architecture.md 为唯一事实来源。

## 4. 测试矩阵要求（四角色：设计者列矩阵，实现者照做，验证者核对）

每个新接口或状态机改动至少覆盖三类用例，缺一类验证者驳回：

1. 正常路径：成功响应/状态流转的精确断言（整串或字段全等，禁止只断言非空）；
2. 边界：空值、越界、分页溢出、过期、排序边界（参照 app-state 分页与 shared-types 常量边界用例风格）；
3. 错误路径：死端口归 Transport、损坏数据回退、fail-fast 的精确错误码或错误类型。

新增用例数须与契约所列矩阵一致；矩阵外顺手加的用例不算交付。

## 5. 豁免登记（禁止静默放宽）

| 规则 | 位置 | 理由 | 到期日期 | 回填任务 |
|---|---|---|---|---|
| RUSTSEC-2024-0370（proc-macro-error unmaintained） | `deny.toml` advisories.ignore | 经 dioxus-desktop → gtk3-macros 传递引入，无安全升级（advisory 明示）；仅 unmaintained 类别，非漏洞 | 2027-06-15 | 上游 gtk/dioxus 升级后删除条目 |
| RUSTSEC-2024-0436（paste unmaintained） | 同上 | 经 rav1e（image 编码链）传递引入，构建期宏依赖，无安全升级 | 2027-06-15 | 上游 rav1e/image 升级后删除条目 |
| RUSTSEC-2025-0057（fxhash unmaintained） | 同上 | 经 phf_codegen/wry 传递引入，无安全升级 | 2027-06-15 | 上游 phf/wry 升级后删除条目 |

新增豁免时在本节逐条登记：规则名、位置、理由、到期日期、回填任务编号；到期未处理即视为门禁失败。

## 7. 供应链门禁（cargo-deny + workflow 结构）

- 唯一入口：`bash scripts/supply-chain.sh`（本地与 CI 同口径）；CI 是 ci.yml 的 `supply-chain` job（另有 EmbarkStudios/cargo-deny-action 直跑同一策略，结构检查以脚本为准）。
- 策略：根目录 `deny.toml` 管 licenses/bans/advisories/sources 四面；`licenses.exceptions` 须为空，`advisories.ignore` 只许带 `id`+`reason` 的逐条豁免且须在本文件第 5 节登记。
- 锁文件 `Cargo.lock`、`apps/web-client/package-lock.json`、`e2e/package-lock.json` 必须入库；Cargo.lock 的 registry 包必须带 checksum 且不许出现 git/路径来源依赖（脚本兜底检查）。
- workflow：顶层 `permissions: contents: read`；第一方 actions（actions/*）固定 `@vN` 大版本，第三方 actions 固定完整 commit SHA；步骤内 curl 直下工件必须同一步骤带 `sha256sum -c`/`sha1sum -c` 校验（如 dx 0.7.10、Android NDK r27）。

## 6. 跨平台完成定义

- desktop-app：windows-latest、macos-latest 的 `cargo check -p desktop-app --all-targets`（CI 有位）；
- mobile-app：`cargo check -p mobile-app --target aarch64-linux-android --all-targets`；
- web：`dx build --release --platform web` 且 `public/app.css` 非空。
仅 Linux 本地绿不等于完成，验证者须贴三平台证据或声明未跑并标注风险。
