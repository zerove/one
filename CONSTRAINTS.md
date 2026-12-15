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
| 测试标记数（`#[test]`/`#[tokio::test]`，排除 target） | 529 | 只增不减；删测试须在 PR 说明并由验证者确认覆盖被等价用例替代 |
| ADG findings 基线 | `.adg-baseline/ui-components.json` 现有计数 | 只减不增；error 级永不进基线（机制见 docs/adg-baseline.md） |
| clippy | `-D warnings`（workspace + demo feature） | 零警告；新增 allow 须限期登记（见第 5 节） |
| rust 版本 | toolchain stable，`rust-version = 1.85`（Cargo.toml） | 不得引入高于 1.85 的语言特性 |
| 关键超时 | api-client CONNECT_TIMEOUT=2s（竞速拉开，见提交 14dd375） | 改超时须有竞速/负载测试证据，不许拍脑袋改数 |

覆盖率：本项目 CI 未设行覆盖率阈值（无 cargo-tarpaulin/coverage job），故此处不虚构百分比；以测试标记数、边界矩阵用例数与 ADG 基线作为可验替代。将来引入覆盖率工具时在本节登记工具与阈值后才生效。

## 3. 接口与错误模型契约（设计者与实现者共用）

- REST 错误体：`{"error":{"code","message"}}`，api-server 统一产出，api-client 统一解析；禁止再发明第二种错误体。
- 共享类型唯一来源：`shared-types` 的 DTO 与常量；api-client、app-state、app-shell 只消费不另定义同名 DTO。
- 平台能力：只经 `platform::PlatformHandle` trait 注入（Web localStorage / Desktop 文件 / Mobile 打开链接）；禁止在业务 crate 直接读 `cfg(target_os)` 做行为分支，确需时抽纯函数并补单测（见提交 823fb19 前例）。
- 会话：token 存储键 `app.session`；Session 含 `expires_at`，过期判定在 app-state，禁止各端自判。
- 分层边界：api-client、app-state、shared-types 无 UI；app-shell 只做布局导航通知，不含业务状态；service-mesh 业务只许在 `examples/service-mesh`，删除示例底座必须仍可编译。

## 4. 测试矩阵要求（四角色：设计者列矩阵，实现者照做，验证者核对）

每个新接口或状态机改动至少覆盖三类用例，缺一类验证者驳回：

1. 正常路径：成功响应/状态流转的精确断言（整串或字段全等，禁止只断言非空）；
2. 边界：空值、越界、分页溢出、过期、排序边界（参照 app-state 分页与 shared-types 常量边界用例风格）；
3. 错误路径：死端口归 Transport、损坏数据回退、fail-fast 的精确错误码或错误类型。

新增用例数须与契约所列矩阵一致；矩阵外顺手加的用例不算交付。

## 5. 豁免登记（禁止静默放宽）

当前无豁免。新增豁免时在本节逐条登记：规则名、位置、理由、到期日期、回填任务编号；到期未处理即视为门禁失败。

## 6. 跨平台完成定义

- desktop-app：windows-latest、macos-latest 的 `cargo check -p desktop-app --all-targets`（CI 有位）；
- mobile-app：`cargo check -p mobile-app --target aarch64-linux-android --all-targets`；
- web：`dx build --release --platform web` 且 `public/app.css` 非空。
仅 Linux 本地绿不等于完成，验证者须贴三平台证据或声明未跑并标注风险。
