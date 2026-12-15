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
mod tests;
