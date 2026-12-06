use super::*;

/// Single recurring autonomous agent task tracked by [`SchedulesPlugin`].
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct ScheduledTaskEntry {
    /// Stable task identifier (e.g. `"sched-1"`).
    pub(crate) id: String,
    /// Task prompt executed on each wakeup.
    pub(crate) prompt: String,
    /// Recurrence interval in milliseconds.
    #[get(type(copy))]
    pub(crate) interval_ms: u64,
    /// Next Unix epoch wakeup deadline in milliseconds.
    #[get(type(copy))]
    pub(crate) next_run_ms: u64,
    /// Number of times this task has fired.
    #[get(type(copy))]
    pub(crate) run_count: u64,
    /// Whether this schedule is actively armed.
    #[get(type(copy))]
    pub(crate) active: bool,
}

/// Optional first-party plugin providing recurring scheduled agent tasks with exact-deadline wakeups.
#[derive(Clone, Data, Debug)]
pub struct SchedulesPlugin {
    /// Immutable validated manifest for `builtin.schedules`.
    pub(crate) manifest: PluginManifest,
    /// Ordered recurring task entries.
    pub(crate) tasks: Vec<ScheduledTaskEntry>,
    /// Monotonic sequence counter for assigning task identifiers.
    #[get(type(copy))]
    pub(crate) next_seq: u64,
}
