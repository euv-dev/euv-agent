/// Default maximum token budget allocated to a rendered `<mission_anchor>` recency block.
pub const DEFAULT_MISSION_ANCHOR_MAX_TOKENS: usize = 320;

/// Approximate characters per token used for deterministic offline budget estimation.
pub const COORD_CHARS_PER_TOKEN: usize = 4;

/// Maximum character length allowed for a compact [`HandoverReport`] summary returned to the parent agent.
pub const HANDOVER_SUMMARY_MAX_CHARS: usize = 600;

/// Maximum character length preserved when auto-initializing `TaskCharter::goal` from the first user prompt.
pub const CHARTER_GOAL_MAX_CHARS: usize = 240;

/// Default maximum tool-calling rounds assigned to a scoped [`WorkContract`].
pub const DEFAULT_WORK_CONTRACT_MAX_ROUNDS: usize = 16;

/// Default token budget assigned to a scoped [`WorkContract`].
pub const DEFAULT_WORK_CONTRACT_TOKEN_BUDGET: u32 = 16_000;

/// Opening XML tag wrapping the recency attention anchor block.
pub const MISSION_ANCHOR_OPEN_TAG: &str = "<mission_anchor>";

/// Closing XML tag wrapping the recency attention anchor block.
pub const MISSION_ANCHOR_CLOSE_TAG: &str = "</mission_anchor>";

/// Markdown heading introducing the verbatim preserved Mission Charter inside compacted context summaries.
pub const COMPACT_CHARTER_HEADING: &str = "### Mission Charter (Preserved)";

/// Prefix generating sequential charter milestone identifiers (`m-1`, `m-2`, ...).
pub const MILESTONE_ID_PREFIX: &str = "m-";

/// Checkbox marker for a pending milestone.
pub const MILESTONE_MARK_PENDING: &str = "[ ]";

/// Checkbox marker for an in-progress milestone.
pub const MILESTONE_MARK_IN_PROGRESS: &str = "[>]";

/// Checkbox marker for a completed milestone.
pub const MILESTONE_MARK_DONE: &str = "[x]";

/// Checkbox marker for a blocked milestone.
pub const MILESTONE_MARK_BLOCKED: &str = "[!]";

/// Canonical string token for `MilestoneStatus::Pending`.
pub const MILESTONE_STATUS_PENDING: &str = "pending";

/// Canonical string token for `MilestoneStatus::InProgress`.
pub const MILESTONE_STATUS_IN_PROGRESS: &str = "in_progress";

/// Canonical string token for `MilestoneStatus::Done`.
pub const MILESTONE_STATUS_DONE: &str = "done";

/// Canonical string token for `MilestoneStatus::Blocked`.
pub const MILESTONE_STATUS_BLOCKED: &str = "blocked";

/// Canonical string token for `AgentCoordinationRole::Coordinator`.
pub const COORD_ROLE_COORDINATOR: &str = "coordinator";

/// Canonical string token for `AgentCoordinationRole::Builder`.
pub const COORD_ROLE_BUILDER: &str = "builder";

/// Canonical string token for `AgentCoordinationRole::Researcher`.
pub const COORD_ROLE_RESEARCHER: &str = "researcher";

/// Canonical string token for `AgentCoordinationRole::Reviewer`.
pub const COORD_ROLE_REVIEWER: &str = "reviewer";

/// Canonical string token for `AgentCoordinationRole::PlanReadOnly`.
pub const COORD_ROLE_PLAN: &str = "plan_read_only";

/// Display title for `AgentCoordinationRole::Coordinator`.
pub const COORD_ROLE_LABEL_COORDINATOR: &str = "Coordinator";

/// Display title for `AgentCoordinationRole::Builder`.
pub const COORD_ROLE_LABEL_BUILDER: &str = "Builder";

/// Display title for `AgentCoordinationRole::Researcher`.
pub const COORD_ROLE_LABEL_RESEARCHER: &str = "Researcher";

/// Display title for `AgentCoordinationRole::Reviewer`.
pub const COORD_ROLE_LABEL_REVIEWER: &str = "Reviewer";

/// Display title for `AgentCoordinationRole::PlanReadOnly`.
pub const COORD_ROLE_LABEL_PLAN: &str = "Plan (Read-Only)";

/// Canonical token for `ToolDomain::Core`.
pub const TOOL_DOMAIN_CORE: &str = "core";

/// Canonical token for `ToolDomain::WorkspaceRead`.
pub const TOOL_DOMAIN_WORKSPACE_READ: &str = "workspace_read";

/// Canonical token for `ToolDomain::WorkspaceWrite`.
pub const TOOL_DOMAIN_WORKSPACE_WRITE: &str = "workspace_write";

/// Canonical token for `ToolDomain::Shell`.
pub const TOOL_DOMAIN_SHELL: &str = "shell";

/// Canonical token for `ToolDomain::ClientControl`.
pub const TOOL_DOMAIN_CLIENT_CONTROL: &str = "client_control";

/// Canonical token for `ToolDomain::Schedule`.
pub const TOOL_DOMAIN_SCHEDULE: &str = "schedule";

/// Canonical token for `ToolDomain::Voice`.
pub const TOOL_DOMAIN_VOICE: &str = "voice";

/// Canonical token for `ToolDomain::Analytics`.
pub const TOOL_DOMAIN_ANALYTICS: &str = "analytics";

/// Canonical token for `ToolDomain::SubAgent`.
pub const TOOL_DOMAIN_SUBAGENT: &str = "subagent";

/// Canonical token for `ToolDomain::Mcp`.
pub const TOOL_DOMAIN_MCP: &str = "mcp";

/// Canonical token for `ToolDomain::A2a`.
pub const TOOL_DOMAIN_A2A: &str = "a2a";

/// Canonical token for `ToolDomain::ComputerUse`.
pub const TOOL_DOMAIN_COMPUTER_USE: &str = "computer_use";

/// Canonical token for `ToolDomain::Network`.
pub const TOOL_DOMAIN_NETWORK: &str = "network";

/// Canonical token for `ToolDomain::ExternalWrite`.
pub const TOOL_DOMAIN_EXTERNAL_WRITE: &str = "external_write";

/// Canonical token for `ToolDomain::Memory`.
pub const TOOL_DOMAIN_MEMORY: &str = "memory";

/// Canonical token for `ToolDomain::System`.
pub const TOOL_DOMAIN_SYSTEM: &str = "system";

/// Base display name for `BudgetTier::Normal`.
pub const BUDGET_TIER_NAME_NORMAL: &str = "Normal";

/// Base display name for `BudgetTier::AggressiveFold`.
pub const BUDGET_TIER_NAME_AGGRESSIVE_FOLD: &str = "Aggressive Fold";

/// Canonical default label for `BudgetTier::Normal` (`80%` default compaction threshold).
pub const BUDGET_TIER_NORMAL: &str = "Normal (<80%)";

/// Canonical default label for `BudgetTier::AggressiveFold` (`80%` default compaction threshold).
pub const BUDGET_TIER_AGGRESSIVE_FOLD: &str = "Aggressive Fold (<80%)";

/// Canonical label for `BudgetTier::CompactRequired`.
pub const BUDGET_TIER_COMPACT_REQUIRED: &str = "Compact Threshold";

/// Canonical string token for `HandoverStatus::Completed`.
pub const HANDOVER_STATUS_COMPLETED: &str = "completed";

/// Canonical string token for `HandoverStatus::Partial`.
pub const HANDOVER_STATUS_PARTIAL: &str = "partial";

/// Canonical string token for `HandoverStatus::Blocked`.
pub const HANDOVER_STATUS_BLOCKED: &str = "blocked";

/// Canonical string token for `HandoverStatus::Failed`.
pub const HANDOVER_STATUS_FAILED: &str = "failed";

/// Suffix appended when truncating long text to a character budget.
pub const COORD_ELLIPSIS: &str = "...";

/// Default maximum token budget for the compact [`TaskCharter`] summary forwarded to sub-agent workers (`500` tokens).
pub const DEFAULT_WORKER_CHARTER_MAX_TOKENS: usize = 500;

/// Default soft context occupancy threshold percentage (`90%`) when archived transcript retrieval is enabled.
pub const COMPACT_SOFT_THRESHOLD_PCT: u8 = 90;

/// Default fallback auto-compaction occupancy threshold percentage (`90%`) when archived transcript retrieval is disabled.
pub const COMPACT_FALLBACK_THRESHOLD_PCT: u8 = 90;

/// Divisor capping reserved output tokens at `window / 4` when computing `L_max`.
pub const COMPACT_OUTPUT_RESERVE_DIVISOR: u64 = 4;

/// Maximum token budget granted to an asynchronous background compaction summary (`25_000` tokens).
pub const COMPACT_ASYNC_SUMMARY_MAX_TOKENS: u64 = 25_000;

/// Minimum token budget granted to an asynchronous background compaction summary (`256` tokens).
pub const COMPACT_ASYNC_SUMMARY_MIN_TOKENS: u64 = 256;

/// Divisor computing `0.2 * L_soft` (`L_soft / 5`) for asynchronous background compaction summaries.
pub const COMPACT_ASYNC_SUMMARY_SOFT_DIVISOR: u64 = 5;

/// Maximum token budget for a bounded [`HandoverReport`] `body` (`4_000` tokens).
pub const HANDOVER_MAX_TOKENS: usize = 4_000;

/// Leading head token budget retained when truncating an oversized [`HandoverReport`] `body` (`800` tokens).
pub const HANDOVER_HEAD_TOKENS: usize = 800;

/// Trailing tail token budget retained when truncating an oversized [`HandoverReport`] `body` (`800` tokens).
pub const HANDOVER_TAIL_TOKENS: usize = 800;

/// Maximum character budget for a bounded [`HandoverReport`] `body` (`16_000` chars).
pub const HANDOVER_MAX_CHARS: usize = HANDOVER_MAX_TOKENS * COORD_CHARS_PER_TOKEN;

/// Leading head character budget retained when truncating an oversized [`HandoverReport`] `body` (`3_200` chars).
pub const HANDOVER_HEAD_CHARS: usize = HANDOVER_HEAD_TOKENS * COORD_CHARS_PER_TOKEN;

/// Trailing tail character budget retained when truncating an oversized [`HandoverReport`] `body` (`3_200` chars).
pub const HANDOVER_TAIL_CHARS: usize = HANDOVER_TAIL_TOKENS * COORD_CHARS_PER_TOKEN;

/// Keyword fragment matching researcher role labels.
pub(crate) const ROLE_MATCH_RESEARCH: &str = "research";

/// Keyword fragment matching explorer role labels.
pub(crate) const ROLE_MATCH_EXPLOR: &str = "explor";

/// Keyword fragment matching analyst role labels.
pub(crate) const ROLE_MATCH_ANALYST: &str = "analyst";

/// Keyword fragment matching reviewer role labels.
pub(crate) const ROLE_MATCH_REVIEW: &str = "review";

/// Keyword fragment matching auditor role labels.
pub(crate) const ROLE_MATCH_AUDIT: &str = "audit";

/// Keyword fragment matching verifier role labels.
pub(crate) const ROLE_MATCH_VERIF: &str = "verif";

/// Keyword fragment matching coordinator role labels.
pub(crate) const ROLE_MATCH_COORD: &str = "coord";

/// Keyword fragment matching architect role labels.
pub(crate) const ROLE_MATCH_LEAD: &str = "lead";

/// Keyword fragment matching planner role labels.
pub(crate) const ROLE_MATCH_PLAN: &str = "plan";

/// Keyword alias for active milestone status.
pub(crate) const MILESTONE_ALIAS_ACTIVE: &str = "active";

/// Keyword alias for running milestone status.
pub(crate) const MILESTONE_ALIAS_WORKING: &str = "working";

/// Keyword alias for completed milestone status.
pub(crate) const MILESTONE_ALIAS_COMPLETE: &str = "complete";

/// Keyword alias for completed milestone status (`completed`).
pub(crate) const MILESTONE_ALIAS_COMPLETED: &str = "completed";

/// Keyword alias for finished milestone status.
pub(crate) const MILESTONE_ALIAS_FINISHED: &str = "finished";

/// Keyword alias for stalled milestone status.
pub(crate) const MILESTONE_ALIAS_STUCK: &str = "stuck";

/// Handover instruction appended to scoped sub-agent [`WorkContract`] prompts.
pub(crate) const WORK_CONTRACT_HANDOVER_DIRECTIVE: &str = "Provide a complete, clear final answer for the child session listing touched files, verified evidence, and any open risks; a compact handover summary (<= 600 chars) is automatically distilled for parent context without dumping raw logs.";

/// Label when no owned paths are specified in a [`WorkContract`].
pub(crate) const WORK_CONTRACT_PATHS_ANY: &str = "(read-only / advisory)";

/// Fallback handover summary when raw sub-agent output was empty.
pub(crate) const HANDOVER_EMPTY_SUMMARY: &str = "Sub-agent finished with empty output.";

/// Alternate token alias for `ToolDomain::WorkspaceRead` (`read`).
pub(crate) const DOMAIN_ALIAS_READ: &str = "read";

/// Alternate token alias for `ToolDomain::WorkspaceRead` (`files`).
pub(crate) const DOMAIN_ALIAS_FILES: &str = "files";

/// Alternate token alias for `ToolDomain::WorkspaceWrite` (`write`).
pub(crate) const DOMAIN_ALIAS_WRITE: &str = "write";

/// Alternate token alias for `ToolDomain::WorkspaceWrite` (`edit`).
pub(crate) const DOMAIN_ALIAS_EDIT: &str = "edit";

/// Alternate token alias for `ToolDomain::Shell` (`exec`).
pub(crate) const DOMAIN_ALIAS_EXEC: &str = "exec";

/// Alternate token alias for `ToolDomain::Shell` (`terminal`).
pub(crate) const DOMAIN_ALIAS_TERMINAL: &str = "terminal";

/// Alternate token alias for `ToolDomain::ClientControl` (`client`).
pub(crate) const DOMAIN_ALIAS_CLIENT: &str = "client";

/// Alternate token alias for `ToolDomain::Schedule` (`schedules`).
pub(crate) const DOMAIN_ALIAS_SCHEDULES: &str = "schedules";

/// Alternate token alias for `ToolDomain::Schedule` (`cron`).
pub(crate) const DOMAIN_ALIAS_CRON: &str = "cron";

/// Alternate token alias for `ToolDomain::SubAgent` (`swarm`).
pub(crate) const DOMAIN_ALIAS_SWARM: &str = "swarm";

/// Alternate token alias for `ToolDomain::A2a` (`agent2agent`).
pub(crate) const DOMAIN_ALIAS_AGENT2AGENT: &str = "agent2agent";

/// Alternate token alias for `ToolDomain::ComputerUse` (`desktop`).
pub(crate) const DOMAIN_ALIAS_DESKTOP: &str = "desktop";

/// Alternate token alias for `ToolDomain::Network` (`web`).
pub(crate) const DOMAIN_ALIAS_WEB: &str = "web";

/// Alternate token alias for `ToolDomain::Network` (`http`).
pub(crate) const DOMAIN_ALIAS_HTTP: &str = "http";

/// Alternate token alias for `ToolDomain::ExternalWrite` (`external`).
pub(crate) const DOMAIN_ALIAS_EXTERNAL: &str = "external";

/// Alternate token alias for `HandoverStatus::Completed` (`done`).
pub(crate) const HANDOVER_ALIAS_DONE: &str = "done";

/// Alternate token alias for `HandoverStatus::Failed` (`error`).
pub(crate) const HANDOVER_ALIAS_ERROR: &str = "error";

/// Alternate token alias for `HandoverStatus::Failed` (`fail`).
pub(crate) const HANDOVER_ALIAS_FAIL: &str = "fail";

/// Alternate token alias for `MilestoneStatus::InProgress` (`in-progress`).
pub(crate) const MILESTONE_ALIAS_IN_PROGRESS_DASH: &str = "in-progress";

/// Alternate token alias for `MilestoneStatus::InProgress` (`wip`).
pub(crate) const MILESTONE_ALIAS_WIP: &str = "wip";

/// Alternate token alias for `MilestoneStatus::Done` (`passed`).
pub(crate) const MILESTONE_ALIAS_PASSED: &str = "passed";

/// Prefix indicating an error or failure line inside raw sub-agent output.
pub(crate) const HANDOVER_DETECT_BLOCKED: &str = "blocked";

/// Prefix indicating a failure line inside raw sub-agent output.
pub(crate) const HANDOVER_DETECT_FAILED: &str = "failed:";

/// Markdown heading introducing invalidated constraints inside compacted charter sections.
pub(crate) const COMPACT_INVALIDATED_HEADING: &str = "#### Invalidated Constraints";

/// Markdown heading introducing superseded decisions inside compacted charter sections.
pub(crate) const COMPACT_SUPERSEDED_HEADING: &str = "#### Superseded Decisions";

/// Markdown heading introducing open questions inside compacted charter sections.
pub(crate) const COMPACT_OPEN_QUESTIONS_HEADING: &str = "#### Open Questions";

/// Section label introducing the compact charter summary inside a worker [`WorkContract`] prompt.
pub(crate) const WORK_CONTRACT_CHARTER_HEADING: &str = "Working-State Charter:";

/// Section label introducing completion criteria inside a worker [`WorkContract`] prompt.
pub(crate) const WORK_CONTRACT_DONE_WHEN_HEADING: &str = "Done When:";

/// Marker inserted between the retained head and tail of a truncated [`HandoverReport`] `body`.
pub(crate) const HANDOVER_TRUNCATED_MARKER: &str = "\n... [truncated; see transcript_ref] ...\n";
