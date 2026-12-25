use super::*;

/// Upstream LLM HTTP wire protocol supported natively by the agent client runtime.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ProviderWireApi {
    /// Standard OpenAI-compatible `/chat/completions` endpoint (OpenAI, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio, custom proxies).
    #[default]
    OpenAiChat,
    /// OpenAI / Codex `/responses` wire protocol.
    OpenAiResponses,
    /// Anthropic native `/v1/messages` wire protocol (`x-api-key`).
    AnthropicMessages,
    /// Google Gemini native `generateContent` wire protocol (`x-goog-api-key`).
    GeminiGenerateContent,
}

/// Optional reasoning effort hint forwarded to reasoning-capable models.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ReasoningEffort {
    /// Omit explicit reasoning effort and use provider default.
    #[default]
    Default,
    /// Low reasoning budget for fast responses.
    Low,
    /// Balanced reasoning budget.
    Medium,
    /// Deep reasoning budget for complex coding tasks.
    High,
}

/// Role of a single message inside the LLM multi-turn conversation payload.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmMessageRole {
    /// External progressive rules/skills context (never built-in).
    System,
    /// End-user prompt message.
    #[default]
    User,
    /// Assistant prose or tool-call request message.
    Assistant,
    /// Tool execution result returned back to the model.
    Tool,
}

/// Functional category classifying an agent execution trace record.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AgentCallCategory {
    /// Progressive Tier 1/2 skill activation or loading event.
    SkillLoad,
    /// Model Context Protocol (`MCP`) server tool invocation.
    McpCall,
    /// Built-in workspace or plugin tool execution.
    #[default]
    ToolCall,
    /// Native host client-control (`client_*`) action.
    ClientControl,
}

/// Lifecycle execution status of a single [`AgentCallRecord`].
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AgentCallStatus {
    /// Call is currently executing.
    #[default]
    Running,
    /// Call completed successfully without error.
    Succeeded,
    /// Call terminated with an error payload or transport failure.
    Failed,
    /// Call paused awaiting interactive user permission approval.
    AwaitingApproval,
    /// Call was cancelled by the user before completion.
    Cancelled,
}

/// Incremental streaming event emitted by an asynchronous LLM agent turn.
#[derive(Clone, Debug, PartialEq)]
pub enum LlmStreamEvent {
    /// Incremental assistant Markdown text chunk arrived from the upstream SSE stream.
    Delta(String),
    /// Incremental model thinking or reasoning text chunk arrived from the upstream SSE stream.
    ReasoningDelta(String),
    /// Notification that the agent started executing a named workspace tool.
    ToolStarted(String),
    /// Structured live notification emitted when a tool, MCP, client-control, or skill call starts.
    CallStarted(AgentCallRecord),
    /// Structured live notification emitted when a tool, MCP, client-control, or skill call finishes.
    CallFinished(AgentCallRecord),
    /// Live notification emitted when the active [`TaskCharter`] is updated during an agent turn.
    CharterUpdated(TaskCharter),
    /// Live notification emitted when [`CoordinationMetrics`] advance during an agent turn.
    MetricsUpdated(CoordinationMetrics),
    /// Live notification emitted immediately when the agent mounts a dynamic UI component via `render_euv_ui`.
    DynamicUiMounted(DynamicUiBlock),
    /// Live notification emitted when a thread's frozen prompt epoch is committed after the first provider response or refreshed across compaction.
    PromptEpochRefreshed(Box<FrozenPromptSnapshot>),
    /// Incremental system-free conversation checkpoint emitted after completed tool rounds or before a mid-turn error so retry resumes without redoing completed work.
    TurnCheckpoint(Vec<LlmChatMessage>),
    /// Live notification emitted immediately when a harness subagent (`spawn_subagent` or `fork_subagent`) starts running.
    SubagentStarted(SubagentLifecycleEvent),
    /// Live notification emitted when a harness subagent completes or fails with its transcript summary.
    SubagentFinished(SubagentLifecycleEvent),
    /// Terminal completion payload containing the finalized turn result or error string.
    Completed(Box<Result<LlmAgentTurnResult, String>>),
}
