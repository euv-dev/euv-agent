/// Deterministic exit code indicating successful CLI execution.
pub const EXIT_OK: i32 = 0;

/// Deterministic exit code indicating a runtime, persistence, or transport error.
pub const EXIT_RUNTIME_ERROR: i32 = 1;

/// Deterministic exit code indicating invalid CLI flags, arguments, or usage syntax.
pub const EXIT_USAGE_ERROR: i32 = 2;

/// Deterministic exit code indicating a pending tool approval blocked or denied execution.
pub const EXIT_APPROVAL_REQUIRED: i32 = 3;

/// Deterministic exit code indicating execution was interrupted or cancelled by the user.
pub const EXIT_CANCELLED: i32 = 130;

/// Non-blocking turn event poll interval in milliseconds on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TURN_POLL_INTERVAL_MS: u64 = 15;

/// Export format identifier for JSON transcripts.
pub(crate) const EXPORT_FMT_JSON: &str = "json";

/// Export format identifier for Markdown transcripts.
pub(crate) const EXPORT_FMT_MARKDOWN: &str = "markdown";

/// Short export format alias for Markdown transcripts.
pub(crate) const EXPORT_FMT_MD: &str = "md";

/// Plugin enabled status label.
pub(crate) const LABEL_PLUGIN_ENABLED: &str = "enabled";

/// Plugin disabled status label.
pub(crate) const LABEL_PLUGIN_DISABLED: &str = "disabled";

/// Approval action label when approved.
pub(crate) const LABEL_APPROVAL_APPROVED: &str = "approved";

/// Approval action label when denied.
pub(crate) const LABEL_APPROVAL_DENIED: &str = "denied";

/// Interactive REPL prompt displayed before each user input line.
pub(crate) const REPL_PROMPT_PREFIX: &str = "euv> ";

/// Interactive REPL welcome banner emitted on startup in non-quiet human mode.
pub(crate) const REPL_WELCOME_BANNER: &str =
    "Interactive session ready. Type a prompt, /help for commands, or /exit to quit.";

/// Slash help completion trigger suffix (` ?`).
pub(crate) const SLASH_HELP_SUFFIX: &str = " ?";

/// Slash root help completion query (`/?`).
pub(crate) const SLASH_ROOT_HELP_QUERY: &str = "/?";

/// Hint printed after CLI argument usage errors.
pub(crate) const HINT_RUN_HELP: &str = "Run `euv-agent-cli --help` for usage.";

/// Diagnostic emitted when one-shot `run` receives an empty prompt.
pub(crate) const ERR_EMPTY_PROMPT: &str =
    "empty prompt provided; pass a prompt argument or pipe text via stdin";

/// Diagnostic emitted when `threads show` or `threads export` references an unknown thread ID.
pub(crate) const ERR_CLI_THREAD_NOT_FOUND: &str = "conversation thread not found";

/// Diagnostic emitted when `threads export` receives an unsupported `--format` value.
pub(crate) const ERR_UNSUPPORTED_EXPORT_FORMAT: &str =
    "unsupported export format (expected markdown or json)";

/// Diagnostic emitted when `sandbox set` receives an unrecognized mode string.
pub(crate) const ERR_UNKNOWN_SANDBOX_MODE: &str = "unknown sandbox mode (expected read_only, workspace_write, restricted, full_access, or disabled)";

/// Notice emitted when `approvals list` has zero pending approval gates.
pub(crate) const MSG_NO_PENDING_APPROVALS: &str = "No pending tool approvals.";

/// Notice emitted when `mcp list` or `mcp status` finds zero discovered MCP servers.
pub(crate) const MSG_NO_MCP_SERVERS: &str = "No local MCP servers discovered.";

/// Notice emitted when a thread has no messages yet in `threads show`.
pub(crate) const MSG_THREAD_NO_MESSAGES: &str = "(no messages)";

/// Fallback workspace path when `current_dir` cannot be resolved.
pub(crate) const FALLBACK_WORKSPACE_DIR: &str = ".";

/// Approval source label for approvals tracked in [`ApprovalCoordinator`].
pub(crate) const APPROVAL_SOURCE_TURN: &str = "suspended_turn";

/// Approval source label for approvals tracked in [`AgentRuntimeEngine`].
pub(crate) const APPROVAL_SOURCE_ENGINE: &str = "runtime_engine";

/// MCP server enabled status label.
pub(crate) const LABEL_MCP_ENABLED: &str = "enabled";

/// MCP server disabled status label.
pub(crate) const LABEL_MCP_DISABLED: &str = "disabled";
