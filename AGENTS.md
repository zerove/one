# one 项目代理入口（薄覆盖层）

> 全局基准在 `~/.jcode/AGENTS.md`（分级路由、四角色契约、SOP），本文件只写本项目特有覆盖，不重复全局条文。
> 机器可验门禁见同目录 `CONSTRAINTS.md`，与本文件冲突时以 CONSTRAINTS.md 的数字与命令为准。

## 项目一句话

Rust 全栈跨平台基础框架（11 crate：api-client、api-server、app-shell、app-state、cli、core-engine、platform、server、shared-types、storage-db、ui-components），`crates/service-mesh`（crate `service-mesh`）是三端共享的产品业务层、不可删除，位于 `crates/` 产品层（与 11 个底座 crate 并列）。分层与依赖方向以 `docs/architecture.md` 为准，README「架构」节与其一致。

## 本项目特有规则

- **门禁分三级**（细节与 job 清单以 CONSTRAINTS.md 第 1 节为准）：开发迭代用本地窄验证 `justrust check/test -p <crate>` 串行快速反馈，只算迭代不算完成；宣称完成前必须本地跑全量 `bash scripts/test.sh`；跨平台 check、web `dx build`、cargo-deny、ADG、E2E 等以远端 CI 该提交全绿为最终验收，CI 未绿不得宣称完成。本机因负载极高无法完整跑完全量时，以远端 CI 全绿代替第 2 级证据并如实说明本地未完整跑完的原因（如 exit 143 外力终止），不得用窄验证冒充全量宣称完成。禁止手敲子集命令代替全量入口。
- **TS 侧**：apps/web-client 的 public/app.css 非空、`dx build --release --platform web` 在 CI 校验；改前端后本地至少跑该构建。
- **跨平台**：desktop-app 需过 windows/macos check，mobile-app 需过 `aarch64-linux-android` check；只在 Linux 绿不等于完成。
- **基线只减不增**：`.adg-baseline/ui-components.json` 只许减少，禁止以重新 snapshot 代替修复；error 级别永不进基线。机制见 `docs/adg-baseline.md`。
- **错误模型**：API 错误统一 `{"error":{"code","message"}}`；crate 层错误用 thiserror 定义，禁用字符串错误与吞错（全局禁令的本项目落点）。
- **平台注入**：`platform::PlatformHandle` 由各 app 入口注入，业务代码只消费 trait 接口，禁止在 crate 内直读环境决定平台行为。
- **语言**：注释、文档、提交信息中文，标识符英文（承接全局语言一致性，不再展开）。

##Bad ↔ Good 正反例

- Bad：为过 clippy 加 `#![allow(...)]` 或删测试。Good：修根因；确需豁免时只在 CONSTRAINTS.md 登记并限期。
- Bad：改 `shared-types` 的 DTO 字段不同步 api-client 与测试矩阵。Good：先改契约（CONSTRAINTS 接口节）→ 改类型 → 改消费方 → 跑矩阵测试。
- Bad：在 `crates/service-mesh` 里沉淀底座能力。Good：产品业务层只组合底座接口，底座能力落对应 crate 并补单测；`service-mesh` 是产品层不可删除，替换见 README「如何替换业务层」。

## 任务路由补充

- 改单个 crate 内部逻辑按 standard；改 shared-types/platform trait 或跨 crate 契约按 ultra，走全局技能 `role-coordination` 四角色。
- 计划文档与 README 架构冲突时先改 README 口径再动代码，不许两套并存。
