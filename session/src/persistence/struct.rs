use super::*;

/// Resolved persistent storage file layout matching `~/.euv-agent/` across GUI and CLI frontends.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct PersistentStoragePaths {
    /// Root agent configuration directory (`~/.euv-agent` or custom config directory).
    pub(crate) data_dir: PathBuf,
    /// Path to `config.json`.
    pub(crate) config_path: PathBuf,
    /// Path to `secrets.json`.
    pub(crate) secrets_path: PathBuf,
    /// Path to `models.json`.
    pub(crate) models_path: PathBuf,
    /// Path to `threads.json`.
    pub(crate) threads_path: PathBuf,
    /// Path to `paired_pcs.json`.
    pub(crate) paired_pcs_path: PathBuf,
    /// Path to `schedules.json`.
    pub(crate) schedules_path: PathBuf,
    /// Path to `preferences.json`.
    pub(crate) preferences_path: PathBuf,
    /// Path to `voice.json`.
    pub(crate) voice_path: PathBuf,
    /// When `true`, all persistence runs strictly in memory without touching the host filesystem.
    #[get(type(copy))]
    pub(crate) memory_only: bool,
}

/// Native filesystem storage hooks performing atomic, backup-rotated, lock-serialized JSON persistence.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Data, Debug, New)]
pub struct NativeFsStorageHooks {
    /// Destination filesystem path for `threads.json`.
    pub(crate) threads_path: PathBuf,
    /// Destination filesystem path for `paired_pcs.json`.
    pub(crate) paired_pcs_path: PathBuf,
}

/// Target-independent in-memory storage hooks suitable for WebAssembly, `guest-wasm`, and isolated tests.
#[derive(Clone, Debug, Default)]
pub struct InMemoryStorageHooks {
    /// In-memory `threads.json` payload guarded by an async-safe `RwLock`.
    pub(crate) threads_json: Arc<RwLock<Option<String>>>,
    /// In-memory `paired_pcs.json` payload guarded by an async-safe `RwLock`.
    pub(crate) paired_pcs_json: Arc<RwLock<Option<String>>>,
}

/// Zero-sized namespace struct exposing canonical `threads.json` and `paired_pcs.json` serialization and persistence operations.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThreadStorePersistence;
