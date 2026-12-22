/// Structured file tools that trigger progressive subdirectory instruction discovery (shell commands are intentionally excluded).
pub const HARNESS_FILE_DISCOVERY_TOOLS: [&str; 3] = ["read_file", "write_file", "edit_file"];

/// Tail compaction prompt appended verbatim after the replayed conversation prefix to maximize server KV-cache hit rate.
pub const HARNESS_PREFIX_REPLAY_COMPACT_PROMPT: &str = concat!(
    "Compact the conversation above into a single `<compacted-summary>...</compacted-summary>` block.\n",
    "Rules:\n",
    "1. Preserve EVERY one of these 8 Markdown headings in exact order (write `(none)` if empty):\n",
    "   - `## Primary Request and Intent`\n",
    "   - `## Key Technical Concepts`\n",
    "   - `## Files and Code`\n",
    "   - `## Errors and Fixes`\n",
    "   - `## Pending Jobs`\n",
    "   - `## Current Work`\n",
    "   - `## Next Step`\n",
    "   - `## Critical Context`\n",
    "2. If an earlier `<compacted-summary>` appears in the history, merge still-valid facts with newer progress rather than copying verbatim.\n",
    "3. Keep the summary strictly shorter than the history being compacted."
);

/// Corrective retry guidance appended when a compaction attempt failed schema or shrinkage validation.
pub const HARNESS_COMPACT_RETRY_GUIDANCE: &str = "Previous summary was rejected because it failed shrinkage or missed required `<compacted-summary>` sections. Be strictly more concise and include all 8 required headings.";

/// Label prefix injected for newly discovered subdirectory instruction files.
pub const HARNESS_INSTR_ADDED_PREFIX: &str = "Loaded agent instructions from";

/// Label prefix injected when a previously loaded instruction file changes on disk.
pub const HARNESS_INSTR_UPDATED_PREFIX: &str = "Updated agent instructions from";

/// Label prefix injected when a previously loaded instruction file is removed from disk.
pub const HARNESS_INSTR_REMOVED_PREFIX: &str = "Removed agent instructions file";

/// JSON key for the flat `todos` array parameter on `todo_write`.
pub const HARNESS_JKEY_TODOS: &str = "todos";

/// JSON key for a todo item `content` string.
pub const HARNESS_JKEY_CONTENT: &str = "content";

/// JSON key for a todo item or report `status` string.
pub const HARNESS_JKEY_STATUS: &str = "status";

/// JSON key for a subagent report `summary` string.
pub const HARNESS_JKEY_SUMMARY: &str = "summary";

/// JSON key for a subagent report `artifacts` string array.
pub const HARNESS_JKEY_ARTIFACTS: &str = "artifacts";

/// Error returned when `todo_write` arguments lack a valid `todos` array.
pub const HARNESS_ERR_INVALID_TODO_ARGS: &str =
    "todo_write requires JSON object with `todos: [{ content, status }]`";

/// Error returned when `subagent_report` arguments lack a non-empty `summary`.
pub const HARNESS_ERR_EMPTY_SUBAGENT_SUMMARY: &str =
    "subagent_report requires a non-empty `summary` string";
