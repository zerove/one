# Rust 高性能全栈跨平台基础框架（含 Service Mesh 示例）

一套用于快速开发全栈跨平台不同类型应用的高性能、低资源占用、极致使用体验的基础框架，自带可替换的 Service Mesh 示例。

## 架构

```text
apps/web-client    -> service-mesh
apps/desktop-app   -> service-mesh -> platform
apps/mobile-app    -> service-mesh -> platform

service-mesh
  -> app-shell, app-state, api-client, ui-components

api-client -> shared-types
app-state  -> api-client
app-shell  -> dioxus + ui-components + shared-types
platform   -> wasm32 / native + serde_json + thiserror + shared-types
```

```text
apps/*/src/main.rs          由平台注入 PlatformHandle，启动 service_mesh::App
examples/service-mesh       业务示例：Router、登录、服务页、工单页、Mock 数据
crates/api-client           纯 Rust HTTP 客户端，支持 Web/native 运行时配置
crates/app-state            分页状态机 + 认证会话（Session/LoginClient），负责统一的 Loaded/Failed 语义
crates/app-shell            Dioxus 通用布局、导航、通知、FormShell/LoginScreen 和 Table/Pager（`ui-components` + `shared-types`；`RoleBadge` 在 `ui-components`）
crates/platform             平台能力抽象：Web localStorage / Desktop 文件存储 / Mobile 打开链接；会话 token 存储 app.session
crates/api-server           Axum API，错误统一为 {"error":{"code","message"}}
crates/core-engine          业务校验与状态流转
crates/storage-db           SQLite 持久化、迁移
```

分层边界：

- `api-client`、`app-state`、`shared-types` 是无 UI 的基础层；`app-shell` 只负责通用布局；实际 `dioxus` + `ui-components` + `shared-types`；`RoleBadge` 在 `ui-components`；`app-shell::Notice` 独立于 `ui-components::Notice`。
- Service Mesh 业务都在 `examples/service-mesh`，删除它后底座依然完整。
- 平台能力通过 `platform::PlatformHandle` 注入到应用，示例 UI 只消费接口。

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

E2E 会启动 release 后端（`127.0.0.1:3000`）和静态 Web 服务（`127.0.0.1:9099`，SPA `/login` fallback）；`scripts/e2e.sh` 导出 `AUTH_ENABLED=0` + `SEED_ADMIN_USERNAME=admin` + `SEED_ADMIN_PASSWORD=admin-password`。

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

凭据存储与前端相互独立：`login` 成功后 token 写入 `~/.config/one/token`（XDG_CONFIG_HOME 优先，权限 `0600`），明文密码永不写盘；`ONE_TOKEN` 环境变量可覆盖文件 token。前端（service-mesh）则经 `platform` 将 token 存入 `app.session`。

本地命令：`one new`（见下）、`one add <primitive>`、`one dev`/`one build`（转发 cargo）、`one help`。完整用法见 `one help`。

## 用 `one new` 创建项目

```bash
one new <crate-name> [--platform desktop,mobile,web] [--db sqlite|postgres|none] [--client-only] [--template fullstack]
```

默认模式为 `fullstack` 模板 + `sqlite`：非 `--client-only` 且 `--db sqlite` 时生成真实 Axum + SQLite 后端（`server` feature 包含 dioxus server、axum、tokio、rusqlite；fullstack 主体含 NotesPanel 与双入口）。`--db postgres` 目前仅提示、尚未自动生成服务端；`--db none` 或 `--client-only` 生成纯前端。模板可选 `fullstack|basic|desktop|mobile|web|commerce|ai-knowledge|saas-console|iot-monitor`。生成物包含 `[package.metadata.one]` 配置块。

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

桌面/移动的存储能力默认经 `platform::NativePlatform` 落盘文件（macOS/Linux）或 localStorage（Web）；移动端当前主要用于入口/验证。

## API

详细业务 API、工单状态流转和参数上限见：

- [`docs/service-mesh.md`](docs/service-mesh.md)
- [`docs/production-auth.md`](docs/production-auth.md)

### 认证与授权

- 服务端环境变量 `AUTH_ENABLED`：**未设置或非 `0` 时鉴权开启**；`AUTH_ENABLED=0` 时全部放行（E2E 用此保留匿名写入）。
- `POST /api/auth/login` -> `200 LoginResponse`；失败 `401 unauthorized`；**不随 `AUTH_ENABLED=0` 关闭**。
- `POST /api/auth/logout` -> `204`（已认证；豁免 `can_write`）；`GET /api/auth/me` -> `200 User`。
- `AUTH_ENABLED=0` 时 `GET /api/auth/me` 无/无效 token 返回匿名用户；非 `0` 时要求有效 `Authorization: Bearer <token>`。
- 鉴权开启时：`/health` + `POST /api/auth/login` 免鉴权；其余需 Bearer；写操作需 `can_write`；`/api/users` 需 admin `can_manage_users`。
- 用户管理（admin）：`GET /api/users` / `POST /api/users`（`201`）/ `DELETE /api/users/{id}`（`204`，禁止删除最后一个 admin）。
- 种子管理员：`SEED_ADMIN_USERNAME` + `SEED_ADMIN_PASSWORD`，启动 `seed_admin`（幂等；仅两者非空时尝试）。
- 前端 `examples/service-mesh`：`Route::Login` + `LoginForm`；token 存 `platform` `app.session`；启动 `me()` 恢复；`401` 自动登出；`demo` 用 `admin/admin-demo-pass` 跳过网络。
- 角色 `viewer`/`operator`/`admin`；密码 `pbkdf2-sha256$120000$salt_hex$hash_hex`；token TTL `SESSION_TTL_SECONDS`（8h）。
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
./scripts/test.sh       # fmt 检查 + clippy(-D warnings) + workspace 测试 + demo feature 检查
./scripts/e2e.sh        # release server + Web E2E
./scripts/build.sh      # server + desktop + web
./validate_build.sh     # test + build
```

注：`.plan/` 被 `.gitignore` 排除、不入库，仅作本地只读开发契约参考。

## 支持矩阵

| 平台 | 编译/测试 | 状态 |
|---|---|---|
| Web | `dx build --release --platform web`, CI, E2E | 完整支持 |
| Linux Desktop | `justrust build -p desktop-app --release`, CI | 完整支持 |
| Windows/macOS Desktop | `justrust check -p desktop-app --all-targets`, CI | 手动桌面入口，未在本地验证 |
| Android/iOS | `justrust check -p mobile-app`（宿主） | 只有入口，未验证真机构建 |

## 当前限制

- 认证默认开启；`AUTH_ENABLED=1`/非 `0` 要求 Bearer + RBAC；`AUTH_ENABLED=0` 时放行。`SEED_ADMIN_*` 可植入 admin。Mock 默认关闭；`demo` 显式；**E2E `AUTH_ENABLED=0`**；本地可 `AUTH_ENABLED=1` smoke；生产 `AUTH_ENABLED=1`。
- E2E 目前覆盖 Web，桌面/移动入口由 `justrust check` 保证。

## 如何移除示例并开始自定义开发

本框架设计为纯净、高性能的跨平台基础底座。`examples/service-mesh` 仅作为全栈架构参考示例。若需将其移除以开发您自己的应用：

```bash
# 运行一键净化脚本，自动清理示例目录并更新 Cargo.toml
./scripts/clean-example.sh
```

之后，您可以在 `apps/*/src/main.rs` 中接入您自己的业务 UI 和模块。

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
  app-shell/        Dioxus 通用布局、导航、通知、Table/Pager
  cli/              `one` 命令行（脚手架 + 后端命令组）
  core-engine/      业务校验与状态流转
  platform/         Web/Native 平台能力
  server/           服务端启动入口（bin）
  shared-types/     跨端契约类型
  storage-db/       SQLite 持久化
  ui-components/    展示组件
examples/
  service-mesh/     Service Mesh 示例（可删除）
scripts/
  test.sh
  e2e.sh
  build.sh
  adg-check.sh
  adg_baseline.py
  clean-example.sh
  audit-footprint.sh
.github/workflows/
  ci.yml
  adg.yml
```
