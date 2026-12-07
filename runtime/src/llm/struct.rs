use super::*;

/// Tracks repeated failing `(tool_name, canonical_args)` calls within an agent turn to break doom loops.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct ToolCallLoopGuard {
    /// Error counts indexed by `(tool_name, canonical_normalized_args_json)`.
    pub(crate) error_counts: BTreeMap<(String, String), usize>,
}

/// Structured single-step provider completion outcome preserving text, tool calls, token counts, truncation status, and reasoning indicators.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct ProviderStepResponse {
    /// Accumulated assistant Markdown text emitted in this step.
    pub(crate) text: String,
    /// Ordered tool invocations emitted by the model in this step.
    pub(crate) tool_calls: Vec<LlmToolCall>,
    /// Prompt or input tokens reported by the provider.
    #[get(type(copy))]
    pub(crate) prompt_tokens: u32,
    /// Completion or output tokens reported by the provider.
    #[get(type(copy))]
    pub(crate) completion_tokens: u32,
    /// Whether the provider terminated output due to token limits (`length`, `max_tokens`, `max_output_tokens`, or `MAX_TOKENS`).
    #[get(type(copy))]
    pub(crate) was_truncated: bool,
    /// Raw normalized finish or stop reason reported by the provider when present.
    pub(crate) finish_reason: String,
    /// Whether the provider emitted reasoning/thinking chunks (`reasoning_content` / `reasoning`) during this step.
    #[get(type(copy))]
    pub(crate) had_reasoning: bool,
}
