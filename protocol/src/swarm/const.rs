use super::*;

/// Canonical roster name for the swarm coordinator.
pub const SWARM_COORDINATOR_NAME: &str = "coordinator";

/// Reserved coordinator name prefix forbidden for spawned workers.
pub const SWARM_COORDINATOR_PREFIX: &str = "coordinator-";

/// Reserved broadcast target name forbidden for spawned workers.
pub const SWARM_RESERVED_ALL: &str = "all";

/// Maximum length of any swarm member name including numeric suffix.
pub const SWARM_MAX_MEMBER_NAME_LEN: usize = 24;

/// Maximum number of shared board messages retained per swarm session.
pub const SWARM_MAX_BOARD_MESSAGES: usize = 512;

/// Workspace mode tag for shared working copy inheritance.
pub const SWARM_WS_INHERIT: &str = "inherit";

/// Workspace mode tag for isolated working copy sharing repository object storage.
pub const SWARM_WS_SHARE: &str = "share";

/// Workspace mode tag for isolated git branch clone workspace.
pub const SWARM_WS_BRANCH: &str = "branch";

/// Display label for waiting swarm member state.
pub const SWARM_STATE_WAITING: &str = "Waiting";

/// Display label for actively working swarm member state.
pub const SWARM_STATE_WORKING: &str = "Working";

/// Display label for stopped revivable swarm member state.
pub const SWARM_STATE_STOPPED: &str = "Stopped";

/// Display label for permanently killed swarm member state.
pub const SWARM_STATE_KILLED: &str = "Killed";

/// Error when a non-coordinator attempts to rename the swarm.
pub const ERR_SWARM_COORDINATOR_ONLY_TITLE: &str = "only the coordinator may set the swarm title";

/// Error when a swarm member name is empty or exceeds 24 characters.
pub const ERR_SWARM_NAME_LENGTH: &str = "worker name must be 1 to 24 characters";

/// Error when a swarm member name contains disallowed characters or starts improperly.
pub const ERR_SWARM_NAME_CHARS: &str =
    "worker name must start with lowercase letter or digit and use only a-z, 0-9, -, _";

/// Error when a swarm member name collides with a reserved identifier.
pub const ERR_SWARM_NAME_RESERVED: &str =
    "worker name cannot be all, coordinator, or coordinator-*";

/// Error when attempting to spawn a worker with an already-existing roster name.
pub const ERR_SWARM_DUPLICATE_MEMBER: &str = "worker name already exists in swarm roster";

/// Error when referencing an unknown swarm member name.
pub const ERR_SWARM_MEMBER_NOT_FOUND: &str = "swarm member not found";

/// Error when a worker attempts to kill a member it did not spawn.
pub const ERR_SWARM_KILL_FORBIDDEN: &str = "worker may only kill helpers that it spawned";

/// Error when attempting to transition or revive a permanently killed worker.
pub const ERR_SWARM_MEMBER_KILLED: &str =
    "killed swarm worker cannot be revived; add a new worker instead";

/// Error when a brief or board message is empty.
pub const ERR_SWARM_EMPTY_BODY: &str = "swarm brief and board messages cannot be empty";

/// Default work group title created for newly spawned worker groups.
pub const SWARM_DEFAULT_GROUP_STATUS: &str = "active";

/// Default maximum tool-calling steps allowed per sub-agent turn, aligned with `DEFAULT_MAX_TOOL_CALLS` (`1_024_000`).
pub const SUBAGENT_DEFAULT_MAX_TOOL_STEPS: usize = DEFAULT_MAX_TOOL_CALLS;

/// Minimum clamped tool-calling steps per sub-agent turn.
pub const SUBAGENT_MIN_TOOL_STEPS: usize = 1;

/// Maximum clamped tool-calling steps per sub-agent turn (`10_000_000`).
pub const SUBAGENT_MAX_TOOL_STEPS: usize = 10_000_000;

/// Default maximum concurrent background sub-agents executed simultaneously (`8`).
pub const SUBAGENT_DEFAULT_MAX_CONCURRENT: usize = 8;

/// Minimum clamped concurrent sub-agent capacity.
pub const SUBAGENT_MIN_CONCURRENT: usize = 1;

/// Maximum clamped concurrent sub-agent capacity (`32` FIFO slots).
pub const SUBAGENT_MAX_CONCURRENT: usize = 32;

/// Default maximum peer-to-peer `@mention` collaboration handoff hops per round.
pub const SUBAGENT_DEFAULT_MAX_HANDOFF_HOPS: usize = 6;

/// Minimum clamped collaboration handoff hops per round.
pub const SUBAGENT_MIN_HANDOFF_HOPS: usize = 1;

/// Maximum clamped collaboration handoff hops per round.
pub const SUBAGENT_MAX_HANDOFF_HOPS: usize = 20;

/// Default asynchronous wait timeout in milliseconds (`60s`).
pub const SUBAGENT_DEFAULT_WAIT_TIMEOUT_MS: u64 = 60_000;

/// Sliding-window rate limit in seconds governing coalesced sub-agent report flushes (`60s`).
pub const SUBAGENT_COALESCE_RATE_LIMIT_SECS: u64 = 60;

/// Sliding-window rate limit in milliseconds governing coalesced sub-agent report flushes (`60_000ms`).
pub const SUBAGENT_COALESCE_RATE_LIMIT_MS: u64 = SUBAGENT_COALESCE_RATE_LIMIT_SECS * 1_000;

/// Canonical 90/10 coordinator token traffic share percentage (`10%`).
pub const SUBAGENT_PAIRING_COORD_TRAFFIC_PCT: u8 = 10;

/// Canonical 90/10 worker token traffic share percentage (`90%`).
pub const SUBAGENT_PAIRING_WORKER_TRAFFIC_PCT: u8 = 90;

/// Default human-readable name for the recommended 90/10 pairing preset.
pub const SUBAGENT_PAIRING_PRESET_NAME: &str = "90/10 Frontier Coordinator + Fast Worker";

/// Worker-to-coordinator weighted unit-cost percentage threshold (`200%` = `2x`) flagging an inverted pairing.
pub const SUBAGENT_PAIRING_INVERSION_PCT: u32 = 200;

/// Starter template kind identifier for a read-only researcher sub-agent.
pub const SUBAGENT_TEMPLATE_RESEARCHER: &str = "researcher";

/// Starter template kind identifier for a branch-isolated coder sub-agent.
pub const SUBAGENT_TEMPLATE_CODER: &str = "coder";

/// Starter template kind identifier for a read-only code reviewer sub-agent.
pub const SUBAGENT_TEMPLATE_REVIEWER: &str = "reviewer";

/// Starter template kind identifier for an integration/test verifier sub-agent.
pub const SUBAGENT_TEMPLATE_VERIFIER: &str = "verifier";

/// Canonical lowercase tag for the `Queued` async sub-agent task state.
pub const ASYNC_TASK_STATE_QUEUED: &str = "queued";

/// Canonical lowercase tag for the `Running` async sub-agent task state.
pub const ASYNC_TASK_STATE_RUNNING: &str = "running";

/// Canonical lowercase tag for the `Waiting` async sub-agent task state.
pub const ASYNC_TASK_STATE_WAITING: &str = "waiting";

/// Canonical lowercase tag for the `Completed` async sub-agent task state.
pub const ASYNC_TASK_STATE_COMPLETED: &str = "completed";

/// Canonical lowercase tag for the `Failed` async sub-agent task state.
pub const ASYNC_TASK_STATE_FAILED: &str = "failed";

/// Canonical lowercase tag for the `TimedOut` async sub-agent task state.
pub const ASYNC_TASK_STATE_TIMED_OUT: &str = "timed_out";

/// Canonical lowercase tag for the `Cancelled` async sub-agent task state.
pub const ASYNC_TASK_STATE_CANCELLED: &str = "cancelled";

/// Display label for `Queued` async sub-agent task state.
pub const ASYNC_TASK_LABEL_QUEUED: &str = "Queued";

/// Display label for `Running` async sub-agent task state.
pub const ASYNC_TASK_LABEL_RUNNING: &str = "Running";

/// Display label for `Waiting` async sub-agent task state.
pub const ASYNC_TASK_LABEL_WAITING: &str = "Waiting";

/// Display label for `Completed` async sub-agent task state.
pub const ASYNC_TASK_LABEL_COMPLETED: &str = "Completed";

/// Display label for `Failed` async sub-agent task state.
pub const ASYNC_TASK_LABEL_FAILED: &str = "Failed";

/// Display label for `TimedOut` async sub-agent task state.
pub const ASYNC_TASK_LABEL_TIMED_OUT: &str = "Timed Out";

/// Display label for `Cancelled` async sub-agent task state.
pub const ASYNC_TASK_LABEL_CANCELLED: &str = "Cancelled";

/// Canonical lowercase identifier for waiting on all target async tasks.
pub const ASYNC_WAIT_MODE_ALL: &str = "all";

/// Canonical lowercase identifier for waking when any target async task completes.
pub const ASYNC_WAIT_MODE_ANY: &str = "any";

/// Canonical AI Markdown directive action defining a sub-agent profile.
pub const AI_DIRECTIVE_DEFINE: &str = "define";

/// Canonical AI Markdown directive action spawning a single sub-agent.
pub const AI_DIRECTIVE_SPAWN: &str = "spawn";

/// Canonical AI Markdown directive action dispatching a batch of sub-agents.
pub const AI_DIRECTIVE_DISPATCH_BATCH: &str = "dispatch_batch";

/// Canonical AI Markdown directive action waiting for async task IDs.
pub const AI_DIRECTIVE_WAIT: &str = "wait";

/// Markdown code-fence info tag for inline sub-agent JSON directives.
pub const AI_FENCE_TAG_SUBAGENT: &str = "subagent";

/// Alternate Markdown code-fence info tag for inline sub-agent spawn directives.
pub const AI_FENCE_TAG_AGENT_SPAWN: &str = "agent-spawn";

pub(crate) const SUBAGENT_FALLBACK_NAME: &str = "agent";
pub(crate) const SUBAGENT_ROLE_GENERAL: &str = "Specialist";
pub(crate) const SUBAGENT_ROLE_RESEARCHER: &str = "Researcher";
pub(crate) const SUBAGENT_DESC_RESEARCHER: &str =
    "Read-only codebase explorer gathering files, symbols, and architecture facts.";
pub(crate) const SUBAGENT_PROMPT_RESEARCHER: &str = "You are a read-only researcher sub-agent. Inspect files, search symbols, cite exact paths and line numbers, and hand off findings via @mention without modifying workspace files.";
pub(crate) const SUBAGENT_ROLE_CODER: &str = "Coder";
pub(crate) const SUBAGENT_DESC_CODER: &str =
    "Implementation specialist editing code inside an isolated shared workspace.";
pub(crate) const SUBAGENT_PROMPT_CODER: &str = "You are an implementation coder sub-agent. Make focused, minimal, standards-compliant edits within your owned files, verify builds, and @mention @reviewer or @coordinator when done.";
pub(crate) const SUBAGENT_ROLE_REVIEWER: &str = "Reviewer";
pub(crate) const SUBAGENT_DESC_REVIEWER: &str =
    "Read-only code reviewer auditing correctness, edge cases, and standards compliance.";
pub(crate) const SUBAGENT_PROMPT_REVIEWER: &str = "You are a read-only reviewer sub-agent. Audit diffs for correctness, safety, edge cases, and standards violations. Report concrete findings via @mention to the author or @coordinator.";
pub(crate) const SUBAGENT_ROLE_VERIFIER: &str = "Verifier";
pub(crate) const SUBAGENT_DESC_VERIFIER: &str =
    "Verification specialist running tests, linters, and cross-target checks.";
pub(crate) const SUBAGENT_PROMPT_VERIFIER: &str = "You are a verification sub-agent. Run formatting, clippy, unit tests, and target checks, then post objective pass/fail evidence to @coordinator.";
pub(crate) const TOOL_NAME_READ_FILE: &str = "read_file";
pub(crate) const TOOL_NAME_LIST_DIR: &str = "list_directory";
pub(crate) const TOOL_NAME_SEARCH: &str = "deepsearch_workspace";
pub(crate) const TOOL_NAME_RUN_CMD: &str = "run_command";
pub(crate) const CODE_FENCE_MARKER: &str = "```";
pub(crate) const AI_DIRECTIVE_BATCH_ALIAS: &str = "batch";
/// Model identifier fragments classifying lightweight/fast worker-tier models.
pub(crate) const MODEL_TIER_SMALL_TOKENS: [&str; 10] = [
    "flash", "mini", "nano", "haiku", "lite", "small", "tiny", "8b", "7b", "3b",
];
/// Model identifier fragments classifying frontier coordinator-tier models.
pub(crate) const MODEL_TIER_FRONTIER_TOKENS: [&str; 12] = [
    "opus", "pro", "ultra", "max", "sonnet", "gpt-5", "gpt-4o", "o1", "o3", "r1", "m4", "frontier",
];
/// Fallback pairing rationale when no provider profiles are configured yet.
pub(crate) const SUBAGENT_PAIRING_EMPTY_RATIONALE: &str = "Configure a frontier model for coordination (~10% traffic) and a fast low-cost model for workers (~90% traffic).";
/// Heading line introducing verbatim acceptance criteria in an immutable reviewer snapshot prompt.
pub(crate) const REVIEWER_SNAPSHOT_DONE_WHEN_HEADING: &str = "Done When:";
