use super::*;

/// Single milestone entry tracked inside a [`TaskCharter`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct CharterMilestone {
    /// Stable short identifier (for example `"m-1"`).
    pub(crate) id: String,
    /// Concise imperative milestone title.
    pub(crate) title: String,
    /// Current lifecycle status (`Pending`, `InProgress`, `Done`, or `Blocked`).
    #[get(type(copy))]
    pub(crate) status: MilestoneStatus,
    /// Optional owning agent handle (`"main"` or sub-agent name).
    #[new(skip)]
    pub(crate) owner: String,
    /// Optional concise verification evidence recorded upon completion.
    #[new(skip)]
    pub(crate) evidence: String,
}

/// Deduplicated verified workspace fact published on the shared coordination blackboard and preserved across compactions.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct BlackboardFact {
    /// Normalized canonical fact key (for example `"build.command"` or `"api.wire_count"`).
    pub(crate) key: String,
    /// Compact verified fact value.
    pub(crate) value: String,
    /// Agent roster handle that verified and published this fact.
    pub(crate) source_agent: String,
    /// Monotonic blackboard revision when this fact was last updated.
    #[get(type(copy))]
    pub(crate) revision: u64,
}

/// Property-rights path lease claimed by an agent to prevent parallel edit collisions.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct TerritoryLease {
    /// Normalized workspace-relative file or directory path prefix.
    pub(crate) path_prefix: String,
    /// Owning agent roster handle holding this lease.
    pub(crate) owner_agent: String,
    /// `true` for exclusive write ownership; `false` for shared read lease.
    #[get(type(copy))]
    pub(crate) exclusive: bool,
    /// Monotonic blackboard revision when this lease was acquired.
    #[get(type(copy))]
    pub(crate) acquired_revision: u64,
}

/// Compaction-proof Mission Charter pinning user goals, hard red-line constraints, milestones, decisions, and verified facts across long-running sessions.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct TaskCharter {
    /// Original user mission goal preserved verbatim across context compactions.
    pub(crate) goal: String,
    /// Non-negotiable constraints and red lines that must never be violated or dropped.
    #[new(skip)]
    pub(crate) hard_constraints: Vec<String>,
    /// Ordered checklist of execution milestones.
    #[new(skip)]
    pub(crate) milestones: Vec<CharterMilestone>,
    /// Pinned architectural or workflow decisions already settled.
    #[new(skip)]
    pub(crate) decisions_made: Vec<String>,
    /// Compact verified workspace facts retained across compactions.
    #[new(skip)]
    pub(crate) verified_facts: Vec<BlackboardFact>,
    /// Active immediate next step keeping attention anchored at the recency edge.
    #[new(skip)]
    pub(crate) current_focus: String,
    /// Number of context compactions survived by this charter.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) compaction_count: u32,
    /// Monotonic revision counter incremented on every charter mutation.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) revision: u64,
}

/// Scoped structured work order handed to a sub-agent instead of dumping raw parent chat history.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct WorkContract {
    /// Unique task identifier for tracking and handover correlation.
    pub(crate) task_id: String,
    /// Target sub-agent roster name.
    pub(crate) agent_name: String,
    /// Authorized societal division-of-labor role controlling tool access.
    #[get(type(copy))]
    pub(crate) role: AgentCoordinationRole,
    /// Concrete single-purpose objective assigned to this sub-agent.
    pub(crate) objective: String,
    /// Explicit file or directory paths owned by this sub-agent.
    #[new(skip)]
    pub(crate) owned_paths: Vec<String>,
    /// Hard constraints inherited from the parent [`TaskCharter`].
    #[new(skip)]
    pub(crate) constraints: Vec<String>,
    /// Relevant verified facts drawn from the shared blackboard.
    #[new(skip)]
    pub(crate) relevant_facts: Vec<BlackboardFact>,
    /// Maximum tool-calling rounds permitted for this work order.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) max_tool_rounds: usize,
    /// Token budget ceiling assigned to this work order.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) token_budget: u32,
}

/// Compact structured handover report returned by a sub-agent so raw worker logs never bloat parent context.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct HandoverReport {
    /// Task identifier matching the originating [`WorkContract`].
    pub(crate) task_id: String,
    /// Reporting sub-agent roster name.
    pub(crate) agent_name: String,
    /// Terminal completion status of the work order.
    #[get(type(copy))]
    pub(crate) status: HandoverStatus,
    /// Concise summary strictly capped to `<= 600` characters.
    pub(crate) summary: String,
    /// Workspace-relative file paths created or modified by the sub-agent.
    #[new(skip)]
    pub(crate) touched_files: Vec<String>,
    /// Concise verified evidence items (tests run, checks passed, key facts).
    #[new(skip)]
    pub(crate) verified_evidence: Vec<String>,
    /// Remaining risks, follow-ups, or blockers requiring parent attention.
    #[new(skip)]
    pub(crate) open_risks: Vec<String>,
}

/// Cumulative coordination efficiency and reliability metrics tracked per thread.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct CoordinationMetrics {
    /// Estimated prompt tokens saved by role- and intent-scoped tool schema filtering.
    #[get(type(copy))]
    pub(crate) schema_tokens_saved: u64,
    /// Estimated prompt tokens saved by progressive observation folding of stale tool results.
    #[get(type(copy))]
    pub(crate) folded_tokens_saved: u64,
    /// Estimated context tokens reclaimed via charter-preserving context compaction.
    #[get(type(copy))]
    pub(crate) compaction_tokens_saved: u64,
    /// Total tool calls attempted during coordinated execution.
    #[get(type(copy))]
    pub(crate) tool_calls_attempted: u64,
    /// Total tool calls that completed without error.
    #[get(type(copy))]
    pub(crate) tool_calls_succeeded: u64,
    /// Total tool calls whose malformed JSON or aliased parameters were automatically repaired pre-flight.
    #[get(type(copy))]
    pub(crate) tool_calls_repaired: u64,
    /// Total repeated-failure retry doom loops intercepted by the circuit-breaking advisor.
    #[get(type(copy))]
    pub(crate) doom_loops_prevented: u64,
    /// Number of tools emitted on the most recent LLM request after dynamic filtering.
    #[get(type(copy))]
    pub(crate) active_tool_count: usize,
    /// Total tools in the full catalog before dynamic filtering.
    #[get(type(copy))]
    pub(crate) total_tool_count: usize,
    /// Active three-tier fiscal budget state.
    #[get(type(copy))]
    pub(crate) budget_tier: BudgetTier,
    /// Total prompt input tokens served from provider KV/prompt cache across this thread or turn.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) cache_read_tokens: u64,
    /// Total prompt input tokens written into provider KV/prompt cache across this thread or turn.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) cache_creation_tokens: u64,
    /// Total prompt input tokens sent across all LLM steps (cached and uncached combined).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) total_prompt_tokens: u64,
    /// Total compaction-boundary prompt epoch refreshes committed across this thread or turn.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) prompt_refresh_count: u64,
}

/// Immutable UI-friendly snapshot of the shared coordination blackboard (active territory leases and verified facts).
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct CoordinationBlackboardSnapshot {
    /// Currently active workspace path leases.
    pub(crate) leases: Vec<TerritoryLease>,
    /// Deduplicated verified workspace facts.
    pub(crate) facts: Vec<BlackboardFact>,
    /// Current monotonic blackboard revision.
    #[get(type(copy))]
    pub(crate) revision: u64,
}
