use super::*;

/// Static wire-history, sanitization, timeline reconciliation, and title helpers on [`WireHistoryBuilder`].
impl WireHistoryBuilder {
    /// Strips internal wire notices (`<availability_notice>`, `<live_vision_hint>`, `<system-reminder>`, `[Remote PC ...]`, swarm sentinels, and internal subagent fences) from `text`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw input text.
    ///
    /// # Returns
    ///
    /// - `String` - Clean display-safe Markdown text.
    #[must_use]
    pub fn strip_internal_wire_notices(text: &str) -> String {
        strip_internal_wire_notices_impl(text)
    }

    /// Sanitizes raw user prompt text for visible chat bubbles without mutating any wire-only supplements.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw user prompt string.
    ///
    /// # Returns
    ///
    /// - `String` - Clean display-safe user message body.
    #[must_use]
    pub fn sanitize_user_display(text: &str) -> String {
        strip_internal_wire_notices_impl(text)
    }

    /// Sanitizes raw assistant Markdown output for visible chat bubbles by removing internal sentinels, reminders, and spawn fences.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw assistant response Markdown.
    ///
    /// # Returns
    ///
    /// - `String` - Clean display-safe assistant message body.
    #[must_use]
    pub fn sanitize_assistant_display(text: &str) -> String {
        strip_internal_wire_notices_impl(text)
    }

    /// Borrow-preserving assistant display sanitizer avoiding heap allocations whenever `text` contains no sentinels or internal wire directives.
    ///
    /// # Arguments
    ///
    /// - `&'a str` - Raw stored or live-streaming assistant response Markdown.
    /// - `bool` - `true` when sanitizing an in-flight streaming buffer.
    ///
    /// # Returns
    ///
    /// - `Cow<'a, str>` - Borrowed clean slice or owned sanitized display Markdown.
    #[must_use]
    pub fn sanitize_assistant_display_cow<'a>(text: &'a str, streaming: bool) -> Cow<'a, str> {
        strip_internal_wire_notices_cow(text, streaming)
    }

    /// Builds a strictly alternating outbound [`LlmChatMessage`] history attaching `wire_supplements` strictly on wire payloads and `trailing_attachments` on the trailing user message.
    ///
    /// # Arguments
    ///
    /// - `&[ConversationMessage]` - Stored thread chat messages.
    /// - `&BTreeMap<String, Vec<String>>` - Wire-only supplements keyed by message ID.
    /// - `&[LlmMediaAttachment]` - Trailing multimodal attachments for the active turn.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Outbound protocol message list with aligned trailing tool results.
    #[must_use]
    pub fn build_llm_history(
        messages: &[ConversationMessage],
        wire_supplements: &BTreeMap<String, Vec<String>>,
        trailing_attachments: &[LlmMediaAttachment],
    ) -> Vec<LlmChatMessage> {
        build_llm_history_impl(messages, wire_supplements, trailing_attachments, None)
    }

    /// Builds an outbound [`LlmChatMessage`] history appending `fallback_prompt` when history is empty or ends on a non-user message.
    ///
    /// # Arguments
    ///
    /// - `&[ConversationMessage]` - Stored thread chat messages.
    /// - `&BTreeMap<String, Vec<String>>` - Wire-only supplements keyed by message ID.
    /// - `&[LlmMediaAttachment]` - Trailing multimodal attachments for the active turn.
    /// - `&str` - Fallback user instruction text.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Outbound protocol message list with aligned trailing tool results.
    #[must_use]
    pub fn build_llm_history_with_fallback(
        messages: &[ConversationMessage],
        wire_supplements: &BTreeMap<String, Vec<String>>,
        trailing_attachments: &[LlmMediaAttachment],
        fallback_prompt: &str,
    ) -> Vec<LlmChatMessage> {
        build_llm_history_impl(
            messages,
            wire_supplements,
            trailing_attachments,
            Some(fallback_prompt),
        )
    }

    /// Reconciles live streaming timeline segments with final assistant body, reasoning, call records, and persisted dynamic UI blocks.
    ///
    /// # Arguments
    ///
    /// - `Vec<ChatTimelineSegment>` - Live streaming timeline recorded during execution.
    /// - `&str` - Final sanitized assistant Markdown body.
    /// - `&str` - Final accumulated reasoning prose.
    /// - `&[AgentCallRecord]` - Completed call records bound to this assistant turn.
    /// - `&[DynamicUiBlock]` - Live dynamically mounted UI blocks in live arrival order.
    /// - `&[DynamicUiBlock]` - Final persisted UI blocks stored on the assistant message.
    ///
    /// # Returns
    ///
    /// - `Vec<ChatTimelineSegment>` - Index-consistent chronological timeline ready for persistence.
    #[must_use]
    pub fn reconcile_final_timeline(
        live_timeline: Vec<ChatTimelineSegment>,
        body: &str,
        final_reasoning: &str,
        final_call_records: &[AgentCallRecord],
        mounted_dynamic_blocks: &[DynamicUiBlock],
        persisted_blocks: &[DynamicUiBlock],
    ) -> Vec<ChatTimelineSegment> {
        let mut mapped_live_blocks: Vec<Option<usize>> =
            Vec::with_capacity(mounted_dynamic_blocks.len());
        let mut used_persisted: BTreeSet<usize> = BTreeSet::new();
        for live_blk in mounted_dynamic_blocks.iter() {
            let found: Option<usize> = persisted_blocks
                .iter()
                .enumerate()
                .find(|(idx, cand): &(usize, &DynamicUiBlock)| {
                    !used_persisted.contains(idx) && *cand == live_blk
                })
                .map(|(idx, _): (usize, &DynamicUiBlock)| idx);
            if let Some(idx) = found {
                let _: bool = used_persisted.insert(idx);
            }
            mapped_live_blocks.push(found);
        }
        let mut out: Vec<ChatTimelineSegment> = Vec::with_capacity(live_timeline.len() + 4);
        let mut referenced_blocks: BTreeSet<usize> = BTreeSet::new();
        for seg in live_timeline.into_iter() {
            match seg {
                ChatTimelineSegment::DynamicBlock { block_index } => {
                    if let Some(Some(mapped_idx)) = mapped_live_blocks.get(block_index)
                        && referenced_blocks.insert(*mapped_idx)
                    {
                        out.push(ChatTimelineSegment::DynamicBlock {
                            block_index: *mapped_idx,
                        });
                    }
                }
                ChatTimelineSegment::Reasoning { text } => {
                    if !text.trim().is_empty() {
                        out.push(ChatTimelineSegment::Reasoning { text });
                    }
                }
                ChatTimelineSegment::Text { markdown } => {
                    let clean_md: String = Self::sanitize_assistant_display(&markdown);
                    if !clean_md.is_empty() {
                        out.push(ChatTimelineSegment::Text { markdown: clean_md });
                    }
                }
                ChatTimelineSegment::Call { call_id } => {
                    push_unique_timeline_call(&mut out, &call_id);
                }
            }
        }
        let has_reasoning: bool = out
            .iter()
            .any(|seg: &ChatTimelineSegment| matches!(seg, ChatTimelineSegment::Reasoning { .. }));
        if !has_reasoning && !final_reasoning.trim().is_empty() {
            out.insert(
                0,
                ChatTimelineSegment::Reasoning {
                    text: final_reasoning.trim().to_string(),
                },
            );
        }
        let has_text: bool = out
            .iter()
            .any(|seg: &ChatTimelineSegment| matches!(seg, ChatTimelineSegment::Text { .. }));
        if !has_text && !body.trim().is_empty() {
            out.push(ChatTimelineSegment::Text {
                markdown: body.trim().to_string(),
            });
        }
        for rec in final_call_records.iter() {
            push_unique_timeline_call(&mut out, rec.get_id());
        }
        for idx in 0..persisted_blocks.len() {
            if referenced_blocks.insert(idx) {
                out.push(ChatTimelineSegment::DynamicBlock { block_index: idx });
            }
        }
        out
    }

    /// Removes resolved `ApprovalGate` blocks matching `approval_id` from `blocks_map` and remaps surviving `DynamicBlock` indices in `timelines_map`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Resolved approval identifier to prune.
    /// - `&mut BTreeMap<String, Vec<DynamicUiBlock>>` - Per-message dynamic block map updated in place.
    /// - `&mut BTreeMap<String, Vec<ChatTimelineSegment>>` - Per-message chronological timeline map kept index-consistent.
    pub fn prune_approval_gates_from_blocks_and_timelines(
        approval_id: &str,
        blocks_map: &mut BTreeMap<String, Vec<DynamicUiBlock>>,
        timelines_map: &mut BTreeMap<String, Vec<ChatTimelineSegment>>,
    ) {
        let msg_ids: Vec<String> = blocks_map.keys().cloned().collect();
        for msg_id in msg_ids.into_iter() {
            if let Some(list) = blocks_map.get_mut(&msg_id) {
                let mut remap: Vec<Option<usize>> = Vec::with_capacity(list.len());
                let mut kept: Vec<DynamicUiBlock> = Vec::with_capacity(list.len());
                for blk in list.drain(..) {
                    let is_target: bool = matches!(
                        &blk,
                        DynamicUiBlock::ApprovalGate {
                            approval_id: bid, ..
                        } if bid.as_str() == approval_id
                    );
                    if is_target {
                        remap.push(None);
                    } else {
                        let next_idx: usize = kept.len();
                        remap.push(Some(next_idx));
                        kept.push(blk);
                    }
                }
                *list = kept;
                if let Some(tl) = timelines_map.get_mut(&msg_id) {
                    let mut updated_tl: Vec<ChatTimelineSegment> = Vec::with_capacity(tl.len());
                    for seg in tl.drain(..) {
                        match seg {
                            ChatTimelineSegment::DynamicBlock { block_index } => {
                                if let Some(Some(new_idx)) = remap.get(block_index) {
                                    updated_tl.push(ChatTimelineSegment::DynamicBlock {
                                        block_index: *new_idx,
                                    });
                                }
                            }
                            other => updated_tl.push(other),
                        }
                    }
                    *tl = updated_tl;
                }
            }
        }
        blocks_map.retain(|_: &String, list: &mut Vec<DynamicUiBlock>| !list.is_empty());
    }

    /// Removes resolved `ApprovalGate` blocks matching `approval_id` across both thread-level blocks and per-message blocks/timelines.
    ///
    /// # Arguments
    ///
    /// - `&mut ConversationThread` - Owning conversation thread to update in place.
    /// - `&str` - Resolved approval identifier to prune.
    pub fn prune_approval_gates_from_thread(thread: &mut ConversationThread, approval_id: &str) {
        thread
            .get_mut_dynamic_blocks()
            .retain(|blk: &DynamicUiBlock| {
                !matches!(
                    blk,
                    DynamicUiBlock::ApprovalGate {
                        approval_id: bid, ..
                    } if bid.as_str() == approval_id
                )
            });
        let mut blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> =
            take(thread.get_mut_message_blocks());
        let mut timelines_map: BTreeMap<String, Vec<ChatTimelineSegment>> =
            take(thread.get_mut_message_timelines());
        Self::prune_approval_gates_from_blocks_and_timelines(
            approval_id,
            &mut blocks_map,
            &mut timelines_map,
        );
        let _: &mut ConversationThread = thread
            .set_message_blocks(blocks_map)
            .set_message_timelines(timelines_map);
    }

    /// Derives a clean, bounded single-line conversation thread title from an opening user prompt.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw opening user prompt text.
    ///
    /// # Returns
    ///
    /// - `String` - Clean title capped to 48 characters or [`CONVERSATION_DEFAULT_THREAD_TITLE`].
    #[must_use]
    pub fn derive_thread_title(raw_prompt: &str) -> String {
        let clean: String = Self::sanitize_user_display(raw_prompt);
        let first_line: &str = clean
            .lines()
            .map(str::trim)
            .find(|line: &&str| !line.is_empty())
            .unwrap_or("");
        if first_line.is_empty() {
            return CONVERSATION_DEFAULT_THREAD_TITLE.to_string();
        }
        let collapsed: String = first_line
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
        let char_count: usize = collapsed.chars().count();
        if char_count <= DERIVED_TITLE_MAX_CHARS {
            return collapsed;
        }
        let take_chars: usize = DERIVED_TITLE_MAX_CHARS.saturating_sub(TITLE_ELLIPSIS.len());
        let mut out: String = collapsed.chars().take(take_chars).collect();
        out.push_str(TITLE_ELLIPSIS);
        out
    }

    /// Appends `incoming` dynamic UI blocks to `target` with approval-gate deduplication and eviction of oldest non-approval blocks beyond `max_len`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<DynamicUiBlock>` - Target dynamic block collection.
    /// - `&[DynamicUiBlock]` - Incoming blocks from a turn or tool invocation.
    /// - `usize` - Maximum retained count for non-approval blocks.
    pub fn push_dynamic_blocks_protecting_approvals(
        target: &mut Vec<DynamicUiBlock>,
        incoming: &[DynamicUiBlock],
        max_len: usize,
    ) {
        for blk in incoming.iter() {
            if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk
                && target.iter().any(|existing: &DynamicUiBlock| {
                    matches!(
                        existing,
                        DynamicUiBlock::ApprovalGate {
                            approval_id: existing_id,
                            ..
                        } if existing_id.as_str() == approval_id.as_str()
                    )
                })
            {
                continue;
            }
            target.push(blk.clone());
        }
        while target.len() > max_len {
            let Some(evict_idx) = target.iter().position(|blk: &DynamicUiBlock| {
                !matches!(blk, DynamicUiBlock::ApprovalGate { .. })
            }) else {
                break;
            };
            let _: DynamicUiBlock = target.remove(evict_idx);
        }
    }

    /// Inserts or updates `record` by ID inside `records`, preserving any previously bound non-empty `message_id`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<AgentCallRecord>` - Target call record collection.
    /// - `AgentCallRecord` - Incoming live or completed call record.
    pub fn upsert_call_record(records: &mut Vec<AgentCallRecord>, mut record: AgentCallRecord) {
        if let Some(existing) = records
            .iter_mut()
            .find(|item: &&mut AgentCallRecord| item.get_id() == record.get_id())
        {
            if record.get_message_id().trim().is_empty()
                && !existing.get_message_id().trim().is_empty()
            {
                let _: &mut AgentCallRecord =
                    record.set_message_id(existing.get_message_id().clone());
            }
            *existing = record;
        } else {
            records.push(record);
        }
    }
}
