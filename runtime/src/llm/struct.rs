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

/// Incremental cross-platform Server-Sent Events parser shared identically by native HTTP and WebAssembly `ReadableStream` clients across all four LLM wire protocols.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct ProviderSseStreamParser {
    /// Active provider wire protocol governing SSE frame decoding.
    #[get(type(copy))]
    pub(crate) wire_api: ProviderWireApi,
    /// Trailing partial line bytes buffered across arbitrary network chunk boundaries.
    #[new(skip)]
    pub(crate) pending_bytes: Vec<u8>,
    /// Accumulated visible assistant Markdown text emitted during this stream.
    #[new(skip)]
    pub(crate) full_text: String,
    /// Accumulated model reasoning or thinking text emitted during this stream.
    #[new(skip)]
    pub(crate) full_reasoning: String,
    /// Reported prompt or input token count.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) prompt_tokens: u32,
    /// Reported completion or output token count.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) completion_tokens: u32,
    /// Reported prompt cache read token count.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) cache_read_tokens: u64,
    /// Reported prompt cache creation token count.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) cache_creation_tokens: u64,
    /// Whether the provider signaled output truncation due to token limits.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) was_truncated: bool,
    /// Raw finish or stop reason string reported by the provider.
    #[new(skip)]
    pub(crate) finish_reason: String,
    /// Whether any reasoning or thinking output was observed during this stream.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) had_reasoning: bool,
    /// OpenAI Chat tool-call accumulator indexed by tool call slot `(id, name, arguments)`.
    #[new(skip)]
    pub(crate) openai_calls: BTreeMap<usize, (String, String, String)>,
    /// Anthropic tool-use accumulator indexed by content block index `(id, name, partial_json, initial_json)`.
    #[new(skip)]
    pub(crate) anth_calls: BTreeMap<usize, (String, String, String, String)>,
    /// Anthropic thinking and redacted-thinking block accumulator indexed by content block index.
    #[new(skip)]
    pub(crate) anth_thinking: BTreeMap<usize, LlmThinkingBlock>,
    /// Direct completed tool calls collected from Gemini stream chunks.
    #[new(skip)]
    pub(crate) direct_calls: Vec<LlmToolCall>,
    /// Final OpenAI Responses payload captured on `response.completed` or `response.incomplete`.
    #[new(skip)]
    pub(crate) responses_final: Option<ProviderStepResponse>,
    /// Incremental inline `<think>...</think>` splitter used for OpenAI Chat streams.
    #[new(skip)]
    pub(crate) think_splitter: ThinkTagStreamSplitter,
}

/// Parsed HTTP or HTTPS endpoint components for direct incremental HTTP/1.1 streaming requests.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ParsedStreamUrl {
    /// Whether TLS encryption (`https://`) is required.
    pub(crate) is_https: bool,
    /// Unbracketed hostname or IP literal used for TCP dial and TLS SNI.
    pub(crate) host: String,
    /// Target TCP port number.
    pub(crate) port: u16,
    /// Formatted HTTP `Host` header value preserving explicit non-default ports and IPv6 brackets.
    pub(crate) host_header: String,
    /// Request target path plus optional `?query` component.
    pub(crate) path_and_query: String,
}

/// Incremental HTTP/1.1 `Transfer-Encoding: chunked` body decoder implementing [`Read`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct HttpChunkedReader<R>
where
    R: BufRead,
{
    /// Underlying buffered response stream.
    pub(crate) inner: R,
    /// Unread payload bytes remaining in the active HTTP chunk.
    pub(crate) remaining_in_chunk: usize,
    /// Whether the terminating `0\r\n` chunk has been consumed.
    pub(crate) finished: bool,
    /// Reusable line scratch buffer for chunk-size headers and trailer lines.
    pub(crate) line_buf: Vec<u8>,
}

/// Read adapter wrapping a socket stream with short poll slices so `cancel_flag` aborts mid-stream immediately.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct CancelAwareStreamReader<'a, R>
where
    R: Read,
{
    /// Underlying plain TCP or TLS stream.
    pub(crate) inner: R,
    /// Cooperative cancellation flag checked whenever a read slice times out.
    pub(crate) cancel_flag: &'a AtomicBool,
    /// Maximum continuous idle duration tolerated without receiving any response bytes.
    pub(crate) idle_timeout: Duration,
}

/// Cached per-`(base_url, wire_api, model_id)` parameter-compatibility overrides learned from upstream HTTP 400/422 responses.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProviderParamCompatFlags {
    /// Whether upstream requires `max_completion_tokens` instead of `max_tokens`.
    #[get(type(copy))]
    pub(crate) force_max_completion_tokens: bool,
    /// Whether upstream rejects `max_completion_tokens` and requires legacy `max_tokens`.
    #[get(type(copy))]
    pub(crate) force_max_tokens: bool,
    /// Whether upstream rejects custom `temperature` values and requires omitting `temperature`.
    #[get(type(copy))]
    pub(crate) omit_temperature: bool,
}
