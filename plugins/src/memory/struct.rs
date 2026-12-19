use super::*;

/// Single persisted long-term memory record stored in `~/.euv-agent/memory.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct MemoryEntry {
    /// Stable memory identifier (e.g. `"mem-1"`).
    pub(crate) id: String,
    /// Classification bucket (`"fact"`, `"preference"`, or `"playbook"`).
    pub(crate) category: String,
    /// Durable user preference, factual statement, or reusable playbook body.
    pub(crate) content: String,
    /// Unix epoch timestamp in milliseconds when stored.
    #[get(type(copy))]
    pub(crate) created_ms: u64,
    /// Number of times this entry was matched by `/recall` or `memory_recall`.
    #[get(type(copy))]
    pub(crate) recall_count: u64,
}

/// Serializable root document persisted to `~/.euv-agent/memory.json`.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct MemoryStoreFile {
    /// Storage schema version (`1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Next monotonic sequence number for memory entry IDs.
    #[get(type(copy))]
    pub(crate) next_seq: u64,
    /// Persisted memory entries in insertion order.
    pub(crate) entries: Vec<MemoryEntry>,
}

/// Optional first-party plugin owning durable `~/.euv-agent/memory.json` long-term memory and recall.
#[derive(Clone, Data, Debug)]
pub struct MemoryPlugin {
    /// Immutable validated manifest for `builtin.memory`.
    pub(crate) manifest: PluginManifest,
    /// Backing JSON storage path (used on native targets; purely in-memory on `wasm32`).
    pub(crate) storage_path: PathBuf,
    /// Active in-memory mirror of persisted memory entries.
    pub(crate) store: MemoryStoreFile,
    /// Associative sparse-engram memory index synchronized with `store`.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) engram_index: EngramMemoryIndex,
    /// Most recent contradiction warning produced while storing a memory entry.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) last_conflict_note: Option<String>,
}
