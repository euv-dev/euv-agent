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
    /// Optional persisted model thinking or reasoning trace associated with an assistant message.
    #[new(skip)]
    #[serde(default)]
    pub(crate) reasoning_content: String,
}

/// Reactive per-thread runtime telemetry snapshot driving sidebar status badges, yellow approval highlights, and live ticking elapsed seconds.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ThreadSidebarRuntime {
    /// Current execution lifecycle status of this conversation thread.
    #[get(type(copy))]
    pub(crate) status: ThreadRunStatus,
    /// Live or final elapsed turn duration in whole seconds.
    #[get(type(copy))]
    pub(crate) elapsed_secs: u64,
    /// Number of unresolved interactive permission approvals pausing this thread.
    #[get(type(copy))]
    pub(crate) pending_approval_count: usize,
    /// Concise active tool or stage label currently executing on this thread.
    pub(crate) active_tool_hint: String,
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

/// Immutable history record describing a single background execution attempt of a [`ScheduledAgentTask`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ScheduledTaskRunRecord {
    /// Unique identifier for this execution attempt.
    pub(crate) run_id: String,
    /// Identifier of the parent [`ScheduledAgentTask`].
    pub(crate) task_id: String,
    /// Human-readable timestamp when execution started.
    pub(crate) started_at: String,
    /// Human-readable timestamp when execution reached a terminal state.
    pub(crate) finished_at: String,
    /// Total elapsed wall-clock execution duration in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Terminal lifecycle outcome for this run.
    #[get(type(copy))]
    pub(crate) state: ScheduledTaskRunState,
    /// Retry attempt number (`0` for the primary run, `1..=max_retries` for automatic retries).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) retry_attempt: u32,
    /// Truncated human-readable preview of the run's output.
    #[new(skip)]
    #[serde(default)]
    pub(crate) output_preview: String,
    /// Optional diagnostic error message when the run failed, timed out, or was cancelled.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) error: Option<String>,
}

/// Persisted recurring scheduled task that periodically wakes up the agent with a configured prompt.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ScheduledAgentTask {
    /// Stable unique scheduled task identifier.
    pub(crate) id: String,
    /// Human-readable short task title.
    pub(crate) name: String,
    /// Agent prompt or slash command executed whenever this schedule triggers.
    pub(crate) prompt: String,
    /// Recurrence interval in seconds (minimum `1` second; UI presets start at `60` seconds).
    #[get(type(copy))]
    pub(crate) interval_secs: u64,
    /// Whether this schedule is actively armed and polling for due runs.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Human-readable timestamp of the most recent execution (`"Never"` before first run).
    #[new(skip)]
    #[serde(default)]
    pub(crate) last_run_at: String,
    /// Unix epoch timestamp in seconds when the task is next due to trigger.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) next_run_epoch_secs: u64,
    /// Cumulative number of times this scheduled task has executed.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) run_count: u64,
    /// Brief status caption from the latest execution.
    #[new(skip)]
    #[serde(default)]
    pub(crate) last_status: String,
    /// Maximum wall-clock execution timeout in seconds (default `1800`, clamped to `10..=86400`).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default = "default_schedule_timeout_secs")]
    pub(crate) timeout_secs: u64,
    /// Maximum automatic retry attempts on failure or timeout (default `2`, clamped to `0..=5`).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default = "default_schedule_max_retries")]
    pub(crate) max_retries: u32,
    /// Base exponential-backoff retry delay in seconds (default `30`, clamped to `5..=3600`).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default = "default_schedule_retry_backoff_secs")]
    pub(crate) retry_backoff_secs: u64,
    /// Overlap handling policy when a new tick fires while an earlier run is still active.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) overlap_policy: ScheduleOverlapPolicy,
    /// Optional dedicated conversation thread identifier isolating long-running task output from foreground chat.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) dedicated_thread_id: Option<String>,
    /// Persisted checkpoint summary injected into the next run so multi-step long tasks resume smoothly.
    #[new(skip)]
    #[serde(default)]
    pub(crate) checkpoint_summary: String,
    /// Elapsed wall-clock duration in milliseconds of the most recent completed run.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) last_duration_ms: u64,
    /// Count of consecutive failed or timed-out runs since the last successful execution.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) consecutive_failures: u32,
    /// Ring-buffered recent execution history capped at the newest `10` entries.
    #[new(skip)]
    #[serde(default)]
    pub(crate) run_history: Vec<ScheduledTaskRunRecord>,
}
