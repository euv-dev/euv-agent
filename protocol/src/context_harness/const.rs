/// Default maximum total byte budget for preloaded hierarchical agent instruction files.
pub const HARNESS_INSTRUCTIONS_DEFAULT_MAX_BYTES: usize = 32_768;

/// Primary agent instruction file names checked per directory in broad-to-narrow order.
pub const HARNESS_INSTRUCTION_PRIMARY_FILES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];

/// Local override instruction file names checked after primary files in each directory.
pub const HARNESS_INSTRUCTION_LOCAL_FILES: [&str; 2] = ["AGENTS.local.md", "CLAUDE.local.md"];

/// Default global home environment variable overriding `~/.euv-agent` for user-level `AGENTS.md`.
pub const HARNESS_HOME_ENV_VAR: &str = "EUV_AGENT_HOME";

/// Default user-level home directory name under `$HOME`.
pub const HARNESS_HOME_DIR_NAME: &str = ".euv-agent";

/// Opening tag wrapping append-only progressive instruction updates and runtime reminders.
pub const HARNESS_SYSTEM_REMINDER_OPEN: &str = "<system-reminder>";

/// Closing tag wrapping append-only progressive instruction updates and runtime reminders.
pub const HARNESS_SYSTEM_REMINDER_CLOSE: &str = "</system-reminder>";

/// Default Unicode codepoint threshold above which tool results become eligible for pressure-only middle pruning.
pub const HARNESS_PRUNE_THRESHOLD_CHARS: usize = 8_192;

/// Default leading Unicode codepoints retained verbatim when middle-pruning an oversized tool result.
pub const HARNESS_PRUNE_HEAD_CHARS: usize = 4_096;

/// Default trailing Unicode codepoints retained verbatim when middle-pruning an oversized tool result.
pub const HARNESS_PRUNE_TAIL_CHARS: usize = 1_024;

/// Deterministic middle placeholder spliced between retained head and tail slices when pruning tool results.
pub const HARNESS_PRUNE_MIDDLE_PLACEHOLDER: &str = "\n\n[... tool result middle pruned ...]\n\n";

/// Default model context window occupancy ratio (`90%`) triggering pressure pruning and compaction.
pub const HARNESS_COMPACT_THRESHOLD_RATIO: f32 = 0.90;

/// Default recent raw conversation ratio (`10%`) retained verbatim during compaction.
pub const HARNESS_COMPACT_RETAIN_RATIO: f32 = 0.10;

/// Default maximum retry attempts when LLM compaction summary fails shrinkage or schema checks.
pub const HARNESS_COMPACT_DEFAULT_RETRIES: usize = 2;

/// Minimum characters-per-token heuristic used for deterministic token estimation.
pub const HARNESS_CHARS_PER_TOKEN: usize = 4;

/// Opening XML tag wrapping every validated 8-section structured compaction summary.
pub const HARNESS_COMPACTED_SUMMARY_OPEN: &str = "<compacted-summary>";

/// Closing XML tag wrapping every validated 8-section structured compaction summary.
pub const HARNESS_COMPACTED_SUMMARY_CLOSE: &str = "</compacted-summary>";

/// Placeholder written inside an empty section of the strict 8-section compaction template.
pub const HARNESS_COMPACT_EMPTY_SECTION: &str = "(none)";

/// Ordered mandatory Markdown section headings required inside every `<compacted-summary>` block.
pub const HARNESS_COMPACT_REQUIRED_SECTIONS: [&str; 8] = [
    "## Primary Request and Intent",
    "## Key Technical Concepts",
    "## Files and Code",
    "## Errors and Fixes",
    "## Pending Jobs",
    "## Current Work",
    "## Next Step",
    "## Critical Context",
];

/// Tool name for the restrained flat full-list replacement checklist tool.
pub const HARNESS_TOOL_TODO_WRITE: &str = "todo_write";

/// Tool name for spawning a fresh isolated-context subagent.
pub const HARNESS_TOOL_SPAWN_SUBAGENT: &str = "spawn_subagent";

/// Tool name for forking a subagent inheriting parent completed surface history.
pub const HARNESS_TOOL_FORK_SUBAGENT: &str = "fork_subagent";

/// Tool name for dedicated subagent-to-parent concise report submission.
pub const HARNESS_TOOL_SUBAGENT_REPORT: &str = "subagent_report";

/// Error returned when `todo_write` sets more than one `in_progress` item while `allow_parallel_in_progress` is `false`.
pub const HARNESS_ERR_PARALLEL_TODO_FORBIDDEN: &str =
    "only one todo item may be in_progress when allow_parallel_in_progress is false";

/// Error returned when a `todo_write` item has an empty `content` field.
pub const HARNESS_ERR_EMPTY_TODO_CONTENT: &str = "todo item content must not be empty";

/// Status wire string for a pending todo item.
pub const HARNESS_TODO_STATUS_PENDING: &str = "pending";

/// Status wire string for an active in-progress todo item.
pub const HARNESS_TODO_STATUS_IN_PROGRESS: &str = "in_progress";

/// Status wire string for a completed todo item.
pub const HARNESS_TODO_STATUS_COMPLETED: &str = "completed";

/// Soft background compaction watermark ratio (`0.60E`) maximizing KV-cache reuse with verbatim archive retrieval.
pub const HARNESS_COMPACT_SOFT_RATIO: f32 = 0.60;

/// Hard overflow compaction watermark ratio (`0.95E`) triggering immediate overflow protection.
pub const HARNESS_COMPACT_HARD_RATIO: f32 = 0.95;

/// Maximum UTF-8 character budget for pyramid-structured L2 user interruption summaries.
pub const HARNESS_PYRAMID_MAX_CHARS: usize = 450;

/// Minimum remaining quota ratio (`20%`) below which background proactive patrols hard-trip to zero tokens.
pub const HARNESS_LOW_QUOTA_CIRCUIT_BREAKER_RATIO: f32 = 0.20;

/// Reserved share (`70%`) of the working-state ledger prompt budget allocated to hard user constraints.
pub const HARNESS_LEDGER_RULES_BUDGET_RATIO: f32 = 0.70;

/// Reserved share (`30%`) of the working-state ledger prompt budget allocated to unresolved user questions.
pub const HARNESS_LEDGER_QUESTIONS_BUDGET_RATIO: f32 = 0.30;

/// Default batching window in milliseconds (`2_000ms`) coalescing rapid parallel worker completions into one turn.
pub const HARNESS_COALESCE_WINDOW_MS: u64 = 2_000;

/// Error returned when a subagent at depth >= 1 attempts nested delegation.
pub const HARNESS_ERR_NESTED_DELEGATION_FORBIDDEN: &str =
    "nested subagent delegation is forbidden; only the root coordinator (depth 0) may delegate";
