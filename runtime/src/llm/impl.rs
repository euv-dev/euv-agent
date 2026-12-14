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
                let _: &mut Self = self.set_pending(after.to_string());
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
                let _: &mut Self = self.set_pending(tail.to_string());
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
        self.get_mut_pending_bytes().extend_from_slice(bytes);
        let mut drained: Vec<Vec<u8>> = Vec::new();
        {
            let buf: &mut Vec<u8> = self.get_mut_pending_bytes();
            let mut start: usize = 0;
            for (idx, &byte) in buf.iter().enumerate() {
                if byte == b'\n' {
                    drained.push(buf[start..=idx].to_vec());
                    start = idx + 1;
                }
            }
            if start > 0 {
                let _: Vec<u8> = buf.drain(..start).collect();
            }
        }
        for line_bytes in drained.into_iter() {
            let line_cow: Cow<'_, str> = String::from_utf8_lossy(&line_bytes);
            self.push_line(line_cow.as_ref(), on_chunk);
        }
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
        let Ok(val) = from_str::<Value>(data) else {
            return;
        };
        match self.get_wire_api() {
            ProviderWireApi::OpenAiChat => self.apply_openai_chat_event(&val, on_chunk),
            ProviderWireApi::OpenAiResponses => self.apply_openai_responses_event(&val, on_chunk),
            ProviderWireApi::AnthropicMessages => self.apply_anthropic_event(&val, on_chunk),
            ProviderWireApi::GeminiGenerateContent => self.apply_gemini_event(&val, on_chunk),
        }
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
            let mut flushed: Vec<(bool, String)> = Vec::new();
            self.get_mut_think_splitter().finish_dispatch(
                &mut |is_reasoning: bool, slice: &str| {
                    flushed.push((is_reasoning, slice.to_string()));
                },
            );
            for (is_reasoning, slice) in flushed.into_iter() {
                if is_reasoning {
                    let _: &mut Self = self.set_had_reasoning(true);
                    self.get_mut_full_reasoning().push_str(&slice);
                } else {
                    self.get_mut_full_text().push_str(&slice);
                }
                on_chunk(is_reasoning, &slice);
            }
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
                let mut emitted: Vec<(bool, String)> = Vec::new();
                self.get_mut_think_splitter().push_dispatch(
                    chunk,
                    &mut |is_reasoning: bool, slice: &str| {
                        emitted.push((is_reasoning, slice.to_string()));
                    },
                );
                for (is_reasoning, slice) in emitted.into_iter() {
                    if is_reasoning {
                        let _: &mut Self = self.set_had_reasoning(true);
                        self.get_mut_full_reasoning().push_str(&slice);
                    } else {
                        self.get_mut_full_text().push_str(&slice);
                    }
                    on_chunk(is_reasoning, &slice);
                }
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
