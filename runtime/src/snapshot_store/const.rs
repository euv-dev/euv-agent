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

/// Persistent Engram binary ledger filename stored under `<data_dir>/experience.eng` for cross-session verified insights.
pub const EXPERIENCE_LEDGER_FILE_NAME: &str = "experience.eng";

/// Fallback sanitized filename stem used when a thread identifier contains no safe ASCII characters.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SNAPSHOT_FALLBACK_THREAD_STEM: &str = "thread";

/// File extension used for per-thread session snapshot JSON archives.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SNAPSHOT_FILE_EXT: &str = "json";

/// Number of per-thread snapshot I/O lock shards eliminating cross-thread write contention.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SNAPSHOT_IO_LOCK_SHARDS: usize = 64;

/// Legacy JSON object prefix distinguishing monolithic `ArchivedTranscriptBundle` archives from append-only NDJSON segment streams.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TRANSCRIPT_LEGACY_BUNDLE_PREFIX: &str = "{\"version\":";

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

/// Fallback topic category applied when a verified insight omits a non-empty topic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXPERIENCE_DEFAULT_TOPIC: &str = "general";

/// Diagnostic returned when attempting to record an empty or whitespace-only verified insight.
pub(crate) const ERR_INSIGHT_EMPTY: &str = "cannot record an empty verified insight";

/// Diagnostic returned when serializing the cross-session verified insight ledger yields empty bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_EXPERIENCE_SERIALIZE: &str =
    "failed to serialize verified insight engram ledger";

/// BM25 peak-score threshold below which archived transcript search invokes sparse SDR fallback/boost.
pub(crate) const TRANSCRIPT_BM25_WEAK_SCORE_THRESHOLD: f64 = 1.0;

/// Minimum active-bit overlap required for sparse SDR archived transcript fallback hits.
pub(crate) const TRANSCRIPT_SPARSE_MIN_OVERLAP: u16 = 3;

/// Minimum normalized basis-point overlap score required for sparse SDR archived transcript fallback hits.
pub(crate) const TRANSCRIPT_SPARSE_MIN_SCORE_BPS: u16 = 900;

/// Divisor converting basis-point sparse overlap scores (`0..=10_000`) to normalized `[0.0, 1.0]` floats.
pub(crate) const TRANSCRIPT_SPARSE_BPS_SCALE: f64 = 10_000.0;

/// Score scaling weight applied to sparse SDR archived transcript fallback/boost hits.
pub(crate) const TRANSCRIPT_SPARSE_FALLBACK_WEIGHT: f64 = 0.5;
