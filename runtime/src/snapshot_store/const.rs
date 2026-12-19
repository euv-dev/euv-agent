/// Subdirectory under the persistent agent data directory storing per-thread session snapshot archives.
pub const SESSION_SNAPSHOTS_DIR_NAME: &str = "snapshots";

/// Maximum number of point-in-time snapshots retained per conversation thread before oldest entries are pruned.
pub const MAX_SESSION_SNAPSHOTS_PER_THREAD: usize = 64;

/// Current serialization schema version for persisted per-thread session snapshot files.
pub const SESSION_SNAPSHOT_FILE_VERSION: u32 = 1;

/// Subdirectory under the persistent agent data directory storing per-thread archived pre-compaction transcripts.
pub const TRANSCRIPT_ARCHIVES_DIR_NAME: &str = "transcripts";

/// Maximum number of archived transcript segments retained per conversation thread before oldest entries are pruned.
pub const MAX_TRANSCRIPT_SEGMENTS_PER_THREAD: usize = 64;

/// Default archived transcript thread identifier used when a session does not supply an explicit thread ID.
pub const DEFAULT_TRANSCRIPT_THREAD_ID: &str = "default";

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

/// Prefix generating sequential archived transcript segment identifiers (`seg-1`, `seg-2`, ...).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TRANSCRIPT_SEGMENT_ID_PREFIX: &str = "seg-";

/// Default segment identifier returned by WebAssembly transcript archiving stubs.
#[cfg(target_arch = "wasm32")]
pub(crate) const TRANSCRIPT_WASM_SEGMENT_ID: &str = "seg-1";

/// Minimum allowed `max_chars` cap accepted by `read_archived_transcript`.
pub(crate) const TRANSCRIPT_READ_MIN_CHARS: usize = 256;

/// BM25 content field weight used when scoring archived transcript entries.
pub(crate) const TRANSCRIPT_BM25_CONTENT_WEIGHT: f64 = 1.0;

/// Exact case-insensitive substring boost added alongside BM25 during archived transcript search.
pub(crate) const TRANSCRIPT_EXACT_MATCH_BOOST: f64 = 50.0;

/// Diagnostic returned when appending an empty transcript entry slice.
pub(crate) const ERR_TRANSCRIPT_EMPTY_SEGMENT: &str = "cannot archive an empty transcript segment";

/// Diagnostic returned when `transcript_read` requests a nonexistent segment identifier.
pub(crate) const ERR_TRANSCRIPT_SEGMENT_NOT_FOUND: &str = "archived transcript segment not found";

/// Normalized role label recorded for archived `User` messages.
pub(crate) const TRANSCRIPT_ROLE_USER: &str = "user";

/// Normalized role label recorded for archived `Assistant` messages.
pub(crate) const TRANSCRIPT_ROLE_ASSISTANT: &str = "assistant";

/// Normalized role label recorded for archived `Tool` messages.
pub(crate) const TRANSCRIPT_ROLE_TOOL: &str = "tool";

/// Normalized role label recorded for archived `System` messages.
pub(crate) const TRANSCRIPT_ROLE_SYSTEM: &str = "system";
