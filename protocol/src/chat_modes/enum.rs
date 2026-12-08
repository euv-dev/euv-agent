use super::*;

/// Active inline execution mode governing how Chat turns are orchestrated.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ChatExecutionMode {
    /// Standard single-turn conversational assistant mode.
    #[default]
    Standard,
    /// Inline multi-agent Antigravity Swarm coordinator mode with an optional collapsible live board.
    Swarm {
        /// Short Swarm session title displayed in the inline Chat mode strip and board header.
        #[serde(default)]
        title: String,
        /// Whether the inline Live Swarm Board card is currently expanded inside Chat.
        #[serde(default)]
        board_open: bool,
    },
    /// Autonomous verify-until-complete goal mode driven by `<!-- GOAL_COMPLETE -->`.
    Goal {
        /// User objective being iteratively executed and audited.
        #[serde(default)]
        objective: String,
        /// Current 1-based iteration index.
        #[serde(default)]
        iteration: u32,
        /// Maximum allowed autonomous iterations before halting.
        #[serde(default)]
        max_iterations: u32,
        /// `true` once the assistant emits `<!-- GOAL_COMPLETE -->` after self-verification.
        #[serde(default)]
        verified: bool,
    },
    /// Recurring prompt execution loop running on a fixed cadence and optional iteration cap.
    Loop {
        /// Prompt dispatched on each scheduled loop tick.
        #[serde(default)]
        prompt: String,
        /// Cadence interval in seconds between successive runs.
        #[serde(default)]
        interval_secs: u64,
        /// Maximum total runs (`0` indicates unlimited until `/loop stop`).
        #[serde(default)]
        max_iterations: u32,
        /// Number of loop ticks completed so far.
        #[serde(default)]
        completed_runs: u32,
        /// Unix epoch seconds timestamp for the next scheduled run (`0` when unscheduled).
        #[serde(default)]
        next_tick_epoch_secs: u64,
    },
    /// Read-only architecture planning mode blocking workspace mutations until exited.
    Plan {
        /// Optional planning task or focus description.
        #[serde(default)]
        objective: String,
    },
}

/// Lifecycle state for a worker displayed on the inline Chat Swarm Board.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SwarmWorkerState {
    /// Actively executing a turn or tool pipeline.
    Working,
    /// Parked on the message board awaiting an `@mention` wakeup.
    #[default]
    Waiting,
    /// Completed its assigned deliverable and reported `[done]`.
    Done,
    /// Permanently terminated and removed from active capacity.
    Killed,
}

/// Structured command parsed from `/swarm`, `/goal`, `/loop`, or `/plan` slash input inside Chat.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum ParsedChatModeCommand {
    /// Start or update inline Swarm mode with the given task objective.
    SwarmStart(String),
    /// Toggle visibility of the inline Live Swarm Board card inside Chat.
    SwarmBoardToggle,
    /// Print current inline Swarm roster and board sequence summary.
    SwarmStatus,
    /// Update the active Swarm board title.
    SwarmTitle(String),
    /// Stop inline Swarm mode and return Chat to standard execution.
    SwarmStop,
    /// Start autonomous Goal mode for `objective` capped at `max_iterations`.
    GoalStart {
        /// Goal objective to accomplish and verify.
        objective: String,
        /// Maximum autonomous audit iterations permitted.
        max_iterations: u32,
    },
    /// Inspect current autonomous Goal progress and verification state.
    GoalStatus,
    /// Cancel an active autonomous Goal run and return to standard mode.
    GoalCancel,
    /// Start a recurring Loop with `prompt`, `interval_secs`, and optional `max_iterations`.
    LoopStart {
        /// Prompt text executed on every loop tick.
        prompt: String,
        /// Interval in seconds between ticks.
        interval_secs: u64,
        /// Maximum number of runs (`0` = unlimited until `/loop stop`).
        max_iterations: u32,
    },
    /// Inspect active Loop schedule, cadence, and completed run count.
    LoopStatus,
    /// Stop the active Loop schedule and return to standard mode.
    LoopStop,
    /// Enter read-only Plan mode with an optional task focus.
    PlanStart(String),
    /// Exit read-only Plan mode and return to standard mode.
    PlanExit,
}

/// Evaluation verdict returned after inspecting an assistant turn emitted under `/goal` mode.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum GoalTurnDecision {
    /// Assistant emitted `<!-- GOAL_COMPLETE -->` confirming verification passed.
    Complete,
    /// Assistant emitted `<!-- GOAL_CANCELLED -->` aborting the goal run.
    Cancelled,
    /// Objective not yet verified and iteration budget remains; enqueue the follow-up audit prompt.
    ContinueWithAudit(String),
    /// Iteration budget reached without receiving a completion sentinel.
    ReachedLimit,
}
