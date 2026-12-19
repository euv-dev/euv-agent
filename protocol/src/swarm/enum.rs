use super::*;

/// Lifecycle state of an Antigravity Swarm worker on the shared message board.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum SwarmMemberState {
    /// Asleep on the message board until mentioned or woken by a post.
    #[default]
    Waiting,
    /// Actively executing a turn or background task.
    Working,
    /// Unloaded or paused; revived automatically when mentioned on the board.
    Stopped,
    /// Permanently terminated with its isolated workspace deleted.
    Killed,
}

/// Repository workspace isolation strategy for a spawned Swarm worker.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SwarmWorkspaceMode {
    /// Shares the parent workspace directly (default for readers and verifiers).
    #[default]
    Inherit,
    /// Isolated working copy sharing repository object storage (`git worktree`).
    Share,
    /// Isolated cloned/branched workspace for parallel editing and builds.
    Branch,
}

/// Execution lifecycle state for an asynchronously scheduled sub-agent task.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AsyncSubAgentTaskState {
    /// Waiting for a concurrency slot in the scheduler queue.
    #[default]
    Queued,
    /// Actively executing inside a background async worker.
    Running,
    /// Suspended while waiting on downstream sub-agents or board responses.
    Waiting,
    /// Finished successfully with output captured.
    Completed,
    /// Terminated with an execution error or caught panic.
    Failed,
    /// Exceeded its deadline before finishing.
    TimedOut,
    /// Cooperatively cancelled prior to completion.
    Cancelled,
}

/// Wait barrier policy for joining asynchronously dispatched sub-agent tasks.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AsyncSubAgentWaitMode {
    /// Wait until every target task reaches a terminal state or the timeout elapses.
    #[default]
    All,
    /// Wake as soon as at least one target task reaches a terminal state or the timeout elapses.
    Any,
}

/// Action verb parsed from an AI Markdown sub-agent directive fence (`subagent` / `agent-spawn`).
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiSubAgentDirectiveAction {
    /// Register or update a dynamic [`SubAgentProfile`] at runtime.
    Define,
    /// Spawn and asynchronously dispatch a single sub-agent task.
    #[default]
    Spawn,
    /// Spawn a batch of sub-agents declared in the nested `agents` list.
    DispatchBatch,
    /// Wait for one or more previously dispatched task IDs.
    Wait,
}

/// Execution delegation regime selecting solo (`K=1`) vs delegated coordinator/worker routing.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SubAgentExecutionRegime {
    /// Runs `Solo` when `task_count <= 1` and `Delegated` when `task_count >= 2`.
    #[default]
    Auto,
    /// Executes directly without coordinator/worker indirection overhead.
    Solo,
    /// Routes work through the coordinator and scoped sub-agent workers.
    Delegated,
}

/// Coarse capability/cost tier inferred from a model identifier for 90/10 pairing recommendations.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SubAgentModelTier {
    /// Balanced/general-purpose tier when neither small nor frontier markers match.
    #[default]
    Standard,
    /// Lightweight, low-cost, high-throughput tier suited for the ~90% worker volume.
    Small,
    /// High-reasoning frontier tier suited for the ~10% coordinator volume.
    Frontier,
}

/// Durable delivery watermark state ensuring exactly-once restart delivery of sub-agent outcomes.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SubAgentDeliveryState {
    /// Task was queued before shutdown and can be recovered cleanly.
    #[default]
    Queued,
    /// Task was actively running when checkpointed.
    Running,
    /// Task completed before shutdown and has not yet been delivered to the parent coordinator.
    CompletedUndelivered,
    /// Task was interrupted on cold start and has not yet been reported failed once.
    InterruptedUndelivered,
    /// Terminal outcome was delivered to the parent coordinator (must never be delivered again).
    Delivered,
}
