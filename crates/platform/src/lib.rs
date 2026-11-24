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
    fn load(&self, key: &str) -> Option<String>;
    fn save(&self, key: &str, value: &str);
    fn open_url(&self, url: &str) -> Result<(), PlatformError>;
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

    fn load(&self, key: &str) -> Option<String> {
        self.store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .get(key)
            .cloned()
    }

    fn save(&self, key: &str, value: &str) {
        self.store
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(key.into(), value.into());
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

    fn load(&self, key: &str) -> Option<String> {
        let storage = web_sys::window()?.local_storage().ok().flatten()?;
        storage.get_item(key).ok().flatten()
    }

    fn save(&self, key: &str, value: &str) {
        if let Some(storage) = web_sys::window()
            .and_then(|window| window.local_storage().ok())
            .flatten()
        {
            let _ = storage.set_item(key, value);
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

    fn load(&self, key: &str) -> Option<String> {
        match &self.inner {
            #[cfg(target_arch = "wasm32")]
            HandleInner::Web(platform) => platform.load(key),
            #[cfg(not(target_arch = "wasm32"))]
            HandleInner::Native(platform) => platform.load(key),
        }
    }

    fn save(&self, key: &str, value: &str) {
        match &self.inner {
            #[cfg(target_arch = "wasm32")]
            HandleInner::Web(platform) => platform.save(key, value),
            #[cfg(not(target_arch = "wasm32"))]
            HandleInner::Native(platform) => platform.save(key, value),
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
    fn mobile_does_not_support_opening_urls() {
        let platform = NativePlatform::in_memory(PlatformKind::Mobile);
        assert_eq!(
            platform.open_url("https://example.com"),
            Err(PlatformError::Unsupported)
        );
    }
}
