/// Maximum buffered lifecycle events retained before dropping oldest unread entries.
pub const SCHEDULER_MAX_BUFFERED_EVENTS: usize = 256;

/// Maximum UTF-8 character count preserved in a run record's output preview (`8000` chars for full inspection).
pub const SCHEDULER_OUTPUT_PREVIEW_MAX_CHARS: usize = 8_000;

pub(crate) const SCHEDULER_ELLIPSIS: &str = "...";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LONG_SCHED_THREAD_NAME: &str = "euv-agent-scheduler";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCHEDULER_ERR_PANICKED: &str = "Scheduled task panicked during execution.";

pub(crate) const SCHEDULER_ERR_CANCELLED: &str = "Scheduled task run was cancelled.";

pub(crate) const SCHEDULER_MS_PER_SECOND: u64 = 1_000;

pub(crate) const SCHEDULER_RUN_ID_PREFIX: &str = "run";

pub(crate) const SCHEDULER_STATUS_FAILED: &str = "Failed";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCHEDULER_CANCEL_POLL_MS: u64 = 20;

pub(crate) const SCHEDULER_STATUS_RUNNING: &str = "Running";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LONG_SCHED_WORKER_THREADS: usize = 2;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCHEDULER_CANCEL_GRACE_MS: u64 = 25;

pub(crate) const SCHEDULER_STATUS_CANCELLED: &str = "Cancelled";

pub(crate) const SCHEDULER_STATUS_SUCCEEDED: &str = "Succeeded";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCHEDULER_STATUS_TIMED_OUT: &str = "Timed Out";

pub(crate) const SCHEDULER_CHECKPOINT_HEADER: &str = "[Previous Checkpoint Summary]";

pub(crate) const SCHEDULER_ERR_TASK_NOT_FOUND: &str = "Scheduled task not found.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCHEDULER_ERR_WORKER_ABORTED: &str = "Scheduled task worker aborted.";

pub(crate) const SCHEDULER_MSG_SKIPPED_OVERLAP: &str =
    "Skipped overlapping tick while previous run is still active.";

pub(crate) const SCHEDULER_MSG_QUEUED_FOLLOW_UP: &str =
    "Coalesced overlapping tick into one queued follow-up run.";
