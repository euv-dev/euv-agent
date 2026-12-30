use super::*;

/// Optional per-million-token pricing table attached to a [`ModelProviderProfile`] for local efficiency cost telemetry.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ModelPricingPerMillion {
    /// Price per 1,000,000 uncached input/prompt tokens (`p_u`).
    #[get(type(copy))]
    pub(crate) input: f64,
    /// Price per 1,000,000 cached prompt-read tokens (`p_c`).
    #[get(type(copy))]
    pub(crate) cache_read: f64,
    /// Price per 1,000,000 cached prompt-write/creation tokens.
    #[get(type(copy))]
    pub(crate) cache_write: f64,
    /// Price per 1,000,000 output/completion tokens (`p_o`).
    #[get(type(copy))]
    pub(crate) output: f64,
    /// ISO currency code or label (for example `"USD"`).
    pub(crate) currency: String,
}

/// User-defined custom LLM provider and model profile persisted in local configuration.
#[derive(Clone, Data, Default, New, PartialEq, Serialize)]
pub struct ModelProviderProfile {
    /// Stable unique profile identifier (for example `"my-deepseek"` or `"ollama"`).
    pub(crate) id: String,
    /// Human-readable display name shown in pickers and settings.
    pub(crate) name: String,
    /// Wire protocol spoken by `base_url`.
    #[get(type(copy))]
    pub(crate) wire_api: ProviderWireApi,
    /// Provider endpoint root URL without `/chat/completions` suffix.
    pub(crate) base_url: String,
    /// Raw API key or `{env:VAR_NAME}` environment variable reference.
    pub(crate) api_key: String,
    /// Exact model identifier sent in upstream API payloads.
    pub(crate) model_id: String,
    /// Dynamically discovered or user-pinned model IDs available on this provider.
    #[new(skip)]
    #[serde(default)]
    pub(crate) available_models: Vec<String>,
    /// Context window token capacity.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) context_window: u32,
    /// Arbitrary user-editable JSON key-value parameters merged into every upstream request body (supports dot-paths such as `generationConfig.temperature` or `reasoning.effort`).
    #[new(skip)]
    #[serde(default)]
    pub(crate) request_params: BTreeMap<String, serde_json::Value>,
    /// Optional extra HTTP headers forwarded on every upstream request.
    #[new(skip)]
    #[serde(default)]
    pub(crate) custom_headers: BTreeMap<String, String>,
    /// Optional per-million-token pricing used to estimate session cost telemetry (`C_cost`).
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) pricing: Option<ModelPricingPerMillion>,
}

/// Persistent collection of custom model profiles and the active selection.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ModelConfigStore {
    /// Identifier of the currently selected [`ModelProviderProfile`].
    pub(crate) active_profile_id: String,
    /// Ordered user-configured provider and model profiles.
    pub(crate) profiles: Vec<ModelProviderProfile>,
}

/// Quick-fill provider template matching mainstream Agent client presets.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ProviderPresetSpec {
    /// Default profile identifier.
    pub(crate) id: String,
    /// Preset display name.
    pub(crate) name: String,
    /// Target wire protocol.
    #[get(type(copy))]
    pub(crate) wire_api: ProviderWireApi,
    /// Canonical endpoint Base URL.
    pub(crate) base_url: String,
    /// Default environment variable placeholder for the API key.
    pub(crate) api_key_template: String,
    /// Suggested starter model identifier.
    pub(crate) default_model_id: String,
}

/// Structured reasoning or redacted thinking block captured from an upstream provider response for display and multi-turn wire echo.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct LlmThinkingBlock {
    /// Block kind (`"thinking"` or `"redacted_thinking"`).
    pub(crate) kind: String,
    /// Human-readable thinking text emitted by the model.
    pub(crate) thinking: String,
    /// Cryptographic signature echoed back on `thinking` blocks for Anthropic-compatible endpoints.
    pub(crate) signature: String,
    /// Opaque payload carried by `redacted_thinking` blocks for lossless multi-turn echo.
    pub(crate) data: String,
}

/// Single tool invocation emitted by an LLM during an agentic turn.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct LlmToolCall {
    /// Provider-assigned tool call correlation identifier.
    pub(crate) call_id: String,
    /// Tool function name (for example `"read_file"`, `"write_file"`, `"run_command"`).
    pub(crate) name: String,
    /// JSON-serialized tool arguments string.
    pub(crate) arguments_json: String,
    /// Optional cryptographic thought signature emitted by Gemini 2.5+/3/4 models alongside `functionCall` parts.
    #[new(skip)]
    #[serde(default)]
    pub(crate) thought_signature: String,
}

/// Multimodal file or image attachment carried alongside a user chat message across all provider wire APIs.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct LlmMediaAttachment {
    /// MIME type of the attached payload (for example `"image/png"`, `"image/jpeg"`, or `"text/plain"`).
    pub(crate) mime_type: String,
    /// Display filename of the attached file.
    pub(crate) filename: String,
    /// Base64-encoded binary payload used for native multimodal image wire blocks.
    pub(crate) base64_data: String,
    /// Extracted plain-text representation inlined for non-image text, code, or document attachments.
    pub(crate) text_extract: String,
}

/// Single message turn exchanged with an upstream LLM API.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct LlmChatMessage {
    /// Conversation participant role.
    #[get(type(copy))]
    pub(crate) role: LlmMessageRole,
    /// Text content payload.
    pub(crate) content: String,
    /// Optional tool calls emitted on an assistant turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) tool_calls: Vec<LlmToolCall>,
    /// Correlation identifier when `role == LlmMessageRole::Tool`.
    #[new(skip)]
    #[serde(default)]
    pub(crate) tool_call_id: String,
    /// Tool name when `role == LlmMessageRole::Tool`.
    #[new(skip)]
    #[serde(default)]
    pub(crate) tool_name: String,
    /// Accumulated model thinking or reasoning text emitted during an assistant turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) reasoning_content: String,
    /// Ordered provider thinking or redacted-thinking blocks preserved for lossless multi-turn wire echo.
    #[new(skip)]
    #[serde(default)]
    pub(crate) thinking_blocks: Vec<LlmThinkingBlock>,
    /// Optional multimodal image or text file attachments sent on this message turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) attachments: Vec<LlmMediaAttachment>,
}

/// Result of testing connectivity and authentication against a custom model provider.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ModelConnectionTestResult {
    /// `true` when the provider responded cleanly to the probe.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// HTTP status code (`0` on transport failure).
    #[get(type(copy))]
    pub(crate) status_code: u16,
    /// Measured round-trip probe latency in milliseconds.
    #[get(type(copy))]
    pub(crate) latency_ms: u64,
    /// Number of discovered models returned by the endpoint (if supported).
    #[get(type(copy))]
    pub(crate) discovered_models: usize,
    /// Human-readable status summary or diagnostic message.
    pub(crate) message: String,
}

/// Pending permission approval request surfaced by an agentic LLM tool call for interactive HITL resolution.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct LlmPendingApproval {
    /// Engine-issued pending approval identifier (`apr-...`).
    pub(crate) approval_id: String,
    /// Target shell command, git clone URL, or workspace-relative file path awaiting confirmation.
    pub(crate) command_or_path: String,
    /// Policy rationale explaining why confirmation is required.
    pub(crate) reason: String,
    /// Provider-assigned tool call correlation identifier matching the suspended assistant tool call.
    #[new(skip)]
    #[serde(default)]
    pub(crate) tool_call_id: String,
    /// Tool function name requested by the suspended assistant tool call.
    #[new(skip)]
    #[serde(default)]
    pub(crate) tool_name: String,
}

/// Structured execution trace record for a single skill load, MCP call, workspace/plugin tool call, or client-control action.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct AgentCallRecord {
    /// Stable unique call correlation identifier.
    pub(crate) id: String,
    /// Owning assistant chat message identifier (empty while the turn is still streaming).
    #[new(skip)]
    pub(crate) message_id: String,
    /// Classification distinguishing skill loads, MCP calls, tool calls, and client-control actions.
    #[get(type(copy))]
    pub(crate) category: AgentCallCategory,
    /// Originating provider label (for example MCP server name, `"builtin"`, `"plugin"`, `"client"`, or `"skill"`).
    pub(crate) source_label: String,
    /// Invoked tool function name or loaded skill identifier.
    pub(crate) name: String,
    /// JSON-serialized call arguments payload.
    pub(crate) arguments_json: String,
    /// Untruncated execution output, JSON payload, or diagnostic error text.
    #[new(skip)]
    pub(crate) output_text: String,
    /// Current or terminal lifecycle execution status.
    #[get(type(copy))]
    pub(crate) status: AgentCallStatus,
    /// Measured wall-clock execution duration in milliseconds (`0` while running).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Formatted wall-clock timestamp when the call started.
    #[new(skip)]
    pub(crate) timestamp: String,
}

/// Result of one complete multi-turn agentic LLM execution (including tool calls and dynamic UI).
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct LlmAgentTurnResult {
    /// Final assistant Markdown text returned by the model.
    pub(crate) assistant_markdown: String,
    /// Active model identifier that produced this turn.
    pub(crate) model_id: String,
    /// Number of tool calls executed during this agent turn.
    #[get(type(copy))]
    pub(crate) tool_calls_executed: usize,
    /// Total elapsed wall-clock latency in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Approximate or provider-reported prompt tokens.
    #[get(type(copy))]
    pub(crate) prompt_tokens: u32,
    /// Approximate or provider-reported completion tokens.
    #[get(type(copy))]
    pub(crate) completion_tokens: u32,
    /// Prompt tokens reported for the final LLM step of this turn representing actual live context occupancy (not summed across tool-loop steps).
    #[new(skip)]
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) last_step_prompt_tokens: u32,
    /// Completion tokens reported for the final LLM step of this turn.
    #[new(skip)]
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) last_step_completion_tokens: u32,
    /// Prompt input tokens served from provider prompt/KV cache across all steps in this turn.
    #[new(skip)]
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) cache_read_tokens: u64,
    /// Prompt input tokens written into provider prompt/KV cache across all steps in this turn.
    #[new(skip)]
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) cache_creation_tokens: u64,
    /// Structured execution trace spans for UI rendering.
    #[new(skip)]
    pub(crate) trace_spans: Vec<DynamicTraceSpan>,
    /// Pending permission approvals triggered by tool calls during this turn.
    #[new(skip)]
    pub(crate) pending_approvals: Vec<LlmPendingApproval>,
    /// True when any workspace files were modified, created, or cloned during this turn.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) workspace_mutated: bool,
    /// Protocol-level conversation history up to the suspended tool call(s) when awaiting user approval.
    #[new(skip)]
    #[serde(default)]
    pub(crate) suspended_convo: Vec<LlmChatMessage>,
    /// Detailed chronological records of every skill load, MCP call, tool call, and client-control call executed in this turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) call_records: Vec<AgentCallRecord>,
    /// Efficiency and reliability metrics collected by the societal-rule coordination engine during this turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) coordination_metrics: CoordinationMetrics,
    /// Updated [`TaskCharter`] snapshot when mutated during this agent turn.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) updated_charter: Option<Box<TaskCharter>>,
    /// Full accumulated model thinking or reasoning trace emitted across all steps of this agent turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) reasoning_content: String,
    /// Live declarative [`DynamicUiBlock`] instances mounted via `render_euv_ui` tool calls during this turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Total upstream model HTTP requests dispatched during this turn (`N`, including overflow retries and wrap-up).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) model_request_count: u32,
    /// Total transient or overflow retry attempts performed during this turn.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) retry_count: u32,
    /// Active frozen prompt epoch committed for this turn (`0` when unavailable).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) prompt_epoch: u64,
    /// Frozen prompt snapshot committed on or refreshed during this turn (set only after the provider answered).
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) committed_prompt_snapshot: Option<Box<FrozenPromptSnapshot>>,
}

/// Live lifecycle payload streamed whenever an inline harness subagent (`spawn_subagent` or `fork_subagent`) starts or completes, including recursive nesting.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SubagentLifecycleEvent {
    /// Deterministic hierarchical subagent identifier (unique across recursive levels).
    pub(crate) agent_id: String,
    /// Optional parent subagent identifier when spawned recursively beneath another subagent.
    #[new(skip)]
    #[get(skip)]
    pub(crate) parent_agent_id: Option<String>,
    /// Display roster name shown in the sidebar tree row (without leading `@`).
    pub(crate) agent_name: String,
    /// Descriptive role label displayed beside the subagent name.
    pub(crate) role: String,
    /// Original delegated task brief recorded in the child conversation thread.
    pub(crate) brief: String,
    /// Zero-based recursion depth of this subagent (`1` for direct child of root thread).
    #[get(type(copy))]
    pub(crate) depth: u8,
    /// Whether the subagent execution succeeded (`true` on completion, `false` on failure).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) succeeded: bool,
    /// Final assistant Markdown summary or error diagnostic emitted on completion.
    #[new(skip)]
    pub(crate) output_markdown: String,
    /// Total execution duration in milliseconds reported on completion.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Chronological tool, MCP, client-control, and skill call records executed inside this subagent turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) call_records: Vec<AgentCallRecord>,
    /// Accumulated model thinking or reasoning trace emitted inside this subagent turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) reasoning_content: String,
    /// Live declarative dynamic UI blocks mounted during this subagent turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Untruncated full assistant Markdown produced by this subagent for its child session view.
    #[new(skip)]
    #[serde(default)]
    pub(crate) full_output_markdown: String,
    /// Active model identifier that executed this subagent turn.
    #[new(skip)]
    #[serde(default)]
    pub(crate) model_id: String,
    /// Prompt tokens consumed across this subagent turn.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) prompt_tokens: u32,
    /// Completion tokens generated across this subagent turn.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) completion_tokens: u32,
    /// Prompt tokens served from provider prompt/KV cache across this subagent turn.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) cache_read_tokens: u32,
}
