pub use shared_types::Role;

#[cfg(not(target_arch = "wasm32"))]
use serde_json::Value;

#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;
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
        let path = state_path();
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
        if self.kind() == PlatformKind::Mobile {
            return Err(PlatformError::Unsupported);
        }
        #[cfg(target_os = "windows")]
        {
            Command::new("cmd")
                .args(["/C", "start", "", url])
                .spawn()
                .map_err(|_| PlatformError::LaunchFailed)?;
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("open")
                .arg(url)
                .spawn()
                .map_err(|_| PlatformError::LaunchFailed)?;
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            if Command::new("xdg-open").arg(url).spawn().is_err() {
                return Err(PlatformError::Unsupported);
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
        {
            return Err(PlatformError::Unsupported);
        }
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
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
        Some(base.join("UniversalServiceMesh").join("ui-state.json"))
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        Some(
            home.join("Library")
                .join("Application Support")
                .join("UniversalServiceMesh")
                .join("ui-state.json"),
        )
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|home| home.join(".local").join("share"))
            })?;
        Some(base.join("UniversalServiceMesh").join("ui-state.json"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
    {
        None
    }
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
}
