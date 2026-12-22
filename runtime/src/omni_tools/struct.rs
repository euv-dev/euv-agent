use super::*;

/// Thread-safe persistent cross-session long-term memory store backed by `Arc<tokio::sync::RwLock<Vec<OmniMemoryEntry>>>`.
#[derive(Clone, Debug)]
pub struct OmniMemoryStore {
    /// Backing filesystem path for atomic JSON persistence (typically `~/.euv-agent/memory.json`).
    pub(crate) path: PathBuf,
    /// Synchronized in-memory list of long-term memory entries guarded by `tokio::sync::RwLock`.
    pub(crate) entries: Arc<RwLock<Vec<OmniMemoryEntry>>>,
}

/// Parsed single-file mutation operation extracted from a Codex or unified diff patch.
#[derive(Clone, Debug)]
pub(crate) struct PatchFileOp {
    /// Operation tag (`PATCH_OP_ADD`, `PATCH_OP_UPDATE`, or `PATCH_OP_DELETE`).
    pub(crate) op_kind: u8,
    /// Workspace-relative destination path.
    pub(crate) rel_path: String,
    /// Ordered `(old_lines, new_lines)` replacement hunks for update operations.
    pub(crate) hunks: Vec<(Vec<String>, Vec<String>)>,
    /// File lines emitted for add-file operations.
    pub(crate) added_lines: Vec<String>,
}
