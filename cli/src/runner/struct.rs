use super::*;

/// Zero-sized namespace struct driving `euv-agent-cli` execution from process arguments or injected I/O streams.
#[derive(Clone, Copy, Debug, Default)]
pub struct CliApp;

/// Aggregated result collected while executing and polling a streaming turn loop.
#[derive(Clone, Debug, Default)]
pub(crate) struct TurnExecutionReport {
    /// Terminal disposition of the turn loop.
    pub(crate) outcome: TurnLoopOutcome,
    /// Final accumulated or committed assistant Markdown text.
    pub(crate) content: String,
    /// Optional diagnostic error string when `outcome == TurnLoopOutcome::Failed`.
    pub(crate) error: Option<String>,
    /// `true` when the turn ended paused awaiting interactive approval.
    pub(crate) awaiting_approval: bool,
    /// Pending approval descriptors left unresolved when blocked.
    pub(crate) pending_approvals: Vec<LlmPendingApproval>,
    /// All [`SessionEvent`] frames observed during this turn execution.
    pub(crate) events: Vec<SessionEvent>,
}

/// Structured JSON envelope emitted for one-shot `run` commands in `--json` mode.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RunJsonOutput {
    /// `true` when the turn completed successfully with exit code `0`.
    pub(crate) ok: bool,
    /// Deterministic CLI exit code corresponding to this run.
    pub(crate) exit_code: i32,
    /// Active conversation thread identifier.
    pub(crate) thread_id: String,
    /// Final assistant Markdown content produced by the turn.
    pub(crate) content: String,
    /// `true` when paused awaiting tool approval.
    pub(crate) awaiting_approval: bool,
    /// Unresolved pending approval descriptors when `awaiting_approval` is `true`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) pending_approvals: Vec<LlmPendingApproval>,
    /// Optional diagnostic error message on failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) error: Option<String>,
    /// Ordered session events emitted during the turn.
    pub(crate) events: Vec<SessionEvent>,
}

/// Concise JSON thread summary entry emitted by `threads list --json`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ThreadSummaryItem {
    /// Stable conversation thread identifier.
    pub(crate) id: String,
    /// Human-readable thread title.
    pub(crate) title: String,
    /// Current lifecycle status label.
    pub(crate) status: String,
    /// Total persisted messages in this thread.
    pub(crate) message_count: usize,
    /// Last updated timestamp string.
    pub(crate) updated_at: String,
    /// `true` when this thread is currently active.
    pub(crate) active: bool,
    /// Optional parent thread identifier for child sub-agent threads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) parent_thread_id: Option<String>,
}

/// Structured JSON payload for `threads list`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ThreadListPayload {
    /// Currently focused thread identifier.
    pub(crate) active_thread_id: String,
    /// Ordered thread summary entries.
    pub(crate) threads: Vec<ThreadSummaryItem>,
}

/// Structured JSON payload for `threads new`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ThreadCreatedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Newly created thread identifier.
    pub(crate) thread_id: String,
    /// Assigned human-readable thread title.
    pub(crate) title: String,
}

/// Structured JSON payload for `threads delete`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ThreadDeletedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Deleted thread identifier.
    pub(crate) deleted_thread_id: String,
    /// Currently active thread identifier after deletion.
    pub(crate) active_thread_id: String,
}

/// Structured JSON payload for `threads export` when `--json` wraps a Markdown export.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ThreadExportPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Exported thread identifier.
    pub(crate) thread_id: String,
    /// Export format identifier (`markdown` or `json`).
    pub(crate) format: String,
    /// Verified privacy-sanitized export body.
    pub(crate) content: String,
}

/// Single pending approval descriptor emitted by `approvals list --json`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ApprovalPendingItem {
    /// Engine-issued approval identifier (`apr-...`).
    pub(crate) approval_id: String,
    /// Optional owning thread identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) thread_id: Option<String>,
    /// Tool function name when known.
    pub(crate) tool_name: String,
    /// Target shell command, path, or URL awaiting confirmation.
    pub(crate) command_or_path: String,
    /// Policy rationale explaining why approval is required.
    pub(crate) reason: String,
    /// Originating queue (`suspended_turn` or `runtime_engine`).
    pub(crate) source: String,
}

/// Structured JSON payload for `approvals list`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ApprovalsListPayload {
    /// Pending approval descriptors.
    pub(crate) pending: Vec<ApprovalPendingItem>,
}

/// Structured JSON payload for `approvals approve` and `approvals deny`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ApprovalActionPayload {
    /// Always `true` when resolution succeeded.
    pub(crate) ok: bool,
    /// Resolved approval identifier.
    pub(crate) approval_id: String,
    /// Applied decision (`approved` or `denied`).
    pub(crate) decision: String,
    /// `true` when one-shot sandbox bypass was applied.
    pub(crate) bypass_sandbox: bool,
    /// Events emitted by resolving the approval.
    pub(crate) events: Vec<SessionEvent>,
}

/// Structured JSON payload for `sandbox set`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct SandboxSetPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Canonical active sandbox mode string.
    pub(crate) mode: String,
    /// Full effective [`SandboxPolicy`] snapshot.
    pub(crate) policy: SandboxPolicy,
}

/// Single plugin summary item emitted by `plugins list --json`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PluginSummaryItem {
    /// Stable plugin identifier.
    pub(crate) id: String,
    /// Human-readable plugin display name.
    pub(crate) name: String,
    /// Concise plugin description.
    pub(crate) description: String,
    /// Current enabled state.
    pub(crate) enabled: bool,
    /// `true` for mandatory locked core plugins.
    pub(crate) locked: bool,
}

/// Structured JSON payload for `plugins list`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PluginsListPayload {
    /// Ordered registered plugin summaries.
    pub(crate) plugins: Vec<PluginSummaryItem>,
}

/// Structured JSON payload for `plugins enable` and `plugins disable`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PluginTogglePayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Target plugin identifier.
    pub(crate) plugin_id: String,
    /// Resulting enabled flag.
    pub(crate) enabled: bool,
}

/// Structured JSON payload for `mcp list` and `mcp status`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct McpStatusPayload {
    /// Total count of discovered local MCP servers.
    pub(crate) count: usize,
    /// Discovered local MCP server descriptors.
    pub(crate) servers: Vec<DiscoveredMcpServer>,
}
