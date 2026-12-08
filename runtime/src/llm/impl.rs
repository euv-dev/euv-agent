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
                let buf: String = std::mem::take(self.get_mut_pending());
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
                let buf: String = std::mem::take(self.get_mut_pending());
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
        let remaining: String = std::mem::take(self.get_mut_pending());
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
