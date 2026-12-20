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

/// Canonical stored status marker indicating a scheduled task is queued.
pub(crate) const SCHED_STATE_QUEUED: &str = "Queued";

/// Canonical stored status marker indicating a scheduled task is running.
pub(crate) const SCHED_STATE_RUNNING: &str = "Running";
pub(crate) const SCHED_RETRY_PRESET_LABELS: [&str; 4] = ["0", "1", "2", "3"];
pub(crate) const SCHED_RETRY_PRESET_COUNTS: [u32; 4] = [0, 1, 2, 3];
pub(crate) const SCHED_SEG_WIDTH_OVERLAP_PX: f32 = 216.0;
pub(crate) const SCHED_SEG_WIDTH_RETRIES_PX: f32 = 160.0;
pub(crate) const SCHED_SEG_WIDTH_TIMEOUT_PX: f32 = 200.0;
pub(crate) const SCHED_INTERVAL_SEG_WIDTH_PX: f32 = 240.0;
pub(crate) const SCHED_TIMEOUT_PRESET_LABELS: [&str; 4] = ["5m", "30m", "1h", "4h"];
pub(crate) const SCHED_TIMEOUT_PRESET_SECS: [u64; 4] = [300, 1_800, 3_600, 14_400];
pub(crate) const SCHED_DEFAULT_RETRY_PRESET_IDX: usize = 2;
pub(crate) const SCHED_DEFAULT_OVERLAP_PRESET_IDX: usize = 0;
pub(crate) const SCHED_DEFAULT_TIMEOUT_PRESET_IDX: usize = 1;
pub(crate) const SCHED_CHEVRON_PX: f32 = 12.0;
