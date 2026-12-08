/// Built-in coordination tool name updating the thread's compaction-proof [`TaskCharter`].
pub const TOOL_UPDATE_TASK_CHARTER: &str = "update_task_charter";

/// Built-in escape-hatch tool name requesting deferred authorized tool domains on demand.
pub const TOOL_EXPAND_TOOLSET: &str = "expand_toolset";

/// Description emitted in the JSON schema for `update_task_charter`.
pub const TOOL_DESC_UPDATE_TASK_CHARTER: &str = "Pin or update the active TaskCharter goal, hard constraints, milestones, settled decisions, verified facts, or immediate focus so attention survives context compaction.";

/// Description emitted in the JSON schema for `expand_toolset`.
pub const TOOL_DESC_EXPAND_TOOLSET: &str = "Unlock additional authorized tool domains (workspace_write, shell, client_control, schedule, voice, analytics, subagent, mcp, a2a) for the remainder of this turn.";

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

/// Tool prefix identifying client schedule tools.
pub(crate) const PREFIX_CLIENT_SCHEDULE: &str = "client_schedule_";

/// Tool prefix identifying client voice tools.
pub(crate) const PREFIX_CLIENT_VOICE: &str = "client_voice_";

/// Tool prefix identifying client analytics tools.
pub(crate) const PREFIX_CLIENT_ANALYTICS: &str = "client_analytics_";

/// Tool prefix identifying sub-agent or swarm delegation tools.
pub(crate) const PREFIX_SUBAGENT: &str = "subagent_";

/// Alternate tool prefix identifying swarm delegation tools.
pub(crate) const PREFIX_SWARM: &str = "swarm_";

/// Tool name opening a file in the explorer pane (read-only).
pub(crate) const TOOL_CLIENT_OPEN_FILE_NAME: &str = "client_open_file";

/// Parameter description for `update_task_charter.goal`.
pub(crate) const PDESC_CHARTER_GOAL: &str = "Updated overarching user goal statement.";

/// Parameter description for `update_task_charter.add_constraint`.
pub(crate) const PDESC_CHARTER_CONSTRAINT: &str =
    "Hard red-line constraint to pin permanently across compactions.";

/// Parameter description for `update_task_charter.milestone_id`.
pub(crate) const PDESC_CHARTER_MILESTONE_ID: &str =
    "Optional existing milestone ID (for example m-1) to update.";

/// Parameter description for `update_task_charter.milestone_title`.
pub(crate) const PDESC_CHARTER_MILESTONE_TITLE: &str =
    "Concise milestone title to create or update.";

/// Parameter description for `update_task_charter.milestone_status`.
pub(crate) const PDESC_CHARTER_MILESTONE_STATUS: &str =
    "Milestone status: pending, in_progress, done, or blocked.";

/// Parameter description for `update_task_charter.milestone_owner`.
pub(crate) const PDESC_CHARTER_MILESTONE_OWNER: &str =
    "Optional owner roster handle for this milestone.";

/// Parameter description for `update_task_charter.milestone_evidence`.
pub(crate) const PDESC_CHARTER_MILESTONE_EVIDENCE: &str =
    "Concise verification evidence when marking a milestone done.";

/// Parameter description for `update_task_charter.add_decision`.
pub(crate) const PDESC_CHARTER_DECISION: &str =
    "Settled architectural or workflow decision to preserve verbatim.";

/// Parameter description for `update_task_charter.fact_key`.
pub(crate) const PDESC_CHARTER_FACT_KEY: &str = "Canonical key for a verified workspace fact.";

/// Parameter description for `update_task_charter.fact_value`.
pub(crate) const PDESC_CHARTER_FACT_VALUE: &str = "Compact verified value for fact_key.";

/// Parameter description for `update_task_charter.current_focus`.
pub(crate) const PDESC_CHARTER_FOCUS: &str =
    "Immediate next step pinned at the recency attention anchor.";

/// Parameter description for `expand_toolset.domains`.
pub(crate) const PDESC_EXPAND_DOMAINS: &str = "Comma-separated domain names to unlock (workspace_write, shell, client_control, schedule, voice, analytics, subagent, mcp, a2a).";

/// Error returned when a blackboard lock cannot be acquired on single-threaded WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_BLACKBOARD_LOCK: &str = "coordination blackboard RwLock contended";

/// Error returned when an agent attempts to claim a path with an empty owner name.
pub(crate) const ERR_LEASE_EMPTY_OWNER: &str = "territory lease requires non-empty owner_agent";

/// Error returned when a path argument contains parent directory traversal or null bytes.
pub(crate) const ERR_PREFLIGHT_UNSAFE_PATH: &str =
    "path must be workspace-relative without `..` traversal or null bytes";

/// Error returned when a required parameter is missing or empty during pre-flight validation.
pub(crate) const ERR_PREFLIGHT_MISSING_PATH: &str = "missing required non-empty `path` parameter";

/// Error returned when `edit_file` omits `old_text`.
pub(crate) const ERR_PREFLIGHT_MISSING_OLD_TEXT: &str =
    "missing required non-empty `old_text` parameter for edit_file";

/// Error returned when `search_files` omits `query`.
pub(crate) const ERR_PREFLIGHT_MISSING_QUERY: &str =
    "missing required non-empty `query` parameter for search_files";

/// Error returned when `run_command` omits `command`.
pub(crate) const ERR_PREFLIGHT_MISSING_COMMAND: &str =
    "missing required non-empty `command` parameter for run_command";

/// Error returned when `git_clone` omits `url`.
pub(crate) const ERR_PREFLIGHT_MISSING_URL: &str =
    "missing required non-empty `url` parameter for git_clone";

/// Error returned when `load_skill` omits `skill_id`.
pub(crate) const ERR_PREFLIGHT_MISSING_SKILL_ID: &str =
    "missing required non-empty `skill_id` parameter for load_skill";

/// Error returned when an A2A tool omits `peer`.
pub(crate) const ERR_PREFLIGHT_MISSING_A2A_PEER: &str =
    "missing required non-empty `peer` parameter for A2A tool";

/// Error returned when `a2a_send_task` omits `message`.
pub(crate) const ERR_PREFLIGHT_MISSING_A2A_MESSAGE: &str =
    "missing required non-empty `message` parameter for a2a_send_task";

/// Error returned when `a2a_get_task` or `a2a_cancel_task` omits `task_id`.
pub(crate) const ERR_PREFLIGHT_MISSING_A2A_TASK_ID: &str =
    "missing required non-empty `task_id` parameter for A2A task operation";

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
pub(crate) const CONTRACT_READONLY_DIRECTIVE: &str = "Read-only role enforced: inspect files and report verified findings only; never mutate workspace files or run mutating commands.";

/// Keywords activating the `Schedule` domain during intent-based tool filtering.
pub(crate) const INTENT_SCHEDULE_KEYWORDS: [&str; 16] = [
    "schedule",
    "cron",
    "timer",
    "recurring",
    "periodic",
    "interval",
    "every day",
    "hourly",
    "daily",
    "定时",
    "计划任务",
    "周期",
    "每天",
    "每小时",
    "提醒",
    "排程",
];

/// Keywords activating the `Voice` domain during intent-based tool filtering.
pub(crate) const INTENT_VOICE_KEYWORDS: [&str; 14] = [
    "voice",
    "speak",
    "tts",
    "stt",
    "dictat",
    "audio",
    "speech",
    "read aloud",
    "语音",
    "朗读",
    "播报",
    "听写",
    "配音",
    "声音",
];

/// Keywords activating the `ClientControl` domain during intent-based tool filtering.
pub(crate) const INTENT_CLIENT_KEYWORDS: [&str; 29] = [
    "theme",
    "dark",
    "light",
    "plugin",
    "thread",
    "compact",
    "preference",
    "sidebar",
    "pane",
    "permission",
    "yolo",
    "model",
    "switch view",
    "open file",
    "主题",
    "深色",
    "浅色",
    "暗色",
    "插件",
    "会话",
    "对话",
    "压缩",
    "偏好",
    "设置",
    "侧边栏",
    "权限",
    "切换模型",
    "切换视图",
    "打开文件",
];

/// Keywords activating the `Analytics` domain during intent-based tool filtering.
pub(crate) const INTENT_ANALYTICS_KEYWORDS: [&str; 13] = [
    "analytics",
    "usage",
    "token",
    "cost",
    "latency",
    "metric",
    "stats",
    "统计",
    "用量",
    "消耗",
    "费用",
    "耗时",
    "延迟",
];

/// Keywords activating the `SubAgent` domain during intent-based tool filtering.
pub(crate) const INTENT_SUBAGENT_KEYWORDS: [&str; 13] = [
    "subagent",
    "sub-agent",
    "swarm",
    "delegate",
    "parallel",
    "worker",
    "multi-agent",
    "子代理",
    "分身",
    "并行",
    "委派",
    "协作",
    "多智能体",
];

/// Keywords activating the `Mcp` domain during intent-based tool filtering.
pub(crate) const INTENT_MCP_KEYWORDS: [&str; 8] = [
    "mcp",
    "bridge",
    "external tool",
    "blender",
    "server",
    "模型上下文",
    "外部工具",
    "桥接",
];

/// Keywords activating the `A2a` domain during intent-based tool filtering.
pub(crate) const INTENT_A2A_KEYWORDS: [&str; 9] = [
    "a2a",
    "agent2agent",
    "agent card",
    "agent-card",
    "well-known/agent",
    "远程agent",
    "远端agent",
    "远程智能体",
    "远端智能体",
];

/// Default actor label recorded when `update_task_charter` omits an owner.
pub(crate) const DEFAULT_COORD_ACTOR: &str = "main";

/// Compaction marker heading used inside compacted LLM history summaries.
pub(crate) const COMPACT_LLM_SUMMARY_PREFIX: &str = "[Context Compacted]";

/// Suffix inserted when an individually oversized message body is trimmed during emergency context compaction.
pub(crate) const COMPACT_TRUNCATED_SUFFIX: &str = "\n… [truncated for context budget]\n";

/// Substring patterns identifying upstream HTTP 400 / provider context-length overflow errors eligible for automatic compaction recovery.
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
pub(crate) const COMPACT_MODEL_HINT_GEMINI: &str = "gemini";

/// Model identifier substring selecting the 200k-token Claude default context window fallback.
pub(crate) const COMPACT_MODEL_HINT_CLAUDE: &str = "claude";

/// Default context window budget for Gemini models when profile `context_window` is `0`.
pub(crate) const COMPACT_WINDOW_FALLBACK_GEMINI: u64 = 1_000_000;

/// Default context window budget for Claude models when profile `context_window` is `0`.
pub(crate) const COMPACT_WINDOW_FALLBACK_CLAUDE: u64 = 200_000;
