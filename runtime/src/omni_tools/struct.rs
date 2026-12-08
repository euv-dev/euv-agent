use super::*;

/// Thread-safe persistent cross-session long-term memory store backed by `Arc<tokio::sync::RwLock<Vec<OmniMemoryEntry>>>`.
#[derive(Clone, Debug)]
pub struct OmniMemoryStore {
    /// Backing filesystem path for atomic JSON persistence (typically `~/.euv-agent/memory.json`).
    pub(crate) path: PathBuf,
    /// Synchronized in-memory list of long-term memory entries guarded by `tokio::sync::RwLock`.
    pub(crate) entries: Arc<RwLock<Vec<OmniMemoryEntry>>>,
}
