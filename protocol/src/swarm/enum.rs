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
