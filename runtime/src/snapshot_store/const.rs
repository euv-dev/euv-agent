/// Subdirectory under the persistent agent data directory storing per-thread session snapshot archives.
pub const SESSION_SNAPSHOTS_DIR_NAME: &str = "snapshots";

/// Maximum number of point-in-time snapshots retained per conversation thread before oldest entries are pruned.
pub const MAX_SESSION_SNAPSHOTS_PER_THREAD: usize = 64;

/// Current serialization schema version for persisted per-thread session snapshot files.
pub const SESSION_SNAPSHOT_FILE_VERSION: u32 = 1;

/// Fallback sanitized filename stem used when a thread identifier contains no safe ASCII characters.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SNAPSHOT_FALLBACK_THREAD_STEM: &str = "thread";

/// File extension used for per-thread session snapshot JSON archives.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SNAPSHOT_FILE_EXT: &str = "json";

/// Maximum byte length of a sanitized thread identifier filename stem.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SNAPSHOT_MAX_STEM_LEN: usize = 96;

/// Fallback empty snapshot label prefix applied when neither caller nor trigger supplies a label.
pub(crate) const SNAPSHOT_DEFAULT_LABEL_PREFIX: &str = "Snapshot";

/// Diagnostic returned when a requested snapshot identifier does not exist in a thread's store.
pub(crate) const ERR_SNAPSHOT_NOT_FOUND: &str = "session snapshot not found";
