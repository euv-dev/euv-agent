/// Maximum allowed retry attempts per failed or timed-out scheduled run.
pub const SCHEDULE_MAX_RETRIES_MAX: u32 = 5;

/// Maximum allowed wall-clock timeout in seconds for a single scheduled run (`24h`).
pub const SCHEDULE_TIMEOUT_MAX_SECS: u64 = 86_400;

/// Minimum allowed wall-clock timeout in seconds for a single scheduled run (`10s`).
pub const SCHEDULE_TIMEOUT_MIN_SECS: u64 = 10;

/// Maximum allowed concurrent background scheduled task executions.
pub const SCHEDULE_MAX_CONCURRENT_MAX: usize = 16;

/// Minimum allowed concurrent background scheduled task executions.
pub const SCHEDULE_MAX_CONCURRENT_MIN: usize = 1;

/// Default automatic retry attempts on failed or timed-out scheduled runs.
pub const SCHEDULE_MAX_RETRIES_DEFAULT: u32 = 2;

/// Maximum number of recent execution records retained per scheduled task.
pub const SCHEDULE_RUN_HISTORY_CAPACITY: usize = 10;

/// Default wall-clock timeout in seconds for a single scheduled run (`30m`).
pub const SCHEDULE_TIMEOUT_DEFAULT_SECS: u64 = 1_800;

/// Default maximum number of concurrent background scheduled task runs.
pub const SCHEDULE_DEFAULT_MAX_CONCURRENT: usize = 3;

/// Maximum base retry backoff delay in seconds (`1h`).
pub const SCHEDULE_RETRY_BACKOFF_MAX_SECS: u64 = 3_600;

/// Minimum base retry backoff delay in seconds (`5s`).
pub const SCHEDULE_RETRY_BACKOFF_MIN_SECS: u64 = 5;

/// Default base retry backoff delay in seconds (`30s`).
pub const SCHEDULE_RETRY_BACKOFF_DEFAULT_SECS: u64 = 30;

/// Schema version number persisted inside per-thread session snapshot bundles.
pub const SESSION_SNAPSHOT_SCHEMA_VERSION: u32 = 1;

/// Maximum UTF-8 character count preserved in a user-supplied session snapshot label.
pub const SESSION_SNAPSHOT_LABEL_MAX_CHARS: usize = 96;

/// Selector keyword resolving to the most recently captured session snapshot.
pub const SNAPSHOT_SELECTOR_LATEST: &str = "latest";

/// Opening delimiter tag wrapping one-shot deferred runtime availability notices appended to trailing user turns.
pub const PROMPT_AVAILABILITY_NOTICE_OPEN: &str = "<availability_notice>";

/// Closing delimiter tag wrapping one-shot deferred runtime availability notices appended to trailing user turns.
pub const PROMPT_AVAILABILITY_NOTICE_CLOSE: &str = "</availability_notice>";

/// Maximum number of individual added or removed tool or skill names listed inside one availability notice.
pub const PROMPT_NOTICE_MAX_ITEMS: usize = 12;

/// Structured error code emitted when a tool present in the frozen prompt snapshot was removed before compaction.
pub const ERR_CODE_TOOL_UNAVAILABLE_PENDING_COMPACT: &str = "tool_unavailable_pending_compact";

/// Schema version number persisted inside per-thread archived transcript bundles.
pub const ARCHIVED_TRANSCRIPT_SCHEMA_VERSION: u32 = 1;

/// Default maximum search hits returned by `transcript_search`.
pub const TRANSCRIPT_SEARCH_DEFAULT_LIMIT: usize = 8;

/// Upper bound on search hits returned by `transcript_search`.
pub const TRANSCRIPT_SEARCH_MAX_LIMIT: usize = 20;

/// Maximum UTF-8 characters retained per snippet in `transcript_search` results.
pub const TRANSCRIPT_SNIPPET_MAX_CHARS: usize = 320;

/// Default maximum UTF-8 characters returned by `transcript_read`.
pub const TRANSCRIPT_READ_DEFAULT_MAX_CHARS: usize = 6_000;

/// Hard upper bound on UTF-8 characters returned by `transcript_read`.
pub const TRANSCRIPT_READ_MAX_CHARS: usize = 12_000;

pub(crate) const PROMPT_REFRESH_LABEL_SKILLS: &str = "skills";
pub(crate) const PROMPT_REFRESH_LABEL_MCP: &str = "MCP";
pub(crate) const PROMPT_REFRESH_LABEL_PLUGINS: &str = "plugins";
pub(crate) const PROMPT_REFRESH_LABEL_PERSONA: &str = "persona";
pub(crate) const PROMPT_REFRESH_LABEL_ENV: &str = "environment";
pub(crate) const PROMPT_REFRESH_LABEL_PERMISSIONS: &str = "permissions";
pub(crate) const PROMPT_REFRESH_LABEL_VISION: &str = "vision";
pub(crate) const PROMPT_REFRESH_LABEL_MEMORY: &str = "memory";
pub(crate) const PROMPT_REFRESH_LABEL_ROLES: &str = "roles";
pub(crate) const PROMPT_REFRESH_NOTICE_INTRO: &str =
    "Deferred runtime changes are pending until the next /compact or /new session:";
pub(crate) const PROMPT_REFRESH_NOTICE_HINT: &str = "Run /compact refresh to apply them now.";
pub(crate) const PROMPT_REFRESH_LIST_SEP: &str = ", ";
pub(crate) const PROMPT_REFRESH_GROUP_ADDED_TOOLS: &str = "added tools";
pub(crate) const PROMPT_REFRESH_GROUP_REMOVED_TOOLS: &str = "removed tools";
pub(crate) const PROMPT_REFRESH_GROUP_ADDED_SKILLS: &str = "added skills";
pub(crate) const PROMPT_REFRESH_GROUP_REMOVED_SKILLS: &str = "removed skills";

pub(crate) const OVERLAP_LABEL_SKIP: &str = "Skip";
pub(crate) const OVERLAP_LABEL_QUEUE: &str = "Queue";
pub(crate) const RUN_STATE_LABEL_FAILED: &str = "Failed";
pub(crate) const RUN_STATE_LABEL_QUEUED: &str = "Queued";
pub(crate) const RUN_STATE_LABEL_RUNNING: &str = "Running";
pub(crate) const OVERLAP_LABEL_CONCURRENT: &str = "Parallel";
pub(crate) const RUN_STATE_LABEL_CANCELLED: &str = "Cancelled";
pub(crate) const RUN_STATE_LABEL_SUCCEEDED: &str = "Succeeded";
pub(crate) const RUN_STATE_LABEL_TIMED_OUT: &str = "Timed Out";
pub(crate) const THREAD_STATUS_LABEL_IDLE: &str = "Idle";
pub(crate) const THREAD_STATUS_LABEL_RUNNING: &str = "Running";
pub(crate) const THREAD_STATUS_LABEL_AWAITING_APPROVAL: &str = "Approval";
pub(crate) const THREAD_STATUS_LABEL_COMPLETED: &str = "Done";
pub(crate) const THREAD_STATUS_LABEL_FAILED: &str = "Failed";
pub(crate) const SNAPSHOT_TRIGGER_LABEL_MANUAL: &str = "Manual";
pub(crate) const SNAPSHOT_TRIGGER_LABEL_CLEAR: &str = "Before Clear";
pub(crate) const SNAPSHOT_TRIGGER_LABEL_COMPACT: &str = "Before Compact";
pub(crate) const SNAPSHOT_TRIGGER_LABEL_ROLLBACK: &str = "Before Rollback";
