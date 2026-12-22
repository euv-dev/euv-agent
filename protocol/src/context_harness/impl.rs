use super::*;

/// Default DSH pruner configuration (`threshold=8192`, `head=4096`, `tail=1024`).
impl Default for ToolResultPrunerConfig {
    /// Builds the canonical DSH deterministic tool result pruner defaults.
    ///
    /// # Returns
    ///
    /// - `Self` - Default pruner configuration.
    fn default() -> Self {
        Self::new(
            HARNESS_PRUNE_THRESHOLD_CHARS,
            HARNESS_PRUNE_HEAD_CHARS,
            HARNESS_PRUNE_TAIL_CHARS,
            HARNESS_PRUNE_MIDDLE_PLACEHOLDER.to_string(),
        )
    }
}

/// Deterministic middle-pruning entrypoints on [`ToolResultPrunerConfig`].
impl ToolResultPrunerConfig {
    /// Deterministically slices an oversized tool result by Unicode codepoints, keeping head and tail slices around the middle placeholder.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pruner configuration.
    /// - `&str` - Raw tool result output string.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Pruned output when length exceeded `threshold_chars`, or `None`.
    #[must_use]
    pub fn prune_middle(&self, raw: &str) -> Option<String> {
        prune_tool_result_middle(raw, self)
    }
}

/// Validation helpers for [`TodoWriteConfig`].
impl TodoWriteConfig {
    /// Validates a full-list replacement [`HarnessTodoItem`] slice against `allow_parallel_in_progress`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Todo write configuration.
    /// - `&[HarnessTodoItem]` - Proposed replacement items.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit when valid or diagnostic error.
    pub fn validate_items(&self, items: &[HarnessTodoItem]) -> Result<(), String> {
        validate_todo_write_items(items, *self)
    }
}

/// Parsing helpers for [`HarnessTodoStatus`].
impl HarnessTodoStatus {
    /// Parses a wire status string (`pending`, `in_progress`, `completed`) into [`HarnessTodoStatus`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw status string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed status variant or `None`.
    #[must_use]
    pub fn parse_wire(raw: &str) -> Option<Self> {
        parse_harness_todo_status(raw)
    }
}

/// Default DSH compaction policy (`threshold=0.80`, `retain=0.16`, `max_retries=2`).
impl Default for CompactionPolicy {
    /// Builds the canonical ratio-scaled compaction policy.
    ///
    /// # Returns
    ///
    /// - `Self` - Default compaction policy.
    fn default() -> Self {
        Self {
            threshold_ratio: HARNESS_COMPACT_THRESHOLD_RATIO,
            retain_ratio: HARNESS_COMPACT_RETAIN_RATIO,
            max_retries: HARNESS_COMPACT_DEFAULT_RETRIES,
            model_overrides: BTreeMap::new(),
        }
    }
}

/// Policy resolution helpers for [`CompactionPolicy`].
impl CompactionPolicy {
    /// Resolves effective `(threshold_ratio, retain_ratio)` for `model_id`, honoring per-model overrides.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compaction policy.
    /// - `&str` - Upstream model identifier string.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Clamped `(threshold_ratio, retain_ratio)` pair for `model_id`.
    #[must_use]
    pub fn resolve_for_model(&self, model_id: &str) -> (f32, f32) {
        let lower: String = model_id.trim().to_ascii_lowercase();
        let Self {
            threshold_ratio,
            retain_ratio,
            model_overrides,
            ..
        } = self;
        if !lower.is_empty() {
            for (pattern, policy) in model_overrides.iter() {
                if !pattern.is_empty() && lower.contains(&pattern.to_ascii_lowercase()) {
                    return (
                        policy.get_threshold_ratio().clamp(0.25, 0.95),
                        policy.get_retain_ratio().clamp(0.05, 0.45),
                    );
                }
            }
        }
        (
            threshold_ratio.clamp(0.25, 0.95),
            retain_ratio.clamp(0.05, 0.45),
        )
    }

    /// Computes exact `(threshold_tokens, retain_tokens)` scaled to `context_window_tokens`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compaction policy.
    /// - `&str` - Upstream model identifier string.
    /// - `u64` - Model context window size in tokens.
    ///
    /// # Returns
    ///
    /// - `(u64, u64)` - Tuple `(threshold_tokens, retain_tokens)`.
    #[must_use]
    pub fn token_budgets(&self, model_id: &str, context_window_tokens: u64) -> (u64, u64) {
        let (thresh_r, retain_r): (f32, f32) = self.resolve_for_model(model_id);
        let win_f: f64 = context_window_tokens.max(1) as f64;
        let thresh_tok: u64 = ((win_f * (thresh_r as f64)).round() as u64).max(1);
        let retain_tok: u64 = ((win_f * (retain_r as f64)).round() as u64).max(1);
        (thresh_tok, retain_tok)
    }

    /// Validates that `candidate` is wrapped in `<compacted-summary>...</compacted-summary>` and contains all 8 mandatory DSH Markdown headings in order.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate summary text.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Canonical `<compacted-summary>` block or validation error.
    pub fn validate_summary(candidate: &str) -> Result<String, String> {
        validate_compacted_summary(candidate)
    }
}

/// Append-only event recording, JSONL persistence, and non-destructive model-surface projection for [`SessionEventLog`].
impl SessionEventLog {
    /// Creates an empty append-only session event log for `session_id`.
    ///
    /// # Arguments
    ///
    /// - `String` - Stable session or thread identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Fresh log starting at sequence `1`.
    #[must_use]
    pub fn new(session_id: String) -> Self {
        Self {
            session_id,
            next_seq: 1,
            events: Vec::new(),
        }
    }

    /// Estimates token count deterministically from UTF-8 text length.
    ///
    /// # Arguments
    ///
    /// - `&str` - Input UTF-8 text slice.
    ///
    /// # Returns
    ///
    /// - `u64` - Estimated token count.
    #[must_use]
    pub fn estimate_text_tokens(text: &str) -> u64 {
        estimate_harness_tokens(text)
    }

    /// Estimates total token footprint across a slice of [`LlmChatMessage`] turns.
    ///
    /// # Arguments
    ///
    /// - `&[LlmChatMessage]` - Messages to measure.
    ///
    /// # Returns
    ///
    /// - `u64` - Estimated token count.
    #[must_use]
    pub fn estimate_messages_tokens(messages: &[LlmChatMessage]) -> u64 {
        estimate_harness_messages_tokens(messages)
    }

    /// Formats an append-only `<system-reminder>` block wrapping `body`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Reminder text payload.
    ///
    /// # Returns
    ///
    /// - `String` - Text wrapped in `<system-reminder>` tags.
    #[must_use]
    pub fn wrap_reminder(body: &str) -> String {
        wrap_system_reminder(body)
    }

    /// Appends a single lossless event to the log and returns its assigned monotonic sequence number.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable session event log.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    /// - `SessionEventKind` - Event payload to append.
    ///
    /// # Returns
    ///
    /// - `u64` - Assigned 1-based monotonic sequence number.
    pub fn append(&mut self, timestamp_ms: u64, kind: SessionEventKind) -> u64 {
        let Self {
            next_seq, events, ..
        } = self;
        if *next_seq == 0 {
            *next_seq = 1;
        }
        let assigned: u64 = *next_seq;
        *next_seq = assigned.saturating_add(1);
        events.push(SessionEvent::new(assigned, timestamp_ms, kind));
        assigned
    }

    /// Appends a single non-system [`LlmChatMessage`] to the lossless session event log.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable session event log.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    /// - `&LlmChatMessage` - Conversation message to record.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Assigned sequence number, or `None` when `msg` has `LlmMessageRole::System`.
    pub fn append_llm_message(&mut self, timestamp_ms: u64, msg: &LlmChatMessage) -> Option<u64> {
        match msg.get_role() {
            LlmMessageRole::System => None,
            LlmMessageRole::User => Some(self.append(
                timestamp_ms,
                SessionEventKind::UserMessage {
                    content: msg.get_content().clone(),
                },
            )),
            LlmMessageRole::Assistant => Some(self.append(
                timestamp_ms,
                SessionEventKind::AssistantMessage {
                    content: msg.get_content().clone(),
                    reasoning_content: msg.get_reasoning_content().clone(),
                    tool_calls: msg.get_tool_calls().clone(),
                },
            )),
            LlmMessageRole::Tool => Some(self.append(
                timestamp_ms,
                SessionEventKind::ToolResult {
                    tool_call_id: msg.get_tool_call_id().clone(),
                    tool_name: msg.get_tool_name().clone(),
                    content: msg.get_content().clone(),
                    is_error: false,
                },
            )),
        }
    }

    /// Initializes a [`SessionEventLog`] by ingesting all non-system messages from an existing [`LlmChatMessage`] slice.
    ///
    /// # Arguments
    ///
    /// - `String` - Stable session identifier.
    /// - `&[LlmChatMessage]` - Existing conversation messages.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated append-only session event log.
    #[must_use]
    pub fn from_llm_messages(
        session_id: String,
        messages: &[LlmChatMessage],
        timestamp_ms: u64,
    ) -> Self {
        let mut log: Self = Self::new(session_id);
        for msg in messages.iter() {
            let _: Option<u64> = log.append_llm_message(timestamp_ms, msg);
        }
        log
    }

    /// Appends a non-destructive `SurfaceOp::Replace` projection superseding `start_seq..=end_seq` on the model-facing surface.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable session event log.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    /// - `(u64, u64)` - Inclusive `(start_seq, end_seq)` raw sequence range replaced on the surface.
    /// - `Vec<u64>` - Exact list of raw event sequence numbers replaced.
    /// - `(LlmMessageRole, String, String, String)` - Tuple `(role, content, tool_call_id, tool_name)`.
    ///
    /// # Returns
    ///
    /// - `u64` - Sequence number assigned to the projection event.
    pub fn append_surface_replace(
        &mut self,
        timestamp_ms: u64,
        range: (u64, u64),
        source_event_seqs: Vec<u64>,
        replacement: (LlmMessageRole, String, String, String),
    ) -> u64 {
        let (start, end): (u64, u64) = range;
        let (replacement_role, replacement_content, tool_call_id, tool_name): (
            LlmMessageRole,
            String,
            String,
            String,
        ) = replacement;
        self.append(
            timestamp_ms,
            SessionEventKind::SurfaceProjection {
                surface_op: SurfaceOp::Replace { start, end },
                source_event_seqs,
                replacement_role,
                replacement_content,
                tool_call_id,
                tool_name,
            },
        )
    }

    /// Projects the append-only log into the active model-facing surface by overlaying all `SurfaceProjection` replacements without mutating raw events.
    ///
    /// # Returns
    ///
    /// - `Vec<ProjectedSurfaceMessage>` - Ordered messages ready for upstream LLM APIs alongside their raw sequence bounds.
    #[must_use]
    pub fn project_surface(&self) -> Vec<ProjectedSurfaceMessage> {
        let Self { events, .. } = self;
        let mut active: Vec<ProjectedSurfaceMessage> = Vec::with_capacity(events.len());
        for ev in events.iter() {
            let seq: u64 = ev.get_seq();
            match ev.get_kind() {
                SessionEventKind::UserMessage { content } => {
                    active.push(ProjectedSurfaceMessage::new(
                        seq,
                        seq,
                        false,
                        LlmChatMessage::new(LlmMessageRole::User, content.clone()),
                    ));
                }
                SessionEventKind::AssistantMessage {
                    content,
                    reasoning_content,
                    tool_calls,
                } => {
                    let mut msg: LlmChatMessage =
                        LlmChatMessage::new(LlmMessageRole::Assistant, content.clone());
                    let _: &mut LlmChatMessage = msg
                        .set_reasoning_content(reasoning_content.clone())
                        .set_tool_calls(tool_calls.clone());
                    active.push(ProjectedSurfaceMessage::new(seq, seq, false, msg));
                }
                SessionEventKind::ToolResult {
                    tool_call_id,
                    tool_name,
                    content,
                    ..
                } => {
                    let mut msg: LlmChatMessage =
                        LlmChatMessage::new(LlmMessageRole::Tool, content.clone());
                    let _: &mut LlmChatMessage = msg
                        .set_tool_call_id(tool_call_id.clone())
                        .set_tool_name(tool_name.clone());
                    active.push(ProjectedSurfaceMessage::new(seq, seq, false, msg));
                }
                SessionEventKind::SystemReminder { content, .. } => {
                    active.push(ProjectedSurfaceMessage::new(
                        seq,
                        seq,
                        false,
                        LlmChatMessage::new(LlmMessageRole::User, wrap_system_reminder(content)),
                    ));
                }
                SessionEventKind::SubagentReport {
                    agent_id,
                    mode,
                    status,
                    summary,
                    artifacts,
                } => {
                    let mode_lbl: &str = match mode {
                        SubagentMode::Spawn => "spawn",
                        SubagentMode::Fork => "fork",
                    };
                    let status_lbl: &str = match status {
                        SubagentReportStatus::Completed => "completed",
                        SubagentReportStatus::Blocked => "blocked",
                        SubagentReportStatus::Failed => "failed",
                    };
                    let art_line: String = if artifacts.is_empty() {
                        String::new()
                    } else {
                        format!("\nartifacts: {}", artifacts.join(", "))
                    };
                    let body: String = format!(
                        "[subagent_report id={agent_id} mode={mode_lbl} status={status_lbl}]\n{summary}{art_line}"
                    );
                    active.push(ProjectedSurfaceMessage::new(
                        seq,
                        seq,
                        false,
                        LlmChatMessage::new(LlmMessageRole::User, wrap_system_reminder(&body)),
                    ));
                }
                SessionEventKind::TodoWrite { .. } => {}
                SessionEventKind::SurfaceProjection {
                    surface_op,
                    replacement_role,
                    replacement_content,
                    tool_call_id,
                    tool_name,
                    ..
                } => {
                    let SurfaceOp::Replace { start, end } = *surface_op;
                    let mut rep_msg: LlmChatMessage =
                        LlmChatMessage::new(*replacement_role, replacement_content.clone());
                    if !tool_call_id.is_empty() {
                        let _: &mut LlmChatMessage = rep_msg.set_tool_call_id(tool_call_id.clone());
                    }
                    if !tool_name.is_empty() {
                        let _: &mut LlmChatMessage = rep_msg.set_tool_name(tool_name.clone());
                    }
                    let projected_item: ProjectedSurfaceMessage =
                        ProjectedSurfaceMessage::new(start, end, true, rep_msg);
                    let mut next_active: Vec<ProjectedSurfaceMessage> =
                        Vec::with_capacity(active.len());
                    let mut inserted: bool = false;
                    for existing in active.into_iter() {
                        let overlaps: bool =
                            existing.get_end_seq() >= start && existing.get_start_seq() <= end;
                        if overlaps {
                            if !inserted {
                                next_active.push(projected_item.clone());
                                inserted = true;
                            }
                        } else {
                            next_active.push(existing);
                        }
                    }
                    if !inserted {
                        next_active.push(projected_item);
                    }
                    active = next_active;
                }
            }
        }
        active
    }

    /// Projects the append-only log directly into a ready-to-send `Vec<LlmChatMessage>` slice.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Model-facing conversation surface.
    #[must_use]
    pub fn project_llm_messages(&self) -> Vec<LlmChatMessage> {
        self.project_surface()
            .into_iter()
            .map(|item: ProjectedSurfaceMessage| item.message)
            .collect()
    }

    /// Returns the active checklist produced by the latest `TodoWrite` event in the log.
    ///
    /// # Returns
    ///
    /// - `Vec<HarnessTodoItem>` - Latest replaced checklist (empty when no `todo_write` occurred).
    #[must_use]
    pub fn latest_todos(&self) -> Vec<HarnessTodoItem> {
        let Self { events, .. } = self;
        for ev in events.iter().rev() {
            if let SessionEventKind::TodoWrite { items } = ev.get_kind() {
                return items.clone();
            }
        }
        Vec::new()
    }

    /// Serializes the append-only session log into line-delimited JSONL for lossless disk storage and replay.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Line-delimited JSONL string or serialization error.
    pub fn encode_jsonl(&self) -> Result<String, String> {
        let Self { events, .. } = self;
        let mut lines: Vec<String> = Vec::with_capacity(events.len());
        for ev in events.iter() {
            let encoded: String = to_string(ev).map_err(|err: Error| err.to_string())?;
            lines.push(encoded);
        }
        Ok(lines.join("\n"))
    }

    /// Reconstructs an append-only [`SessionEventLog`] from line-delimited JSONL text.
    ///
    /// # Arguments
    ///
    /// - `String` - Session identifier.
    /// - `&str` - Raw JSONL text loaded from disk.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Reconstructed lossless session log or parse error.
    pub fn decode_jsonl(session_id: String, raw: &str) -> Result<Self, String> {
        let mut events: Vec<SessionEvent> = Vec::new();
        let mut max_seq: u64 = 0;
        for line in raw.lines() {
            let trimmed: &str = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let ev: SessionEvent =
                from_str::<SessionEvent>(trimmed).map_err(|err: Error| err.to_string())?;
            max_seq = max_seq.max(ev.get_seq());
            events.push(ev);
        }
        Ok(Self {
            session_id,
            next_seq: max_seq.saturating_add(1).max(1),
            events,
        })
    }
}
