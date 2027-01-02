use super::*;

/// Doom-loop detection and recovery helpers for [`ToolCallLoopGuard`].
impl ToolCallLoopGuard {
    /// Records a tool call outcome and returns a corrective hint once the same failing call repeats.
    ///
    /// # Arguments
    ///
    /// - `&str` - Invoked tool name.
    /// - `&str` - Canonical normalized JSON arguments string.
    /// - `bool` - `true` when the tool execution returned an error or failure status.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Actionable corrective strategy hint when the repeat threshold is reached.
    pub fn record_outcome(
        &mut self,
        tool_name: &str,
        normalized_args: &str,
        is_error: bool,
    ) -> Option<String> {
        let key: (String, String) = (tool_name.to_string(), normalized_args.to_string());
        if !is_error {
            let _: Option<usize> = self.get_mut_error_counts().remove(&key);
            return None;
        }
        let entry: &mut usize = self.get_mut_error_counts().entry(key).or_insert(0);
        *entry = entry.saturating_add(1);
        let count: usize = *entry;
        if count >= DOOM_LOOP_ERROR_THRESHOLD {
            Some(format!(
                "Tool `{tool_name}` failed {count} times with identical arguments. Stop repeating the same failing call; inspect workspace state with `list_directory` or `read_file` and adjust your strategy."
            ))
        } else {
            None
        }
    }
}

/// Incremental `<think>...</think>` tag splitting helpers for [`ThinkTagStreamSplitter`].
impl ThinkTagStreamSplitter {
    /// Computes the longest suffix byte length of `text` that matches a proper prefix of `tag`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending buffered text.
    /// - `&str` - Target opening or closing tag literal.
    ///
    /// # Returns
    ///
    /// - `usize` - Trailing byte count to retain in `pending` until more bytes arrive.
    fn trailing_tag_prefix_len(text: &str, tag: &str) -> usize {
        let max_check: usize = text.len().min(tag.len().saturating_sub(1));
        let mut len: usize = max_check;
        while len > 0 {
            let start: usize = text.len() - len;
            if text.is_char_boundary(start) && tag.starts_with(&text[start..]) {
                return len;
            }
            len -= 1;
        }
        0
    }

    /// Routes a visible text slice to `on_chunk`, trimming leading blank newlines immediately after `</think>` before the first visible output.
    ///
    /// # Arguments
    ///
    /// - `&str` - Visible text slice outside `<think>...</think>`.
    /// - `&mut ChunkFn` - Unified chunk callback `(is_reasoning, text)`.
    fn emit_visible_dispatch<ChunkFn>(&mut self, slice: &str, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        if slice.is_empty() {
            return;
        }
        let cleaned: &str = if self.get_saw_close_tag() && !self.get_emitted_visible() {
            slice.trim_start_matches(['\r', '\n'])
        } else {
            slice
        };
        if !cleaned.is_empty() {
            let _: &mut Self = self.set_emitted_visible(true);
            on_chunk(false, cleaned);
        }
    }

    /// Feeds one incremental chunk through the `<think>...</think>` state machine, emitting `(true, chunk)` for reasoning and `(false, chunk)` for visible reply text.
    ///
    /// # Arguments
    ///
    /// - `&str` - Incremental text chunk from an upstream provider stream.
    /// - `&mut ChunkFn` - Unified callback receiving `(is_reasoning, text)`.
    pub fn push_dispatch<ChunkFn>(&mut self, chunk: &str, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        if chunk.is_empty() {
            return;
        }
        if self.get_pending().is_empty() && !chunk.as_bytes().contains(&b'<') {
            if self.get_in_think() {
                on_chunk(true, chunk);
            } else {
                self.emit_visible_dispatch(chunk, on_chunk);
            }
            return;
        }
        self.get_mut_pending().push_str(chunk);
        loop {
            let currently_thinking: bool = self.get_in_think();
            let target_tag: &str = if currently_thinking {
                THINK_TAG_CLOSE
            } else {
                THINK_TAG_OPEN
            };
            let found_pos: Option<usize> = self.get_pending().find(target_tag);
            if let Some(pos) = found_pos {
                let buf: String = take(self.get_mut_pending());
                let before: &str = &buf[..pos];
                let after: &str = &buf[pos + target_tag.len()..];
                if currently_thinking {
                    if !before.is_empty() {
                        on_chunk(true, before);
                    }
                    let _: &mut Self = self.set_in_think(false).set_saw_close_tag(true);
                } else {
                    self.emit_visible_dispatch(before, on_chunk);
                    let _: &mut Self = self.set_in_think(true);
                }
                if !after.is_empty() {
                    self.get_mut_pending().push_str(after);
                }
                continue;
            }
            let hold: usize = Self::trailing_tag_prefix_len(self.get_pending(), target_tag);
            let total_len: usize = self.get_pending().len();
            let safe_len: usize = total_len.saturating_sub(hold);
            if safe_len > 0 {
                let buf: String = take(self.get_mut_pending());
                let safe: &str = &buf[..safe_len];
                let tail: &str = &buf[safe_len..];
                if currently_thinking {
                    on_chunk(true, safe);
                } else {
                    self.emit_visible_dispatch(safe, on_chunk);
                }
                if !tail.is_empty() {
                    self.get_mut_pending().push_str(tail);
                }
            }
            break;
        }
    }

    /// Flushes any buffered trailing characters at end-of-stream through `on_chunk`.
    ///
    /// # Arguments
    ///
    /// - `&mut ChunkFn` - Unified callback receiving `(is_reasoning, text)`.
    pub fn finish_dispatch<ChunkFn>(&mut self, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        let remaining: String = take(self.get_mut_pending());
        if remaining.is_empty() {
            return;
        }
        if self.get_in_think() {
            on_chunk(true, &remaining);
        } else {
            self.emit_visible_dispatch(&remaining, on_chunk);
        }
    }

    /// Feeds one incremental chunk through the `<think>...</think>` state machine, invoking `on_reasoning` for thinking content and `on_delta` for visible reply content.
    ///
    /// # Arguments
    ///
    /// - `&str` - Incremental text chunk from an upstream provider stream.
    /// - `&mut DeltaFn` - Callback receiving visible reply chunks.
    /// - `&mut ReasoningFn` - Callback receiving extracted `<think>` reasoning chunks.
    pub fn push<DeltaFn, ReasoningFn>(
        &mut self,
        chunk: &str,
        on_delta: &mut DeltaFn,
        on_reasoning: &mut ReasoningFn,
    ) where
        DeltaFn: FnMut(&str),
        ReasoningFn: FnMut(&str),
    {
        self.push_dispatch(chunk, &mut |is_reasoning: bool, slice: &str| {
            if is_reasoning {
                on_reasoning(slice);
            } else {
                on_delta(slice);
            }
        });
    }

    /// Flushes any buffered trailing characters at end-of-stream so partial literal `<` sequences are never dropped.
    ///
    /// # Arguments
    ///
    /// - `&mut DeltaFn` - Callback receiving any remaining visible text.
    /// - `&mut ReasoningFn` - Callback receiving any remaining thinking text.
    pub fn finish<DeltaFn, ReasoningFn>(
        &mut self,
        on_delta: &mut DeltaFn,
        on_reasoning: &mut ReasoningFn,
    ) where
        DeltaFn: FnMut(&str),
        ReasoningFn: FnMut(&str),
    {
        self.finish_dispatch(&mut |is_reasoning: bool, slice: &str| {
            if is_reasoning {
                on_reasoning(slice);
            } else {
                on_delta(slice);
            }
        });
    }
}

/// Cross-platform incremental SSE framing and protocol decoding methods for [`ProviderSseStreamParser`].
impl ProviderSseStreamParser {
    /// Feeds raw incremental bytes from an HTTP or WebAssembly `ReadableStream` chunk, splitting on `\n` boundaries and dispatching every completed SSE line immediately.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw incoming chunk bytes from the network response body.
    /// - `&mut ChunkFn` - Live callback invoked with `(false, visible_chunk)` or `(true, reasoning_chunk)`.
    pub fn push_bytes<ChunkFn>(&mut self, bytes: &[u8], on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        if bytes.is_empty() {
            return;
        }
        if self.get_pending_bytes().is_empty() {
            let mut start: usize = 0;
            for (idx, &byte) in bytes.iter().enumerate() {
                if byte == b'\n' {
                    let line_slice: &[u8] = &bytes[start..=idx];
                    match from_utf8(line_slice) {
                        Ok(line_str) => self.push_line(line_str, on_chunk),
                        Err(_) => {
                            let line_cow: Cow<'_, str> = String::from_utf8_lossy(line_slice);
                            self.push_line(line_cow.as_ref(), on_chunk);
                        }
                    }
                    start = idx + 1;
                }
            }
            if start < bytes.len() {
                self.get_mut_pending_bytes()
                    .extend_from_slice(&bytes[start..]);
            }
            return;
        }
        let mut buf: Vec<u8> = take(self.get_mut_pending_bytes());
        buf.extend_from_slice(bytes);
        let mut start: usize = 0;
        for (idx, &byte) in buf.iter().enumerate() {
            if byte == b'\n' {
                let line_slice: &[u8] = &buf[start..=idx];
                match from_utf8(line_slice) {
                    Ok(line_str) => self.push_line(line_str, on_chunk),
                    Err(_) => {
                        let line_cow: Cow<'_, str> = String::from_utf8_lossy(line_slice);
                        self.push_line(line_cow.as_ref(), on_chunk);
                    }
                }
                start = idx + 1;
            }
        }
        if start > 0 {
            let rem: usize = buf.len() - start;
            buf.copy_within(start.., 0);
            buf.truncate(rem);
        }
        *self.get_mut_pending_bytes() = buf;
    }

    /// Processes a single Server-Sent Events line for the active [`ProviderWireApi`], forwarding live text and reasoning deltas through `on_chunk`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single SSE line (with or without trailing newline).
    /// - `&mut ChunkFn` - Live callback invoked with `(false, visible_chunk)` or `(true, reasoning_chunk)`.
    pub fn push_line<ChunkFn>(&mut self, line: &str, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        let trimmed: &str = line.trim();
        let Some(data_raw) = trimmed.strip_prefix(SSE_DATA_PREFIX) else {
            return;
        };
        let data: &str = data_raw.trim();
        if data.is_empty() || data == SSE_DONE_SENTINEL {
            return;
        }
        match self.get_wire_api() {
            ProviderWireApi::OpenAiChat => {
                if self.try_apply_openai_chat_fast(data, on_chunk) {
                    return;
                }
                let Ok(val) = from_str::<Value>(data) else {
                    return;
                };
                self.apply_openai_chat_event(&val, on_chunk);
            }
            ProviderWireApi::OpenAiResponses => {
                if self.try_apply_openai_responses_fast(data, on_chunk) {
                    return;
                }
                let Ok(val) = from_str::<Value>(data) else {
                    return;
                };
                self.apply_openai_responses_event(&val, on_chunk);
            }
            ProviderWireApi::AnthropicMessages => {
                if self.try_apply_anthropic_fast(data, on_chunk) {
                    return;
                }
                let Ok(val) = from_str::<Value>(data) else {
                    return;
                };
                self.apply_anthropic_event(&val, on_chunk);
            }
            ProviderWireApi::GeminiGenerateContent => {
                let Ok(val) = from_str::<Value>(data) else {
                    return;
                };
                self.apply_gemini_event(&val, on_chunk);
            }
        }
    }

    /// Dispatches a visible/think-tagged OpenAI Chat content chunk directly into parser buffers without allocating intermediate `Vec<(bool, String)>` storage.
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-empty OpenAI Chat `delta.content` slice.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    fn push_openai_think_chunk<ChunkFn>(&mut self, chunk: &str, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        let Self {
            think_splitter,
            had_reasoning,
            full_reasoning,
            full_text,
            ..
        } = self;
        think_splitter.push_dispatch(chunk, &mut |is_reasoning: bool, slice: &str| {
            if is_reasoning {
                *had_reasoning = true;
                full_reasoning.push_str(slice);
            } else {
                full_text.push_str(slice);
            }
            on_chunk(is_reasoning, slice);
        });
    }

    /// Attempts borrowed zero-`Value` decoding for common OpenAI Chat SSE delta frames, returning `false` when `usage`, `message`, or `tool_calls` require full `Value` handling.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON payload after `data:`.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when fully handled via the borrowed fast path.
    fn try_apply_openai_chat_fast<ChunkFn>(&mut self, data: &str, on_chunk: &mut ChunkFn) -> bool
    where
        ChunkFn: FnMut(bool, &str),
    {
        let Ok(fast) = from_str::<OpenAiChatSseFast<'_>>(data) else {
            return false;
        };
        if fast.usage.is_some() {
            return false;
        }
        let Some(choices) = fast.choices else {
            return true;
        };
        let Some(first) = choices.first() else {
            return true;
        };
        if first.message.is_some() {
            return false;
        }
        if first
            .delta
            .as_ref()
            .is_some_and(|d: &OpenAiChatDeltaFast<'_>| d.tool_calls.is_some())
        {
            return false;
        }
        if let Some(fr) = first.finish_reason.as_deref()
            && !fr.is_empty()
        {
            let _: &mut Self = self.set_finish_reason(fr.to_string());
            if is_truncation_finish_reason(fr) {
                let _: &mut Self = self.set_was_truncated(true);
            }
        }
        if let Some(delta) = first.delta.as_ref() {
            if let Some(r_chunk) = delta
                .reasoning_content
                .as_deref()
                .or(delta.reasoning.as_deref())
                && !r_chunk.is_empty()
            {
                let _: &mut Self = self.set_had_reasoning(true);
                self.get_mut_full_reasoning().push_str(r_chunk);
                on_chunk(true, r_chunk);
            }
            if let Some(chunk) = delta.content.as_deref()
                && !chunk.is_empty()
            {
                self.push_openai_think_chunk(chunk, on_chunk);
            }
        }
        true
    }

    /// Attempts borrowed zero-`Value` decoding for high-frequency OpenAI Responses text and reasoning delta frames.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON payload after `data:`.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when handled via the borrowed fast path.
    fn try_apply_openai_responses_fast<ChunkFn>(
        &mut self,
        data: &str,
        on_chunk: &mut ChunkFn,
    ) -> bool
    where
        ChunkFn: FnMut(bool, &str),
    {
        let Ok(fast) = from_str::<OpenAiResponsesSseFast<'_>>(data) else {
            return false;
        };
        let ev_type: &str = fast.ev_type.as_deref().unwrap_or("");
        if ev_type == SSE_EV_RESPONSE_TEXT_DELTA {
            if let Some(chunk) = fast.delta.as_deref()
                && !chunk.is_empty()
            {
                self.get_mut_full_text().push_str(chunk);
                on_chunk(false, chunk);
            }
            return true;
        }
        if ev_type == SSE_EV_RESPONSE_REASONING_SUMMARY_DELTA
            || ev_type == SSE_EV_RESPONSE_REASONING_TEXT_DELTA
        {
            if let Some(chunk) = fast.delta.as_deref()
                && !chunk.is_empty()
            {
                let _: &mut Self = self.set_had_reasoning(true);
                self.get_mut_full_reasoning().push_str(chunk);
                on_chunk(true, chunk);
            }
            return true;
        }
        ev_type != SSE_EV_RESPONSE_COMPLETED && ev_type != SSE_EV_RESPONSE_INCOMPLETE
    }

    /// Attempts borrowed zero-`Value` decoding for high-frequency Anthropic `content_block_delta` frames.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON payload after `data:`.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when handled via the borrowed fast path.
    fn try_apply_anthropic_fast<ChunkFn>(&mut self, data: &str, on_chunk: &mut ChunkFn) -> bool
    where
        ChunkFn: FnMut(bool, &str),
    {
        let Ok(fast) = from_str::<AnthropicSseFast<'_>>(data) else {
            return false;
        };
        let ev_type: &str = fast.ev_type.as_deref().unwrap_or("");
        if ev_type != SSE_EV_CONTENT_BLOCK_DELTA {
            return false;
        }
        let idx: usize = fast
            .index
            .map(|n: u64| usize::try_from(n).unwrap_or(usize::MAX))
            .unwrap_or(0);
        if let Some(delta) = fast.delta.as_ref() {
            let d_type: &str = delta.delta_type.as_deref().unwrap_or("");
            if d_type == SSE_DELTA_TEXT
                && let Some(chunk) = delta.text.as_deref()
                && !chunk.is_empty()
            {
                self.get_mut_full_text().push_str(chunk);
                on_chunk(false, chunk);
            } else if d_type == SSE_DELTA_INPUT_JSON
                && let Some(part) = delta.partial_json.as_deref()
                && let Some(entry) = self.get_mut_anth_calls().get_mut(&idx)
            {
                entry.2.push_str(part);
            } else if d_type == SSE_DELTA_THINKING
                && let Some(chunk) = delta.thinking.as_deref()
                && !chunk.is_empty()
            {
                let _: &mut Self = self.set_had_reasoning(true);
                self.get_mut_full_reasoning().push_str(chunk);
                on_chunk(true, chunk);
                let entry: &mut LlmThinkingBlock = self
                    .get_mut_anth_thinking()
                    .entry(idx)
                    .or_insert_with(|| LlmThinkingBlock::thinking(String::new(), String::new()));
                entry.get_mut_thinking().push_str(chunk);
            } else if d_type == SSE_DELTA_SIGNATURE
                && let Some(sig_part) = delta.signature.as_deref()
                && !sig_part.is_empty()
            {
                let entry: &mut LlmThinkingBlock = self
                    .get_mut_anth_thinking()
                    .entry(idx)
                    .or_insert_with(|| LlmThinkingBlock::thinking(String::new(), String::new()));
                entry.get_mut_signature().push_str(sig_part);
            }
        }
        true
    }

    /// Flushes any trailing buffered line bytes and inline `<think>` state, returning the finalized [`ProviderStepResponse`].
    ///
    /// # Arguments
    ///
    /// - `&mut ChunkFn` - Live callback invoked for any remaining flushed visible or reasoning text.
    ///
    /// # Returns
    ///
    /// - `ProviderStepResponse` - Complete accumulated step response across text, reasoning, thinking blocks, tool calls, token counts, and truncation flags.
    #[must_use]
    pub fn finish<ChunkFn>(mut self, on_chunk: &mut ChunkFn) -> ProviderStepResponse
    where
        ChunkFn: FnMut(bool, &str),
    {
        let tail_bytes: Vec<u8> = take(self.get_mut_pending_bytes());
        if !tail_bytes.is_empty() {
            let tail_cow: Cow<'_, str> = String::from_utf8_lossy(&tail_bytes);
            self.push_line(tail_cow.as_ref(), on_chunk);
        }
        if self.get_wire_api() == ProviderWireApi::OpenAiChat {
            let Self {
                think_splitter,
                had_reasoning,
                full_reasoning,
                full_text,
                ..
            } = &mut self;
            think_splitter.finish_dispatch(&mut |is_reasoning: bool, slice: &str| {
                if is_reasoning {
                    *had_reasoning = true;
                    full_reasoning.push_str(slice);
                } else {
                    full_text.push_str(slice);
                }
                on_chunk(is_reasoning, slice);
            });
        }
        let full_text: String = take(self.get_mut_full_text());
        let full_reasoning: String = take(self.get_mut_full_reasoning());
        if let Some(mut resp_final) = self.get_mut_responses_final().take() {
            if !full_text.is_empty() {
                let _: &mut ProviderStepResponse = resp_final.set_text(full_text);
            }
            if !full_reasoning.is_empty() {
                let _: &mut ProviderStepResponse = resp_final
                    .set_reasoning_text(full_reasoning)
                    .set_had_reasoning(true);
            } else if !resp_final.get_reasoning_text().is_empty() {
                on_chunk(true, resp_final.get_reasoning_text().as_str());
            }
            return resp_final;
        }
        let mut direct_calls: Vec<LlmToolCall> = take(self.get_mut_direct_calls());
        let openai_calls: BTreeMap<usize, (String, String, String)> =
            take(self.get_mut_openai_calls());
        for (idx, (id, name, args)) in openai_calls.into_iter() {
            if !name.is_empty() {
                let call_id: String = if id.is_empty() {
                    format!("call_{idx}")
                } else {
                    id
                };
                let args_json: String = if args.trim().is_empty() {
                    EMPTY_JSON_OBJ.to_string()
                } else {
                    args
                };
                direct_calls.push(LlmToolCall::new(call_id, name, args_json));
            }
        }
        let anth_calls: BTreeMap<usize, (String, String, String, String)> =
            take(self.get_mut_anth_calls());
        for (idx, (id, name, streamed_args, initial_json)) in anth_calls.into_iter() {
            if !name.is_empty() {
                let call_id: String = if id.is_empty() {
                    format!("toolu_{idx}")
                } else {
                    id
                };
                let args_json: String = if !streamed_args.trim().is_empty() {
                    streamed_args
                } else if !initial_json.trim().is_empty() {
                    initial_json
                } else {
                    EMPTY_JSON_OBJ.to_string()
                };
                direct_calls.push(LlmToolCall::new(call_id, name, args_json));
            }
        }
        let anth_thinking: BTreeMap<usize, LlmThinkingBlock> = take(self.get_mut_anth_thinking());
        let thinking_blocks: Vec<LlmThinkingBlock> = anth_thinking
            .into_values()
            .filter(|tb: &LlmThinkingBlock| {
                !tb.get_thinking().is_empty()
                    || !tb.get_signature().is_empty()
                    || !tb.get_data().is_empty()
            })
            .collect();
        let finish_reason: String = take(self.get_mut_finish_reason());
        let mut out: ProviderStepResponse = ProviderStepResponse::default();
        let _: &mut ProviderStepResponse = out
            .set_text(full_text)
            .set_tool_calls(direct_calls)
            .set_prompt_tokens(self.get_prompt_tokens())
            .set_completion_tokens(self.get_completion_tokens())
            .set_cache_read_tokens(self.get_cache_read_tokens())
            .set_cache_creation_tokens(self.get_cache_creation_tokens())
            .set_was_truncated(self.get_was_truncated())
            .set_finish_reason(finish_reason)
            .set_had_reasoning(self.get_had_reasoning())
            .set_reasoning_text(full_reasoning)
            .set_thinking_blocks(thinking_blocks);
        out
    }

    /// Decodes one OpenAI Chat Completions SSE JSON payload into parser accumulators and live deltas.
    ///
    /// # Arguments
    ///
    /// - `&Value` - Parsed JSON frame from an OpenAI Chat SSE `data:` line.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    fn apply_openai_chat_event<ChunkFn>(&mut self, val: &Value, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        let (server_prompt, server_cr, server_cc): (u32, u64, u64) =
            extract_openai_server_cache_usage(val);
        if server_prompt > 0 {
            let next_p: u32 = self.get_prompt_tokens().max(server_prompt);
            let _: &mut Self = self.set_prompt_tokens(next_p);
        }
        if let Some(c) = val
            .pointer(JPTR_USAGE_COMPLETION_TOKENS)
            .and_then(|v: &Value| v.as_u64())
        {
            let _: &mut Self = self.set_completion_tokens(c as u32);
        }
        if server_cr > 0 {
            let next_cr: u64 = self.get_cache_read_tokens().max(server_cr);
            let _: &mut Self = self.set_cache_read_tokens(next_cr);
        }
        if server_cc > 0 {
            let next_cc: u64 = self.get_cache_creation_tokens().max(server_cc);
            let _: &mut Self = self.set_cache_creation_tokens(next_cc);
        }
        if let Some(fr) = val
            .pointer(JPTR_CHOICES_0_FINISH_REASON)
            .and_then(|v: &Value| v.as_str())
            && !fr.is_empty()
        {
            let _: &mut Self = self.set_finish_reason(fr.to_string());
            if is_truncation_finish_reason(fr) {
                let _: &mut Self = self.set_was_truncated(true);
            }
        }
        if let Some(delta) = val
            .pointer(JPTR_CHOICES_0_DELTA)
            .or_else(|| val.pointer(JPTR_CHOICES_0_MESSAGE))
        {
            if let Some(r_chunk) = delta
                .get(JKEY_REASONING_CONTENT)
                .or_else(|| delta.get(JKEY_REASONING))
                .and_then(|v: &Value| v.as_str())
                && !r_chunk.is_empty()
            {
                let _: &mut Self = self.set_had_reasoning(true);
                self.get_mut_full_reasoning().push_str(r_chunk);
                on_chunk(true, r_chunk);
            }
            if let Some(chunk) = delta.get(JKEY_CONTENT).and_then(|v: &Value| v.as_str())
                && !chunk.is_empty()
            {
                self.push_openai_think_chunk(chunk, on_chunk);
            }
            if let Some(tc_arr) = delta
                .get(JKEY_TOOL_CALLS)
                .and_then(|v: &Value| v.as_array())
            {
                for item in tc_arr.iter() {
                    let explicit_idx: Option<usize> = item
                        .get(JKEY_INDEX)
                        .and_then(|v: &Value| v.as_u64())
                        .map(|n: u64| usize::try_from(n).unwrap_or(usize::MAX));
                    let item_id: Option<&str> = item
                        .get(JKEY_ID)
                        .and_then(|v: &Value| v.as_str())
                        .filter(|s: &&str| !s.is_empty());
                    let calls_map: &mut BTreeMap<usize, (String, String, String)> =
                        self.get_mut_openai_calls();
                    let idx: usize = explicit_idx.unwrap_or_else(|| {
                        if let Some(cid) = item_id {
                            if let Some((existing_idx, _)) = calls_map.iter().find(
                                |(_, entry): &(&usize, &(String, String, String))| {
                                    entry.0.as_str() == cid
                                },
                            ) {
                                *existing_idx
                            } else {
                                calls_map
                                    .keys()
                                    .next_back()
                                    .map(|k: &usize| k.saturating_add(1))
                                    .unwrap_or(0)
                            }
                        } else {
                            calls_map.keys().next_back().copied().unwrap_or(0)
                        }
                    });
                    let entry: &mut (String, String, String) = calls_map.entry(idx).or_default();
                    if let Some(id) = item_id {
                        entry.0 = id.to_string();
                    }
                    if let Some(fn_obj) = item.get(JKEY_FUNCTION) {
                        if let Some(nm) = fn_obj.get(JKEY_NAME).and_then(|v: &Value| v.as_str())
                            && !nm.is_empty()
                            && entry.1 != nm
                        {
                            entry.1.push_str(nm);
                        }
                        if let Some(ar_val) = fn_obj.get(JKEY_ARGUMENTS)
                            && let Some(ar) = extract_json_arguments_text(ar_val)
                        {
                            entry.2.push_str(&ar);
                        }
                    }
                }
            }
        }
    }

    /// Decodes one OpenAI Responses SSE JSON payload into parser accumulators and live deltas.
    ///
    /// # Arguments
    ///
    /// - `&Value` - Parsed JSON frame from an OpenAI Responses SSE `data:` line.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    fn apply_openai_responses_event<ChunkFn>(&mut self, val: &Value, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        let ev_type: &str = val
            .get(JKEY_TYPE)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        if ev_type == SSE_EV_RESPONSE_TEXT_DELTA
            && let Some(chunk) = val.get(JKEY_DELTA).and_then(|v: &Value| v.as_str())
            && !chunk.is_empty()
        {
            self.get_mut_full_text().push_str(chunk);
            on_chunk(false, chunk);
        } else if (ev_type == SSE_EV_RESPONSE_REASONING_SUMMARY_DELTA
            || ev_type == SSE_EV_RESPONSE_REASONING_TEXT_DELTA)
            && let Some(chunk) = val.get(JKEY_DELTA).and_then(|v: &Value| v.as_str())
            && !chunk.is_empty()
        {
            let _: &mut Self = self.set_had_reasoning(true);
            self.get_mut_full_reasoning().push_str(chunk);
            on_chunk(true, chunk);
        } else if (ev_type == SSE_EV_RESPONSE_COMPLETED || ev_type == SSE_EV_RESPONSE_INCOMPLETE)
            && let Some(resp_obj) = val.get(JKEY_RESPONSE)
        {
            let mut parsed_resp: ProviderStepResponse =
                parse_openai_responses_payload_detailed(resp_obj);
            if ev_type == SSE_EV_RESPONSE_INCOMPLETE && !parsed_resp.get_was_truncated() {
                let _: &mut ProviderStepResponse = parsed_resp.set_was_truncated(true);
            }
            let _: &mut Self = self.set_responses_final(Some(parsed_resp));
        }
    }

    /// Decodes one Anthropic Messages SSE JSON payload into parser accumulators and live deltas.
    ///
    /// # Arguments
    ///
    /// - `&Value` - Parsed JSON frame from an Anthropic SSE `data:` line.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    fn apply_anthropic_event<ChunkFn>(&mut self, val: &Value, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        let ev_type: &str = val
            .get(JKEY_TYPE)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        if ev_type == SSE_EV_MESSAGE_START {
            let base_in: u64 = val
                .pointer(JPTR_ANTHROPIC_MSG_INPUT_TOKENS)
                .and_then(|v: &Value| v.as_u64())
                .unwrap_or(0);
            let cache_create_in: u64 = val
                .pointer(JPTR_ANTHROPIC_MSG_CACHE_CREATION_TOKENS)
                .and_then(|v: &Value| v.as_u64())
                .unwrap_or(0);
            let cache_read_in: u64 = val
                .pointer(JPTR_ANTHROPIC_MSG_CACHE_READ_TOKENS)
                .and_then(|v: &Value| v.as_u64())
                .unwrap_or(0);
            let total_in: u64 = base_in
                .saturating_add(cache_create_in)
                .saturating_add(cache_read_in);
            if total_in > 0 {
                let _: &mut Self = self.set_prompt_tokens(total_in as u32);
            }
            if cache_create_in > 0 {
                let next_cc: u64 = self.get_cache_creation_tokens().max(cache_create_in);
                let _: &mut Self = self.set_cache_creation_tokens(next_cc);
            }
            if cache_read_in > 0 {
                let next_cr: u64 = self.get_cache_read_tokens().max(cache_read_in);
                let _: &mut Self = self.set_cache_read_tokens(next_cr);
            }
            if let Some(out_tok) = val
                .pointer(JPTR_ANTHROPIC_MSG_OUTPUT_TOKENS)
                .and_then(|v: &Value| v.as_u64())
                && out_tok > 0
            {
                let next_comp: u32 = self.get_completion_tokens().max(out_tok as u32);
                let _: &mut Self = self.set_completion_tokens(next_comp);
            }
        } else if ev_type == SSE_EV_MESSAGE_DELTA {
            let delta_in: u64 = val
                .pointer(JPTR_USAGE_INPUT_TOKENS)
                .and_then(|v: &Value| v.as_u64())
                .unwrap_or(0);
            let delta_cc: u64 = val
                .pointer(JPTR_USAGE_CACHE_CREATION_INPUT_TOKENS)
                .and_then(|v: &Value| v.as_u64())
                .unwrap_or(0);
            let delta_cr: u64 = val
                .pointer(JPTR_USAGE_CACHE_READ_INPUT_TOKENS)
                .and_then(|v: &Value| v.as_u64())
                .unwrap_or(0);
            let prev_cached: u64 = self
                .get_cache_read_tokens()
                .saturating_add(self.get_cache_creation_tokens());
            let prev_base_in: u64 = u64::from(self.get_prompt_tokens()).saturating_sub(prev_cached);
            let eff_base_in: u64 = if delta_in > 0 { delta_in } else { prev_base_in };
            let next_cc: u64 = self.get_cache_creation_tokens().max(delta_cc);
            let next_cr: u64 = self.get_cache_read_tokens().max(delta_cr);
            let delta_total_in: u64 = eff_base_in.saturating_add(next_cc).saturating_add(next_cr);
            if delta_total_in > 0 {
                let next_p: u32 = self.get_prompt_tokens().max(delta_total_in as u32);
                let _: &mut Self = self.set_prompt_tokens(next_p);
            }
            if delta_cc > 0 {
                let _: &mut Self = self.set_cache_creation_tokens(next_cc);
            }
            if delta_cr > 0 {
                let _: &mut Self = self.set_cache_read_tokens(next_cr);
            }
            if let Some(c) = val
                .pointer(JPTR_USAGE_OUTPUT_TOKENS)
                .and_then(|v: &Value| v.as_u64())
            {
                let _: &mut Self = self.set_completion_tokens(c as u32);
            }
            if let Some(sr) = val
                .pointer(JPTR_ANTHROPIC_DELTA_STOP_REASON)
                .and_then(|v: &Value| v.as_str())
                && !sr.is_empty()
            {
                let _: &mut Self = self.set_finish_reason(sr.to_string());
                if is_truncation_finish_reason(sr) {
                    let _: &mut Self = self.set_was_truncated(true);
                }
            }
        } else if ev_type == SSE_EV_CONTENT_BLOCK_START {
            let idx: usize = val
                .get(JKEY_INDEX)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| usize::try_from(n).unwrap_or(usize::MAX))
                .unwrap_or(0);
            if let Some(block) = val.get(JKEY_CONTENT_BLOCK) {
                let b_type: &str = block
                    .get(JKEY_TYPE)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                if b_type == JVAL_TOOL_USE {
                    let id: String = block
                        .get(JKEY_ID)
                        .and_then(|v: &Value| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let name: String = block
                        .get(JKEY_NAME)
                        .and_then(|v: &Value| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let initial_json: String = block
                        .get(JKEY_INPUT)
                        .filter(|v: &&Value| {
                            v.as_object()
                                .is_some_and(|obj: &Map<String, Value>| !obj.is_empty())
                        })
                        .and_then(|v: &Value| to_string(v).ok())
                        .unwrap_or_default();
                    let _: Option<(String, String, String, String)> = self
                        .get_mut_anth_calls()
                        .insert(idx, (id, name, String::new(), initial_json));
                } else if b_type == JVAL_THINKING {
                    let init_thinking: String = block
                        .get(JKEY_THINKING)
                        .and_then(|v: &Value| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let init_sig: String = block
                        .get(JKEY_SIGNATURE)
                        .and_then(|v: &Value| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if !init_thinking.is_empty() {
                        let _: &mut Self = self.set_had_reasoning(true);
                        self.get_mut_full_reasoning().push_str(&init_thinking);
                        on_chunk(true, &init_thinking);
                    }
                    let _: Option<LlmThinkingBlock> = self
                        .get_mut_anth_thinking()
                        .insert(idx, LlmThinkingBlock::thinking(init_thinking, init_sig));
                } else if b_type == JVAL_REDACTED_THINKING {
                    let data: String = block
                        .get(JKEY_DATA)
                        .and_then(|v: &Value| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if !data.is_empty() {
                        let _: &mut Self = self.set_had_reasoning(true);
                    }
                    let _: Option<LlmThinkingBlock> = self
                        .get_mut_anth_thinking()
                        .insert(idx, LlmThinkingBlock::redacted(data));
                }
            }
        } else if ev_type == SSE_EV_CONTENT_BLOCK_DELTA {
            let idx: usize = val
                .get(JKEY_INDEX)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| usize::try_from(n).unwrap_or(usize::MAX))
                .unwrap_or(0);
            if let Some(delta) = val.get(JKEY_DELTA) {
                let d_type: &str = delta
                    .get(JKEY_TYPE)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                if d_type == SSE_DELTA_TEXT
                    && let Some(chunk) = delta.get(JKEY_TEXT).and_then(|v: &Value| v.as_str())
                    && !chunk.is_empty()
                {
                    self.get_mut_full_text().push_str(chunk);
                    on_chunk(false, chunk);
                } else if d_type == SSE_DELTA_INPUT_JSON
                    && let Some(part) = delta
                        .get(JKEY_PARTIAL_JSON)
                        .and_then(|v: &Value| v.as_str())
                    && let Some(entry) = self.get_mut_anth_calls().get_mut(&idx)
                {
                    entry.2.push_str(part);
                } else if d_type == SSE_DELTA_THINKING
                    && let Some(chunk) = delta.get(JKEY_THINKING).and_then(|v: &Value| v.as_str())
                    && !chunk.is_empty()
                {
                    let _: &mut Self = self.set_had_reasoning(true);
                    self.get_mut_full_reasoning().push_str(chunk);
                    on_chunk(true, chunk);
                    let entry: &mut LlmThinkingBlock =
                        self.get_mut_anth_thinking().entry(idx).or_insert_with(|| {
                            LlmThinkingBlock::thinking(String::new(), String::new())
                        });
                    entry.get_mut_thinking().push_str(chunk);
                } else if d_type == SSE_DELTA_SIGNATURE
                    && let Some(sig_part) =
                        delta.get(JKEY_SIGNATURE).and_then(|v: &Value| v.as_str())
                    && !sig_part.is_empty()
                {
                    let entry: &mut LlmThinkingBlock =
                        self.get_mut_anth_thinking().entry(idx).or_insert_with(|| {
                            LlmThinkingBlock::thinking(String::new(), String::new())
                        });
                    entry.get_mut_signature().push_str(sig_part);
                }
            }
        }
    }

    /// Decodes one Gemini `streamGenerateContent` SSE JSON payload into parser accumulators and live deltas.
    ///
    /// # Arguments
    ///
    /// - `&Value` - Parsed JSON frame from a Gemini SSE `data:` line.
    /// - `&mut ChunkFn` - Live delta callback `(is_reasoning, text)`.
    fn apply_gemini_event<ChunkFn>(&mut self, val: &Value, on_chunk: &mut ChunkFn)
    where
        ChunkFn: FnMut(bool, &str),
    {
        let chunk_resp: ProviderStepResponse = parse_gemini_response_detailed(val);
        if !chunk_resp.get_reasoning_text().is_empty() {
            let _: &mut Self = self.set_had_reasoning(true);
            self.get_mut_full_reasoning()
                .push_str(chunk_resp.get_reasoning_text());
            on_chunk(true, chunk_resp.get_reasoning_text());
        }
        if !chunk_resp.get_text().is_empty() {
            self.get_mut_full_text().push_str(chunk_resp.get_text());
            on_chunk(false, chunk_resp.get_text());
        }
        for mut call in chunk_resp.get_tool_calls().iter().cloned() {
            let next_id: String = format!("gem-call-{}", self.get_direct_calls().len());
            call.set_call_id(next_id);
            self.get_mut_direct_calls().push(call);
        }
        if chunk_resp.get_prompt_tokens() > 0 {
            let _: &mut Self = self.set_prompt_tokens(chunk_resp.get_prompt_tokens());
        }
        if chunk_resp.get_completion_tokens() > 0 {
            let _: &mut Self = self.set_completion_tokens(chunk_resp.get_completion_tokens());
        }
        if chunk_resp.get_cache_read_tokens() > 0 {
            let _: &mut Self = self.set_cache_read_tokens(chunk_resp.get_cache_read_tokens());
        }
        if !chunk_resp.get_finish_reason().is_empty() {
            let _: &mut Self = self.set_finish_reason(chunk_resp.get_finish_reason().clone());
        }
        if chunk_resp.get_was_truncated() {
            let _: &mut Self = self.set_was_truncated(true);
        }
    }
}

/// Static associated API wrappers on `ProviderStepResponse`.
impl ProviderStepResponse {
    /// Ensures the trailing user message in `convo` carries active live Screen Share and/or Camera image attachments and context hints.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine supplying live vision consent and cached frames.
    /// - `&mut [LlmChatMessage]` - Mutable conversation message slice whose trailing `User` turn will be enriched.
    /// - `bool` - When `true`, captures a fresh native frame on the current background thread if the cache is empty or stale.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of newly attached live vision image attachments appended to the trailing user message.
    pub fn attach_active_live_vision_frames_to_convo(
        engine: &AgentRuntimeEngine,
        convo: &mut [LlmChatMessage],
        allow_native_capture: bool,
    ) -> usize {
        attach_active_live_vision_frames_to_convo(engine, convo, allow_native_capture)
    }

    /// Caps oversized tool output using a 60% head + 40% tail budget so summaries, exit codes, and stack traces survive.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw tool result text.
    /// - `usize` - Maximum character budget to retain.
    ///
    /// # Returns
    ///
    /// - `String` - Original string if within budget, or UTF-8-safe head+tail truncated string.
    #[must_use]
    pub fn budget_tool_output(raw: &str, max_chars: usize) -> String {
        budget_tool_output(raw, max_chars)
    }

    /// Validates `profile` and builds the provider-specific `/models` discovery endpoint URL shared across native and WebAssembly transports.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Normalized `/models` endpoint URL or validation error.
    pub fn build_provider_models_url(profile: &ModelProviderProfile) -> Result<String, String> {
        build_provider_models_url(profile)
    }

    /// Builds the ordered HTTP request headers (optional `Content-Type`, wire-protocol authentication, and custom profile headers) shared across native and WebAssembly LLM transports.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile defining wire protocol and custom headers.
    /// - `&str` - Resolved runtime API key secret (empty skips authentication headers).
    /// - `bool` - Whether to include `Content-Type: application/json`.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, String)>` - Ordered `(header_name, header_value)` pairs ready for native HTTP or browser `fetch()`.
    #[must_use]
    pub fn build_provider_request_headers(
        profile: &ModelProviderProfile,
        resolved_key: &str,
        include_json_content_type: bool,
    ) -> Vec<(String, String)> {
        build_provider_request_headers(profile, resolved_key, include_json_content_type)
    }

    /// Builds the wire-protocol endpoint URL and JSON request payload for a single LLM completion step across all supported provider APIs.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile specifying wire protocol, endpoint base URL, and generation parameters.
    /// - `&[LlmChatMessage]` - Ordered conversation history including system instructions, user turns, assistant tool calls, and tool outputs.
    /// - `&[Value]` - OpenAI-style function tool schemas available to the model.
    /// - `bool` - Whether SSE streaming fields or endpoint variants should be enabled.
    ///
    /// # Returns
    ///
    /// - `(String, Value)` - Target HTTP endpoint URL and serialized JSON request payload.
    #[must_use]
    pub fn build_provider_request_payload(
        profile: &ModelProviderProfile,
        messages: &[LlmChatMessage],
        tools: &[Value],
        request_stream: bool,
    ) -> (String, Value) {
        build_provider_request_payload(profile, messages, tools, request_stream)
    }

    /// Builds the wire-protocol endpoint URL and JSON request payload with optional epoch-scoped `prompt_cache_key` metadata.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile.
    /// - `&[LlmChatMessage]` - Ordered conversation history.
    /// - `&[Value]` - OpenAI-style function tool schemas.
    /// - `bool` - Whether SSE streaming is enabled.
    /// - `Option<PromptEpochCacheKeyMeta>` - Optional `(prompt_epoch, prefix_fingerprint)` tuple.
    ///
    /// # Returns
    ///
    /// - `(String, Value)` - Target endpoint URL and serialized JSON request payload.
    #[must_use]
    pub fn build_provider_request_payload_with_epoch(
        profile: &ModelProviderProfile,
        messages: &[LlmChatMessage],
        tools: &[Value],
        request_stream: bool,
        epoch_meta: Option<PromptEpochCacheKeyMeta>,
    ) -> (String, Value) {
        build_provider_request_payload_with_epoch(
            profile,
            messages,
            tools,
            request_stream,
            epoch_meta,
        )
    }

    /// Applies cached in-process endpoint compatibility overrides (`prompt_cache_key` omission) to an outgoing JSON request payload.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile.
    /// - `&mut Value` - Outgoing JSON request payload object.
    pub fn apply_cached_provider_param_compat(profile: &ModelProviderProfile, payload: &mut Value) {
        apply_cached_provider_param_compat(profile, payload);
    }

    /// Mutates `payload` and records endpoint compatibility when `err_msg` is an HTTP 400 or 422 rejection of an auto-injected `prompt_cache_key`.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile.
    /// - `&mut Value` - Outgoing JSON request payload object.
    /// - `&str` - Formatted upstream HTTP error diagnostic.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `payload` was updated for a safe compatibility retry.
    #[must_use]
    pub fn try_mutate_payload_for_param_error(
        profile: &ModelProviderProfile,
        payload: &mut Value,
        err_msg: &str,
    ) -> bool {
        try_mutate_payload_for_param_error(profile, payload, err_msg)
    }

    /// Derives an epoch-scoped OpenAI `prompt_cache_key` mixing `prompt_epoch` and `prefix_fingerprint`.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Active model provider profile.
    /// - `&[LlmChatMessage]` - Ordered conversation message sequence.
    /// - `u64` - Active 1-based frozen prompt epoch.
    /// - `u64` - 64-bit FNV-1a digest over frozen system prompts and canonical tool schemas.
    ///
    /// # Returns
    ///
    /// - `String` - Epoch-scoped routing key, or empty string when unseeded.
    #[must_use]
    pub fn derive_prompt_cache_key_for_epoch(
        profile: &ModelProviderProfile,
        messages: &[LlmChatMessage],
        prompt_epoch: u64,
        prefix_fingerprint: u64,
    ) -> String {
        derive_prompt_cache_key_for_epoch(profile, messages, prompt_epoch, prefix_fingerprint)
    }

    /// Builds a canonically sorted [`FrozenPromptSnapshot`] for a compaction window.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine.
    /// - `&[PluginToolSpec]` - Live active plugin tool specs.
    /// - `Option<&str>` - Optional custom system persona.
    /// - `AgentCoordinationRole` - Active coordination role.
    /// - `PromptSnapshotWindowOpts` - Tuple `(context_window_tokens, prompt_epoch, is_pending_freeze, now_epoch_ms)`.
    ///
    /// # Returns
    ///
    /// - `FrozenPromptSnapshot` - Complete immutable prompt snapshot.
    #[must_use]
    pub fn build_frozen_prompt_snapshot(
        engine: &AgentRuntimeEngine,
        plugin_tools: &[PluginToolSpec],
        custom_system_persona: Option<&str>,
        role: AgentCoordinationRole,
        window_opts: PromptSnapshotWindowOpts,
    ) -> FrozenPromptSnapshot {
        build_frozen_prompt_snapshot(
            engine,
            plugin_tools,
            custom_system_persona,
            role,
            window_opts,
        )
    }

    /// Composes leading `System` messages directly from a [`FrozenPromptSnapshot`] without scanning disk.
    ///
    /// # Arguments
    ///
    /// - `&FrozenPromptSnapshot` - Frozen per-session prompt snapshot.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Ordered leading system messages.
    #[must_use]
    pub fn compose_system_context_from_snapshot(
        snapshot: &FrozenPromptSnapshot,
    ) -> Vec<LlmChatMessage> {
        compose_system_context_from_snapshot(snapshot)
    }

    /// Captures live prompt-affecting fingerprints, tool names, skill IDs, and combined digest without scanning disk.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine.
    /// - `&ProgressiveContextState` - Current live progressive state.
    /// - `&[PluginToolSpec]` - Live active plugin tool specs.
    /// - `Option<&str>` - Optional custom system persona.
    /// - `AgentCoordinationRole` - Active coordination role.
    ///
    /// # Returns
    ///
    /// - `LivePromptStateTuple` - `(fingerprints, live_tool_names, live_skill_ids, live_digest)`.
    #[must_use]
    pub fn snapshot_live_prompt_state(
        engine: &AgentRuntimeEngine,
        prog: &ProgressiveContextState,
        plugin_tools: &[PluginToolSpec],
        custom_system_persona: Option<&str>,
        role: AgentCoordinationRole,
    ) -> LivePromptStateTuple {
        snapshot_live_prompt_state(engine, prog, plugin_tools, custom_system_persona, role)
    }

    /// Builds the browser-safe client tool schemas (`render_euv_ui` and dynamic UI telemetry/logic tools) available for direct WebAssembly LLM requests without native shell or filesystem access.
    ///
    /// # Returns
    ///
    /// - `Vec<Value>` - Ordered JSON tool definitions executable directly inside the WebAssembly browser runtime.
    #[must_use]
    pub fn build_web_client_safe_tool_schemas() -> Vec<Value> {
        build_web_client_safe_tool_schemas()
    }

    /// Composes the immutable static Block 0 execution system prompt (execution contract, deterministic runtime environment, workspace root, optional user persona) and a separate trailing volatile `System` block for runtime permission mode, live vision toggles, and progressive Tier 0/1 skills.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine supplying workspace root, device platform, permission mode, live vision permissions, and progressive skill metadata.
    /// - `Option<&str>` - Optional user-authored custom system persona (`UserPreferences::custom_system_persona`).
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Leading immutable Block 0 `System` message followed by a trailing volatile runtime `System` message so Block 0 KV cache is never invalidated by runtime state toggles.
    #[must_use]
    pub fn compose_system_context_messages(
        engine: &AgentRuntimeEngine,
        custom_system_persona: Option<&str>,
    ) -> Vec<LlmChatMessage> {
        compose_system_context_messages(engine, custom_system_persona)
    }

    /// Ensures every `tool_call_id` on a trailing `Assistant(tool_calls)` message has a matching, deduplicated, and identically ordered `Tool` result message.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<LlmChatMessage>` - Mutable conversation message sequence ending with an `Assistant` tool-call turn and its trailing `Tool` results.
    pub fn ensure_complete_trailing_tool_results(convo: &mut Vec<LlmChatMessage>) {
        ensure_complete_trailing_tool_results(convo)
    }

    /// Executes a single LLM-requested tool call against `engine` respecting active Permission/YOLO rules.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine.
    /// - `&LlmToolCall` - Tool invocation emitted by the LLM.
    ///
    /// # Returns
    ///
    /// - `(String, bool, Option<LlmPendingApproval>)` - Serialized JSON tool output, mutation flag, and optional pending HITL approval request.
    #[must_use]
    pub fn execute_agent_tool_call(
        engine: &AgentRuntimeEngine,
        call: &LlmToolCall,
    ) -> (String, bool, Option<LlmPendingApproval>) {
        execute_agent_tool_call(engine, call)
    }

    /// Executes the `get_dynamic_ui_events` tool querying captured dynamic UI interaction and emitted runtime events.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine.
    /// - `&Value` - Parsed JSON tool arguments.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized JSON response.
    #[must_use]
    pub fn execute_get_dynamic_ui_events_tool(engine: &AgentRuntimeEngine, args: &Value) -> String {
        execute_get_dynamic_ui_events_tool(engine, args)
    }

    /// Executes the `get_dynamic_ui_state` tool returning live state, scroll metrics, and last event for one or all dynamic apps.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine.
    /// - `&Value` - Parsed JSON tool arguments.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized JSON response.
    #[must_use]
    pub fn execute_get_dynamic_ui_state_tool(engine: &AgentRuntimeEngine, args: &Value) -> String {
        execute_get_dynamic_ui_state_tool(engine, args)
    }

    /// Parses and validates a `render_euv_ui` tool call JSON payload into a live [`DynamicUiBlock`] and compact JSON receipt.
    ///
    /// # Arguments
    ///
    /// - `&Value` - Repaired JSON arguments object supplied to `render_euv_ui`.
    ///
    /// # Returns
    ///
    /// - `Result<(DynamicUiBlock, String), String>` - Validated [`DynamicUiBlock`] and compact receipt JSON, or a validation diagnostic.
    pub fn execute_render_euv_ui_tool(args: &Value) -> Result<(DynamicUiBlock, String), String> {
        execute_render_euv_ui_tool(args)
    }

    /// Executes the `run_dynamic_logic` tool running sandboxed [`DynamicLogicOp`] pipelines and/or named handlers.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine.
    /// - `&Value` - Parsed JSON tool arguments.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized JSON execution report.
    #[must_use]
    pub fn execute_run_dynamic_logic_tool(engine: &AgentRuntimeEngine, args: &Value) -> String {
        execute_run_dynamic_logic_tool(engine, args)
    }

    /// Fetches an HTTP(S) resource for dynamic `LiveEuvApp` `HttpFetch` logic handlers with a 10-second timeout and 256 KiB response body cap.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target `http://` or `https://` URL.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Bounded UTF-8 response body text on HTTP 2xx, or diagnostic error string.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_dynamic_ui_http_get(url: &str) -> Result<String, String> {
        fetch_dynamic_ui_http_get(url)
    }

    /// WebAssembly stub returning an unsupported error for native dynamic UI HTTP fetches.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target HTTP(S) URL (unused on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn fetch_dynamic_ui_http_get(_url: &str) -> Result<String, String> {
        fetch_dynamic_ui_http_get(_url)
    }

    /// Fetches available model IDs from the user's configured custom provider endpoint (`GET /models`).
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, String>` - Sorted discovered model identifiers or diagnostic error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_provider_models(profile: &ModelProviderProfile) -> Result<Vec<String>, String> {
        fetch_provider_models(profile)
    }

    /// WebAssembly stub returning an unsupported error for native HTTP model discovery.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile (unused on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn fetch_provider_models(_profile: &ModelProviderProfile) -> Result<Vec<String>, String> {
        fetch_provider_models(_profile)
    }

    /// Formats an explicit user permission denial as a structured JSON tool result payload for LLM consumption.
    ///
    /// # Returns
    ///
    /// - `String` - Compact JSON string informing the model that permission was denied by the user.
    #[must_use]
    pub fn format_approval_denied_tool_json() -> String {
        format_approval_denied_tool_json()
    }

    /// Formats a [`CommandExecutionOutcome`] as a flat structured JSON tool result payload for LLM consumption.
    ///
    /// # Arguments
    ///
    /// - `&CommandExecutionOutcome` - Executed command outcome containing exit code, cwd, stdout, and stderr.
    ///
    /// # Returns
    ///
    /// - `String` - Compact JSON string encoding the command verdict, exit code, duration, cwd, stdout, and stderr.
    #[must_use]
    pub fn format_command_outcome_tool_json(outcome: &CommandExecutionOutcome) -> String {
        format_command_outcome_tool_json(outcome)
    }

    /// Formats a [`FileWriteOutcome`] as a flat structured JSON tool result payload for LLM consumption.
    ///
    /// # Arguments
    ///
    /// - `&FileWriteOutcome` - Executed file write outcome containing relative path, byte count, and diff stats.
    ///
    /// # Returns
    ///
    /// - `String` - Compact JSON string encoding the write verdict, relative path, bytes written, and diff summary.
    #[must_use]
    pub fn format_file_write_outcome_tool_json(outcome: &FileWriteOutcome) -> String {
        format_file_write_outcome_tool_json(outcome)
    }

    /// Formats a runtime tool execution error as a structured JSON tool result payload for LLM consumption.
    ///
    /// # Arguments
    ///
    /// - `&str` - Machine-readable error code.
    /// - `&str` - Human-readable error message.
    ///
    /// # Returns
    ///
    /// - `String` - Compact JSON string encoding the error verdict, code, and message.
    #[must_use]
    pub fn format_tool_error_json(code: &str, message: &str) -> String {
        format_tool_error_json(code, message)
    }

    /// Formats a browser `fetch()` failure into an actionable diagnostic message, attaching CORS guidance when browser cross-origin restrictions or network errors occur.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target endpoint URL requested by the browser.
    /// - `&str` - Raw error string returned by the browser `fetch()` promise or HTTP layer.
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable diagnostic message with CORS mitigation guidance when applicable.
    #[must_use]
    pub fn format_web_fetch_error(url: &str, raw_err: &str) -> String {
        format_web_fetch_error(url, raw_err)
    }

    /// Imports user-configured custom model providers from existing Codex (`~/.codex/config.toml`), OpenCode (`~/.config/opencode/opencode.json`), and Cline (`~/.cline/data/settings/providers.json`) files under `user_home`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - User home directory to inspect.
    ///
    /// # Returns
    ///
    /// - `Vec<ModelProviderProfile>` - Validated profiles discovered from local external agent configs.
    #[must_use]
    pub fn import_external_agent_model_configs(user_home: &Path) -> Vec<ModelProviderProfile> {
        import_external_agent_model_configs(user_home)
    }

    /// Parses a provider `/models` JSON response body (OpenAI `data[].id` or Gemini/generic `models[].name|id`) into a sorted, deduplicated model ID list.
    ///
    /// # Arguments
    ///
    /// - `&str` - Request URL included in JSON decode diagnostics.
    /// - `&str` - Raw UTF-8 JSON response body text.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, String>` - Sorted, deduplicated model identifiers or parse error.
    pub fn parse_provider_models_response(
        url: &str,
        body_text: &str,
    ) -> Result<Vec<String>, String> {
        parse_provider_models_response(url, body_text)
    }

    /// Parses one non-streaming provider JSON response across all four wire protocols into a [`ProviderStepResponse`].
    ///
    /// # Arguments
    ///
    /// - `ProviderWireApi` - Active provider wire protocol.
    /// - `&Value` - Decoded upstream JSON response payload.
    ///
    /// # Returns
    ///
    /// - `ProviderStepResponse` - Assistant text, reasoning text, thinking blocks, tool calls, token counts, and truncation flags.
    #[must_use]
    pub fn parse_provider_response_detailed(
        wire_api: ProviderWireApi,
        parsed: &Value,
    ) -> ProviderStepResponse {
        parse_provider_response_detailed(wire_api, parsed)
    }

    /// Parses a complete Server-Sent Events payload slice for `wire_api`, forwarding live `(is_reasoning, text)` chunks through `on_chunk`.
    ///
    /// # Arguments
    ///
    /// - `ProviderWireApi` - Active provider wire protocol.
    /// - `&str` - Complete SSE text chunk or payload containing one or more `data:` lines.
    /// - `&mut ChunkFn` - Unified live callback invoked with `(false, visible_chunk)` or `(true, reasoning_chunk)`.
    ///
    /// # Returns
    ///
    /// - `ProviderStepResponse` - Finalized accumulated response across text, reasoning, tool calls, token counts, and truncation flags.
    #[must_use]
    pub fn parse_sse_chunk_for_protocol<ChunkFn>(
        wire_api: ProviderWireApi,
        chunk: &str,
        on_chunk: &mut ChunkFn,
    ) -> ProviderStepResponse
    where
        ChunkFn: FnMut(bool, &str),
    {
        parse_sse_chunk_for_protocol(wire_api, chunk, on_chunk)
    }

    /// Repairs malformed LLM tool-call argument JSON and normalizes common parameter aliases cleanly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Invoked tool name (used to keep alias normalization conflict-free).
    /// - `&str` - Raw arguments JSON string produced by the model.
    ///
    /// # Returns
    ///
    /// - `(Value, String)` - Repaired JSON object value and compact canonical JSON string.
    #[must_use]
    pub fn repair_tool_call_arguments(tool_name: &str, raw_args: &str) -> (Value, String) {
        repair_tool_call_arguments(tool_name, raw_args)
    }

    /// Resolves the runtime API key string for `profile`, expanding `{secret:<key_id>}` from `secrets.json` as well as `{env:VAR}` or `$VAR` references safely.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved bearer/API key value (empty if unset).
    #[must_use]
    pub fn resolve_profile_api_key(profile: &ModelProviderProfile) -> String {
        resolve_profile_api_key(profile)
    }

    /// Runs a complete societal-rule coordinated multi-turn LLM execution with dual-anchor attention lock, dynamic role/intent tool filtering, progressive observation folding, pre-flight tool validation, and circuit-breaking failure coaching.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
    /// - `&ModelProviderProfile` - User-configured custom model profile.
    /// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
    /// - `CoordinatedControlContext<'_>` - Active plugin tool specs, optional user persona, and optional client control handler.
    /// - `CoordinatedRuntimeContext<'_>` - Coordination tuple `(charter, blackboard, role, occupancy_pct, compact_threshold_pct)`.
    /// - `(&AtomicBool, EventFn, PluginFn)` - Execution tuple `(cancel_flag, stream_event_callback, plugin_dispatch_callback)`.
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, coordination metrics, updated charter, and execution trace records.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run_agent_turn_streaming_coordinated<EventFn, PluginFn>(
        engine: &AgentRuntimeEngine,
        profile: &ModelProviderProfile,
        history: &[LlmChatMessage],
        control_context: CoordinatedControlContext<'_>,
        coord_context: CoordinatedRuntimeContext<'_>,
        callbacks: (&AtomicBool, EventFn, PluginFn),
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
        PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
    {
        run_agent_turn_streaming_coordinated(
            engine,
            profile,
            history,
            control_context,
            coord_context,
            callbacks,
        )
    }

    /// WebAssembly stub returning an unsupported error for native coordinated streaming LLM execution.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
    /// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
    /// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
    /// - `CoordinatedControlContext<'_>` - Plugin tool specs, optional persona, and optional client control handler (unused on WebAssembly).
    /// - `CoordinatedRuntimeContext<'_>` - Coordination context tuple (unused on WebAssembly).
    /// - `(&AtomicBool, EventFn, PluginFn)` - Cancellation and callback tuple (unused on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn run_agent_turn_streaming_coordinated<EventFn, PluginFn>(
        _engine: &AgentRuntimeEngine,
        _profile: &ModelProviderProfile,
        _history: &[LlmChatMessage],
        _control_context: CoordinatedControlContext<'_>,
        _coord_context: CoordinatedRuntimeContext<'_>,
        _callbacks: (&AtomicBool, EventFn, PluginFn),
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
        PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
    {
        run_agent_turn_streaming_coordinated(
            _engine,
            _profile,
            _history,
            _control_context,
            _coord_context,
            _callbacks,
        )
    }

    /// Runs a snapshot-pinned coordinated multi-turn LLM execution, freezing after the first answered request and flushing atomically across inner compaction.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
    /// - `&ModelProviderProfile` - User-configured custom model profile.
    /// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
    /// - `CoordinatedControlContext<'_>` - Active plugin tool specs, optional user persona, and optional client control handler.
    /// - `CoordinatedRuntimeContext<'_>` - Coordination tuple `(charter, blackboard, role, occupancy_pct, compact_threshold_pct)`.
    /// - `Option<&FrozenPromptSnapshot>` - Optional per-session frozen prompt snapshot.
    /// - `(&AtomicBool, EventFn, PluginFn)` - Execution tuple `(cancel_flag, stream_event_callback, plugin_dispatch_callback)`.
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, coordination metrics, updated charter, committed prompt snapshot, and execution trace records.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run_agent_turn_streaming_with_snapshot<EventFn, PluginFn>(
        engine: &AgentRuntimeEngine,
        profile: &ModelProviderProfile,
        history: &[LlmChatMessage],
        control_context: CoordinatedControlContext<'_>,
        coord_context: CoordinatedRuntimeContext<'_>,
        initial_snapshot: Option<&FrozenPromptSnapshot>,
        callbacks: (&AtomicBool, EventFn, PluginFn),
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
        PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
    {
        run_agent_turn_streaming_with_snapshot(
            engine,
            profile,
            history,
            control_context,
            coord_context,
            initial_snapshot,
            callbacks,
        )
    }

    /// Summarizes an archived pre-compaction turn slice into a bounded handover note via a single non-streaming LLM request without tools.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target model profile configured by the user.
    /// - `&[LlmChatMessage]` - Ordered older conversation turns to summarize.
    /// - `&TaskCharter` - Active session charter providing goal and constraint context.
    /// - `u64` - Maximum output summary budget in tokens.
    /// - `&AtomicBool` - Cooperative cancellation flag for aborting stale background compaction jobs.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Bounded UTF-8-safe summary Markdown or diagnostic error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn summarize_compaction_slice(
        profile: &ModelProviderProfile,
        older: &[LlmChatMessage],
        charter: &TaskCharter,
        summary_budget_tokens: u64,
        cancel_flag: &AtomicBool,
    ) -> Result<String, String> {
        summarize_compaction_slice_with_llm(
            profile,
            older,
            charter,
            summary_budget_tokens,
            cancel_flag,
        )
    }

    /// Runs a complete societal-rule coordinated multi-turn LLM execution with optional frozen prompt snapshot and sub-agent limits.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
    /// - `&ModelProviderProfile` - User-configured custom model profile.
    /// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
    /// - `CoordinatedControlContext<'_>` - Plugin tool specs, optional persona, and optional client control handler.
    /// - `CoordinatedRuntimeContext<'_>` - Coordination context tuple.
    /// - `SnapshotAndLimits<'_>` - Optional `(initial_snapshot, limits)` tuple.
    /// - `(&AtomicBool, EventFn, PluginFn)` - Cancellation and callback tuple.
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, coordination metrics, updated charter, committed prompt snapshot, and execution trace records.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run_agent_turn_streaming_with_limits<EventFn, PluginFn>(
        engine: &AgentRuntimeEngine,
        profile: &ModelProviderProfile,
        history: &[LlmChatMessage],
        control_context: CoordinatedControlContext<'_>,
        coord_context: CoordinatedRuntimeContext<'_>,
        snapshot_and_limits: SnapshotAndLimits<'_>,
        callbacks: (&AtomicBool, EventFn, PluginFn),
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
        PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
    {
        run_agent_turn_streaming_with_limits(
            engine,
            profile,
            history,
            control_context,
            coord_context,
            snapshot_and_limits,
            callbacks,
        )
    }

    /// WebAssembly stub returning an unsupported error for native snapshot-pinned coordinated streaming LLM execution.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
    /// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
    /// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
    /// - `CoordinatedControlContext<'_>` - Plugin tool specs, optional persona, and optional client control handler (unused on WebAssembly).
    /// - `CoordinatedRuntimeContext<'_>` - Coordination context tuple (unused on WebAssembly).
    /// - `Option<&FrozenPromptSnapshot>` - Optional frozen prompt snapshot (unused on WebAssembly).
    /// - `(&AtomicBool, EventFn, PluginFn)` - Cancellation and callback tuple (unused on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn run_agent_turn_streaming_with_snapshot<EventFn, PluginFn>(
        _engine: &AgentRuntimeEngine,
        _profile: &ModelProviderProfile,
        _history: &[LlmChatMessage],
        _control_context: CoordinatedControlContext<'_>,
        _coord_context: CoordinatedRuntimeContext<'_>,
        _initial_snapshot: Option<&FrozenPromptSnapshot>,
        _callbacks: (&AtomicBool, EventFn, PluginFn),
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
        PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
    {
        run_agent_turn_streaming_with_snapshot(
            _engine,
            _profile,
            _history,
            _control_context,
            _coord_context,
            _initial_snapshot,
            _callbacks,
        )
    }

    /// Runs a complete multi-turn agentic LLM turn with active plugin tool schemas, optional user persona, live SSE streaming, and plugin tool dispatch.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
    /// - `&ModelProviderProfile` - User-configured custom model profile.
    /// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
    /// - `(&[PluginToolSpec], Option<&str>)` - Tuple of `(active_plugin_tools, optional_custom_system_persona)`.
    /// - `&AtomicBool` - Cancellation flag checked between SSE chunks and tool steps.
    /// - `EventFn` - Live streaming event callback receiving incremental Markdown deltas and tool status.
    /// - `PluginFn` - Callback routing non-core tool calls to active plugins.
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, pending approvals, and mutation flag.
    pub fn run_agent_turn_streaming_with_plugins<EventFn, PluginFn>(
        engine: &AgentRuntimeEngine,
        profile: &ModelProviderProfile,
        history: &[LlmChatMessage],
        plugin_context: (&[PluginToolSpec], Option<&str>),
        cancel_flag: &AtomicBool,
        on_event: EventFn,
        plugin_dispatch: PluginFn,
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
        PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
    {
        run_agent_turn_streaming_with_plugins(
            engine,
            profile,
            history,
            plugin_context,
            cancel_flag,
            on_event,
            plugin_dispatch,
        )
    }

    /// Atomically saves `store` to `config_path` creating parent directories as needed.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `models.json` file path.
    /// - `&ModelConfigStore` - Model configuration store to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable write or filesystem error message.
    pub fn save_model_config_store(
        config_path: &Path,
        store: &ModelConfigStore,
    ) -> Result<(), String> {
        save_model_config_store(config_path, store)
    }

    /// Tests connectivity and authentication against `profile`, returning HTTP status, round-trip latency, and discovered model count.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target custom model profile to probe.
    ///
    /// # Returns
    ///
    /// - `ModelConnectionTestResult` - Structured probe outcome.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn test_provider_connection(profile: &ModelProviderProfile) -> ModelConnectionTestResult {
        test_provider_connection(profile)
    }

    /// WebAssembly stub returning an unsupported connection probe result.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Target provider profile (unused on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `ModelConnectionTestResult` - Failed probe result explaining native runtime requirement.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn test_provider_connection(_profile: &ModelProviderProfile) -> ModelConnectionTestResult {
        test_provider_connection(_profile)
    }

    /// Pre-checks `query` against `blackboard`'s grounded memory index and formats a concise cited `[Grounded Memory]` note strictly when verified.
    ///
    /// # Arguments
    ///
    /// - `&CoordinationBlackboard` - Shared thread blackboard holding verified workspace facts.
    /// - `&str` - User query or claim to verify against grounded memory.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cited `[Grounded Memory]` context note strictly for `Grounded` verdicts, or `None` for `Unknown`, `Uncertain`, and `Contradicted`.
    #[must_use]
    pub fn precheck_grounded_context_note(
        blackboard: &CoordinationBlackboard,
        query: &str,
    ) -> Option<String> {
        precheck_grounded_context_note(blackboard, query)
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Read`] for [`LiveHttpStream`].
impl Read for LiveHttpStream {
    /// Implements the `read` operation on [`LiveHttpStream`].
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Mutable reference to a `[u8]` (mutated in place).
    ///
    /// # Returns
    ///
    /// - `io::Result<usize>` - A `io::Result<usize>` value.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.read(buf),
            Self::Tls(tls) => tls.read(buf),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Write`] for [`LiveHttpStream`].
impl Write for LiveHttpStream {
    /// Implements the `write` operation on [`LiveHttpStream`].
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Shared reference to a `[u8]`.
    ///
    /// # Returns
    ///
    /// - `io::Result<usize>` - A `io::Result<usize>` value.
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.write(buf),
            Self::Tls(tls) => tls.write(buf),
        }
    }

    /// Implements the `flush` operation on [`LiveHttpStream`].
    ///
    /// # Returns
    ///
    /// - `io::Result<()>` - A `io::Result<()>` value.
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(tcp) => tcp.flush(),
            Self::Tls(tls) => tls.flush(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<R> Read for CancelAwareStreamReader<'_, R>
where
    R: Read,
{
    /// Implements the `read` operation on [`CancelAwareStreamReader`].
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Mutable reference to a `[u8]` (mutated in place).
    ///
    /// # Returns
    ///
    /// - `io::Result<usize>` - A `io::Result<usize>` value.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Self {
            inner,
            cancel_flag,
            idle_timeout,
        } = self;
        let idle_start: Instant = Instant::now();
        loop {
            if cancel_flag.load(Ordering::Acquire) {
                return Ok(0);
            }
            match inner.read(buf) {
                Ok(n) => return Ok(n),
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err)
                    if err.kind() == io::ErrorKind::WouldBlock
                        || err.kind() == io::ErrorKind::TimedOut =>
                {
                    if cancel_flag.load(Ordering::Acquire) {
                        return Ok(0);
                    }
                    if idle_start.elapsed() >= *idle_timeout {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            STREAM_ERR_IDLE_TIMEOUT,
                        ));
                    }
                }
                Err(err) => return Err(err),
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<R> HttpChunkedReader<R>
where
    R: BufRead,
{
    /// Wraps `inner` in an incremental HTTP/1.1 chunked transfer decoder.
    ///
    /// # Arguments
    ///
    /// - `R` - Buffered HTTP response stream positioned at the first chunk header.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready chunked stream decoder.
    pub(crate) fn new(inner: R) -> Self {
        Self {
            inner,
            remaining_in_chunk: 0,
            finished: false,
            line_buf: Vec::with_capacity(64),
        }
    }

    /// Reads the next non-empty hex chunk-size line, skipping optional chunk extensions.
    ///
    /// # Returns
    ///
    /// - `io::Result<usize>` - Parsed chunk byte length (`0` on terminating chunk or clean EOF).
    fn read_next_chunk_size(&mut self) -> io::Result<usize> {
        let Self {
            inner,
            finished,
            line_buf,
            ..
        } = self;
        loop {
            line_buf.clear();
            let n: usize = inner.read_until(b'\n', line_buf)?;
            if n == 0 {
                *finished = true;
                return Ok(0);
            }
            let line_str: &str = from_utf8(line_buf)
                .map_err(|err: Utf8Error| io::Error::new(io::ErrorKind::InvalidData, err))?
                .trim();
            if line_str.is_empty() {
                continue;
            }
            let hex_part: &str = line_str
                .split(';')
                .next()
                .map(str::trim)
                .unwrap_or_default();
            let size: usize =
                usize::from_str_radix(hex_part, 16).map_err(|err: ParseIntError| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("invalid HTTP chunk size `{hex_part}`: {err}"),
                    )
                })?;
            if size == 0 {
                loop {
                    line_buf.clear();
                    let tn: usize = inner.read_until(b'\n', line_buf)?;
                    if tn == 0 || line_buf.as_slice() == b"\r\n" || line_buf.as_slice() == b"\n" {
                        break;
                    }
                }
                *finished = true;
            }
            return Ok(size);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<R> Read for HttpChunkedReader<R>
where
    R: BufRead,
{
    /// Implements the `read` operation on [`HttpChunkedReader`].
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Mutable reference to a `[u8]` (mutated in place).
    ///
    /// # Returns
    ///
    /// - `io::Result<usize>` - A `io::Result<usize>` value.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Self {
            finished,
            remaining_in_chunk,
            ..
        } = self;
        if *finished || buf.is_empty() {
            return Ok(0);
        }
        if *remaining_in_chunk == 0 {
            let next_len: usize = self.read_next_chunk_size()?;
            if next_len == 0 {
                return Ok(0);
            }
            let Self {
                remaining_in_chunk: rem_slot,
                ..
            } = self;
            *rem_slot = next_len;
        }
        let Self {
            inner,
            remaining_in_chunk,
            finished,
            line_buf,
        } = self;
        let to_read: usize = buf.len().min(*remaining_in_chunk);
        let n: usize = inner.read(&mut buf[..to_read])?;
        if n == 0 {
            *finished = true;
            return Ok(0);
        }
        *remaining_in_chunk = remaining_in_chunk.saturating_sub(n);
        if *remaining_in_chunk == 0 {
            line_buf.clear();
            let _: usize = inner.read_until(b'\n', line_buf)?;
        }
        Ok(n)
    }
}
