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
    /// Prompt input tokens served directly from provider KV/prompt cache on this step.
    #[get(type(copy))]
    pub(crate) cache_read_tokens: u64,
    /// Prompt input tokens written into provider KV/prompt cache on this step.
    #[get(type(copy))]
    pub(crate) cache_creation_tokens: u64,
    /// Whether the provider terminated output due to token limits (`length`, `max_tokens`, `max_output_tokens`, or `MAX_TOKENS`).
    #[get(type(copy))]
    pub(crate) was_truncated: bool,
    /// Raw normalized finish or stop reason reported by the provider when present.
    pub(crate) finish_reason: String,
    /// Whether the provider emitted reasoning/thinking chunks (`reasoning_content` / `reasoning`) during this step.
    #[get(type(copy))]
    pub(crate) had_reasoning: bool,
    /// Full accumulated model thinking or reasoning text captured during this step.
    pub(crate) reasoning_text: String,
    /// Ordered provider thinking or redacted-thinking blocks preserved for multi-turn wire echo.
    pub(crate) thinking_blocks: Vec<LlmThinkingBlock>,
}

/// Incremental UTF-8 streaming splitter separating inline `<think>...</think>` blocks from visible assistant Markdown text across arbitrary chunk boundaries.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct ThinkTagStreamSplitter {
    /// Whether the parser is currently inside an open `<think>` block.
    #[get(type(copy))]
    pub(crate) in_think: bool,
    /// Trailing characters held back while matching a potential partial `<think>` or `</think>` boundary.
    pub(crate) pending: String,
    /// Whether at least one `</think>` closing tag was observed (used to strip leading blank newlines before the first visible reply text).
    #[get(type(copy))]
    pub(crate) saw_close_tag: bool,
    /// Whether any non-empty visible reply text has been emitted so far.
    #[get(type(copy))]
    pub(crate) emitted_visible: bool,
}
