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

/// User-configured or dynamically created reusable sub-agent profile.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SubAgentProfile {
    /// Stable unique profile identifier (lowercase slug).
    pub(crate) id: String,
    /// Roster name used when spawning or `@mention`ing this sub-agent.
    pub(crate) name: String,
    /// Concise functional role label (for example `Researcher`, `Coder`, `Reviewer`).
    pub(crate) role: String,
    /// Human-readable summary describing what this sub-agent owns.
    #[new(skip)]
    pub(crate) description: String,
    /// Optional custom [`ModelProviderProfile`] ID (empty inherits the active model).
    #[new(skip)]
    pub(crate) model_profile_id: String,
    /// Custom system instructions injected when this sub-agent executes a turn.
    #[new(skip)]
    pub(crate) system_prompt: String,
    /// Workspace isolation strategy (`Inherit`, `Share`, `Branch`).
    #[get(type(copy))]
    pub(crate) workspace_mode: SwarmWorkspaceMode,
    /// When `true`, forces read-only execution (`PermissionMode::PlanReadOnly`).
    #[get(type(copy))]
    pub(crate) read_only: bool,
    /// Optional allow-list of permitted tool names (empty permits all workspace/plugin tools).
    #[new(skip)]
    pub(crate) allowed_tools: Vec<String>,
    /// Maximum tool-calling iterations permitted per turn (`1..=64`, default `12`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) max_tool_steps: usize,
    /// Whether this profile is currently enabled for spawning and auto-routing.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Whether this sub-agent may spawn helper sub-agents or hand off to peers.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) can_delegate: bool,
}

/// Persistent collection of user-defined sub-agent profiles and collaboration guardrails (strictly zero built-in prompts on default).
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SubAgentConfigStore {
    /// Ordered user-configured or dynamically registered sub-agent profiles.
    pub(crate) profiles: Vec<SubAgentProfile>,
    /// Maximum concurrent background sub-agents (`1..=16`, default `4`).
    #[get(type(copy))]
    pub(crate) max_concurrent_agents: usize,
    /// Maximum peer-to-peer `@mention` collaboration hops per round (`1..=20`, default `6`).
    #[get(type(copy))]
    pub(crate) max_handoff_hops: usize,
    /// Whether board posts automatically wake and route `@mentioned` sub-agents (default `true`).
    #[get(type(copy))]
    pub(crate) auto_route_mentions: bool,
}

/// Recorded peer-to-peer `@mention` handoff event emitted during a multi-agent collaboration round.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SubAgentHandoffEvent {
    /// Shared board message sequence number that triggered or recorded this handoff.
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Roster name of the sending agent.
    pub(crate) from_agent: String,
    /// Roster name of the receiving agent.
    pub(crate) to_agent: String,
    /// Message or summary handed off between the agents.
    pub(crate) message: String,
    /// One-based collaboration hop counter bounded by `max_handoff_hops`.
    #[get(type(copy))]
    pub(crate) hop: usize,
    /// Formatted event timestamp string.
    pub(crate) timestamp: String,
}

/// Concrete request payload for dispatching a sub-agent turn (synchronously or asynchronously).
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SubAgentDispatchRequest {
    /// Target sub-agent roster name.
    pub(crate) agent_name: String,
    /// Sub-agent functional role label.
    pub(crate) role: String,
    /// Specific task brief or handoff instructions.
    pub(crate) brief: String,
    /// Optional model profile ID override (empty inherits active model).
    #[new(skip)]
    pub(crate) model_profile_id: String,
    /// Custom system prompt applied to this sub-agent turn.
    #[new(skip)]
    pub(crate) system_prompt: String,
    /// Workspace isolation strategy (`Inherit`, `Share`, `Branch`).
    #[get(type(copy))]
    pub(crate) workspace_mode: SwarmWorkspaceMode,
    /// Whether this dispatch enforces read-only execution.
    #[get(type(copy))]
    pub(crate) read_only: bool,
    /// Maximum tool-calling iterations permitted during this turn.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) max_tool_steps: usize,
    /// Roster name of the requester (`coordinator` or delegating agent).
    pub(crate) requested_by: String,
    /// Owning conversation thread identifier for per-session topology isolation.
    #[new(skip)]
    #[serde(default)]
    pub(crate) thread_id: String,
}

/// Result summary emitted by a single sub-agent execution turn.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SubAgentTurnOutcome {
    /// Roster name of the sub-agent that executed the turn.
    pub(crate) agent_name: String,
    /// `true` when the turn succeeded without fatal runtime error.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Assistant Markdown output emitted by the sub-agent.
    pub(crate) output: String,
    /// Diagnostic error message when `ok` is `false`.
    pub(crate) error: String,
    /// Deduplicated `@mention` targets extracted from `output`.
    pub(crate) mentions: Vec<String>,
    /// Shared board sequence number recorded for this reply (`0` if not posted).
    #[get(type(copy))]
    pub(crate) board_seq: u64,
    /// Wall-clock duration in milliseconds for this turn.
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
}

/// Live status and output record tracked for an asynchronously scheduled sub-agent task.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AsyncSubAgentTaskRecord {
    /// Unique monotonic task identifier (for example `"task-1"`).
    pub(crate) task_id: String,
    /// Target sub-agent roster name.
    pub(crate) agent_name: String,
    /// Functional role of the dispatched sub-agent.
    pub(crate) role: String,
    /// Assignment brief supplied when the task was queued.
    pub(crate) brief: String,
    /// Current lifecycle state (`Queued`, `Running`, `Waiting`, `Completed`, `Failed`, `TimedOut`, `Cancelled`).
    #[get(type(copy))]
    pub(crate) state: AsyncSubAgentTaskState,
    /// Captured final output once the task completes.
    #[new(skip)]
    pub(crate) output: String,
    /// Captured error diagnostic when the task fails or is cancelled.
    #[new(skip)]
    pub(crate) error: String,
    /// Formatted timestamp when the task was created.
    pub(crate) created_at: String,
    /// Formatted timestamp when the task entered a terminal state.
    #[new(skip)]
    pub(crate) finished_at: String,
    /// Elapsed wall-clock duration in milliseconds once terminal.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Owning conversation thread identifier isolating this task in its session topology.
    #[new(skip)]
    #[serde(default)]
    pub(crate) thread_id: String,
}

/// Aggregated outcome returned when waiting on one or more asynchronous sub-agent tasks.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AsyncSubAgentWaitResult {
    /// Target task records that reached a terminal state before returning.
    pub(crate) completed: Vec<AsyncSubAgentTaskRecord>,
    /// Target task IDs still non-terminal when returning (`Any` early wakeup or timeout).
    pub(crate) pending_task_ids: Vec<String>,
    /// `true` when the wait barrier returned because its timeout elapsed.
    #[get(type(copy))]
    pub(crate) timed_out: bool,
}

/// Structured sub-agent directive parsed from an AI Markdown fenced block (`subagent` / `agent-spawn`).
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct AiSubAgentDirective {
    /// Requested action verb (`Define`, `Spawn`, `DispatchBatch`, `Wait`).
    #[get(type(copy))]
    pub(crate) action: AiSubAgentDirectiveAction,
    /// Target sub-agent roster name.
    pub(crate) name: String,
    /// Optional functional role label for dynamic agent creation.
    pub(crate) role: String,
    /// Task brief assigned to the spawned sub-agent.
    pub(crate) brief: String,
    /// Optional custom system prompt for a dynamically defined sub-agent.
    #[new(skip)]
    pub(crate) system_prompt: String,
    /// Optional model profile ID override.
    #[new(skip)]
    pub(crate) model_profile_id: String,
    /// Workspace isolation strategy (`Inherit`, `Share`, `Branch`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) workspace_mode: SwarmWorkspaceMode,
    /// Whether the dynamically defined or spawned sub-agent runs read-only.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) read_only: bool,
    /// Wait barrier mode when `action == AiSubAgentDirectiveAction::Wait`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) wait_mode: AsyncSubAgentWaitMode,
    /// Wait timeout in milliseconds when `action == AiSubAgentDirectiveAction::Wait`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) timeout_ms: u64,
    /// Target async task IDs when `action == AiSubAgentDirectiveAction::Wait`.
    #[new(skip)]
    pub(crate) task_ids: Vec<String>,
    /// Nested child directives when `action == AiSubAgentDirectiveAction::DispatchBatch`.
    #[new(skip)]
    pub(crate) agents: Vec<AiSubAgentDirective>,
}
