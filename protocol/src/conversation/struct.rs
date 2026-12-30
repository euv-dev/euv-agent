use super::*;

/// GUI-free source citation attached to a persisted conversation message.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ConversationCitation {
    /// One-based citation index matching `[n]` markers in Markdown content.
    #[get(type(copy))]
    pub(crate) index: usize,
    /// Human-readable source title.
    pub(crate) title: String,
    /// Source URL or workspace file path.
    pub(crate) url: String,
    /// Short quoted excerpt supporting the citation.
    pub(crate) snippet: String,
}

/// GUI-free file or context attachment chip stored on a persisted conversation message.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ConversationAttachment {
    /// Visible filename or attachment label.
    pub(crate) name: String,
    /// MIME type or format hint (for example `"text/rust"` or `"image/png"`).
    pub(crate) mime: String,
    /// Human-readable size badge (for example `"14 KB"`).
    pub(crate) size_label: String,
}

/// GUI-free tool invocation summary pill stored on a persisted conversation message.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ConversationToolCall {
    /// Stable tool-call identifier.
    pub(crate) id: String,
    /// Tool display name.
    pub(crate) name: String,
    /// Brief input/output summary shown alongside the status badge.
    pub(crate) summary: String,
    /// Current tool execution status.
    #[get(type(copy))]
    pub(crate) status: ConversationToolStatus,
}

/// GUI-free canonical chat message record wire-identical to `threads.json` and shared by GUI and CLI.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ConversationMessage {
    /// Stable unique message identifier.
    pub(crate) id: String,
    /// Participant role (`user`, `assistant`, or `system`).
    #[get(type(copy))]
    pub(crate) role: ConversationRole,
    /// Optional display author label (falls back to role label when empty).
    pub(crate) author: String,
    /// Formatted timestamp string.
    pub(crate) timestamp: String,
    /// Sanitized display Markdown body text.
    pub(crate) content: String,
    /// Transient runtime streaming indicator excluded from persistence.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(skip)]
    pub(crate) is_streaming: bool,
    /// Optional citation source entries referenced by `[n]` chips in `content`.
    #[new(skip)]
    pub(crate) citations: Vec<ConversationCitation>,
    /// Optional attached files.
    #[new(skip)]
    pub(crate) attachments: Vec<ConversationAttachment>,
    /// Optional tool invocation pills.
    #[new(skip)]
    pub(crate) tool_calls: Vec<ConversationToolCall>,
    /// Optional compact token usage label (for example `"↑310 ↓532 tok"`).
    #[new(skip)]
    pub(crate) token_usage: String,
}

/// GUI-free persistent conversation thread wire-identical to `~/.euv-agent/threads.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ConversationThread {
    /// Stable unique thread identifier.
    pub(crate) id: String,
    /// Human-readable thread title derived from the first user turn or default label.
    pub(crate) title: String,
    /// Thread creation timestamp string.
    #[new(skip)]
    pub(crate) created_at: String,
    /// Last updated timestamp string.
    pub(crate) updated_at: String,
    /// Stored chat message history for this thread.
    pub(crate) messages: Vec<ConversationMessage>,
    /// Stored dynamic AI UI blocks emitted within this thread.
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Stored dynamic AI UI blocks grouped by their originating chat message ID.
    #[new(skip)]
    pub(crate) message_blocks: BTreeMap<String, Vec<DynamicUiBlock>>,
    /// Persisted model thinking or reasoning traces keyed by originating assistant chat message ID.
    #[new(skip)]
    pub(crate) message_reasonings: BTreeMap<String, String>,
    /// Persisted chronological segment timelines keyed by originating chat message ID.
    #[new(skip)]
    pub(crate) message_timelines: BTreeMap<String, Vec<ChatTimelineSegment>>,
    /// Persisted wire-only prompt supplements keyed by chat message ID and excluded from visible UI text.
    #[new(skip)]
    pub(crate) message_wire_supplements: BTreeMap<String, Vec<String>>,
    /// Persisted execution trace records (tools, MCP calls, skills, client control) for this thread.
    #[new(skip)]
    pub(crate) call_records: Vec<AgentCallRecord>,
    /// Persisted compaction-proof Mission Charter for this conversation thread.
    #[new(skip)]
    pub(crate) task_charter: TaskCharter,
    /// Persisted cumulative coordination savings and tool-call reliability metrics for this thread.
    #[new(skip)]
    pub(crate) coordination_metrics: CoordinationMetrics,
    /// Latest recorded execution lifecycle status for this thread.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) last_run_status: ThreadRunStatus,
    /// Final or latest elapsed turn duration in whole seconds for this thread.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) last_run_duration_secs: u64,
    /// Persisted FIFO queue of pending follow-up prompts for this thread.
    #[new(skip)]
    pub(crate) queued_prompts: Vec<String>,
    /// Execution target binding this conversation thread to the local device or a paired remote PC.
    #[new(skip)]
    pub(crate) execution_target: ThreadExecutionTarget,
    /// Persisted per-session permission posture restored on cold start and thread switch.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) permission_mode: Option<PermissionMode>,
    /// Persisted per-session inline execution mode (`Standard`, `Swarm`, `Goal`, `Loop`, `Plan`).
    #[new(skip)]
    pub(crate) chat_execution_mode: ChatExecutionMode,
    /// Persisted per-session unsent composer draft text.
    #[new(skip)]
    pub(crate) composer_draft: String,
    /// Optional persisted per-session independent local workspace directory path.
    #[new(skip)]
    pub(crate) workspace_path: Option<String>,
    /// Optional persisted per-session model provider profile ID override.
    #[new(skip)]
    pub(crate) model_profile_id: Option<String>,
    /// Persisted per-session model origin binding (`Local` vs paired `Remote` host model profile).
    #[new(skip)]
    pub(crate) model_source: ThreadModelSource,
    /// Optional persisted per-session output verbosity override.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) output_level: Option<ChatOutputLevel>,
    /// Optional persisted per-session frozen prompt snapshot pinning the active compaction window prefix.
    #[new(skip)]
    pub(crate) prompt_snapshot: Option<FrozenPromptSnapshot>,
    /// Optional parent conversation thread identifier linking sub-agent sessions into a hierarchy.
    #[new(skip)]
    pub(crate) parent_thread_id: Option<String>,
    /// Optional asynchronous sub-agent task identifier associated with this child conversation thread.
    #[new(skip)]
    pub(crate) subagent_task_id: Option<String>,
    /// Optional sub-agent roster name associated with this child conversation thread.
    #[new(skip)]
    pub(crate) subagent_name: Option<String>,
}

/// Versioned atomic persistence bundle storing all conversation threads in `~/.euv-agent/threads.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PersistedConversationBundle {
    /// Persistence schema version number for forward and backward compatibility.
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Identifier of the active conversation thread at save time.
    pub(crate) active_thread_id: String,
    /// Ordered collection of persisted conversation threads.
    pub(crate) threads: Vec<ConversationThread>,
}

/// Deterministic 3-tier resolved effective session configuration (`Per-Session > New-Session Defaults > Global Fallback`).
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ResolvedSessionConfig {
    /// Effective local workspace directory path for this conversation session.
    pub(crate) workspace_path: String,
    /// Effective permission mode (`AskAlways`, `AutoSafe`, `PlanReadOnly`, `Yolo`).
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Effective model provider profile identifier (empty when no model profile exists).
    pub(crate) model_profile_id: String,
    /// Effective Chat timeline output verbosity level.
    #[get(type(copy))]
    pub(crate) output_level: ChatOutputLevel,
    /// Effective execution target (`Local` or paired `RemotePc`).
    pub(crate) execution_target: ThreadExecutionTarget,
}

/// Reusable mid-turn checkpoint preserved when an LLM turn fails so `/retry` resumes cleanly.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct FailedTurnResumeCheckpoint {
    /// Identifier of the appended client error callout message removed when retrying.
    pub(crate) error_message_id: String,
    /// Optional identifier of the preserved partial assistant message kept in chat history on retry.
    pub(crate) partial_message_id: Option<String>,
    /// Exact system-free LLM conversation history captured up through all completed tool calls.
    pub(crate) checkpoint_convo: Vec<LlmChatMessage>,
    /// Accumulated partial assistant reply text streamed prior to failure.
    pub(crate) partial_text: String,
    /// Number of completed tool calls already captured in `checkpoint_convo`.
    #[get(type(copy))]
    pub(crate) completed_tool_calls: usize,
}

/// Suspended LLM tool-calling turn awaiting one or more interactive permission approvals before resuming.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PendingToolResumeState {
    /// Conversation thread identifier that owns this suspended tool turn.
    pub(crate) thread_id: String,
    /// Protocol-level conversation history up to the suspended assistant tool call(s).
    pub(crate) convo: Vec<LlmChatMessage>,
    /// Remaining unresolved permission approvals from the suspended assistant step.
    pub(crate) pending: Vec<LlmPendingApproval>,
}
