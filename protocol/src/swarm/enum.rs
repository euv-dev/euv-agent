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
pub enum SwarmWorkspaceMode {
    /// Shares the parent workspace directly (default for readers and verifiers).
    #[default]
    Inherit,
    /// Isolated working copy sharing repository object storage (`git worktree`).
    Share,
    /// Isolated cloned/branched workspace for parallel editing and builds.
    Branch,
}
