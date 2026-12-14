pub use shared_types::Role;

#[cfg(not(target_arch = "wasm32"))]
use serde_json::Value;

#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::ffi::OsString;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::process::Command;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformKind {
    Web,
    Desktop,
    Mobile,
    Unknown,
}

impl PlatformKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Web => "Web",
            Self::Desktop => "Desktop",
            Self::Mobile => "Mobile",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PlatformError {
    #[error("platform does not support opening URLs")]
    Unsupported,
    #[error("storage is unavailable on this platform")]
    StorageUnavailable,
    #[error("failed to open URL")]
    LaunchFailed,
}

pub trait Platform: Clone + 'static {
    fn kind(&self) -> PlatformKind;
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&self, key: &str, value: &str);
    fn remove_item(&self, key: &str);
    fn open_url(&self, url: &str) -> Result<(), PlatformError>;

    /// Backwards compatible alias for [`Platform::get_item`].
    fn load(&self, key: &str) -> Option<String> {
        self.get_item(key)
    }

    /// Backwards compatible alias for [`Platform::set_item`].
    fn save(&self, key: &str, value: &str) {
        self.set_item(key, value);
    }
}

/// Storage key holding the persisted session token.
pub const SESSION_STORAGE_KEY: &str = "app.session";

/// Persist a session token through the platform key-value store.
pub fn remember_session(handle: &PlatformHandle, token: &str) {
    handle.set_item(SESSION_STORAGE_KEY, token);
}

/// Read back the persisted session token, if any.
pub fn recall_session(handle: &PlatformHandle) -> Option<String> {
    handle.get_item(SESSION_STORAGE_KEY)
}

/// Drop the persisted session token.
pub fn forget_session(handle: &PlatformHandle) {
    handle.remove_item(SESSION_STORAGE_KEY);
}

/// Target OS for the `open_url` opener command (pure seam, testable without spawning).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenOs {
    Windows,
    Macos,
    UnixOther,
    Other,
}

impl OpenOs {
    pub fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "macos")]
        {
            Self::Macos
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            Self::UnixOther
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
        {
            Self::Other
        }
    }
}

/// Return `Err(Unsupported)` iff `kind` is Mobile (existing guard, checked first).
pub fn open_url_guard(kind: PlatformKind) -> Result<(), PlatformError> {
    if kind == PlatformKind::Mobile {
        Err(PlatformError::Unsupported)
    } else {
        Ok(())
    }
}

/// Validate a URL for `open_url`: non-empty, no whitespace/control, known scheme.
/// Returns the lowercased scheme on success.
pub fn validate_open_url(url: &str) -> Result<String, PlatformError> {
    if url.is_empty() || url.chars().any(|c| c <= ' ' || c == '\u{7f}') {
        return Err(PlatformError::Unsupported);
    }
    let Some((scheme, rest)) = url.split_once("://") else {
        return Err(PlatformError::Unsupported);
    };
    if scheme.is_empty()
        || !(scheme.as_bytes()[0].is_ascii_alphabetic()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.')))
    {
        return Err(PlatformError::Unsupported);
    }
    let lower = scheme.to_ascii_lowercase();
    if !matches!(lower.as_str(), "http" | "https") || rest.is_empty() {
        return Err(PlatformError::Unsupported);
    }
    Ok(lower)
}

/// Pure opener argv for `os`; `None` on unsupported OS (matches prior cfg arms).
pub fn open_command_for(os: OpenOs, url: &str) -> Option<(String, Vec<String>)> {
    match os {
        OpenOs::Windows => Some((
            "cmd".to_string(),
            vec![
                "/C".to_string(),
                "start".to_string(),
                String::new(),
                url.to_string(),
            ],
        )),
        OpenOs::Macos => Some(("open".to_string(), vec![url.to_string()])),
        OpenOs::UnixOther => Some(("xdg-open".to_string(), vec![url.to_string()])),
        OpenOs::Other => None,
    }
}

/// Error when the opener process fails to spawn (preserves per-OS asymmetry).
pub fn spawn_error_for(os: OpenOs) -> PlatformError {
    match os {
        OpenOs::UnixOther | OpenOs::Other => PlatformError::Unsupported,
        OpenOs::Windows | OpenOs::Macos => PlatformError::LaunchFailed,
    }
}

/// Target OS for native state-file path selection (pure seam, testable without env).
#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)] // non-current variants are exercised by cfg-agnostic table tests
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StateOs {
    Windows,
    Macos,
    Unix,
    Other,
}

#[cfg(not(target_arch = "wasm32"))]
impl StateOs {
    fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "macos")]
        {
            Self::Macos
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            Self::Unix
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
        {
            Self::Other
        }
    }

    fn non_empty(env: &dyn Fn(&str) -> Option<OsString>, name: &str) -> Option<PathBuf> {
        env(name).and_then(|value| {
            if value.is_empty() {
                None
            } else {
                Some(PathBuf::from(value))
            }
        })
    }
}

/// Pure state-path selection: does not read the real environment.
///
/// Semantics (locked by table-driven tests):
/// - Windows: `APPDATA` missing/empty -> `None`; else
///   `$APPDATA/UniversalServiceMesh/ui-state.json` (no `Roaming` appended).
/// - Macos: `HOME` missing/empty -> `None`; else
///   `$HOME/Library/Application Support/UniversalServiceMesh/ui-state.json`.
/// - Unix: non-empty `XDG_DATA_HOME` wins; empty `XDG_DATA_HOME` counts as unset
///   and falls back to `$HOME/.local/share`; `HOME` missing/empty (with no usable
///   XDG) -> `None`. Empty strings must not become a relative-path base.
/// - Other: always `None` (pure in-memory).
///
/// Mobile note: there is currently no dedicated sandbox path for mobile.
/// `mobile()` shares this native logic, so on Android (no `HOME`/`APPDATA`)
/// it falls back to in-memory, and on iOS `HOME` may be set but the derived
/// path is not the canonical sandbox location. No CI job covers mobile
/// targets yet (tracking todo, out of scope this round).
#[cfg(not(target_arch = "wasm32"))]
fn state_path_for(os: StateOs, env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    match os {
        StateOs::Windows => StateOs::non_empty(env, "APPDATA")
            .map(|base| base.join("UniversalServiceMesh").join("ui-state.json")),
        StateOs::Macos => StateOs::non_empty(env, "HOME").map(|home| {
            home.join("Library")
                .join("Application Support")
                .join("UniversalServiceMesh")
                .join("ui-state.json")
        }),
        StateOs::Unix => {
            let base = StateOs::non_empty(env, "XDG_DATA_HOME").or_else(|| {
                StateOs::non_empty(env, "HOME").map(|home| home.join(".local").join("share"))
            })?;
            Some(base.join("UniversalServiceMesh").join("ui-state.json"))
        }
        StateOs::Other => None,
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct NativePlatform {
    kind: PlatformKind,
    path: Option<PathBuf>,
    store: Arc<Mutex<HashMap<String, String>>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativePlatform {
    pub fn new(kind: PlatformKind) -> Self {
        Self::from_path(kind, state_path())
    }

    /// 按显式路径构造（`new` 的实现，供测试用临时目录覆盖落盘/恢复路径）。
    ///
    /// Established silent-failure semantics (unchanged): any read error, invalid
    /// JSON, or wrong shape falls back to an empty store (`unwrap_or_default`).
    /// A `None` path (e.g. mobile in-memory fallback, see `state_path_for`)
    /// likewise starts empty and never touches disk.
    fn from_path(kind: PlatformKind, path: Option<PathBuf>) -> Self {
        let store = path
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|value| serde_json::from_value::<HashMap<String, String>>(value).ok())
            .unwrap_or_default();
        Self {
            kind,
            path,
            store: Arc::new(Mutex::new(store)),
        }
    }

    pub fn in_memory(kind: PlatformKind) -> Self {
        Self {
            kind,
            path: None,
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Persist the store to `self.path`, if any.
    ///
    /// Established silent-failure semantics (unchanged): serialization,
    /// directory creation, and write failures are silently discarded
    /// (`let _ = ...`). With `path == None` (mobile pure in-memory fallback
    /// included) this is a no-op.
    fn persist(&self) {
        let Some(path) = &self.path else {
            return;
        };
        let Ok(json) = serde_json::to_string(
            &*self
                .store
                .lock()
                .unwrap_or_else(|poison| poison.into_inner()),
        ) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, json);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Platform for NativePlatform {
    fn kind(&self) -> PlatformKind {
        self.kind
    }

    fn get_item(&self, key: &str) -> Option<String> {
        self.store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .get(key)
            .cloned()
    }

    fn set_item(&self, key: &str, value: &str) {
        self.store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(key.into(), value.into());
        self.persist();
    }

    fn remove_item(&self, key: &str) {
        self.store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(key);
        self.persist();
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_url(&self, url: &str) -> Result<(), PlatformError> {
        open_url_guard(self.kind())?;
        validate_open_url(url)?;
        let os = OpenOs::current();
        let Some((program, args)) = open_command_for(os, url) else {
            return Err(spawn_error_for(os));
        };
        Command::new(program)
            .args(&args)
            .spawn()
            .map_err(|_| spawn_error_for(os))?;
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Default)]
pub struct WebPlatform;

#[cfg(target_arch = "wasm32")]
impl Platform for WebPlatform {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Web
    }

    fn get_item(&self, key: &str) -> Option<String> {
        let storage = web_sys::window()?.local_storage().ok().flatten()?;
        storage.get_item(key).ok().flatten()
    }

    fn set_item(&self, key: &str, value: &str) {
        if let Some(storage) = web_sys::window()
            .and_then(|window| window.local_storage().ok())
            .flatten()
        {
            let _ = storage.set_item(key, value);
        }
    }

    fn remove_item(&self, key: &str) {
        if let Some(storage) = web_sys::window()
            .and_then(|window| window.local_storage().ok())
            .flatten()
        {
            let _ = storage.remove_item(key);
        }
    }

    fn open_url(&self, _url: &str) -> Result<(), PlatformError> {
        let window = web_sys::window().ok_or(PlatformError::Unsupported)?;
        window
            .open_with_url_and_target(_url, "_blank")
            .map(|_| ())
            .map_err(|_| PlatformError::Unsupported)
    }
}

#[derive(Clone)]
pub struct PlatformHandle {
    inner: HandleInner,
}

#[derive(Clone)]
enum HandleInner {
    #[cfg(target_arch = "wasm32")]
    Web(WebPlatform),
    #[cfg(not(target_arch = "wasm32"))]
    Native(NativePlatform),
}

impl Platform for PlatformHandle {
    fn kind(&self) -> PlatformKind {
        match &self.inner {
            #[cfg(target_arch = "wasm32")]
            HandleInner::Web(platform) => platform.kind(),
            #[cfg(not(target_arch = "wasm32"))]
            HandleInner::Native(platform) => platform.kind(),
        }
    }

    fn get_item(&self, key: &str) -> Option<String> {
        match &self.inner {
            #[cfg(target_arch = "wasm32")]
            HandleInner::Web(platform) => platform.get_item(key),
            #[cfg(not(target_arch = "wasm32"))]
            HandleInner::Native(platform) => platform.get_item(key),
        }
    }

    fn set_item(&self, key: &str, value: &str) {
        match &self.inner {
            #[cfg(target_arch = "wasm32")]
            HandleInner::Web(platform) => platform.set_item(key, value),
            #[cfg(not(target_arch = "wasm32"))]
            HandleInner::Native(platform) => platform.set_item(key, value),
        }
    }

    fn remove_item(&self, key: &str) {
        match &self.inner {
            #[cfg(target_arch = "wasm32")]
            HandleInner::Web(platform) => platform.remove_item(key),
            #[cfg(not(target_arch = "wasm32"))]
            HandleInner::Native(platform) => platform.remove_item(key),
        }
    }

    fn open_url(&self, url: &str) -> Result<(), PlatformError> {
        match &self.inner {
            #[cfg(target_arch = "wasm32")]
            HandleInner::Web(platform) => platform.open_url(url),
            #[cfg(not(target_arch = "wasm32"))]
            HandleInner::Native(platform) => platform.open_url(url),
        }
    }
}

impl PlatformHandle {
    pub fn detect() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                inner: HandleInner::Web(WebPlatform),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::native(PlatformKind::Desktop)
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn desktop() -> Self {
        Self::native(PlatformKind::Desktop)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn mobile() -> Self {
        Self::native(PlatformKind::Mobile)
    }

    /// Handle backed by an in-process map that never touches disk.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn in_memory(kind: PlatformKind) -> Self {
        Self {
            inner: HandleInner::Native(NativePlatform::in_memory(kind)),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn native(kind: PlatformKind) -> Self {
        Self {
            inner: HandleInner::Native(NativePlatform::new(kind)),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn desktop() -> Self {
        Self {
            inner: HandleInner::Web(WebPlatform),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn mobile() -> Self {
        Self {
            inner: HandleInner::Web(WebPlatform),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn state_path() -> Option<PathBuf> {
    state_path_for(StateOs::current(), &|name| std::env::var_os(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_labels_are_stable() {
        assert_eq!(PlatformKind::Web.label(), "Web");
        assert_eq!(PlatformKind::Desktop.label(), "Desktop");
        assert_eq!(PlatformKind::Mobile.label(), "Mobile");
        assert_eq!(PlatformKind::Unknown.label(), "Unknown");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_platform_stores_and_loads() {
        let platform = NativePlatform::in_memory(PlatformKind::Desktop);
        platform.save("a", "1");
        platform.save("b", "2");
        assert_eq!(platform.load("a").as_deref(), Some("1"));
        assert_eq!(platform.load("b").as_deref(), Some("2"));
        assert_eq!(platform.load("missing"), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_platform_removes_items() {
        let platform = NativePlatform::in_memory(PlatformKind::Desktop);
        platform.set_item("a", "1");
        assert_eq!(platform.get_item("a").as_deref(), Some("1"));
        platform.remove_item("a");
        assert_eq!(platform.get_item("a"), None);
        platform.remove_item("never-there");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn session_helpers_round_trip() {
        let handle = PlatformHandle::in_memory(PlatformKind::Desktop);
        assert_eq!(recall_session(&handle), None);
        remember_session(&handle, "token-123");
        assert_eq!(recall_session(&handle).as_deref(), Some("token-123"));
        assert_eq!(
            handle.get_item(SESSION_STORAGE_KEY).as_deref(),
            Some("token-123")
        );
        forget_session(&handle);
        assert_eq!(recall_session(&handle), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn mobile_does_not_support_opening_urls() {
        let platform = NativePlatform::in_memory(PlatformKind::Mobile);
        assert_eq!(
            platform.open_url("https://example.com"),
            Err(PlatformError::Unsupported)
        );
    }

    #[test]
    fn platform_error_messages_are_exact() {
        assert_eq!(
            PlatformError::Unsupported.to_string(),
            "platform does not support opening URLs"
        );
        assert_eq!(
            PlatformError::StorageUnavailable.to_string(),
            "storage is unavailable on this platform"
        );
        assert_eq!(
            PlatformError::LaunchFailed.to_string(),
            "failed to open URL"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_platform_overwrite_empty_value_and_clone_sharing() {
        let platform = NativePlatform::in_memory(PlatformKind::Unknown);
        assert_eq!(platform.kind(), PlatformKind::Unknown);
        // Overwrite replaces the previous value exactly.
        platform.set_item("k", "v1");
        platform.set_item("k", "v2");
        assert_eq!(platform.get_item("k").as_deref(), Some("v2"));
        // Empty-string value is stored (Some("")) distinct from a missing key.
        platform.set_item("empty", "");
        assert_eq!(platform.get_item("empty"), Some(String::new()));
        assert!(platform.get_item("empty").is_some());
        assert_eq!(platform.get_item("missing"), None);
        // Clone shares the same underlying store (Arc<Mutex<..>>).
        let clone = platform.clone();
        clone.set_item("shared", "yes");
        assert_eq!(platform.get_item("shared").as_deref(), Some("yes"));
        platform.remove_item("shared");
        assert_eq!(clone.get_item("shared"), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn handle_kind_and_session_overwrite() {
        let handle = PlatformHandle::in_memory(PlatformKind::Mobile);
        assert_eq!(handle.kind(), PlatformKind::Mobile);
        assert_eq!(handle.kind().label(), "Mobile");
        assert_eq!(SESSION_STORAGE_KEY, "app.session");
        // Re-remembering overwrites the token; forget removes only that key.
        remember_session(&handle, "t1");
        remember_session(&handle, "t2");
        assert_eq!(recall_session(&handle).as_deref(), Some("t2"));
        handle.set_item("other", "keep");
        forget_session(&handle);
        assert_eq!(recall_session(&handle), None);
        assert_eq!(handle.get_item("other").as_deref(), Some("keep"));
        // Mobile handle inherits the Unsupported open_url behaviour.
        assert_eq!(
            handle.open_url("https://example.com"),
            Err(PlatformError::Unsupported)
        );
    }

    // --- Added coverage (exact-value assertions) ---
    // Untestable here, deliberately not written as tests:
    // * `NativePlatform::new` file recovery across instances: `state_path()`
    //   derives from APPDATA/HOME/XDG_DATA_HOME env, so the path is not
    //   controllable without mutating process-global env in parallel tests.
    // * Desktop `open_url` on Linux: spawns `xdg-open` (or Err Unsupported
    //   when absent) - outcome depends on host binaries, flaky by nature.
    // * `PlatformHandle::desktop()/mobile()` storage persistence: they go
    //   through `NativePlatform::new` (same env-controlled path); only their
    //   `kind()` is asserted below.

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn session_helpers_exact_round_trip_overwrite_and_forget() {
        let handle = PlatformHandle::in_memory(PlatformKind::Desktop);
        // Forget before any remember is a no-op leaving None.
        forget_session(&handle);
        assert_eq!(recall_session(&handle), None);
        remember_session(&handle, "tok-abc-123");
        assert_eq!(recall_session(&handle).as_deref(), Some("tok-abc-123"));
        assert_eq!(
            handle.get_item(SESSION_STORAGE_KEY).as_deref(),
            Some("tok-abc-123")
        );
        assert_eq!(
            handle.load(SESSION_STORAGE_KEY).as_deref(),
            Some("tok-abc-123")
        );
        // Overwrite replaces exactly, no appending/concatenation.
        remember_session(&handle, "tok-xyz-999");
        assert_eq!(recall_session(&handle).as_deref(), Some("tok-xyz-999"));
        forget_session(&handle);
        assert_eq!(recall_session(&handle), None);
        assert_eq!(handle.get_item(SESSION_STORAGE_KEY), None);
        // Second forget stays None (idempotent).
        forget_session(&handle);
        assert_eq!(recall_session(&handle), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn load_save_aliases_are_equivalent_to_get_set() {
        let platform = NativePlatform::in_memory(PlatformKind::Desktop);
        // save -> get_item and load agree; set_item -> load agrees.
        platform.save("k1", "v1");
        assert_eq!(platform.get_item("k1").as_deref(), Some("v1"));
        assert_eq!(platform.load("k1").as_deref(), Some("v1"));
        platform.set_item("k2", "v2");
        assert_eq!(platform.load("k2").as_deref(), Some("v2"));
        assert_eq!(platform.get_item("k2").as_deref(), Some("v2"));
        // Alias overwrite and missing-key equivalence.
        platform.save("k1", "v1-new");
        assert_eq!(platform.load("k1").as_deref(), Some("v1-new"));
        assert_eq!(platform.load("missing"), platform.get_item("missing"));
        assert_eq!(platform.load("missing"), None);
        // Same equivalence through PlatformHandle.
        let handle = PlatformHandle::in_memory(PlatformKind::Unknown);
        handle.save("hk", "hv");
        assert_eq!(handle.get_item("hk").as_deref(), Some("hv"));
        handle.set_item("hk2", "hv2");
        assert_eq!(handle.load("hk2").as_deref(), Some("hv2"));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn remove_missing_key_has_no_side_effects() {
        let platform = NativePlatform::in_memory(PlatformKind::Desktop);
        platform.set_item("keep", "1");
        platform.set_item("also-keep", "2");
        platform.remove_item("does-not-exist");
        assert_eq!(platform.get_item("keep").as_deref(), Some("1"));
        assert_eq!(platform.get_item("also-keep").as_deref(), Some("2"));
        assert_eq!(platform.get_item("does-not-exist"), None);
        platform.remove_item("does-not-exist");
        assert_eq!(platform.get_item("keep").as_deref(), Some("1"));
        // Removing a present key leaves siblings intact.
        platform.remove_item("keep");
        assert_eq!(platform.get_item("keep"), None);
        assert_eq!(platform.get_item("also-keep").as_deref(), Some("2"));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn distinct_in_memory_instances_do_not_share_store() {
        // Two separately constructed in_memory instances: independent stores.
        // (Contrast: Clone of one instance shares its Arc store - covered by
        // native_platform_overwrite_empty_value_and_clone_sharing.)
        let a = NativePlatform::in_memory(PlatformKind::Desktop);
        let b = NativePlatform::in_memory(PlatformKind::Desktop);
        a.set_item("k", "from-a");
        assert_eq!(a.get_item("k").as_deref(), Some("from-a"));
        assert_eq!(b.get_item("k"), None);
        b.set_item("k", "from-b");
        assert_eq!(a.get_item("k").as_deref(), Some("from-a"));
        assert_eq!(b.get_item("k").as_deref(), Some("from-b"));
        a.remove_item("k");
        assert_eq!(a.get_item("k"), None);
        assert_eq!(b.get_item("k").as_deref(), Some("from-b"));
        // Same isolation for two in_memory handles (incl. session helpers).
        let h1 = PlatformHandle::in_memory(PlatformKind::Desktop);
        let h2 = PlatformHandle::in_memory(PlatformKind::Desktop);
        remember_session(&h1, "only-h1");
        assert_eq!(recall_session(&h1).as_deref(), Some("only-h1"));
        assert_eq!(recall_session(&h2), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn platform_handle_constructor_kinds_are_exact() {
        assert_eq!(
            PlatformHandle::in_memory(PlatformKind::Desktop).kind(),
            PlatformKind::Desktop
        );
        assert_eq!(
            PlatformHandle::in_memory(PlatformKind::Mobile).kind(),
            PlatformKind::Mobile
        );
        assert_eq!(
            PlatformHandle::in_memory(PlatformKind::Web).kind(),
            PlatformKind::Web
        );
        assert_eq!(
            PlatformHandle::in_memory(PlatformKind::Unknown).kind(),
            PlatformKind::Unknown
        );
        // desktop()/mobile() construct via NativePlatform::new (file-backed);
        // only kind() is asserted - no storage writes made here.
        assert_eq!(PlatformHandle::desktop().kind(), PlatformKind::Desktop);
        assert_eq!(PlatformHandle::mobile().kind(), PlatformKind::Mobile);
        assert_eq!(PlatformHandle::desktop().kind().label(), "Desktop");
        assert_eq!(PlatformHandle::mobile().kind().label(), "Mobile");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn detect_kind_matches_non_wasm_branch() {
        // Implementation: detect() is Web only under cfg(wasm32); on native
        // it delegates to native(Desktop). Assert per the cfg actually taken.
        let detected = PlatformHandle::detect();
        if cfg!(target_arch = "wasm32") {
            assert_eq!(detected.kind(), PlatformKind::Web);
        } else {
            assert_eq!(detected.kind(), PlatformKind::Desktop);
            assert_eq!(detected.kind().label(), "Desktop");
        }
    }

    #[test]
    fn platform_kind_labels_and_error_display_are_exact() {
        assert_eq!(PlatformKind::Web.label(), "Web");
        assert_eq!(PlatformKind::Desktop.label(), "Desktop");
        assert_eq!(PlatformKind::Mobile.label(), "Mobile");
        assert_eq!(PlatformKind::Unknown.label(), "Unknown");
        assert_eq!(
            format!("{}", PlatformError::Unsupported),
            "platform does not support opening URLs"
        );
        assert_eq!(
            format!("{}", PlatformError::StorageUnavailable),
            "storage is unavailable on this platform"
        );
        assert_eq!(
            format!("{}", PlatformError::LaunchFailed),
            "failed to open URL"
        );
        // The three variants are pairwise distinct errors.
        assert_ne!(
            PlatformError::Unsupported,
            PlatformError::StorageUnavailable
        );
        assert_ne!(PlatformError::Unsupported, PlatformError::LaunchFailed);
        assert_ne!(
            PlatformError::StorageUnavailable,
            PlatformError::LaunchFailed
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn mobile_platform_open_url_is_unsupported_exact() {
        // Guarded branch: Mobile returns Unsupported before any spawn, on
        // both NativePlatform and its handle. Desktop open_url is NOT tested
        // (spawn xdg-open / Err depends on host; see registry comment above).
        let native = NativePlatform::in_memory(PlatformKind::Mobile);
        let err = native.open_url("https://example.com").unwrap_err();
        assert_eq!(err, PlatformError::Unsupported);
        assert_eq!(err.to_string(), "platform does not support opening URLs");
        let handle = PlatformHandle::in_memory(PlatformKind::Mobile);
        assert_eq!(
            handle.open_url("https://example.com"),
            Err(PlatformError::Unsupported)
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn file_backed_platform_persists_and_recovers_across_instances() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/dir/ui-state.json");
        {
            let a = NativePlatform::from_path(PlatformKind::Desktop, Some(path.clone()));
            a.set_item("k", "v1");
            a.set_item(SESSION_STORAGE_KEY, "tok-disk");
            // persist creates parent dirs and writes JSON map synchronously.
            let text = std::fs::read_to_string(&path).unwrap();
            let parsed: std::collections::HashMap<String, String> =
                serde_json::from_str(&text).unwrap();
            assert_eq!(parsed.get("k").map(|x| x.as_str()), Some("v1"));
            a.remove_item("k");
        }
        // New instance on same path recovers (k removed, token kept).
        let b = NativePlatform::from_path(PlatformKind::Desktop, Some(path.clone()));
        assert_eq!(b.get_item("k"), None);
        assert_eq!(b.get_item(SESSION_STORAGE_KEY).as_deref(), Some("tok-disk"));
        // Two live instances: own in-memory copies diverge; last persist wins on disk,
        // and neither sees the other's in-memory write until reconstructed.
        let c = NativePlatform::from_path(PlatformKind::Desktop, Some(path.clone()));
        c.set_item("only-c", "c");
        assert_eq!(b.get_item("only-c"), None, "instances do not share store");
        b.set_item("only-b", "b"); // b persists its snapshot (without only-c)
        let d = NativePlatform::from_path(PlatformKind::Desktop, Some(path));
        assert_eq!(d.get_item("only-b").as_deref(), Some("b"));
        assert_eq!(
            d.get_item("only-c"),
            None,
            "later persist with stale snapshot overwrites file"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn file_backed_platform_corrupt_or_wrong_shape_falls_back_to_empty() {
        let dir = tempfile::tempdir().unwrap();
        for (name, content) in [
            ("garbage.json", "{not json"),
            ("array.json", "[1,2,3]"),
            ("wrongvals.json", "{\"k\":42}"),
            ("empty.json", ""),
            ("null.json", "null"),
        ] {
            let path = dir.path().join(name);
            std::fs::write(&path, content).unwrap();
            let p = NativePlatform::from_path(PlatformKind::Unknown, Some(path.clone()));
            assert_eq!(
                p.get_item("k"),
                None,
                "{name} must fall back to empty store"
            );
            // Recovered-empty instance is writable and overwrites corrupt content.
            p.set_item("k", name);
            let q = NativePlatform::from_path(PlatformKind::Unknown, Some(path));
            assert_eq!(q.get_item("k").as_deref(), Some(name));
        }
        // Missing file also starts empty (no panic).
        let missing = dir.path().join("absent/ui-state.json");
        let p = NativePlatform::from_path(PlatformKind::Desktop, Some(missing));
        assert_eq!(p.get_item("anything"), None);
    }

    // --- Pure open_url seam (no spawn) ---

    #[test]
    fn validate_open_url_valid_schemes_exact() {
        assert_eq!(
            validate_open_url("https://example.com"),
            Ok("https".to_string())
        );
        assert_eq!(
            validate_open_url("http://example.com/path?q=1#f"),
            Ok("http".to_string())
        );
        assert_eq!(
            validate_open_url("HTTPS://example.com"),
            Ok("https".to_string())
        );
        assert_eq!(
            validate_open_url("Http://EXAMPLE.com"),
            Ok("http".to_string())
        );
        assert_eq!(validate_open_url("https://a"), Ok("https".to_string()));
        assert_eq!(
            validate_open_url("https://example.com:8443/x"),
            Ok("https".to_string())
        );
    }

    #[test]
    fn validate_open_url_invalid_exact() {
        for bad in [
            "",
            " ",
            "\t",
            "example.com",
            "www.example.com",
            "https://",
            "http://",
            "ftp://example.com",
            "mailto:a@b.com",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/html,hi",
            "://example.com",
            "https:example.com",
            "//example.com",
            "https://exa mple.com",
            "https://example.com/a b",
            " https://example.com",
            "https://example.com ",
            "https://example.com\n",
            "https://example.com\rx",
            "1https://example.com",
            "+https://example.com",
            "-https://example.com",
            "ht_tp://example.com",
            "ht tp://example.com",
            "https://example.com\u{7f}",
            "https://example.com\u{1}",
        ] {
            assert_eq!(
                validate_open_url(bad),
                Err(PlatformError::Unsupported),
                "url={bad:?}"
            );
        }
    }

    #[test]
    fn open_command_for_argv_exact_per_os() {
        let url = "https://example.com/a?b=1";
        assert_eq!(
            open_command_for(OpenOs::Windows, url),
            Some((
                "cmd".to_string(),
                vec![
                    "/C".to_string(),
                    "start".to_string(),
                    String::new(),
                    url.to_string()
                ]
            ))
        );
        assert_eq!(
            open_command_for(OpenOs::Macos, url),
            Some(("open".to_string(), vec![url.to_string()]))
        );
        assert_eq!(
            open_command_for(OpenOs::UnixOther, url),
            Some(("xdg-open".to_string(), vec![url.to_string()]))
        );
        assert_eq!(open_command_for(OpenOs::Other, url), None);
        // URL is passed through verbatim (case preserved) in argv.
        assert_eq!(
            open_command_for(OpenOs::UnixOther, "HTTPS://Example.COM/X"),
            Some((
                "xdg-open".to_string(),
                vec!["HTTPS://Example.COM/X".to_string()]
            ))
        );
    }

    #[test]
    fn open_url_guard_and_spawn_error_exact() {
        assert_eq!(
            open_url_guard(PlatformKind::Mobile),
            Err(PlatformError::Unsupported)
        );
        for k in [
            PlatformKind::Web,
            PlatformKind::Desktop,
            PlatformKind::Unknown,
        ] {
            assert_eq!(open_url_guard(k), Ok(()));
        }
        assert_eq!(
            spawn_error_for(OpenOs::Windows),
            PlatformError::LaunchFailed
        );
        assert_eq!(spawn_error_for(OpenOs::Macos), PlatformError::LaunchFailed);
        assert_eq!(
            spawn_error_for(OpenOs::UnixOther),
            PlatformError::Unsupported
        );
        assert_eq!(spawn_error_for(OpenOs::Other), PlatformError::Unsupported);
    }

    #[test]
    fn open_os_current_matches_cfg() {
        let expected = if cfg!(target_os = "windows") {
            OpenOs::Windows
        } else if cfg!(target_os = "macos") {
            OpenOs::Macos
        } else if cfg!(unix) {
            OpenOs::UnixOther
        } else {
            OpenOs::Other
        };
        assert_eq!(OpenOs::current(), expected);
    }

    #[test]
    fn open_url_seam_pipeline_exact() {
        // Mobile guard precedes validation: even a valid URL is Unsupported for Mobile,
        // and an invalid URL for Desktop fails validation before any spawn decision.
        assert_eq!(
            open_url_guard(PlatformKind::Mobile)
                .and_then(|_| validate_open_url("https://example.com")),
            Err(PlatformError::Unsupported)
        );
        assert_eq!(
            open_url_guard(PlatformKind::Desktop).and_then(|_| validate_open_url("ftp://x")),
            Err(PlatformError::Unsupported)
        );
        assert_eq!(
            open_url_guard(PlatformKind::Desktop)
                .and_then(|_| validate_open_url("https://example.com")),
            Ok("https".to_string())
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn from_path_none_is_in_memory_exact() {
        let p = NativePlatform::from_path(PlatformKind::Desktop, None);
        assert_eq!(p.kind(), PlatformKind::Desktop);
        assert_eq!(p.get_item("k"), None);
        p.set_item("k", "v");
        assert_eq!(p.get_item("k").as_deref(), Some("v"));
        let q = NativePlatform::from_path(PlatformKind::Mobile, None);
        assert_eq!(q.kind(), PlatformKind::Mobile);
        assert_eq!(q.get_item("k"), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn state_path_for_table_exact() {
        fn env_of(entries: &[(&str, &str)]) -> impl Fn(&str) -> Option<std::ffi::OsString> {
            let owned: Vec<(String, std::ffi::OsString)> = entries
                .iter()
                .map(|(k, v)| ((*k).to_string(), std::ffi::OsString::from(v)))
                .collect();
            move |name: &str| {
                owned
                    .iter()
                    .find(|(k, _)| k == name)
                    .map(|(_, v)| v.clone())
            }
        }
        // (os, env entries, expected exact Option<PathBuf>)
        type PathCase<'a> = (StateOs, Vec<(&'a str, &'a str)>, Option<PathBuf>);
        let cases: Vec<PathCase<'_>> = vec![
            // Windows: missing / empty / normal; empty must not yield a relative path.
            (StateOs::Windows, vec![], None),
            (StateOs::Windows, vec![("APPDATA", "")], None),
            (
                StateOs::Windows,
                vec![("APPDATA", r"C:\Users\u\AppData\Roaming")],
                Some(
                    PathBuf::from(r"C:\Users\u\AppData\Roaming")
                        .join("UniversalServiceMesh")
                        .join("ui-state.json"),
                ),
            ),
            // Macos: missing / empty / normal.
            (StateOs::Macos, vec![], None),
            (StateOs::Macos, vec![("HOME", "")], None),
            (
                StateOs::Macos,
                vec![("HOME", "/Users/u")],
                Some(
                    PathBuf::from("/Users/u")
                        .join("Library")
                        .join("Application Support")
                        .join("UniversalServiceMesh")
                        .join("ui-state.json"),
                ),
            ),
            // Unix: XDG non-empty wins over HOME.
            (
                StateOs::Unix,
                vec![("XDG_DATA_HOME", "/xdg"), ("HOME", "/home/u")],
                Some(PathBuf::from("/xdg/UniversalServiceMesh/ui-state.json")),
            ),
            // Unix: XDG empty string counts as unset, falls back to HOME/.local/share
            // (core fix: empty PathBuf join previously produced a relative path).
            (
                StateOs::Unix,
                vec![("XDG_DATA_HOME", ""), ("HOME", "/home/u")],
                Some(PathBuf::from(
                    "/home/u/.local/share/UniversalServiceMesh/ui-state.json",
                )),
            ),
            // Unix: no XDG, HOME normal.
            (
                StateOs::Unix,
                vec![("HOME", "/home/u")],
                Some(PathBuf::from(
                    "/home/u/.local/share/UniversalServiceMesh/ui-state.json",
                )),
            ),
            // Unix: all missing / empty -> None.
            (StateOs::Unix, vec![], None),
            (StateOs::Unix, vec![("XDG_DATA_HOME", "")], None),
            (StateOs::Unix, vec![("HOME", "")], None),
            (
                StateOs::Unix,
                vec![("XDG_DATA_HOME", ""), ("HOME", "")],
                None,
            ),
            // Other: always None regardless of env.
            (StateOs::Other, vec![], None),
            (
                StateOs::Other,
                vec![
                    ("HOME", "/home/u"),
                    ("APPDATA", "/appdata"),
                    ("XDG_DATA_HOME", "/xdg"),
                ],
                None,
            ),
        ];
        for (os, entries, expected) in &cases {
            let env = env_of(entries);
            assert_eq!(
                state_path_for(*os, &env),
                *expected,
                "os={os:?} entries={entries:?}"
            );
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn state_os_current_matches_cfg() {
        let expected = if cfg!(target_os = "windows") {
            StateOs::Windows
        } else if cfg!(target_os = "macos") {
            StateOs::Macos
        } else if cfg!(unix) {
            StateOs::Unix
        } else {
            StateOs::Other
        };
        assert_eq!(StateOs::current(), expected);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn desktop_open_url_invalid_url_is_unsupported_without_spawn() {
        // Invalid URLs are rejected by validation before any opener spawn,
        // so this is deterministic and does not depend on the host opener.
        let p = NativePlatform::in_memory(PlatformKind::Desktop);
        assert_eq!(p.open_url(""), Err(PlatformError::Unsupported));
        assert_eq!(
            p.open_url("ftp://example.com"),
            Err(PlatformError::Unsupported)
        );
        assert_eq!(
            p.open_url("https://exa mple.com"),
            Err(PlatformError::Unsupported)
        );
        // Mobile guard takes precedence even for invalid URLs.
        let m = NativePlatform::in_memory(PlatformKind::Mobile);
        assert_eq!(m.open_url(""), Err(PlatformError::Unsupported));
    }
}
