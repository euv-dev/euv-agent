/// Hidden directory under a workspace root storing isolated Swarm worker checkouts.
pub const SWARM_WORKSPACES_DIR: &str = ".euv-swarm";

/// Git worktree subcommand keyword.
pub const GIT_SUBCMD_WORKTREE: &str = "worktree";

/// Git worktree add verb.
pub const GIT_WORKTREE_ADD: &str = "add";

/// Git worktree remove verb.
pub const GIT_WORKTREE_REMOVE: &str = "remove";

/// Git worktree detached HEAD flag for `Share` workspaces.
pub const GIT_FLAG_DETACH: &str = "--detach";

/// Git force removal flag for cleaning up killed Swarm worker worktrees.
pub const GIT_FLAG_FORCE: &str = "--force";

/// Git branch prefix for isolated `Branch` Swarm workers.
pub const SWARM_BRANCH_PREFIX: &str = "swarm/";

/// Git directory marker name indicating a repository root.
pub const GIT_DIR_MARKER: &str = ".git";

/// Persistent local JSON filename storing user sub-agent configurations (`~/.euv-agent/subagents.json`).
pub const SUBAGENTS_CONFIG_FILE_NAME: &str = "subagents.json";

/// Prefix for monotonic asynchronous sub-agent task identifiers (`task-1`, `task-2`, ...).
pub const ASYNC_TASK_ID_PREFIX: &str = "task-";

/// Diagnostic message recorded when an asynchronous sub-agent task is cancelled.
pub const ERR_SUBAGENT_CANCELLED: &str = "sub-agent task cancelled";

/// Diagnostic message recorded when an asynchronous sub-agent worker panics.
pub const ERR_SUBAGENT_PANICKED: &str = "sub-agent task panicked during execution";

/// Diagnostic returned when attempting native LLM sub-agent execution on WebAssembly.
pub const ERR_SUBAGENT_WASM_UNSUPPORTED: &str =
    "real sub-agent LLM execution requires a native runtime target";

/// Diagnostic returned when no configured model provider profile exists for a sub-agent turn.
pub const ERR_SUBAGENT_NO_MODEL: &str =
    "no configured model provider profile available for sub-agent execution";

/// Diagnostic returned when a requested sub-agent profile cannot be located.
pub const ERR_SUBAGENT_PROFILE_NOT_FOUND: &str = "sub-agent profile not found";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SUBAGENTS_TMP_EXT: &str = "tmp";
pub(crate) const FENCE_TRIPLE_BACKTICK: &str = "```";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCHEDULER_WORKER_THREADS: usize = 2;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCHEDULER_THREAD_NAME: &str = "euv-subagent";
#[cfg(test)]
pub(crate) const COLLAB_READONLY_RULE: &str =
    "Execution policy: READ-ONLY. Never modify workspace files or run mutating commands.";
#[cfg(test)]
pub(crate) const COLLAB_HANDOFF_RULE: &str = "Collaboration protocol: Address peer sub-agents via @name (or @coordinator when reporting final deliverables).";
#[cfg(test)]
pub(crate) const COLLAB_BOARD_EMPTY: &str = "(no unread board messages)";
pub(crate) const DEFAULT_DYNAMIC_ROLE: &str = "Specialist";

#[cfg(target_arch = "wasm32")]
pub(crate) const DEFAULT_SCHEDULER_TS: &str = "00:00:00";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_SCHEDULER_RUNTIME_UNAVAILABLE: &str =
    "async sub-agent tokio runtime unavailable";
pub(crate) const ERR_SUBAGENT_TOOL_NOT_ALLOWED: &str =
    "sub-agent tool call denied by allowed_tools contract";
pub(crate) const ERR_SUBAGENT_MAX_ROUNDS_EXCEEDED: &str =
    "sub-agent exceeded max_tool_rounds guardrail";
/// Error returned when a swarm worker name is not a single safe basename (rejects `.`, `..`, separators, NUL, and leading `-`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_SWARM_INVALID_MEMBER_NAME: &str =
    "swarm worker name must be a single safe directory basename";

pub(crate) const ERR_SUBAGENT_TOKEN_BUDGET_EXCEEDED: &str =
    "sub-agent exceeded token_budget guardrail";

/// Compact prefix applied to blackboard fact keys generated during handover finding ingestion.
pub(crate) const HANDOVER_FACT_KEY_PREFIX: &str = "hw:";

/// Fallback task identifier used when a handover report omits `task_id`.
pub(crate) const HANDOVER_DEFAULT_TASK_KEY: &str = "task";

/// Summary prefix recorded when a sub-agent pauses because a tool requires elevated authorization.
pub(crate) const HANDOVER_APPROVAL_BLOCKED_PREFIX: &str =
    "Sub-agent paused: elevated tool authorization required on parent thread";
