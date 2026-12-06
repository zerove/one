# Architecture

```text
apps/web-client -> examples/service-mesh
apps/desktop-app -> examples/service-mesh -> platform
apps/mobile-app -> examples/service-mesh -> platform

examples/service-mesh
  -> app-shell, app-state, api-client, ui-components

api-client -> shared-types
app-state -> api-client
app-shell -> dioxus + ui-components + shared-types + ui-components + shared-types
platform -> wasm32/native + serde_json + thiserror + shared-types

crates/api-server -> core-engine -> storage-db -> shared-types
```

## Boundaries

- `shared-types`: contract only. No UI or runtime dependencies.
- `api-client`: pure Rust HTTP client. Used by `app-state` and Service Mesh pages. Bearer `token`, `is_unauthorized`, auth + user endpoints.
- `app-state`: pagination state machine + auth session. Owns `LoadState`, page math, `ListState<T>`, `Session`/`SessionState`, `LoginClient`, `sign_in`, and returns plain values.
- `app-shell`: Dioxus-only generic layout. It does not know the Service Mesh domain. Provides `Shell`/`AppNav`/`Notice`/`Empty`/`Table`/`Pager`, `FormShell`, `LoginScreen`, CSS. Actual Cargo.toml `dioxus` + `ui-components` + `shared-types`; `RoleBadge` is `ui-components`, `app-shell::Notice` is separate.
- `platform`: platform capability abstraction used by apps via `PlatformHandle`. Actual `serde_json` + `thiserror` + `shared-types` + wasm. `get_item`/`set_item`/`remove_item` + session helpers (`SESSION_STORAGE_KEY`, `remember_session`/`recall_session`/`forget_session`).
- `examples/service-mesh`: business pages and example rules. It is the removable domain slice.

## How to add a page

1. Add a route variant and route component in `examples/service-mesh/src/lib.rs`.
2. Put the page in `services.rs`, `tickets.rs` or a new module.
3. Return a `Shell` with `AppNav` and use `ListState` + `load_*` for data.
4. Add CSS to `crates/app-shell/src/lib.rs` if needed.

## How to add an API method

1. Add method to `api-client/src/lib.rs`.
2. Expose it through `HttpApiClient`.
3. Use it in `app-state` loader or a Service Mesh page.
4. Update `docs/service-mesh.md` and API tests.

## How to add a platform capability

1. Add trait method to `platform/src/lib.rs`.
2. Implement `WebPlatform` for wasm32 and `NativePlatform` for native.
3. Implement `PlatformHandle` delegation.
4. Call it from `service-mesh` through `use_context::<PlatformHandle>()`.

## How to replace storage

Storage lives in `crates/storage-db`. Change `Database` internals; keep `storage-db::Database` API stable for `core-engine`.
