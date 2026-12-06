pub(crate) const SCHEDULES_NAME: &str = "Scheduled Tasks";

pub(crate) const SCHEDULES_DESC: &str = "Recurring scheduled tasks and autonomous periodic agent wakeups with exact-deadline idle sleeping.";

pub(crate) const SCHEDULES_ICON: &str = "clock";

pub(crate) const SCHEDULES_VIEW_TITLE: &str = "Scheduled Tasks";

pub(crate) const CMD_SCHEDULE: &str = "/schedule";

pub(crate) const CMD_SCHEDULES_ALIAS: &str = "/schedules";

pub(crate) const CMD_SCHEDULE_USAGE: &str = "/schedule [add <seconds> <prompt> | list | clear]";

pub(crate) const CMD_SCHEDULE_DESC: &str =
    "Manage recurring autonomous agent schedules and inspect next wakeups.";

pub(crate) const SUBCMD_ADD: &str = "add";

pub(crate) const SUBCMD_CLEAR: &str = "clear";

pub(crate) const CALLOUT_SCHEDULES_TITLE: &str = "Scheduled Agent Tasks";

pub(crate) const TABLE_SCHEDULES_TITLE: &str = "Active Schedules";

pub(crate) const COL_ID: &str = "ID";

pub(crate) const COL_INTERVAL: &str = "Interval";

pub(crate) const COL_RUNS: &str = "Runs";

pub(crate) const COL_PROMPT: &str = "Prompt";

pub(crate) const EMPTY_SCHEDULES_MSG: &str =
    "No recurring tasks scheduled. Zero idle CPU wakeups active.";

pub(crate) const DEFAULT_INTERVAL_SECS: u64 = 60;

pub(crate) const MS_PER_SECOND: u64 = 1_000;

pub(crate) const SCHEDULE_ID_PREFIX: &str = "sched-";
