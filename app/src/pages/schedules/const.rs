/// Submit button label adding a new scheduled task.
pub const SCHED_BTN_ADD: &str = "Add";

/// Action button label pausing an active scheduled task.
pub const SCHED_BTN_PAUSE: &str = "Pause";

/// Page heading for the Scheduled Tasks center panel.
pub const SCHED_PAGE_TITLE: &str = "Scheduled Tasks";

/// Action button label resuming a paused scheduled task.
pub const SCHED_BTN_RESUME: &str = "Resume";

/// Accessible label for deleting a scheduled task.
pub const SCHED_BTN_DELETE: &str = "Delete Task";

/// Empty state message shown when no scheduled tasks are configured.
pub const SCHED_EMPTY_LABEL: &str = "No agent-internal schedules yet. Click + New Task above to automate a long-running prompt or command without OS cron.";

/// Action button label invoking a scheduled task immediately.
pub const SCHED_BTN_RUN_NOW: &str = "Run";

/// Badge label shown on enabled scheduled tasks.
pub const SCHED_BADGE_ACTIVE: &str = "Active";

/// Badge label shown on paused scheduled tasks.
pub const SCHED_BADGE_PAUSED: &str = "Paused";

/// Section subtitle for the configured scheduled tasks list.
pub const SCHED_SEC_LIST_SUB: &str =
    "Pause, delete, inspect detailed run history, or trigger any long-running task immediately";

/// Page subtitle explaining periodic agent invocation.
pub const SCHED_PAGE_SUBTITLE: &str = "Agent-internal background scheduler for long-running tasks with overlap protection, retries, and checkpoints";

/// Section title for the configured scheduled tasks list.
pub const SCHED_SEC_LIST_TITLE: &str = "Configured Tasks";

/// Section subtitle for the creation form.
pub const SCHED_SEC_CREATE_SUB: &str = "Persisted in ~/.euv-agent/config.json with isolated background execution and zero OS cron dependencies";

/// Form label for the scheduled task name field.
pub const SCHED_FIELD_NAME_LABEL: &str = "Task Name";

/// Section title for creating a new recurring scheduled task.
pub const SCHED_SEC_CREATE_TITLE: &str = "New Scheduled Task";

/// Form label for the agent prompt or command field.
pub const SCHED_FIELD_PROMPT_LABEL: &str = "Agent Prompt / Command";

/// Form label for the recurrence interval selector.
pub const SCHED_FIELD_INTERVAL_LABEL: &str = "Run Interval";

/// Placeholder for the scheduled task name field.
pub const SCHED_FIELD_NAME_PLACEHOLDER: &str = "Task name (e.g. Nightly repo audit)";

/// Placeholder for the agent prompt or command field.
pub const SCHED_FIELD_PROMPT_PLACEHOLDER: &str = "Prompt or /command (e.g. /status)";

pub(crate) const SCHED_BTN_COPY: &str = "Copy";

pub(crate) const SCHED_BTN_COPIED: &str = "Copied";

pub(crate) const SCHED_BTN_DETAILS: &str = "Details";

pub(crate) const SCHED_EMPTY_TITLE: &str = "No scheduled tasks";

pub(crate) const SCHED_STATE_ARMED: &str = "Armed";

pub(crate) const SCHED_BTN_NEW_TASK: &str = "+ New Task";

pub(crate) const SCHED_LABEL_PROMPT: &str = "Full Prompt";

pub(crate) const SCHED_STATE_PAUSED: &str = "Paused";

pub(crate) const SCHED_STATE_QUEUED: &str = "Queued";

pub(crate) const SCHED_LABEL_DUE_NOW: &str = "Due now";

pub(crate) const SCHED_LABEL_OVERLAP: &str = "Overlap";

pub(crate) const SCHED_LABEL_RETRIES: &str = "Retries";

pub(crate) const SCHED_LABEL_TIMEOUT: &str = "Timeout";

pub(crate) const SCHED_STATE_RUNNING: &str = "Running";

pub(crate) const SCHED_LABEL_INTERVAL: &str = "Interval";

pub(crate) const SCHED_STATE_RETRYING: &str = "Retrying";

pub(crate) const SCHED_LABEL_RUN_ERROR: &str = "Error";

pub(crate) const SCHED_BTN_HIDE_DETAILS: &str = "Hide Details";

pub(crate) const SCHED_LABEL_CHECKPOINT: &str = "Checkpoint Summary";

pub(crate) const SCHED_LABEL_RUN_OUTPUT: &str = "Output";

pub(crate) const SCHED_BTN_CLOSE_CREATOR: &str = "Close";

pub(crate) const SCHED_LABEL_RUN_HISTORY: &str = "Execution History";

pub(crate) const SCHED_EMPTY_RUN_HISTORY: &str =
    "No execution records yet. Click Run or wait for the next scheduled wakeup.";

pub(crate) const SCHED_EMPTY_RUN_PAYLOAD: &str = "(no output recorded for this run)";

pub(crate) const SCHED_RETRY_PRESET_LABELS: [&str; 4] = ["0", "1", "2", "3"];

pub(crate) const SCHED_RETRY_PRESET_COUNTS: [u32; 4] = [0, 1, 2, 3];

pub(crate) const SCHED_SEG_WIDTH_OVERLAP_PX: f32 = 216.0;

pub(crate) const SCHED_SEG_WIDTH_RETRIES_PX: f32 = 160.0;

pub(crate) const SCHED_SEG_WIDTH_TIMEOUT_PX: f32 = 200.0;

pub(crate) const SCHED_INTERVAL_SEG_WIDTH_PX: f32 = 240.0;

pub(crate) const SCHED_TIMEOUT_PRESET_LABELS: [&str; 4] = ["5m", "30m", "1h", "4h"];

pub(crate) const SCHED_TIMEOUT_PRESET_SECS: [u64; 4] = [300, 1_800, 3_600, 14_400];

pub(crate) const SCHED_OVERLAP_PRESET_LABELS: [&str; 3] = ["Skip", "Queue", "Parallel"];

pub(crate) const SCHED_DEFAULT_RETRY_PRESET_IDX: usize = 2;

pub(crate) const SCHED_DEFAULT_OVERLAP_PRESET_IDX: usize = 0;

pub(crate) const SCHED_DEFAULT_TIMEOUT_PRESET_IDX: usize = 1;

pub(crate) const SCHED_CHEVRON_PX: f32 = 12.0;

pub(crate) const SCHED_SUBMIT_BTN_H: f32 = 32.0;
