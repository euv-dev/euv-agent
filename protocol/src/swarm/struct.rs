use super::*;

/// Single member tracked on the Antigravity Swarm roster.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SwarmMember {
    /// Unique lowercase roster name (`<= 24` chars).
    pub(crate) name: String,
    /// Roster name of the coordinator or worker that spawned this member.
    pub(crate) owner: String,
    /// Pinned model identifier inherited from the coordinator per model-guard rules.
    pub(crate) model: String,
    /// Current lifecycle state (`Waiting`, `Working`, `Stopped`, `Killed`).
    #[get(type(copy))]
    pub(crate) state: SwarmMemberState,
    /// Workspace isolation posture (`Inherit`, `Share`, `Branch`).
    #[get(type(copy))]
    pub(crate) workspace_mode: SwarmWorkspaceMode,
    /// Resolved workspace directory path assigned to this member.
    #[new(skip)]
    pub(crate) workspace_path: String,
    /// Public assignment brief posted on the board when spawned.
    pub(crate) brief: String,
    /// Optional member name whose conversation history was forked.
    #[new(skip)]
    #[get(skip)]
    pub(crate) forked_from: Option<String>,
    /// Timestamp when the member was added.
    #[new(skip)]
    pub(crate) started_at: String,
    /// Timestamp of the member's most recent board activity or state change.
    #[new(skip)]
    pub(crate) last_activity: String,
}

/// Public message posted on the shared Antigravity Swarm board.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SwarmBoardMessage {
    /// Monotonic board message identifier.
    #[get(type(copy))]
    pub(crate) id: u64,
    /// Roster name of the message author (`coordinator` or worker name).
    pub(crate) sender: String,
    /// Extracted `@name` roster mentions present in `body`.
    pub(crate) mentions: Vec<String>,
    /// `true` when `@all` broadcast targeting was present.
    #[get(type(copy))]
    pub(crate) broadcast_all: bool,
    /// Full public board message text.
    pub(crate) body: String,
    /// Formatted creation timestamp.
    pub(crate) timestamp: String,
}

/// Logical group of Swarm work tracked in the Overview board.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SwarmWorkGroup {
    /// Stable group identifier.
    pub(crate) id: String,
    /// Group summary title.
    pub(crate) title: String,
    /// Roster member names assigned to this work group.
    pub(crate) owner_members: Vec<String>,
    /// Current status label (`active`, `done`, `blocked`).
    pub(crate) status: String,
}

/// Specification for spawning one worker, `n` homogeneous copies, or sharded task workers.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SwarmSpawnSpec {
    /// Base roster name (becomes `<name>-1`..`<name>-k` when `count > 1` or `tasks` is non-empty).
    pub(crate) name: String,
    /// Shared assignment brief defining ownership and completion criteria.
    pub(crate) brief: String,
    /// Workspace isolation strategy (`Inherit`, `Share`, `Branch`).
    #[get(type(copy))]
    pub(crate) workspace: SwarmWorkspaceMode,
    /// Optional explicit model name (honored only when spawned by coordinator).
    #[new(skip)]
    #[get(skip)]
    pub(crate) model: Option<String>,
    /// Number of homogeneous copies to spawn (`1` for a single named worker).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) count: usize,
    /// Optional per-worker sharded target slices combined with `brief`.
    #[new(skip)]
    pub(crate) tasks: Vec<String>,
    /// Optional existing member (or `"coordinator"`) whose history this worker forks.
    #[new(skip)]
    #[get(skip)]
    pub(crate) fork: Option<String>,
    /// Roster actor requesting the spawn (`"coordinator"` or an existing worker).
    pub(crate) requested_by: String,
}

/// Complete state machine for an Antigravity (`agy`) Swarm session.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SwarmSession {
    /// Short display title for the Swarm UI.
    pub(crate) title: String,
    /// High-level goal statement for the swarm overview.
    pub(crate) goal: String,
    /// Whether a swarm session is currently active.
    #[get(type(copy))]
    pub(crate) active: bool,
    /// Coordinator model identifier inherited by helpers unless overridden by coordinator.
    pub(crate) coordinator_model: String,
    /// Ordered roster of spawned swarm members.
    #[new(skip)]
    pub(crate) members: Vec<SwarmMember>,
    /// Public chronological message board shared by coordinator and workers.
    #[new(skip)]
    pub(crate) board: Vec<SwarmBoardMessage>,
    /// Logical work groups visualized in the Swarm Kanban and Overview panes.
    #[new(skip)]
    pub(crate) work_groups: Vec<SwarmWorkGroup>,
    /// Monotonic counter generating board message identifiers.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) next_msg_id: u64,
}
