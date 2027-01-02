use super::*;

/// Structured, JSON-serializable headless session event stream shared by GUI state updates and CLI `--stream-json` NDJSON output.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SessionEvent {
    /// Informational status message or slash-command output notice.
    Notice {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Human-readable Markdown or plain-text notice body.
        message: String,
    },
    /// Recoverable error diagnostic surfaced to the user or automation caller.
    Error {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Human-readable diagnostic error message.
        message: String,
    },
    /// A new root or child conversation thread was created.
    ThreadCreated {
        /// Newly created conversation thread identifier.
        thread_id: String,
        /// Human-readable thread title.
        title: String,
        /// Optional parent thread identifier when created for a sub-agent.
        parent_thread_id: Option<String>,
    },
    /// Active foreground conversation thread changed.
    ThreadSwitched {
        /// Newly active conversation thread identifier.
        thread_id: String,
        /// Human-readable thread title.
        title: String,
    },
    /// An agent turn started streaming locally or on a paired remote PC.
    TurnStarted {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Target model identifier executing the turn.
        model_id: String,
        /// `true` when proxied to a paired remote PC.
        is_remote: bool,
    },
    /// Incremental assistant Markdown text chunk arrived from the SSE stream.
    TextDelta {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Incremental UTF-8 Markdown chunk.
        delta: String,
    },
    /// Incremental model reasoning or thinking chunk arrived from the SSE stream.
    ReasoningDelta {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Incremental UTF-8 reasoning text chunk.
        delta: String,
    },
    /// Notification that a named tool began execution.
    ToolStarted {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Tool function name.
        tool_name: String,
    },
    /// Structured live notification emitted when a tool, MCP, client-control, or skill call started.
    CallStarted {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Structured call trace record.
        record: AgentCallRecord,
    },
    /// Structured live notification emitted when a tool, MCP, client-control, or skill call finished.
    CallFinished {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Completed call trace record.
        record: AgentCallRecord,
    },
    /// Live notification emitted when the agent mounted a dynamic UI block.
    DynamicUiMounted {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Mounted dynamic UI block payload.
        block: DynamicUiBlock,
    },
    /// Live notification emitted when the active Mission Charter updated.
    CharterUpdated {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Updated Mission Charter snapshot.
        charter: TaskCharter,
    },
    /// Live notification emitted when coordination efficiency metrics advanced.
    MetricsUpdated {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Updated coordination metrics snapshot.
        metrics: CoordinationMetrics,
    },
    /// Interactive permission approval required before a gated tool call may execute.
    ApprovalRequired {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Pending approval request descriptor.
        approval: LlmPendingApproval,
    },
    /// Pending approval was resolved by the caller.
    ApprovalResolved {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Resolved approval identifier.
        approval_id: String,
        /// `true` when approved, `false` when denied.
        approved: bool,
        /// Remaining unresolved sibling approvals on the same turn.
        remaining: usize,
    },
    /// A nested sub-agent child thread started executing.
    SubagentStarted {
        /// Owning root conversation thread identifier.
        root_thread_id: String,
        /// Child conversation thread identifier.
        child_thread_id: String,
        /// Sub-agent task identifier.
        agent_id: String,
        /// Sub-agent roster name.
        agent_name: String,
        /// Sub-agent role label.
        role: String,
    },
    /// A nested sub-agent child thread finished executing.
    SubagentFinished {
        /// Owning root conversation thread identifier.
        root_thread_id: String,
        /// Child conversation thread identifier.
        child_thread_id: String,
        /// Sub-agent task identifier.
        agent_id: String,
        /// Sub-agent roster name.
        agent_name: String,
        /// `true` when the sub-agent succeeded.
        succeeded: bool,
    },
    /// Terminal event emitted when a turn completes or pauses for approval.
    TurnCompleted {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Persisted assistant message identifier.
        message_id: String,
        /// Final sanitized assistant Markdown response.
        assistant_markdown: String,
        /// Model identifier that produced this turn.
        model_id: String,
        /// Prompt token count reported for this turn.
        prompt_tokens: u32,
        /// Completion token count reported for this turn.
        completion_tokens: u32,
        /// Total elapsed turn duration in milliseconds.
        elapsed_ms: u64,
        /// `true` when paused awaiting interactive tool approval.
        awaiting_approval: bool,
    },
    /// Terminal event emitted when an agent turn fails with an error.
    TurnFailed {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Human-readable diagnostic error message.
        error: String,
        /// `true` when a reusable checkpoint was captured for `/retry`.
        resumable: bool,
    },
    /// Terminal event emitted when an active turn is cancelled.
    TurnCancelled {
        /// Owning conversation thread identifier.
        thread_id: String,
    },
    /// Permission posture and effective sandbox mode changed for a thread.
    PermissionChanged {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// New active permission posture.
        mode: PermissionMode,
        /// Effective sandbox mode label (`read_only`, `workspace_write`, `full_access`, etc.).
        sandbox_mode: String,
    },
    /// Active model profile or source (`Local` vs `Remote`) changed for a thread.
    ModelChanged {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Selected model profile identifier.
        profile_id: String,
        /// Model origin (`Local` vs `Remote`).
        source: ThreadModelSource,
    },
    /// Categorized local-vs-remote model catalog refreshed.
    CatalogUpdated {
        /// Secret-free categorized model catalog snapshot.
        catalog: CategorizedModelCatalog,
    },
    /// A point-in-time session snapshot was saved.
    SnapshotCreated {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Saved snapshot metadata summary.
        summary: SessionSnapshotSummary,
    },
    /// A conversation thread was rolled back to a historical snapshot.
    SnapshotRestored {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Restored snapshot metadata summary.
        summary: SessionSnapshotSummary,
    },
    /// A privacy-sanitized transcript export completed.
    ExportCompleted {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Output format label (`markdown` or `json`).
        format: String,
        /// Verified redacted export content.
        content: String,
    },
    /// An ephemeral RAM-only forwarded model lease was revoked on turn completion or manual `/revoke`.
    EphemeralLeaseRevoked {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Revoked lease identifier.
        lease_id: String,
        /// `true` when the remote host confirmed immediate lease purge.
        revoked: bool,
    },
}
