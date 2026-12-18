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
