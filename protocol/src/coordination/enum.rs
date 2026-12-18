use super::*;

/// Execution status of a single milestone tracked inside a [`TaskCharter`].
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneStatus {
    /// Milestone has not started yet.
    #[default]
    Pending,
    /// Milestone is currently being worked on.
    InProgress,
    /// Milestone is completed and verified.
    Done,
    /// Milestone is blocked by an external dependency or unresolved constraint.
    Blocked,
}

/// Societal division-of-labor role determining tool scope and write authority for an agent turn.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AgentCoordinationRole {
    /// Coordinates milestones, sub-agents, charter rules, and client control without unnecessary write tools.
    Coordinator,
    /// Implements code changes with workspace read/write and shell tools scoped by intent.
    #[default]
    Builder,
    /// Read-only investigator authorized for workspace reading, search, and read-only inspection only.
    Researcher,
    /// Read-only code reviewer and verifier authorized for inspection only.
    Reviewer,
    /// Read-only planning posture synchronized with `PermissionMode::PlanReadOnly`.
    PlanReadOnly,
}

/// Functional domain grouping agent tools for role-scoped dynamic schema filtering.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ToolDomain {
    /// Always-available coordination primitives (`update_task_charter`, `expand_toolset`, `load_skill`).
    #[default]
    Core,
    /// Read-only workspace inspection (`list_directory`, `read_file`, `search_files`, `client_open_file`).
    WorkspaceRead,
    /// Mutating workspace file operations (`edit_file`, `write_file`, `git_clone`).
    WorkspaceWrite,
    /// Shell execution (`run_command`).
    Shell,
    /// Host client UI, thread, theme, model, plugin, and preference control (`client_*`).
    ClientControl,
    /// Recurring task scheduling (`client_schedule_*`).
    Schedule,
    /// Local voice TTS/STT control (`client_voice_*`).
    Voice,
    /// Analytics, usage, and telemetry tools.
    Analytics,
    /// Sub-agent and swarm delegation tools.
    SubAgent,
    /// External Model Context Protocol (`MCP`) server tools.
    Mcp,
    /// Agent2Agent (`A2A`) remote agent discovery and task delegation tools.
    A2a,
    /// Desktop UI inspection and automation (`computer_use_*`).
    ComputerUse,
    /// Outbound network and web retrieval tools (`web_search`, `web_fetch`, `http_request_call`).
    Network,
    /// Mutating external or host side-effect tools and fail-closed default for unrecognized tools.
    ExternalWrite,
    /// Persistent cross-turn memory mutation tools (`memory_save`, `memory_delete`).
    Memory,
    /// Host or system integration tools outside the workspace boundary (`clipboard_read`).
    System,
}

/// Three-tier context fiscal budget governor state controlling observation folding and charter-preserving compaction.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum BudgetTier {
    /// Context occupancy below 60%: keep the newest 2 tool rounds at full fidelity and fold age >= 3 rounds.
    #[default]
    Normal,
    /// Context occupancy at or above 60% and below compaction threshold: aggressively fold all but the latest tool round.
    AggressiveFold,
    /// Context occupancy at or above compaction threshold: execute charter-preserving context compaction.
    CompactRequired,
}

/// Terminal completion posture reported inside a compact [`HandoverReport`].
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum HandoverStatus {
    /// Assigned objective finished and verified cleanly.
    #[default]
    Completed,
    /// Objective made progress with remaining items noted in `open_risks`.
    Partial,
    /// Execution stopped because of an unresolved blocker or territory conflict.
    Blocked,
    /// Execution terminated due to an error.
    Failed,
}
