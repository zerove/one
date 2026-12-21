# Rust 高性能全栈跨平台基础框架（含 Service Mesh 产品业务层）

一套用于快速开发全栈跨平台不同类型应用的高性能、低资源占用、极致使用体验的基础框架，其中 `crates/service-mesh`（crate `service-mesh`，位于 `crates/` 产品层）是三端共享的产品业务层，不可删除。架构口径以 [`docs/architecture.md`](docs/architecture.md) 为唯一事实来源。

> 架构说明：本仓库采用 **Rust 分层后端（Axum + SQLite）+ Dioxus 多端客户端（Web/Desktop/Mobile）**。前后端通过 `shared-types` 契约与 REST API（`api-client`）通信；不是 Dioxus Fullstack / `#[server]` 同构模式。

## 架构

```text
apps/web-client    -> service-mesh (+ platform)
apps/desktop-app   -> service-mesh (+ platform)
apps/mobile-app    -> service-mesh (+ platform)

# 三端是薄壳：只注入 PlatformHandle 并启动 service-mesh 的 Root/App，
# 全部产品业务（Route、App、页面）都在 service-mesh 中，见 docs/architecture.md。

service-mesh
  -> app-shell, app-state, api-client, ui-components

api-client -> shared-types
app-state  -> api-client
app-shell  -> dioxus + ui-components + shared-types
platform   -> wasm32 / native + serde_json + thiserror + shared-types

server     -> api-server + core-engine
api-server -> core-engine -> storage-db -> shared-types
```

```text
apps/*/src/main.rs          由平台注入 PlatformHandle，启动 service_mesh::App
crates/service-mesh       产品业务层（与 11 个底座 crate 并列，见下方项目结构）：Router、登录、服务页、工单页、Mock 数据（三端唯一产品业务层，不可删除）
crates/api-client           纯 Rust HTTP 客户端，支持 Web/native 运行时配置
crates/app-state            分页状态机 + 认证会话（Session/LoginClient），负责统一的 Loaded/Failed 语义
crates/app-shell            Dioxus 通用布局：Shell/Notice/Empty、FormShell/LoginScreen（`ui-components` + `shared-types`；`RoleBadge` 由 `ui-components` 再导出；`Table` 在 `ui-components`、本地 `Pager`/`AppNav` 在 `service-mesh`，均不在 app-shell）
crates/platform             平台能力抽象：Web localStorage / Desktop 文件存储（原子写 0600、目录 0700）/ Mobile 内存回退（open_url 返回 Unsupported）；会话 token 存储 app.session
crates/api-server           Axum API，错误统一为 {"error":{"code","message"}}
crates/core-engine          业务校验与状态流转
crates/storage-db           SQLite 持久化、迁移
```

分层边界：

- `api-client`、`app-state`、`shared-types` 是无 UI 的基础层；`app-shell` 只负责通用布局；实际 `dioxus` + `ui-components` + `shared-types`；`RoleBadge` 在 `ui-components`；`app-shell::Notice` 独立于 `ui-components::Notice`。
- Service Mesh 业务（`service-mesh` crate）是三端共享的产品业务层，位于 `crates/service-mesh`，不可直接删除；删除它将同时移除三端产品 UI。完整分层与依赖以 [`docs/architecture.md`](docs/architecture.md) 为准。
- 平台能力通过 `platform::PlatformHandle` 注入到应用，产品业务层只消费接口。

## 快速开始

```bash
# 1. 编译并启动后端（默认 127.0.0.1:3000）
#    认证默认开启；可用 AUTH_ENABLED=0 关闭，或 SEED_ADMIN_USERNAME/SEED_ADMIN_PASSWORD 植入 admin
justrust run -p server

# 2. 启动 Web 端（新终端）
cd apps/web-client
dx serve --platform web

# 3. 启动桌面端（新终端）
justrust run -p desktop-app
```

### 环境要求

| 依赖 | 版本 |
|---|---|
| Rust | 1.85+（已加 `rust-toolchain.toml`） |
| Dioxus CLI (`dx`) | 0.7.10 |
| wasm 目标 | `wasm32-unknown-unknown` |

### Linux 系统库

Fedora：

```bash
sudo dnf install gtk3-devel webkit2gtk4.1-devel libxdo-devel openssl-devel pkg-config
```

Ubuntu / Debian：

```bash
sudo apt-get install pkg-config libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev
```

### Web 样式（Tailwind）

三端共享样式产物已入库：`crates/ui-components/assets/one.css`（由 `crates/ui-components/styles/one.css` 编译）。正常 `dx serve/build` 与桌面/移动端构建不依赖 Node；仅在修改共享样式输入或组件 class 后需要重新生成：

```bash
cd apps/web-client
npm ci            # 首次
npm run build:css
npm run check:css # 校验产物与输入一致（CI 同款检查）
```

## 演示

Mock 数据默认关闭。需要离线演示时显式启用：

```bash
# Web
cd apps/web-client
dx serve --platform web --features demo

# 桌面端
justrust run -p desktop-app --features demo
```

只有连接失败、超时这类传输错误才会回退到 Mock 数据；HTTP 错误和 JSON 解析错误仍会显示为错误。`api-client` 将超时单独分类为 `ApiError::Timeout`（其余请求默认 5s，`login`/`me` 放宽到 30s 以容纳高负载下的 PBKDF2 校验），连接失败归 `Transport`；状态码错误优先按错误信封 `{error:{code,message}}` 解析，无信封时按状态码回退默认 code。

### Web E2E

```bash
# 本地构建 + 浏览器端到端验证
./scripts/e2e.sh
```

E2E 会启动 release 后端（`127.0.0.1:3000`）和静态 Web 服务（`127.0.0.1:9099`，SPA `/login` fallback）；`scripts/e2e.sh` 导出 `AUTH_ENABLED=0` + `SEED_ADMIN_USERNAME=admin` + `SEED_ADMIN_PASSWORD=admin-password`，除主规格外还运行 8 个 `stitch-*.spec.ts` 补充规格。真实鉴权浏览器 E2E 由 `scripts/e2e-auth.sh` 单独运行（`AUTH_ENABLED=1`，后端 `3100`、前端 `9110`，`production-auth.spec.ts`），CI `e2e` job 两者都会跑。

#### 手工复用路径（webServer 自启卡住时）

`playwright.config.ts` 两个 `webServer` 首次健康检查无 socket 超时，本机网络栈对已关闭回环端口的 SYN 可能静默丢弃，导致只打出第一行 `pw:webserver HTTP GET` 后挂起（可用 `DEBUG=pw:webserver` 确认）。绕过办法是手动起服务再令 Playwright 复用：

```bash
cd e2e
CORS_ORIGINS=http://127.0.0.1:9099 DATABASE_PATH=e2e-services.db BIND_ADDR=127.0.0.1:3000 AUTH_ENABLED=0 SEED_ADMIN_USERNAME=admin SEED_ADMIN_PASSWORD=admin-password ../target/release/server &
python3 -u spa_server.py 9099 ../target/dx/web-client/release/web/public &
curl --noproxy '*' http://127.0.0.1:3000/health   # 应返回 {"status":"ok"}
E2E_REUSE_SERVER=1 npx playwright test stitch-pages.spec.ts
```

注意：固定端口 `3000/9099` 不要并发跑两套 E2E（默认 `reuseExistingServer:false` 会快速报端口占用，误设复用则会连到对方的旧服务）；跑完手动清理后台进程。

## CLI 客户端（`one`）

`crates/cli` 提供 `one` 命令：本地脚手架子命令经 `api` 模块接真实后端，与 Web/桌面共用 `api-client`。

后端命令组（全局旗标 `--api-base <url>` / `--json` 放在子命令之前）：

```bash
one login <username> [--password <pw>]   # 登录；密码也可经 ONE_PASSWORD 传入
one logout                             # 登出并删除本地 token
one me                                 # 查看当前用户
one users|services|tickets|resources ...  # 用户/服务/工单/资源管理
one sync <instances>                   # 工作区同步计数（POST /api/workspace/sync）
```

凭据存储与前端相互独立：`login` 成功后 token 以原子写（同目录临时文件 + rename）写入 `~/.config/one/token`（XDG_CONFIG_HOME 优先；Windows 为 `%APPDATA%\one\token`），文件权限 `0600`、Unix 目录 `0700`，写失败会报错且不留下半写文件；明文密码永不写盘，`ONE_TOKEN` 环境变量可覆盖文件 token。前端（service-mesh）则经 `platform` 将 token 存入 `app.session`。

本地命令：`one new`（见下）、`one add <primitive>`、`one dev`/`one build`（转发 cargo）、`one help`。完整用法见 `one help`。

## 用 `one new` 创建项目

```bash
one new <crate-name> [--platform desktop,mobile,web] [--db sqlite|postgres|none] [--client-only] [--template <name>]
```

`one new` 会生成独立项目脚手架（与本仓库的分层架构不同，可按需选择模板）。默认 `--template fullstack` + `--db sqlite`：非 `--client-only` 且 `--db sqlite` 时生成带 Axum + SQLite 后端的模板；`--db postgres` 目前仅提示、尚未自动生成服务端；`--db none` 或 `--client-only` 生成纯前端。模板可选 `fullstack|basic|desktop|mobile|web|commerce|ai-knowledge|saas-console|iot-monitor`。生成物包含 `[package.metadata.one]` 配置块。

> 注：这里的 `fullstack` 是 CLI 模板名称（“前端 + 后端”脚手架），不等同于本仓库采用的 Dioxus Fullstack/`#[server]` 同构架构。

## 运行时 API 配置

Web 没有运行期环境变量，请编辑 `apps/web-client/index.html`：

```js
window.__APP_CONFIG__ = { apiBaseUrl: "http://127.0.0.1:3000" };
```

这是部署时可直接修改的入口。

Native 应用使用：

```bash
API_BASE_URL=http://127.0.0.1:3000 justrust run -p desktop-app
```

桌面端存储能力默认经 `platform::NativePlatform` 原子落盘（macOS/Linux，文件 `0600`、目录 `0700`，失败原因经 `last_persist_error()` 可观测并输出到 stderr），Web 用 localStorage；移动端无专用沙箱路径时退回内存，当前主要用于入口/编译验证，`open_url` 在移动端返回 `Unsupported`。

## API

详细业务 API、工单状态流转和参数上限见：

- [`docs/service-mesh.md`](docs/service-mesh.md)
- [`docs/production-auth.md`](docs/production-auth.md)
- [`docs/operations.md`](docs/operations.md)
- [`docs/contract-matrix.md`](docs/contract-matrix.md)

### 认证与授权

- 服务端环境变量 `AUTH_ENABLED`：**未设置或非 `0` 时鉴权开启**；`AUTH_ENABLED=0` 时全部放行（E2E 用此保留匿名写入）。
- `POST /api/auth/login` -> `200 LoginResponse`；失败 `401 unauthorized`；**不随 `AUTH_ENABLED=0` 关闭**。
- `POST /api/auth/logout` -> `204`（已认证；豁免 `can_write`）；`GET /api/auth/me` -> `200 User`。
- `AUTH_ENABLED=0` 时 `GET /api/auth/me` 无/无效 token 返回匿名用户；非 `0` 时要求有效 `Authorization: Bearer <token>`。
- 鉴权开启时：`/health` + `POST /api/auth/login` 免鉴权；其余需 Bearer；写操作需 `can_write`；`/api/users` 需 admin `can_manage_users`。
- 用户管理（admin）：`GET /api/users` / `POST /api/users`（`201`）/ `DELETE /api/users/{id}`（`204`，禁止删除最后一个 admin）。
- 种子管理员：`SEED_ADMIN_USERNAME` + `SEED_ADMIN_PASSWORD`，启动 `seed_admin`（幂等；仅两者非空时尝试）；启动时还会回收已过期 token。PBKDF2 计算在引擎锁外 `spawn_blocking` 执行。
- 前端 `crates/service-mesh`：`Route::Login` + `LoginForm`；token 存 `platform` `app.session`；启动 `me()` 恢复；`401` 自动登出；`demo` 用 `admin/admin-demo-pass` 跳过网络。
- 角色 `viewer`/`operator`/`admin`；密码 `pbkdf2-sha256$600000$salt_hex$hash_hex`（接受区间 `1_000..=2_000_000`，旧 `120_000` 等低迭代哈希登录成功后自动 rehash）；token TTL `SESSION_TTL_SECONDS`（8h）。
- 登录失败限流按 `来源 IP + 用户名`（5 分钟 10 次，活跃 key 硬上限 1024）；`TRUSTED_PROXIES`（逗号分隔 IP）声明可信反向代理，只有直连对端命中时才采信 `X-Forwarded-For`/`X-Real-IP`，默认不信任任何转发头。
- 详见 [`docs/service-mesh.md`](docs/service-mesh.md#认证与用户管理)。

所有错误统一为：

```json
{
  "error": {
    "code": "invalid_query",
    "message": "Failed to deserialize query string: limit: invalid digit found in string"
  }
}
```

常见 `code`：

| `code` | HTTP | 说明 |
|---|---|---|
| `invalid_query` | 400 | 查询参数无法解析 |
| `invalid_json` | 400 | 请求体不是合法 JSON |
| `unsupported_media_type` | 415 | 缺少或错误的 `Content-Type` |
| `validation_error` | 400 | 业务字段校验失败 |
| `invalid_ticket_status` | 400 | 未知的工单状态 |
| `not_found` | 404 | 资源或路由不存在 |
| `unauthorized` | 401 | 缺失/无效 Bearer token；登录失败 |
| `forbidden` | 403 | 已认证但角色不足 |
| `method_not_allowed` | 405 | 路由存在但不支持该 HTTP 方法 |
| `conflict` | 409 | 非法的工单状态流转；重复用户名；删除最后一个 admin |
| `internal_error` | 500 | 未预期的服务端错误 |

## 验证

```bash
./scripts/test.sh       # 本地全量门禁：fmt 检查 + clippy(-D warnings) + workspace 测试 + demo feature 检查
./scripts/supply-chain.sh --offline  # 离线供应链结构检查（锁文件/deny 豁免/workflow 固定）
./scripts/supply-chain.sh            # 离线结构检查 + cargo-deny/cargo-audit
./scripts/e2e.sh        # release server + Web E2E（AUTH_ENABLED=0，含 stitch 补充规格）
./scripts/e2e-auth.sh   # 真实鉴权浏览器 E2E（AUTH_ENABLED=1）
./scripts/build.sh      # server + desktop + web
./validate_build.sh     # test + build
```

完成口径分三级，细节以 `CONSTRAINTS.md` 第 1 节为准：开发迭代用串行窄验证 `justrust check/test -p <crate>`（不算完成）；宣称完成前须本地 `scripts/test.sh` 全绿；跨平台 check、web 发布构建、cargo-deny、ADG、E2E 以推送后远端 CI 在该提交上全绿为最终验收。本机负载极高跑不完全量时以远端 CI 全绿验收并如实说明本地未完整跑完的原因，不得以窄验证冒充全量。

注：`.plan/` 被 `.gitignore` 排除、不入库，仅作本地只读开发契约参考。

## 支持矩阵

| 平台 | 编译/测试 | 状态 |
|---|---|---|
| Web | `dx build --release --platform web`, CI, E2E | 完整支持 |
| Linux Desktop | `justrust build -p desktop-app --release`, CI | 完整支持 |
| Windows/macOS Desktop | CI `desktop-cross-platform` job 编译检查（windows-latest/macos-latest 上 `cargo check -p desktop-app --all-targets --locked`） | 仅编译检查，未在本地验证、未验证真机运行 |
| Android | CI `mobile-check` job 用 NDK 对 `aarch64-linux-android` 做 `cargo check -p mobile-app --target aarch64-linux-android --all-targets --locked`；CI `mobile-android-apk` job 用 dx 0.7.10（`dx build --release --platform android`）构建并上传 APK artifact | 编译检查；CI 已产出 APK artifact 并首跑通过，未验证真机安装运行 |
| iOS | CI `mobile-ios-check` job（macos-latest，`cargo check -p mobile-app --target aarch64-apple-ios --all-targets --locked`，阻塞门禁，无 `continue-on-error`） | CI 编译检查通过（macos runner 上 cargo check 真实执行通过）；未经真机验证，仅入口最低可引用 |

## 当前限制

- 认证默认开启；`AUTH_ENABLED=1`/非 `0` 要求 Bearer + RBAC；`AUTH_ENABLED=0` 时放行。`SEED_ADMIN_*` 可植入 admin。Mock 默认关闭；`demo` 显式；**E2E `AUTH_ENABLED=0`**；本地可 `AUTH_ENABLED=1` smoke；生产 `AUTH_ENABLED=1`。
- E2E 覆盖 Web（`scripts/e2e.sh` 含 `stitch-*.spec.ts` 与 `scripts/e2e-auth.sh` 真实鉴权），桌面/移动入口由 `justrust check` 保证。

## 如何替换业务层并开始自定义开发

`crates/service-mesh`（crate `service-mesh`）是三端（web/desktop/mobile）唯一的产品业务层，不可直接删除：三端的 `Cargo.toml` 都依赖它，直接删目录只会断裂三端，不会得到可运行底座。口径以 [`docs/architecture.md`](docs/architecture.md) 为准。

若要换成自己的业务，按“替换业务层”而非“删除示例”推进：

1. 在 `crates/service-mesh` 的位置新建或替换业务 crate（保持 crate 名、根组件入口与 `Root`/`App` 契约不变），或另建业务 crate 后同步修改三端 `apps/*/Cargo.toml` 依赖、根 `Cargo.toml` workspace members、`scripts/test.sh` 及 CI/dx 配置。
2. 复用底座接口：业务状态经 `api-client` 走 HTTP（或 `demo` feature 下用内置演示数据），不要把业务耦合进 `crates/*` 底座 crate；领域校验与持久化落在后端链 `server -> api-server -> core-engine -> storage-db -> shared-types`。
3. 按 [`docs/architecture.md`](docs/architecture.md) 的「How to add a page」在业务层内增加 Route 与页面模块。
4. 替换完成后删除旧业务代码前先保证三端可编译并通过 `bash scripts/test.sh`；`scripts/clean-example.sh` 是带守卫的历史脚本，默认拒绝执行，不再承诺删了能跑，不要用它一键净化。

## 项目结构

```text
apps/
  web-client/       WASM 入口
  desktop-app/      桌面入口
  mobile-app/       移动入口（当前主要验证入口）
crates/
  api-client/       纯 Rust HTTP 客户端
  api-server/       Axum API 服务端
  app-state/        分页状态与加载状态
  app-shell/        Dioxus 通用布局：Shell/Notice/Empty、FormShell/LoginScreen
  cli/              `one` 命令行（脚手架 + 后端命令组）
  core-engine/      业务校验与状态流转
  platform/         Web/Native 平台能力
  server/           服务端启动入口（bin）
  shared-types/     跨端契约类型
  storage-db/       SQLite 持久化
  ui-components/    展示组件
  service-mesh/     产品层：三端共享产品业务（crate `service-mesh`，三端共用，不可删除，见 docs/architecture.md；与上方 11 个底座 crate 并列）
scripts/
  test.sh
  e2e.sh
  e2e-auth.sh
  supply-chain.sh
  build.sh
  adg-check.sh
  adg_baseline.py
  clean-example.sh
  audit-footprint.sh
.github/workflows/
  ci.yml
  adg.yml
```

## 许可证

本项目采用 [MIT](LICENSE) 许可证（见根目录 `LICENSE`；根 `Cargo.toml` 的 `[workspace.package] license = "MIT"` 统一声明，全部 15 个 workspace 成员以 `license.workspace = true` 继承）。`deny.toml` 对私有/未发布 crate 设置 licenses.private ignore。
