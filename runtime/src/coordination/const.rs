#[cfg(not(target_arch = "wasm32"))]
use super::*;

/// Built-in coordination tool name updating the thread's compaction-proof [`TaskCharter`].
pub const TOOL_UPDATE_TASK_CHARTER: &str = "update_task_charter";

/// Built-in escape-hatch tool name requesting deferred authorized tool domains on demand.
pub const TOOL_EXPAND_TOOLSET: &str = "expand_toolset";

/// Built-in discovery tool name searching deferred authorized tools and returning schemas inside the tool result.
pub const TOOL_TOOL_SEARCH: &str = "tool_search";

/// Built-in proxy tool name invoking a deferred authorized MCP or extended tool without mutating top-level `tools`.
pub const TOOL_MCP_INVOKE: &str = "mcp_invoke";

/// Built-in retrieval tool name searching persisted pre-compaction transcript archives using BM25 and exact matching.
pub const TOOL_TRANSCRIPT_SEARCH: &str = "transcript_search";

/// Built-in retrieval tool name reading bounded turn/line ranges from persisted pre-compaction transcript archives.
pub const TOOL_TRANSCRIPT_READ: &str = "transcript_read";

/// Description emitted in the JSON schema for `update_task_charter`.
pub const TOOL_DESC_UPDATE_TASK_CHARTER: &str = "Pin or update the active TaskCharter goal, hard constraints, milestones, settled decisions, verified facts, or immediate focus so attention survives context compaction.";

/// Description emitted in the JSON schema for `expand_toolset`.
pub const TOOL_DESC_EXPAND_TOOLSET: &str =
    "Unlock additional authorized tool domains for the remainder of this turn.";

/// Description emitted in the JSON schema for `tool_search`.
pub const TOOL_DESC_TOOL_SEARCH: &str = "Search deferred authorized tools by keyword or server and return schemas inside this tool result without altering top-level tools.";

/// Description emitted in the JSON schema for `mcp_invoke`.
pub const TOOL_DESC_MCP_INVOKE: &str =
    "Invoke a deferred authorized MCP or extended tool by exact name with JSON arguments.";

/// Description emitted in the JSON schema for `transcript_search`.
pub const TOOL_DESC_TRANSCRIPT_SEARCH: &str = "Search persisted pre-compaction transcript archives for this thread using BM25 and exact matching, returning bounded snippets and segment IDs.";

/// Description emitted in the JSON schema for `transcript_read`.
pub const TOOL_DESC_TRANSCRIPT_READ: &str = "Read a bounded turn or 1-based line slice from a persisted pre-compaction transcript archive segment for this thread.";

/// Default number of most recent tool-calling rounds retained at full fidelity during observation folding.
pub const DEFAULT_OBSERVATION_KEEP_ROUNDS: usize = 8;

/// Aggressive number of most recent tool-calling rounds retained when context occupancy is >= 60%.
pub const AGGRESSIVE_OBSERVATION_KEEP_ROUNDS: usize = 3;

/// Context occupancy percentage triggering aggressive observation folding (`60%`).
pub const BUDGET_AGGRESSIVE_FOLD_PCT: u8 = 60;

/// Prefix tagging folded stale tool observation receipts.
pub const FOLDED_RECEIPT_PREFIX: &str = "[folded:";

/// Maximum summary character length included inside a folded tool observation receipt.
pub const FOLDED_SUMMARY_MAX_CHARS: usize = 180;

/// Status tag for succeeded folded tool observations.
pub const FOLDED_STATUS_OK: &str = "OK";

/// Status tag for failed folded tool observations.
pub const FOLDED_STATUS_ERR: &str = "ERR";

/// Consecutive failure threshold triggering strategy pivot and circuit-breaking guidance.
pub const CIRCUIT_BREAK_FAILURE_THRESHOLD: usize = 2;

/// Default maximum relevant blackboard facts attached to a sub-agent [`WorkContract`].
pub const DEFAULT_CONTRACT_MAX_FACTS: usize = 8;

/// JSON key `goal` for `update_task_charter`.
pub const CKEY_GOAL: &str = "goal";

/// JSON key `add_constraint` for `update_task_charter`.
pub const CKEY_ADD_CONSTRAINT: &str = "add_constraint";

/// JSON key `milestone_id` for `update_task_charter`.
pub const CKEY_MILESTONE_ID: &str = "milestone_id";

/// JSON key `milestone_title` for `update_task_charter`.
pub const CKEY_MILESTONE_TITLE: &str = "milestone_title";

/// JSON key `milestone_status` for `update_task_charter`.
pub const CKEY_MILESTONE_STATUS: &str = "milestone_status";

/// JSON key `milestone_owner` for `update_task_charter`.
pub const CKEY_MILESTONE_OWNER: &str = "milestone_owner";

/// JSON key `milestone_evidence` for `update_task_charter`.
pub const CKEY_MILESTONE_EVIDENCE: &str = "milestone_evidence";

/// JSON key `add_decision` for `update_task_charter`.
pub const CKEY_ADD_DECISION: &str = "add_decision";

/// JSON key `fact_key` for `update_task_charter`.
pub const CKEY_FACT_KEY: &str = "fact_key";

/// JSON key `fact_value` for `update_task_charter`.
pub const CKEY_FACT_VALUE: &str = "fact_value";

/// JSON key `current_focus` for `update_task_charter`.
pub const CKEY_CURRENT_FOCUS: &str = "current_focus";

/// JSON key `domains` for `expand_toolset`.
pub const CKEY_DOMAINS: &str = "domains";

/// JSON key `unlocked` returned by `expand_toolset`.
pub const CKEY_UNLOCKED: &str = "unlocked";

/// JSON key `denied` returned by `expand_toolset`.
pub const CKEY_DENIED: &str = "denied";

/// JSON key `revision` returned by `update_task_charter`.
pub const CKEY_REVISION: &str = "revision";

/// JSON key `milestones_done` returned by `update_task_charter`.
pub const CKEY_MILESTONES_DONE: &str = "milestones_done";

/// JSON key `milestones_total` returned by `update_task_charter`.
pub const CKEY_MILESTONES_TOTAL: &str = "milestones_total";

/// Minimum zero-based tool round index before injecting `<mission_anchor>` on simple tasks without explicit milestones, constraints, or compaction.
pub const MISSION_ANCHOR_MIN_ROUND: usize = 3;

/// JSON key embedding `<mission_anchor>` cleanly inside a trailing JSON `Tool` observation message without breaking wire role alternation.
pub const JKEY_MISSION_ANCHOR: &str = "_mission_anchor";

/// Hard context occupancy overflow threshold percentage (`95%`) that triggers immediate compaction even if auto-compact is disabled.
pub const COMPACT_HARD_OVERFLOW_PCT: u8 = 95;

/// Minimum allowed auto-compaction threshold percentage (`30%`).
pub const COMPACT_MIN_THRESHOLD_PCT: u8 = 30;

/// Fallback default context window size in tokens when profile metadata omits a window limit.
pub const COMPACT_DEFAULT_CONTEXT_WINDOW: u64 = 128_000;

/// Number of most recent tool-calling rounds retained during hard overflow recovery compaction.
pub const COMPACT_OVERFLOW_KEEP_ROUNDS: usize = 1;

/// Maximum automatic provider retries after HTTP 400 context-overflow compaction recovery.
pub const COMPACT_MAX_OVERFLOW_RETRIES: usize = 2;

/// Character budget applied when trimming an individually oversized message during emergency compaction.
pub const COMPACT_SINGLE_MSG_MAX_CHARS: usize = 16_000;

/// Maximum delegation depth allowing `Coordinator` sub-agent spawning (depth 0 only; depth >= 1 is denied).
pub const MAX_DELEGATION_DEPTH: u8 = 1;

/// Extended tool count threshold above which tools are deferred behind a frozen server-grouped catalog.
pub const DEFERRED_TOOLS_COUNT_THRESHOLD: usize = 64;

/// Absolute maximum estimated schema token budget before deferring extended tools.
pub const DEFERRED_TOOLS_MAX_TOKENS: u64 = 27_500;

/// Percentage of `effective_window` allowed for inline extended tool schemas before deferral (`15%`).
pub const DEFERRED_TOOLS_WINDOW_PCT: u64 = 15;

/// Default maximum estimated token budget for the frozen server-grouped deferred tool catalog.
pub const DEFERRED_CATALOG_MAX_TOKENS: usize = 2_000;

/// Default page size returned by `tool_search`.
pub const DEFAULT_TOOL_SEARCH_LIMIT: usize = 10;

/// Upper bound on page size returned by `tool_search`.
pub const MAX_TOOL_SEARCH_LIMIT: usize = 25;

/// Structured error code emitted when a frozen catalog tool was removed from the live server before compaction.
pub const TOOL_ERR_UNAVAILABLE_PENDING_COMPACT: &str = "tool_unavailable_pending_compact";

/// Structured error code emitted when `mcp_invoke` targets an unknown tool name.
pub const TOOL_ERR_NOT_FOUND: &str = "tool_not_found";

/// Structured error code emitted when `mcp_invoke` targets a domain disallowed for the active role or depth.
pub const TOOL_ERR_UNAUTHORIZED: &str = "tool_unauthorized";

/// Structured error code emitted when `mcp_invoke` receives malformed arguments.
pub const TOOL_ERR_INVALID_ARGS: &str = "invalid_arguments";

/// JSON key `server` for `tool_search` and `mcp_invoke` error payloads.
pub const CKEY_SERVER: &str = "server";

/// JSON key `prefix` filtering tool names inside `tool_search`.
pub const CKEY_PREFIX: &str = "prefix";

/// JSON key `offset` paginating `tool_search` matches.
pub const CKEY_OFFSET: &str = "offset";

/// JSON key `include_schemas` toggling inline schema inclusion inside `tool_search` responses.
pub const CKEY_INCLUDE_SCHEMAS: &str = "include_schemas";

/// JSON key `total_matches` returned by `tool_search`.
pub const CKEY_TOTAL_MATCHES: &str = "total_matches";

/// JSON key `returned` returned by `tool_search`.
pub const CKEY_RETURNED: &str = "returned";

/// JSON key `domain` returned per hit in `tool_search`.
pub const CKEY_DOMAIN: &str = "domain";

/// JSON key `schema` returned per hit in `tool_search`.
pub const CKEY_SCHEMA: &str = "schema";

/// JSON Schema key `items` describing array element schemas during lossless argument coercion.
pub const CKEY_ITEMS: &str = "items";

/// JSON key `invalidate_constraint` retiring a hard constraint inside `update_task_charter`.
pub const CKEY_INVALIDATE_CONSTRAINT: &str = "invalidate_constraint";

/// JSON key `invalidation_reason` supplying why a constraint was retired inside `update_task_charter`.
pub const CKEY_INVALIDATION_REASON: &str = "invalidation_reason";

/// JSON key `supersede_decision` naming a prior decision replaced inside `update_task_charter`.
pub const CKEY_SUPERSEDE_DECISION: &str = "supersede_decision";

/// JSON key `replacement_decision` supplying the replacement decision inside `update_task_charter`.
pub const CKEY_REPLACEMENT_DECISION: &str = "replacement_decision";

/// JSON key `supersede_reason` supplying rationale for superseding a decision inside `update_task_charter`.
pub const CKEY_SUPERSEDE_REASON: &str = "supersede_reason";

/// JSON key `add_open_question` adding an unresolved question inside `update_task_charter`.
pub const CKEY_ADD_OPEN_QUESTION: &str = "add_open_question";

/// JSON key `resolve_open_question` removing a resolved question inside `update_task_charter`.
pub const CKEY_RESOLVE_OPEN_QUESTION: &str = "resolve_open_question";

/// JSON key `segment_id` identifying an archived transcript segment.
pub const CKEY_SEGMENT_ID: &str = "segment_id";

/// JSON key `start_turn` specifying the inclusive starting zero-based turn index for transcript reads.
pub const CKEY_START_TURN: &str = "start_turn";

/// JSON key `end_turn` specifying the inclusive ending zero-based turn index for transcript reads.
pub const CKEY_END_TURN: &str = "end_turn";

/// JSON key `max_chars` bounding returned character count in `transcript_read`.
pub const CKEY_MAX_CHARS: &str = "max_chars";

/// JSON key `hits` carrying ranked search matches in `transcript_search`.
pub const CKEY_HITS: &str = "hits";

/// JSON key `segments` carrying archived segment metadata in `transcript_search`.
pub const CKEY_SEGMENTS: &str = "segments";

/// JSON key `total_turns` reporting matched turn count in transcript payloads.
pub const CKEY_TOTAL_TURNS: &str = "total_turns";

/// JSON key `segments_available` reporting total archived segments in `transcript_read`.
pub const CKEY_SEGMENTS_AVAILABLE: &str = "segments_available";

/// JSON key `trigger` recording the compaction trigger label in archived transcript metadata.
pub const CKEY_TRIGGER: &str = "trigger";

/// JSON key `turn_index` identifying a matching archived turn in `transcript_search`.
pub const CKEY_TURN_INDEX: &str = "turn_index";

/// JSON key `role` identifying a matching archived turn's role in `transcript_search`.
pub const CKEY_ROLE: &str = "role";

/// JSON key `score` identifying a matching archived turn's relevance score in `transcript_search`.
pub const CKEY_SCORE: &str = "score";

/// JSON key `snippet` carrying a bounded excerpt in `transcript_search`.
pub const CKEY_SNIPPET: &str = "snippet";

/// Tool prefix identifying client schedule tools.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFIX_CLIENT_SCHEDULE: &str = "client_schedule_";

/// Tool prefix identifying client voice tools.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFIX_CLIENT_VOICE: &str = "client_voice_";

/// Tool prefix identifying client analytics tools.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFIX_CLIENT_ANALYTICS: &str = "client_analytics_";

/// Tool prefix identifying sub-agent or swarm delegation tools.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFIX_SUBAGENT: &str = "subagent_";

/// Alternate tool prefix identifying swarm delegation tools.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFIX_SWARM: &str = "swarm_";

/// Tool name opening a file in the explorer pane (read-only).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_CLIENT_OPEN_FILE_NAME: &str = "client_open_file";

/// Parameter description for `update_task_charter.goal`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_GOAL: &str = "Updated overarching user goal statement.";

/// Parameter description for `update_task_charter.add_constraint`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_CONSTRAINT: &str =
    "Hard red-line constraint to pin permanently across compactions.";

/// Parameter description for `update_task_charter.milestone_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_MILESTONE_ID: &str =
    "Optional existing milestone ID (for example m-1) to update.";

/// Parameter description for `update_task_charter.milestone_title`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_MILESTONE_TITLE: &str =
    "Concise milestone title to create or update.";

/// Parameter description for `update_task_charter.milestone_status`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_MILESTONE_STATUS: &str =
    "Milestone status: pending, in_progress, done, or blocked.";

/// Parameter description for `update_task_charter.milestone_owner`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_MILESTONE_OWNER: &str =
    "Optional owner roster handle for this milestone.";

/// Parameter description for `update_task_charter.milestone_evidence`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_MILESTONE_EVIDENCE: &str =
    "Concise verification evidence when marking a milestone done.";

/// Parameter description for `update_task_charter.add_decision`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_DECISION: &str =
    "Settled architectural or workflow decision to preserve verbatim.";

/// Parameter description for `update_task_charter.fact_key`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_FACT_KEY: &str = "Canonical key for a verified workspace fact.";

/// Parameter description for `update_task_charter.fact_value`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_FACT_VALUE: &str = "Compact verified value for fact_key.";

/// Parameter description for `update_task_charter.current_focus`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_FOCUS: &str =
    "Immediate next step pinned at the recency attention anchor.";

/// Parameter description for `expand_toolset.domains`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_EXPAND_DOMAINS: &str = "Comma-separated domain names to unlock (workspace_write, shell, client_control, schedule, voice, analytics, subagent, mcp, a2a).";

/// Error returned when an agent attempts to claim a path with an empty owner name.
pub(crate) const ERR_LEASE_EMPTY_OWNER: &str = "territory lease requires non-empty owner_agent";

/// Error returned when a path argument contains parent directory traversal or null bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_UNSAFE_PATH: &str =
    "path must be workspace-relative without `..` traversal or null bytes";

/// Error returned when a required parameter is missing or empty during pre-flight validation.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_PATH: &str = "missing required non-empty `path` parameter";

/// Error returned when `edit_file` omits `old_text`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_OLD_TEXT: &str =
    "missing required non-empty `old_text` parameter for edit_file";

/// Error returned when `search_files` omits `query`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_QUERY: &str =
    "missing required non-empty `query` parameter for search_files";

/// Error returned when `run_command` omits `command`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_COMMAND: &str =
    "missing required non-empty `command` parameter for run_command";

/// Error returned when `git_clone` omits `url`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_URL: &str =
    "missing required non-empty `url` parameter for git_clone";

/// Error returned when `load_skill` omits `skill_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_SKILL_ID: &str =
    "missing required non-empty `skill_id` parameter for load_skill";

/// Error returned when an A2A tool omits `peer`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_A2A_PEER: &str =
    "missing required non-empty `peer` parameter for A2A tool";

/// Error returned when `a2a_send_task` omits `message`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_A2A_MESSAGE: &str =
    "missing required non-empty `message` parameter for a2a_send_task";

/// Error returned when `a2a_get_task` or `a2a_cancel_task` omits `task_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_A2A_TASK_ID: &str =
    "missing required non-empty `task_id` parameter for A2A task operation";

/// Error returned when `apply_patch` omits `patch`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_PATCH: &str =
    "missing required non-empty `patch` parameter for apply_patch";

/// Error returned when `copy_file` or `move_file` omits `from` or `to`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFLIGHT_MISSING_FROM_TO: &str =
    "missing required non-empty `from` and `to` parameters";

/// First-failure recovery coaching tailored for `edit_file`.
pub(crate) const COACH_EDIT_FILE: &str = "Recovery coach: call `read_file` on the target path first to verify exact surrounding lines and whitespace, then supply a unique `old_text` block or set `replace_all: true`.";

/// First-failure recovery coaching tailored for `read_file`.
pub(crate) const COACH_READ_FILE: &str = "Recovery coach: call `list_directory` or `search_files` to confirm the exact workspace-relative path before retrying `read_file`.";

/// First-failure recovery coaching tailored for `write_file`.
pub(crate) const COACH_WRITE_FILE: &str = "Recovery coach: verify the target path is workspace-relative and both `path` and `content` are valid strings; prefer `edit_file` for targeted edits.";

/// First-failure recovery coaching tailored for `run_command`.
pub(crate) const COACH_RUN_COMMAND: &str = "Recovery coach: inspect the exit code and stderr carefully, fix flags or missing prerequisites, and avoid re-running the identical failing command.";

/// First-failure recovery coaching tailored for `search_files`.
pub(crate) const COACH_SEARCH_FILES: &str = "Recovery coach: pass a concise literal substring in `query` and verify directory layout with `list_directory` if no matches appear.";

/// First-failure recovery coaching tailored for generic or plugin/MCP tools.
pub(crate) const COACH_GENERIC_TOOL: &str = "Recovery coach: verify exact parameter names and JSON value types against the tool schema before retrying.";

/// Sub-agent read-only system boundary directive.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONTRACT_READONLY_DIRECTIVE: &str = "Read-only role enforced: inspect files and report verified findings only; never mutate workspace files or run mutating commands.";

/// Default actor label recorded when `update_task_charter` omits an owner.
pub(crate) const DEFAULT_COORD_ACTOR: &str = "main";

/// Substring patterns identifying upstream HTTP 400 / provider context-length overflow errors eligible for automatic compaction recovery.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OVERFLOW_ERR_PATTERNS: [&str; 9] = [
    "context_length_exceeded",
    "maximum context length",
    "prompt is too long",
    "too many tokens",
    "exceeds the context",
    "token limit",
    "context window",
    "input is too long",
    "reduce the length",
];

/// Model identifier substring selecting the 1M-token Gemini default context window fallback.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COMPACT_MODEL_HINT_GEMINI: &str = "gemini";

/// Model identifier substring selecting the 200k-token Claude default context window fallback.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COMPACT_MODEL_HINT_CLAUDE: &str = "claude";

/// Default context window budget for Gemini models when profile `context_window` is `0`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COMPACT_WINDOW_FALLBACK_GEMINI: u64 = 1_000_000;

/// Default context window budget for Claude models when profile `context_window` is `0`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COMPACT_WINDOW_FALLBACK_CLAUDE: u64 = 200_000;

/// Built-in read-only workspace inspection tools belonging to [`ToolDomain::WorkspaceRead`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WORKSPACE_READ_TOOLS: [&str; 16] = [
    TOOL_LIST_DIRECTORY,
    TOOL_READ_FILE,
    TOOL_BATCH_READ_FILES,
    TOOL_FILE_OUTLINE,
    TOOL_FILE_STAT,
    TOOL_SEARCH_FILES,
    TOOL_CLIENT_OPEN_FILE_NAME,
    TOOL_GLOB_FILES,
    TOOL_GIT_STATUS,
    TOOL_GIT_DIFF,
    TOOL_GIT_LOG,
    TOOL_GIT_BRANCH,
    TOOL_GIT_SHOW,
    TOOL_INSPECT_IMAGE,
    TOOL_MEMORY_SEARCH,
    TOOL_ALIAS_MEMORY_RECALL,
];

/// Built-in mutating workspace tools belonging to [`ToolDomain::WorkspaceWrite`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WORKSPACE_WRITE_TOOLS: [&str; 9] = [
    TOOL_EDIT_FILE,
    TOOL_MULTI_EDIT_FILE,
    TOOL_APPLY_PATCH,
    TOOL_WRITE_FILE,
    TOOL_CREATE_DIRECTORY,
    TOOL_COPY_FILE,
    TOOL_GIT_CLONE,
    TOOL_DELETE_FILE,
    TOOL_MOVE_FILE,
];

/// Tool prefix identifying desktop UI inspection and automation tools (`ToolDomain::ComputerUse`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFIX_COMPUTER_USE: &str = "computer_use_";

/// Built-in outbound network and web retrieval tools belonging to [`ToolDomain::Network`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const NETWORK_TOOLS: [&str; 3] =
    [TOOL_WEB_SEARCH, TOOL_WEB_FETCH, TOOL_HTTP_REQUEST_CALL];

/// Built-in mutating memory tools belonging to [`ToolDomain::Memory`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MEMORY_WRITE_TOOLS: [&str; 4] = [
    TOOL_MEMORY_SAVE,
    TOOL_MEMORY_DELETE,
    TOOL_ALIAS_MEMORY_REMEMBER,
    TOOL_ALIAS_MEMORY_FORGET,
];

/// Built-in external host side-effect tools belonging to [`ToolDomain::ExternalWrite`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXTERNAL_WRITE_TOOLS: [&str; 3] = [
    TOOL_CLIPBOARD_WRITE,
    TOOL_SEND_NOTIFICATION,
    TOOL_SPEAK_TEXT,
];

/// Built-in host/system tools outside the workspace belonging to [`ToolDomain::System`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SYSTEM_TOOLS: [&str; 1] = [TOOL_CLIPBOARD_READ];

/// Parameter description for `tool_search.query`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_SEARCH_QUERY: &str =
    "Optional keyword or exact tool name (supports English and CJK).";

/// Parameter description for `tool_search.server`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_SEARCH_SERVER: &str = "Optional exact server or domain group filter.";

/// Parameter description for `tool_search.prefix`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_SEARCH_PREFIX: &str =
    "Optional tool name prefix filter (for example mcp__github).";

/// Parameter description for `tool_search.limit`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_SEARCH_LIMIT: &str = "Maximum matches to return (1-25, default 10).";

/// Parameter description for `tool_search.offset`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_SEARCH_OFFSET: &str = "Zero-based pagination offset (default 0).";

/// Parameter description for `tool_search.include_schemas`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_SEARCH_INCLUDE_SCHEMAS: &str =
    "Include full JSON parameter schemas per match (default true).";

/// Parameter description for `mcp_invoke.tool`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_INVOKE_TOOL: &str = "Exact deferred tool function name to invoke.";

/// Parameter description for `mcp_invoke.arguments`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_INVOKE_ARGUMENTS: &str =
    "JSON arguments object (or JSON-encoded object string) matching the tool schema.";

/// Heading line introducing the frozen server-grouped deferred tool catalog.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DEFERRED_CATALOG_HEADER: &str =
    "[Deferred Tools Catalog] Call tool_search for schemas and mcp_invoke to run:";

/// Hint returned alongside [`TOOL_ERR_UNAVAILABLE_PENDING_COMPACT`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HINT_TOOL_UNAVAILABLE_PENDING_COMPACT: &str = "Run /compact or /compact refresh to reload updated MCP tools without invalidating the active prompt cache prefix.";

/// Message returned alongside [`TOOL_ERR_NOT_FOUND`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MSG_TOOL_NOT_FOUND: &str =
    "tool is not in the catalog; call tool_search to inspect available tools";

/// Message returned alongside [`TOOL_ERR_UNAUTHORIZED`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MSG_TOOL_UNAUTHORIZED: &str =
    "tool domain is not authorized for the active role or delegation depth";

/// Message returned when `mcp_invoke` omits a non-empty `tool` identifier.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_INVOKE_MISSING_TOOL: &str = "missing required non-empty `tool` parameter";

/// Message returned when `mcp_invoke` attempts to call itself recursively.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_INVOKE_RECURSIVE: &str = "mcp_invoke cannot invoke itself recursively";

/// Message returned when `mcp_invoke` receives a non-object `arguments` payload.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_INVOKE_BAD_ARGUMENTS: &str =
    "`arguments` must be a JSON object or JSON-encoded object string";

/// Literal string `"true"` accepted during lossless boolean coercion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COERCE_BOOL_TRUE: &str = "true";

/// Literal string `"false"` accepted during lossless boolean coercion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COERCE_BOOL_FALSE: &str = "false";

/// Double-underscore separator splitting `mcp__<server>__<tool>` identifiers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_DOUBLE_UNDERSCORE_SEP: &str = "__";

/// Exact tool-name relevance boost applied during `tool_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_EXACT_BOOST: f64 = 1000.0;

/// Substring tool-name relevance boost applied during `tool_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_SUBSTR_BOOST: f64 = 5.0;

/// BM25 field weight for tool names during `tool_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_WEIGHT_NAME: f64 = 3.0;

/// BM25 field weight for server/group names during `tool_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_WEIGHT_SERVER: f64 = 2.0;

/// BM25 field weight for tool descriptions during `tool_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_WEIGHT_DESC: f64 = 1.5;

/// BM25 field weight for tool parameter names during `tool_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_WEIGHT_PARAMS: f64 = 1.0;

/// Parameter description for `update_task_charter.invalidate_constraint`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_INVALIDATE_CONSTRAINT: &str =
    "Optional existing hard constraint text to retire into invalidated_constraints.";

/// Parameter description for `update_task_charter.invalidation_reason`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_INVALIDATION_REASON: &str =
    "Optional concise reason explaining why the constraint was invalidated.";

/// Parameter description for `update_task_charter.supersede_decision`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_SUPERSEDE_DECISION: &str =
    "Optional prior decision text replaced by replacement_decision.";

/// Parameter description for `update_task_charter.replacement_decision`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_REPLACEMENT_DECISION: &str =
    "Optional replacement decision text paired with supersede_decision.";

/// Parameter description for `update_task_charter.supersede_reason`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_SUPERSEDE_REASON: &str =
    "Optional concise reason explaining why the prior decision was superseded.";

/// Parameter description for `update_task_charter.add_open_question`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_ADD_OPEN_QUESTION: &str =
    "Optional unresolved question to record on the charter.";

/// Parameter description for `update_task_charter.resolve_open_question`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_CHARTER_RESOLVE_OPEN_QUESTION: &str =
    "Optional resolved question text to remove from open_questions.";

/// Parameter description for `transcript_search.query`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_QUERY: &str =
    "Optional search query (omit or leave empty to list available archived segments).";

/// Parameter description for `transcript_search` / `transcript_read` `segment_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_SEGMENT_ID: &str =
    "Optional archived transcript segment identifier (for example seg-1).";

/// Parameter description for `transcript_search.limit`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_LIMIT: &str =
    "Optional maximum number of ranked search hits to return (default 8, max 20).";

/// Parameter description for `transcript_read.start_turn`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_START_TURN: &str =
    "Optional inclusive 0-based starting archived turn index.";

/// Parameter description for `transcript_read.end_turn`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_END_TURN: &str =
    "Optional inclusive 0-based ending archived turn index.";

/// Parameter description for `transcript_read.start_line`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_START_LINE: &str =
    "Optional inclusive 1-based starting line number within the rendered slice.";

/// Parameter description for `transcript_read.end_line`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_END_LINE: &str =
    "Optional inclusive 1-based ending line number within the rendered slice.";

/// Parameter description for `transcript_read.max_chars`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_TRANSCRIPT_MAX_CHARS: &str =
    "Optional maximum UTF-8 characters to return (default 6000, max 12000).";

/// Error diagnostic returned when transcript retrieval tools are invoked without a persistent archive directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_TRANSCRIPT_ARCHIVE_UNAVAILABLE: &str =
    "archived transcript retrieval is unavailable for this ephemeral session";

/// Guidance returned by `expand_toolset` explaining that top-level `tools` remain frozen and deferred tools are accessed via `tool_search` and `mcp_invoke`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HINT_EXPAND_TOOLSET_DEFERRED: &str = "Top-level tool schemas remain frozen to preserve KV prompt cache; call `tool_search` to inspect schemas and `mcp_invoke` to invoke deferred tools.";

/// Minimum active-bit SDR overlap required before sparse fusion contributes to `tool_search` ranking.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_SPARSE_MIN_OVERLAP: u16 = 5;

/// Minimum basis-point sparse score required before sparse fusion contributes to `tool_search` ranking.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_SPARSE_MIN_SCORE_BPS: u16 = 1_600;

/// Maximum score contribution added by sparse SDR overlap fusion inside `tool_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_WEIGHT_SPARSE: f64 = 2.0;

/// Basis-point denominator normalizing `SparseSearchHit::get_score_bps` into `[0.0, 1.0]`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_SEARCH_SPARSE_BPS_DIVISOR: f64 = 10_000.0;

/// Canonical relation symbol used when observing blackboard `(key, value)` facts as grounded triples.
pub(crate) const COORD_FACT_RELATION_IS: &str = "is";

/// Minimum active-bit SDR overlap required to flag a worker finding as a duplicate of a published fact.
pub(crate) const COORD_DEDUP_MIN_OVERLAP: u16 = 12;

/// Minimum basis-point sparse score (`65%`) required to flag a worker finding as a duplicate of a published fact.
pub(crate) const COORD_DEDUP_MIN_SCORE_BPS: u16 = 6_500;

/// Minimum active-bit SDR overlap required for sparse semantic recall inside `relevant_facts`.
pub(crate) const COORD_RELEVANT_SPARSE_MIN_OVERLAP: u16 = 3;

/// Scaling weight preserving exact keyword-hit precedence over sparse SDR overlap in `relevant_facts`.
pub(crate) const COORD_RELEVANT_KEYWORD_WEIGHT: u64 = 100_000;
