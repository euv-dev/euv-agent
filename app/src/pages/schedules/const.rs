/// Page heading for the Scheduled Tasks center panel.
pub const SCHED_PAGE_TITLE: &str = "Scheduled Tasks";

/// Page subtitle explaining periodic agent invocation.
pub const SCHED_PAGE_SUBTITLE: &str =
    "Periodically wake up the agent to run prompts or slash commands automatically";

/// Section title for creating a new recurring scheduled task.
pub const SCHED_SEC_CREATE_TITLE: &str = "New Scheduled Task";

/// Section subtitle for the creation form.
pub const SCHED_SEC_CREATE_SUB: &str = "Tasks persist locally in ~/.euv-agent/schedules.json and wake the agent automatically while the app is open";

/// Form label for the scheduled task name field.
pub const SCHED_FIELD_NAME_LABEL: &str = "Task Name";

/// Placeholder for the scheduled task name field.
pub const SCHED_FIELD_NAME_PLACEHOLDER: &str = "e.g. Daily repo health check";

/// Form label for the agent prompt or command field.
pub const SCHED_FIELD_PROMPT_LABEL: &str = "Agent Prompt / Command";

/// Placeholder for the agent prompt or command field.
pub const SCHED_FIELD_PROMPT_PLACEHOLDER: &str =
    "e.g. Check git status and summarize pending changes, or /status";

/// Form label for the recurrence interval selector.
pub const SCHED_FIELD_INTERVAL_LABEL: &str = "Run Interval";

/// Submit button label adding a new scheduled task.
pub const SCHED_BTN_ADD: &str = "Add Scheduled Task";

/// Section title for the configured scheduled tasks list.
pub const SCHED_SEC_LIST_TITLE: &str = "Configured Tasks";

/// Section subtitle for the configured scheduled tasks list.
pub const SCHED_SEC_LIST_SUB: &str = "Pause, delete, or trigger any scheduled task immediately";

/// Empty state message shown when no scheduled tasks are configured.
pub const SCHED_EMPTY_LABEL: &str =
    "No scheduled tasks yet. Add a recurring prompt above to wake the agent automatically.";

/// Action button label invoking a scheduled task immediately.
pub const SCHED_BTN_RUN_NOW: &str = "Run Now";

/// Action button label pausing an active scheduled task.
pub const SCHED_BTN_PAUSE: &str = "Pause";

/// Action button label resuming a paused scheduled task.
pub const SCHED_BTN_RESUME: &str = "Resume";

/// Accessible label for deleting a scheduled task.
pub const SCHED_BTN_DELETE: &str = "Delete Task";

/// Badge label shown on enabled scheduled tasks.
pub const SCHED_BADGE_ACTIVE: &str = "Active";

/// Badge label shown on paused scheduled tasks.
pub const SCHED_BADGE_PAUSED: &str = "Paused";
