//! `one-cli` 库接缝：仅为让 `crates/cli/tests/` 集成测能引用
//! `api::run_backend`（此前 `api` 仅为 bin 私有模块）。bin 仍经
//! `src/main.rs` 的 `mod api;` 直引同一文件，两路共用同一份源码。

pub mod api;
