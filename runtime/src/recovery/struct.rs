use super::*;

/// Persistent checkpoint describing an in-flight agent task that can be recovered after an unexpected exit or cold restart.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct InFlightTaskCheckpoint {
    /// Unique identifier for this tracked task checkpoint.
    pub(crate) task_id: String,
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Original user prompt that initiated the task.
    pub(crate) prompt: String,
    /// Partial assistant output accumulated prior to interruption.
    pub(crate) partial_assistant_text: String,
    /// Count of tool/model steps already completed before interruption.
    #[get(type(copy))]
    pub(crate) completed_steps: usize,
    /// Active workspace directory path for this task.
    pub(crate) working_dir: String,
    /// Active model provider profile identifier used for the task.
    pub(crate) model_profile_id: String,
    /// Unix epoch timestamp in milliseconds when the task began.
    #[get(type(copy))]
    pub(crate) started_at_ms: u64,
    /// Unix epoch timestamp in milliseconds of the latest checkpoint update.
    #[get(type(copy))]
    pub(crate) updated_at_ms: u64,
    /// Current cold-start lifecycle status (`Running`, `InterruptedOnColdStart`, `Resumed`, `Dismissed`).
    #[get(type(copy))]
    pub(crate) status: TaskCheckpointStatus,
}

/// Persistent checkpoint capturing an interactive terminal session's directory, command history, output tail, and running state across cold restarts.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct TerminalSessionCheckpoint {
    /// Stable terminal session identifier.
    pub(crate) session_id: String,
    /// Human-readable terminal tab title.
    pub(crate) title: String,
    /// Last active working directory of the terminal session.
    pub(crate) working_dir: String,
    /// Recent command history entries executed in this terminal session.
    pub(crate) command_history: Vec<String>,
    /// Recent terminal output lines preserved for post-restart context.
    pub(crate) output_tail: Vec<String>,
    /// Command line that was running at the time of checkpointing, if any.
    #[get(skip)]
    pub(crate) last_running_command: Option<String>,
    /// Whether a foreground command was still running when the process exited.
    #[get(type(copy))]
    pub(crate) was_running_at_exit: bool,
    /// Exit status code of the most recently completed command, if known.
    #[get(skip)]
    pub(crate) last_exit_code: Option<i32>,
    /// Unix epoch timestamp in milliseconds of the latest checkpoint update.
    #[get(type(copy))]
    pub(crate) updated_at_ms: u64,
}

/// Atomic persistence bundle holding interrupted in-flight agent tasks and terminal session checkpoints.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ColdStartRecoveryBundle {
    /// Persisted in-flight or cold-start interrupted agent task checkpoints.
    #[serde(default)]
    pub(crate) tasks: Vec<InFlightTaskCheckpoint>,
    /// Persisted terminal session checkpoints with command history and running flags.
    #[serde(default)]
    pub(crate) terminal_sessions: Vec<TerminalSessionCheckpoint>,
    /// Persisted sub-agent outcome delivery watermarks guaranteeing exactly-once delivery across restarts.
    #[serde(default)]
    pub(crate) delivery_watermarks: Vec<SubAgentDeliveryWatermark>,
}
