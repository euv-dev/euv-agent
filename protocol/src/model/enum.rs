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

/// Incremental streaming event emitted by an asynchronous LLM agent turn.
#[derive(Clone, Debug, PartialEq)]
pub enum LlmStreamEvent {
    /// Incremental assistant Markdown text chunk arrived from the upstream SSE stream.
    Delta(String),
    /// Notification that the agent started executing a named workspace tool.
    ToolStarted(String),
    /// Terminal completion payload containing the finalized turn result or error string.
    Completed(Result<LlmAgentTurnResult, String>),
}
