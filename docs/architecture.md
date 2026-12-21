# Architecture

> 本仓库采用 **Rust 分层后端（Axum + SQLite）+ Dioxus 多端客户端（Web/Desktop/Mobile）**。前后端通过 `shared-types` 契约与 REST API 通信（`api-client`）；不使用 Dioxus Fullstack/`#[server]` 同构调用链。

```text
apps/web-client -> crates/service-mesh (+ platform)
apps/desktop-app -> crates/service-mesh (+ platform)
apps/mobile-app -> crates/service-mesh (+ platform)

# The three apps are thin shells: each only installs a PlatformHandle
# (detect / desktop / mobile) and launches service-mesh's Root/App.
# All product business (Route enum, App component, pages) lives in service-mesh.

crates/service-mesh (crate `service-mesh`, publish=false)
  -> shared-types, api-client, app-state, app-shell, platform, ui-components
     (no storage-db / core-engine: business state goes over HTTP via
      api-client, or uses built-in demo data under the `demo` feature)

api-client -> shared-types
app-state -> api-client
app-shell -> dioxus + ui-components + shared-types
platform -> wasm32/native + serde_json + thiserror + shared-types

crates/api-server -> core-engine -> storage-db -> shared-types
crates/server (bin) -> api-server + core-engine（读 DATABASE_PATH/BIND_ADDR/AUTH_ENABLED/SEED_ADMIN_* 并启动）
crates/cli (one-cli, bin) -> api-client + shared-types（脚手架本地命令 + login/logout/me/users/services/tickets/resources/sync 后端命令组）
```

## Boundaries

- `shared-types`: contract only. No UI or runtime dependencies.
- `api-client`: pure Rust HTTP client. Used by `app-state` and Service Mesh pages. Bearer `token`, `is_unauthorized`, auth + user endpoints.
- `app-state`: pagination state machine + auth session. Owns `LoadState`, page math, `ListState<T>`, `Session`/`SessionState`, `LoginClient`, `sign_in`, and returns plain values.
- `app-shell`: Dioxus-only generic layout. It does not know the Service Mesh domain. Provides `Shell`/`Notice`/`Empty`, `FormShell`, `LoginScreen` layout markup. (`AppNav` and `Pager` are local to `crates/service-mesh/src/lib.rs`, not app-shell; there is no `Table` component in app-shell.) Actual Cargo.toml `dioxus` + `ui-components` + `shared-types`; `RoleBadge` is `ui-components` (re-exported by app-shell), `app-shell::Notice` is separate. 共享样式由 `service-mesh::App` 根部注入 `ui_components::ONE_CSS`；`app-shell` 不再注入样式，`BASE_CSS` 仅作为测试期过渡常量保留（待清理）。
- `platform`: platform capability abstraction used by apps via `PlatformHandle`. Actual `serde_json` + `thiserror` + `shared-types` + wasm. `get_item`/`set_item`/`remove_item` + session helpers (`SESSION_STORAGE_KEY`, `remember_session`/`recall_session`/`forget_session`). `open_url` accepts only http/https, Web opens with `noopener,noreferrer`, Native writes state atomically (`0600` file / `0700` dir on Unix) and exposes failures via `NativePlatform::last_persist_error()`; Mobile has no dedicated sandbox path (falls back to memory) and `open_url` returns `Unsupported`.
- `crates/service-mesh` (crate `service-mesh`): the shared product business layer for all three apps (`web-client`/`desktop-app`/`mobile-app` each depend on it). It holds the `Route` enum and `App` component (`crates/service-mesh/src/lib.rs`) plus the page modules (`services`/`tickets`/`auth`/`playground`, etc.). It is not a removable/example-only slice: removing it would remove the product UI of all three apps. It lives under `crates/` as the product layer alongside the 11 base crates (base crates are the ones with no product business; `service-mesh` only composes base interfaces).
- `server`: binary entrypoint. Reads env (`DATABASE_PATH`/`BIND_ADDR`/`AUTH_ENABLED`/`TRUSTED_PROXIES`/`SEED_ADMIN_USERNAME`/`SEED_ADMIN_PASSWORD`), purges expired tokens at startup, seeds admin (PBKDF2 outside the engine lock / on blocking pool), starts `api-server`. Serves with `into_make_service_with_connect_info::<SocketAddr>()` so login rate limiting can key on the peer IP; forwarded headers are trusted only from `TRUSTED_PROXIES`.
- `cli` (`one`): scaffold (`new`/`add`/`dev`/`build`) plus backend command group (`login`/`logout`/`me`/`users`/`services`/`tickets`/`resources`/`sync`) via `api-client`. CLI token is stored separately from the frontend: `~/.config/one/token` (XDG_CONFIG_HOME first; Windows `%APPDATA%\one\token`), atomically written with mode `0600` (dir `0700` on Unix); `ONE_TOKEN` overrides the file. Passwords arrive via `--password`/`ONE_PASSWORD` and are never written to disk.

## Styling (shared Tailwind)

- 共享样式输入：`crates/ui-components/styles/one.css`（Tailwind 指令 + daisyUI 主题变量 + 后续 `@layer` 规则）。
- 共享编译产物：`crates/ui-components/assets/one.css`（入库，minified）。由 `apps/web-client` 的 Tailwind 工具链生成：`cd apps/web-client && npm run build:css`；新鲜度校验：`npm run check:css`。
- 三端加载：`ui-components` 导出 `ONE_CSS`（`include_str!` 入库产物），`service-mesh::App` 根部渲染一次 `<style>`，Web/Desktop/Mobile 共用同一份 CSS。`apps/web-client/index.html` 不再链接 `public/app.css`。
- 过渡期：`app-shell::BASE_CSS` 仅作为 `#[cfg(test)]` 常量保留（历史规则文本断言）；**不得在 `BASE_CSS` 新增规则**，也不得恢复注入。新增/迁移样式写入共享 Tailwind 输入并重新生成产物。
- Tailwind 配置/依赖暂时宿主在 `apps/web-client`（`tailwind.config.js`、`package.json`）；`content` 扫描 `crates/**/*.rs` 与 `apps/**/*.rs`，组件 class 必须使用完整静态字面量。

## How to add a page

1. Add a route variant and route component in `crates/service-mesh/src/lib.rs`.
2. Put the page in `services.rs`, `tickets.rs` or a new module.
3. Return a `Shell` with `AppNav` and use `ListState` + `load_*` for data.
4. Add styles in `crates/ui-components/styles/one.css` (shared Tailwind input) if needed, then regenerate `crates/ui-components/assets/one.css`; do not add new rules to `app-shell::BASE_CSS` (test-only legacy).

Example: the services page lives in `crates/service-mesh/src/services.rs` (registered in `crates/service-mesh/src/lib.rs`).

## How to add an API method

1. Add method to `api-client/src/lib.rs`.
2. Expose it through `HttpApiClient`.
3. Use it in `app-state` loader or a Service Mesh page.
4. Update `docs/service-mesh.md` and API tests.

Example: existing service endpoints are implemented in `crates/api-client/src/lib.rs` (`HttpApiClient`).

## How to add a platform capability

1. Add trait method to `platform/src/lib.rs`.
2. Implement `WebPlatform` for wasm32 and `NativePlatform` for native.
3. Implement `PlatformHandle` delegation.
4. Call it from `service-mesh` through `use_context::<PlatformHandle>()`.

Example: storage/session helpers such as `get_item`/`set_item`/`remember_session` are defined in `crates/platform/src/lib.rs`.

## How to replace storage

Storage lives in `crates/storage-db`. Change `Database` internals; keep `storage-db::Database` API stable for `core-engine`.
