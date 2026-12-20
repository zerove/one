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

### 完成验收分三级（缺哪级就停在哪级措辞，不越级宣称）

| 级别 | 证据 | 能宣称什么 |
|---|---|---|
| 1 开发迭代 | 本地窄验证（串行）：`justrust check/test -p <crate>`（改动哪个 crate 跑哪个，不与全量并行抢占，fmt 可单跑 `cargo fmt --all -- --check`） | 只能说「该 crate 窄验证通过」，**不得**说已完成 |
| 2 本地全量 | `bash scripts/test.sh` 全绿（fmt + workspace clippy `-D warnings` + workspace 测试 + service-mesh demo）；改前端另跑 web 构建、改部署链另跑 `scripts/build.sh`/`scripts/e2e.sh`（本地环境具备时） | 可宣称「本地全量通过」，跨平台项仍不算过 |
| 3 远端 CI 最终验收 | 推送后 GitHub Actions 在该提交上全绿：`ci.yml` 的 quality（含 `JUSTRUST=cargo` 重跑 `scripts/test.sh` + server release 构建）、supply-chain（`scripts/supply-chain.sh --offline` 结构门禁 + `cargo-deny`）、web（共享 Tailwind 产物 `crates/ui-components/assets/one.css` 新鲜且非空 + `dx build --release --platform web`）、desktop、desktop-cross-platform（windows/macos `cargo check -p desktop-app --all-targets`）、mobile-check（`aarch64-linux-android` check）、mobile-android-apk、mobile-ios-check（`aarch64-apple-ios` check，阻塞门禁，无 `continue-on-error`）、build、e2e（`scripts/e2e.sh` 含 stitch 补充规格 + `scripts/e2e-auth.sh` 真实鉴权 E2E），及 `adg.yml` 基线检查 | 全部绿才算完成；任一 job 红即未完成，本地绿不能抵消 |

口径要点：

- 本地跑不到的项（windows/macos/Android check、dx 发布构建、cargo-deny、ADG 基线、release 产物与浏览器 E2E）以远端 CI 为唯一验收，不要求开发者在本地复刻全套 CI 环境；但必须等 CI 绿后才能宣称完成，CI 未出结果时只能报「待远端验收」。
- 本地负载例外（只补第 2 级证据缺口，不放宽任何数字）：本机负载极高、全量门禁本地跑不完（如 exit 143 外力终止、构建进程被饿死）时，先按第 1 级串行窄验证（`JUSTRUST_TEST_PARALLEL=0` 串行跑 `-p <crate>`）维持快速反馈，并核查进程树确认是否被外力终止，不得把被终止误报为测试失败或通过；待推送后以远端 CI 在该提交上全绿为验收依据，报告中如实说明本地未完整跑完的原因与已跑到的阶段。禁止用窄验证代替第 2 级宣称完成，禁止以此为由跳步、放宽 `-D warnings` 或删改测试。
- CI 失败先分流：本地可复现的（fmt/clippy/测试）修完重跑 `scripts/test.sh` 再推；只在 CI 环境出现的（工具链目标、系统依赖、产物路径、平台差异）按 job 日志定位，禁止改阈值、跳 job 或把检查挪回本地口径凑绿。
- 例外与豁免仍按第 5 节登记；任何一级证据都不能用「已跑过别的提交」代替本次提交的证据。

## 2. 数值门禁（当前基线，2026-12-18 复核）

| 项 | 当前值 | 守则 |
|---|---|---|
| 测试标记数（`#[test]`/`#[tokio::test]`，排除 target） | 549（复核命令：`rg -g '*.rs' --glob '!target/**' '#\[test\]|#\[tokio::test\]' crates apps \| wc -l`） | 只增不减；删测试须在 PR 说明并由验证者确认覆盖被等价用例替代 |
| ADG findings 基线 | `.adg-baseline/ui-components.json` 现有计数 | 只减不增；error 级永不进基线（机制见 docs/adg-baseline.md） |
| clippy | `-D warnings`（workspace + demo feature） | 零警告；新增 allow 须限期登记（见第 5 节） |
| rust 版本 | toolchain 钉版 1.100.1，`rust-version = 1.85`（Cargo.toml） | 不得引入高于 1.85 的语言特性 |
| 密码哈希 | `PBKDF2_ITERATIONS = 600_000`；接受区间 `1_000..=2_000_000`；旧低迭代编码登录成功后 rehash 到 600_000 | 不得降低生产迭代数或放宽区间；拒绝越界编码防 CPU DoS |
| 登录限流 | 每 `来源 IP + 用户名` 5 分钟 10 次失败；活跃 key 硬上限 `1024` | 不得去掉硬上限或把限流判定挪到 PBKDF2 之后；转发头只在直连对端属于 `TRUSTED_PROXIES` 时采信 |
| 凭据落盘 | CLI token 文件 `0600`、目录 `0700`、临时文件 + rename 原子写；平台状态文件 `0600`、目录 `0700`、原子写 | 不得回退为直接 `fs::write` 或忽略权限/写失败 |
| 关键超时 | api-client CONNECT_TIMEOUT=2s（竞速拉开，见提交 14dd375） | 改超时须有竞速/负载测试证据，不许拍脑袋改数 |

覆盖率：本项目 CI 未设行覆盖率阈值（无 cargo-tarpaulin/coverage job），故此处不虚构百分比；以测试标记数、边界矩阵用例数与 ADG 基线作为可验替代。将来引入覆盖率工具时在本节登记工具与阈值后才生效。

## 3. 接口与错误模型契约（设计者与实现者共用）

- REST 错误体：`{"error":{"code","message"}}`，api-server 统一产出，api-client 统一解析；禁止再发明第二种错误体。
- 共享类型唯一来源：`shared-types` 的 DTO 与常量；api-client、app-state、app-shell 只消费不另定义同名 DTO。
- 平台能力：只经 `platform::PlatformHandle` trait 注入（Web localStorage；Desktop 状态文件原子写 0600/目录 0700；Mobile 存储无沙箱路径时退回内存，`open_url` 返回 `Unsupported`）；Web `open_url` 仅允许 http/https 且带 `noopener,noreferrer`，Windows 打开器不走 `cmd.exe`；禁止在业务 crate 直接读 `cfg(target_os)` 做行为分支，确需时抽纯函数并补单测（见提交 823fb19 前例）。
- 会话：token 存储键 `app.session`；Session 含 `expires_at`，过期判定在 app-state，禁止各端自判。
- 认证边界：`AuthConfig.trusted_proxies` 默认空（env `TRUSTED_PROXIES` 逗号分隔 IP）；无 `ConnectInfo` 或直连对端不可信时不采信 `X-Forwarded-For`/`X-Real-IP`。登录/创建用户/seed 的 PBKDF2 计算必须在引擎全局锁外以 `spawn_blocking` 执行；认证中间件只查一次 token 并向 `me`/`logout` 注入复用结果。
- 分层边界：api-client、app-state、shared-types 无 UI；app-shell 只做布局导航通知，不含业务状态；service-mesh 是三端共享的产品业务层（位于 `crates/service-mesh` 产品层），不可删除，替换见 README「如何替换业务层」；分层以 docs/architecture.md 为唯一事实来源。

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

当前 `deny.toml` 只登记上述 3 条 unmaintained；`cargo audit` 另报告的 2 条 unsound（`RUSTSEC-2024-0429` glib、`RUSTSEC-2026-0097` rand）**未**进入 ignore。需在具备 advisory-db 的环境用 `cargo deny check` / `cargo audit` 核实；若 CI 因它们失败，按上游升级处理，确需豁免时先在本节登记再改 `deny.toml`。

## 6. 供应链门禁（cargo-deny + workflow 结构）

- 唯一入口：`bash scripts/supply-chain.sh`（本地与 CI 同口径）；CI 是 ci.yml 的 `supply-chain` job（先跑 `bash scripts/supply-chain.sh --offline` 做离线结构检查，再由 EmbarkStudios/cargo-deny-action 跑依赖策略）；离线模式 `--offline`/`SUPPLY_CHAIN_OFFLINE=1` 只跳需要 advisory-db/网络的 cargo-deny/audit。
- 策略：根目录 `deny.toml` 管 licenses/bans/advisories/sources 四面；`licenses.exceptions` 须为空，`advisories.ignore` 只许带 `id`+`reason` 的逐条豁免且须在本文件第 5 节登记。
- 锁文件 `Cargo.lock`、`apps/web-client/package-lock.json`、`e2e/package-lock.json` 必须入库；Cargo.lock 的 registry 包必须带 checksum 且不许出现 git/路径来源依赖（脚本兜底检查）。
- workflow：顶层 `permissions: contents: read`；第一方 actions（actions/*）固定 `@vN` 大版本，第三方 actions 固定完整 commit SHA，第三方仓库 checkout（ADG `zerove/ai_developer_growth`）固定完整 commit SHA；步骤内 curl 直下工件必须同一步骤带 `sha256sum -c`/`sha1sum -c` 校验（如 dx 0.7.10、Android NDK r27）。
- 构建脚本与 CI cargo 命令统一带 `--locked`，与入库 `Cargo.lock` 对齐。

## 7. 跨平台完成定义

- desktop-app：windows-latest、macos-latest 的 `cargo check -p desktop-app --all-targets --locked`（CI 有位）；
- mobile-app：`cargo check -p mobile-app --target aarch64-linux-android --all-targets --locked`（Android）与 `cargo check -p mobile-app --target aarch64-apple-ios --all-targets --locked`（iOS，均为阻塞门禁，不再 `continue-on-error`）；Android APK 由 `mobile-android-apk` job 产出 artifact；
- web：共享 Tailwind 产物 `crates/ui-components/assets/one.css` 新鲜且非空，并通过 `dx build --release --platform web`；
- E2E：`scripts/e2e.sh`（含 `stitch-*.spec.ts` 补充规格）与 `scripts/e2e-auth.sh`（`AUTH_ENABLED=1` 真实鉴权浏览器 E2E = `production-auth.spec.ts`）均在 CI `e2e` job 内。
仅 Linux 本地绿不等于完成：第 1、2 级证据对这三项不成立，必须有第 3 级远端 CI 对应 job 在本次提交上为绿（或本人跑通等价命令并贴输出后由验证者认账）；未跑真机运行的只称「编译检查通过」。（CI job 清单见第 1 节第 3 级表。）
