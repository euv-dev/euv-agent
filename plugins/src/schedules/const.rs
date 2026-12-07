pub(crate) const COL_ID: &str = "ID";

pub(crate) const COL_RUNS: &str = "Runs";

pub(crate) const COL_PROMPT: &str = "Prompt";

pub(crate) const SUBCMD_ADD: &str = "add";

pub(crate) const CMD_SCHEDULE: &str = "/schedule";

pub(crate) const COL_INTERVAL: &str = "Interval";

pub(crate) const SUBCMD_CLEAR: &str = "clear";

pub(crate) const MS_PER_SECOND: u64 = 1_000;

pub(crate) const SCHEDULES_DESC: &str = "Agent-internal long-running task scheduler persisted in ~/.euv-agent/config.json with overlap control, automatic retries, checkpoints, and zero OS cron usage.";

pub(crate) const SCHEDULES_ICON: &str = "clock";

pub(crate) const SCHEDULES_NAME: &str = "Scheduled Tasks";

pub(crate) const CMD_SCHEDULE_DESC: &str = "Manage agent-internal long-running schedules (overlap policy, timeout, exponential-backoff retries; never OS crontab/launchctl).";

pub(crate) const CMD_SCHEDULE_USAGE: &str = "/schedule [add <seconds> <prompt> | list | clear]";

pub(crate) const SCHEDULE_ID_PREFIX: &str = "sched-";

pub(crate) const CMD_SCHEDULES_ALIAS: &str = "/schedules";

pub(crate) const EMPTY_SCHEDULES_MSG: &str = "No agent-internal recurring tasks armed. Zero OS cron entries and zero idle CPU wakeups active.";

pub(crate) const SCHEDULES_VIEW_TITLE: &str = "Scheduled Tasks";

pub(crate) const TABLE_SCHEDULES_TITLE: &str = "Agent-Internal Schedules";

pub(crate) const DEFAULT_INTERVAL_SECS: u64 = 60;

pub(crate) const CALLOUT_SCHEDULES_TITLE: &str = "Agent-Internal Scheduled Tasks";
