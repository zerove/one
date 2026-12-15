# Architecture

```text
apps/web-client -> examples/service-mesh (+ platform)
apps/desktop-app -> examples/service-mesh (+ platform)
apps/mobile-app -> examples/service-mesh (+ platform)

# The three apps are thin shells: each only installs a PlatformHandle
# (detect / desktop / mobile) and launches service-mesh's Root/App.
# All product business (Route enum, App component, pages) lives in service-mesh.

examples/service-mesh (crate `service-mesh`, publish=false)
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
- `app-shell`: Dioxus-only generic layout. It does not know the Service Mesh domain. Provides `Shell`/`Notice`/`Empty`, `FormShell`, `LoginScreen`, CSS. (`AppNav` and `Pager` are local to `examples/service-mesh/src/lib.rs`, not app-shell; there is no `Table` component in app-shell.) Actual Cargo.toml `dioxus` + `ui-components` + `shared-types`; `RoleBadge` is `ui-components` (re-exported by app-shell), `app-shell::Notice` is separate.
- `platform`: platform capability abstraction used by apps via `PlatformHandle`. Actual `serde_json` + `thiserror` + `shared-types` + wasm. `get_item`/`set_item`/`remove_item` + session helpers (`SESSION_STORAGE_KEY`, `remember_session`/`recall_session`/`forget_session`).
- `examples/service-mesh` (crate `service-mesh`): the shared product business layer for all three apps (`web-client`/`desktop-app`/`mobile-app` each depend on it). It holds the `Route` enum and `App` component (`examples/service-mesh/src/lib.rs`) plus the page modules (`services`/`tickets`/`auth`/`playground`, etc.). It is not a removable/example-only slice: removing it would remove the product UI of all three apps. `examples/` is only a repository-layout choice. Renaming the crate or moving the directory would touch the three apps' dependencies, CI and dx configuration, so it needs a separate cost/benefit assessment; it is intentionally not done here.
- `server`: binary entrypoint. Reads env (`DATABASE_PATH`/`BIND_ADDR`/`AUTH_ENABLED`/`SEED_ADMIN_USERNAME`/`SEED_ADMIN_PASSWORD`), seeds admin, starts `api-server`.
- `cli` (`one`): scaffold (`new`/`add`/`dev`/`build`) plus backend command group (`login`/`logout`/`me`/`users`/`services`/`tickets`/`resources`/`sync`) via `api-client`. CLI token is stored separately from the frontend: `~/.config/one/token` (XDG_CONFIG_HOME first, mode `0600`); `ONE_TOKEN` overrides the file. Passwords arrive via `--password`/`ONE_PASSWORD` and are never written to disk.

## How to add a page

1. Add a route variant and route component in `examples/service-mesh/src/lib.rs`.
2. Put the page in `services.rs`, `tickets.rs` or a new module.
3. Return a `Shell` with `AppNav` and use `ListState` + `load_*` for data.
4. Add CSS to `crates/app-shell/src/lib.rs` if needed.

Example: the services page lives in `examples/service-mesh/src/services.rs` (registered in `examples/service-mesh/src/lib.rs`).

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
