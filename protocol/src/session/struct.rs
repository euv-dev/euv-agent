use super::*;

/// Single persisted agent conversation message with optional parsed native dynamic UI blocks.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AgentMessageRecord {
    /// Stable message identifier.
    pub(crate) id: String,
    /// Role tag (`user`, `assistant`, or `system`).
    pub(crate) role: String,
    /// Visible author display label.
    pub(crate) author: String,
    /// Formatted timestamp string.
    pub(crate) timestamp: String,
    /// Raw Markdown text (may include fenced `euv-ui` blocks).
    pub(crate) markdown: String,
    /// Extracted native dynamic UI blocks associated with this message.
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Originating device identifier (PC or Mobile).
    pub(crate) origin_device: String,
}

/// Serializable full workspace session snapshot synchronizing PC and Mobile views.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct WorkspaceSessionSnapshot {
    /// Active local or remote workspace root directory.
    pub(crate) workspace_root: String,
    /// Currently previewed or edited file relative path.
    pub(crate) active_file: String,
    /// Active permission policy mode.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Active mainstream agent CLI harness.
    #[get(type(copy))]
    pub(crate) harness: AgentHarnessKind,
    /// Ordered conversation turns.
    pub(crate) messages: Vec<AgentMessageRecord>,
    /// Progressive 3-tier rule and skill disclosure state (zero built-ins).
    pub(crate) progressive: ProgressiveContextState,
    /// Active Antigravity Swarm session state.
    pub(crate) swarm: SwarmSession,
}

/// Persisted recurring scheduled task that periodically wakes up the agent with a configured prompt.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ScheduledAgentTask {
    /// Stable unique scheduled task identifier.
    pub(crate) id: String,
    /// Human-readable short task title.
    pub(crate) name: String,
    /// Agent prompt or slash command executed whenever this schedule triggers.
    pub(crate) prompt: String,
    /// Recurrence interval in seconds (minimum `60` seconds).
    #[get(type(copy))]
    pub(crate) interval_secs: u64,
    /// Whether this schedule is actively armed and polling for due runs.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Human-readable timestamp of the most recent execution (`"Never"` before first run).
    #[new(skip)]
    pub(crate) last_run_at: String,
    /// Unix epoch timestamp in seconds when the task is next due to trigger.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) next_run_epoch_secs: u64,
    /// Cumulative number of times this scheduled task has executed.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) run_count: u64,
    /// Brief status caption from the latest execution.
    #[new(skip)]
    pub(crate) last_status: String,
}
