use super::*;

/// Single chronological message recorded on the inline Chat Swarm Board.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SwarmBoardPost {
    /// Monotonic 1-based board sequence number (`#1`, `#2`, ...).
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Roster handle of the sender (`coordinator` or worker name).
    pub(crate) sender: String,
    /// Full message text posted to the shared board.
    pub(crate) text: String,
    /// Formatted timestamp caption for display on the board.
    pub(crate) timestamp: String,
}

/// Single worker entry rendered on the inline Chat Swarm Board roster.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SwarmWorkerEntry {
    /// Unique lowercase roster name for this worker.
    pub(crate) name: String,
    /// Functional specialist role label (for example `Architect`, `Verifier`).
    pub(crate) role: String,
    /// Current lifecycle state (`Working`, `Waiting`, `Done`, or `Killed`).
    #[get(type(copy))]
    pub(crate) state: SwarmWorkerState,
    /// Concise assignment brief owned by this worker.
    pub(crate) brief: String,
    /// Highest board sequence number authored or triggered by this worker.
    #[get(type(copy))]
    pub(crate) last_post_seq: u64,
}

/// Immutable point-in-time snapshot of the inline Chat Swarm Board rendered in the Chat UI.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SwarmBoardSnapshot {
    /// Short display title for the active Swarm board.
    pub(crate) title: String,
    /// Highest monotonic sequence number posted to the board (`0` when empty).
    #[get(type(copy))]
    pub(crate) head_seq: u64,
    /// Ordered roster of Swarm workers and their live lifecycle states.
    pub(crate) workers: Vec<SwarmWorkerEntry>,
    /// Chronological shared board messages visible to all members.
    pub(crate) messages: Vec<SwarmBoardPost>,
}
