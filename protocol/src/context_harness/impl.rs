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

    /// Evaluates the dual soft/hard compaction watermark (`0.60E` soft background, `0.95E` hard overflow) for `current_tokens`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compaction policy.
    /// - `&str` - Upstream model identifier string.
    /// - `u64` - Effective context window size in tokens.
    /// - `u64` - Current projected context occupancy in tokens.
    ///
    /// # Returns
    ///
    /// - `CompactionWatermark` - Active compaction tier (`Normal`, `SoftBackground`, or `HardOverflow`).
    #[must_use]
    pub fn evaluate_watermark(
        &self,
        model_id: &str,
        context_window_tokens: u64,
        current_tokens: u64,
    ) -> CompactionWatermark {
        let (thresh_r, _): (f32, f32) = self.resolve_for_model(model_id);
        let win_f: f64 = context_window_tokens.max(1) as f64;
        let soft_r: f32 = thresh_r.min(HARNESS_COMPACT_SOFT_RATIO);
        let soft_tok: u64 = ((win_f * (soft_r as f64)).round() as u64).max(1);
        let hard_tok: u64 = ((win_f * (HARNESS_COMPACT_HARD_RATIO as f64)).round() as u64).max(1);
        if current_tokens >= hard_tok {
            CompactionWatermark::HardOverflow
        } else if current_tokens >= soft_tok {
            CompactionWatermark::SoftBackground
        } else {
            CompactionWatermark::Normal
        }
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

    /// Estimates token footprint for a single borrowed [`LlmChatMessage`].
    ///
    /// # Arguments
    ///
    /// - `&LlmChatMessage` - Single message to measure.
    ///
    /// # Returns
    ///
    /// - `u64` - Estimated token count.
    #[must_use]
    pub fn estimate_message_tokens(msg: &LlmChatMessage) -> u64 {
        estimate_harness_message_tokens(msg)
    }

    /// Estimates total token footprint directly over borrowed [`ProjectedSurfaceMessage`] entries without cloning.
    ///
    /// # Arguments
    ///
    /// - `&[ProjectedSurfaceMessage]` - Projected surface messages to measure.
    ///
    /// # Returns
    ///
    /// - `u64` - Estimated token count.
    #[must_use]
    pub fn estimate_surface_tokens(surface: &[ProjectedSurfaceMessage]) -> u64 {
        estimate_harness_surface_tokens(surface)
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

    /// Scans the complete raw append-only event log (including compacted history) for verbatim matches and returns `±context_radius` surrounding turns.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lossless session event log.
    /// - `&str` - Search query or incoming turn text.
    /// - `usize` - Maximum number of top-ranked hits to return.
    /// - `usize` - Surrounding conversational event radius included before and after each hit.
    ///
    /// # Returns
    ///
    /// - `Vec<VerbatimArchiveHit>` - Ranked verbatim archive hits with surrounding turn windows.
    #[must_use]
    pub fn scan_verbatim_archive(
        &self,
        query: &str,
        max_hits: usize,
        context_radius: usize,
    ) -> Vec<VerbatimArchiveHit> {
        let terms: Vec<String> = extract_archive_query_terms(query);
        if terms.is_empty() || max_hits == 0 {
            return Vec::new();
        }
        let Self { events, .. } = self;
        let conv_events: Vec<(u64, &'static str, &str)> = events
            .iter()
            .filter_map(|ev: &SessionEvent| {
                extract_verbatim_event_text(ev.get_kind())
                    .map(|(role, txt): (&'static str, &str)| (ev.get_seq(), role, txt))
            })
            .collect();
        let mut scored: Vec<(usize, usize, Vec<String>)> = Vec::new();
        for (pos, (_, _, text)) in conv_events.iter().enumerate() {
            let lower: String = text.to_ascii_lowercase();
            let mut matched: Vec<String> = Vec::new();
            for term in terms.iter() {
                if lower.contains(term.as_str()) {
                    matched.push(term.clone());
                }
            }
            if !matched.is_empty() {
                scored.push((matched.len(), pos, matched));
            }
        }
        scored.sort_by(
            |a: &(usize, usize, Vec<String>), b: &(usize, usize, Vec<String>)| {
                b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1))
            },
        );
        let mut out: Vec<VerbatimArchiveHit> = Vec::new();
        for (_, pos, matched) in scored.into_iter().take(max_hits) {
            let (seq, role, _): (u64, &'static str, &str) = conv_events[pos];
            let lo: usize = pos.saturating_sub(context_radius);
            let hi: usize = (pos + context_radius + 1).min(conv_events.len());
            let mut snippets: Vec<(u64, String, String)> =
                Vec::with_capacity(hi.saturating_sub(lo));
            for &(w_seq, w_role, w_txt) in conv_events[lo..hi].iter() {
                snippets.push((w_seq, w_role.to_string(), clip_chars(w_txt, 240)));
            }
            out.push(VerbatimArchiveHit::new(
                seq,
                role.to_string(),
                matched,
                snippets,
            ));
        }
        out
    }

    /// Formats zero-token verbatim archive clues as an append-only `<system-reminder>` block when matches exist.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lossless session event log.
    /// - `&str` - Incoming turn or recall query.
    /// - `usize` - Maximum hits to surface.
    /// - `usize` - Surrounding turn radius per hit.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Wrapped `<system-reminder>` block or `None` when no terms matched.
    #[must_use]
    pub fn format_verbatim_clues_reminder(
        &self,
        query: &str,
        max_hits: usize,
        context_radius: usize,
    ) -> Option<String> {
        let hits: Vec<VerbatimArchiveHit> =
            self.scan_verbatim_archive(query, max_hits, context_radius);
        if hits.is_empty() {
            return None;
        }
        let mut lines: Vec<String> = vec!["Verbatim archive clues (raw history):".to_string()];
        for hit in hits.iter() {
            lines.push(format!(
                "- match seq #{} [{}]:",
                hit.get_seq(),
                hit.get_matched_terms().join(", ")
            ));
            for (s_seq, s_role, s_txt) in hit.get_window_snippets().iter() {
                lines.push(format!("  #{s_seq} {s_role}: {s_txt}"));
            }
        }
        Some(Self::wrap_reminder(&lines.join("\n")))
    }
}

/// Durable off-window constraint and pending-question ledger operations for [`WorkingStateLedger`].
impl WorkingStateLedger {
    /// Records a hard user constraint or correction scoped to `matter_id` (empty = global).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable working-state ledger.
    /// - `&str` - Matter identifier (`""` for global rule).
    /// - `&str` - Hard constraint text.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Assigned entry id, or `None` when `content` is blank.
    pub fn record_constraint(
        &mut self,
        matter_id: &str,
        content: &str,
        timestamp_ms: u64,
    ) -> Option<u64> {
        self.record_entry(
            matter_id,
            WorkingStateLedgerEntryKind::HardConstraint,
            content,
            timestamp_ms,
        )
    }

    /// Records an unresolved user decision or open question scoped to `matter_id` (empty = global).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable working-state ledger.
    /// - `&str` - Matter identifier (`""` for global question).
    /// - `&str` - Pending question text.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Assigned entry id, or `None` when `content` is blank.
    pub fn record_question(
        &mut self,
        matter_id: &str,
        content: &str,
        timestamp_ms: u64,
    ) -> Option<u64> {
        self.record_entry(
            matter_id,
            WorkingStateLedgerEntryKind::PendingQuestion,
            content,
            timestamp_ms,
        )
    }

    /// Appends a typed entry into the ledger with deterministic id assignment.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable ledger.
    /// - `&str` - Matter scope id.
    /// - `WorkingStateLedgerEntryKind` - Constraint or question classification.
    /// - `&str` - Entry content text.
    /// - `u64` - Timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Assigned entry id, or `None` when `content` is empty.
    fn record_entry(
        &mut self,
        matter_id: &str,
        kind: WorkingStateLedgerEntryKind,
        content: &str,
        timestamp_ms: u64,
    ) -> Option<u64> {
        let trimmed: &str = content.trim();
        if trimmed.is_empty() {
            return None;
        }
        let Self {
            next_id, entries, ..
        } = self;
        let id: u64 = (*next_id).max(1);
        *next_id = id.saturating_add(1);
        entries.push(WorkingStateEntry::new(
            id,
            matter_id.trim().to_string(),
            kind,
            trimmed.to_string(),
            false,
            timestamp_ms,
        ));
        Some(id)
    }

    /// Marks an existing ledger entry as resolved by `entry_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable ledger.
    /// - `u64` - Entry identifier to resolve.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when found and marked resolved.
    pub fn resolve_entry(&mut self, entry_id: u64) -> bool {
        let Self { entries, .. } = self;
        for entry in entries.iter_mut() {
            if entry.get_id() == entry_id {
                let _: &mut WorkingStateEntry = entry.set_resolved(true);
                return true;
            }
        }
        false
    }

    /// Returns unresolved entries visible to `matter_id` (global entries + exact `matter_id` entries only).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Working-state ledger.
    /// - `&str` - Active matter identifier.
    ///
    /// # Returns
    ///
    /// - `Vec<&WorkingStateEntry>` - Active scoped entries isolated from unrelated matters.
    #[must_use]
    pub fn active_entries_for_matter(&self, matter_id: &str) -> Vec<&WorkingStateEntry> {
        let target: &str = matter_id.trim();
        let Self { entries, .. } = self;
        entries
            .iter()
            .filter(|entry: &&WorkingStateEntry| {
                !entry.get_resolved()
                    && (entry.get_matter_id().is_empty()
                        || (!target.is_empty() && entry.get_matter_id() == target))
            })
            .collect()
    }

    /// Formats active constraints and pending questions for `matter_id` using a strict 70%/30% reserved budget split so accumulated rules never crowd out open questions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Working-state ledger.
    /// - `&str` - Active matter identifier.
    /// - `usize` - Total character budget for the injected block.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Formatted ledger block, or `None` when no active entries exist.
    #[must_use]
    pub fn format_budgeted_block(&self, matter_id: &str, max_chars: usize) -> Option<String> {
        let active: Vec<&WorkingStateEntry> = self.active_entries_for_matter(matter_id);
        if active.is_empty() || max_chars < 32 {
            return None;
        }
        let rules_budget: usize = ((max_chars as f32) * HARNESS_LEDGER_RULES_BUDGET_RATIO)
            .round()
            .max(16.0) as usize;
        let questions_budget: usize = ((max_chars as f32) * HARNESS_LEDGER_QUESTIONS_BUDGET_RATIO)
            .round()
            .max(16.0) as usize;
        let mut rules_lines: Vec<String> = Vec::new();
        let mut rules_used: usize = 0;
        let mut q_lines: Vec<String> = Vec::new();
        let mut q_used: usize = 0;
        for entry in active.into_iter().rev() {
            let line: String = format!("- [#{}] {}", entry.get_id(), entry.get_content());
            let line_len: usize = line.chars().count() + 1;
            match entry.get_kind() {
                WorkingStateLedgerEntryKind::HardConstraint => {
                    if rules_used + line_len <= rules_budget {
                        rules_used += line_len;
                        rules_lines.push(line);
                    }
                }
                WorkingStateLedgerEntryKind::PendingQuestion => {
                    if q_used + line_len <= questions_budget {
                        q_used += line_len;
                        q_lines.push(line);
                    }
                }
            }
        }
        rules_lines.reverse();
        q_lines.reverse();
        let mut sections: Vec<String> = Vec::new();
        if !rules_lines.is_empty() {
            sections.push(format!(
                "### Hard Constraints (70% Reserved)\n{}",
                rules_lines.join("\n")
            ));
        }
        if !q_lines.is_empty() {
            sections.push(format!(
                "### Pending Questions (30% Reserved)\n{}",
                q_lines.join("\n")
            ));
        }
        if sections.is_empty() {
            None
        } else {
            Some(sections.join("\n\n"))
        }
    }
}

/// Concise pyramid-brief presentation helpers for [`SubagentReportPayload`].
impl SubagentReportPayload {
    /// Formats a scannable pyramid brief (`<= max_chars` UTF-8 codepoints, headline + first paragraph first) for L2 user delivery.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conclusion headline.
    /// - `&str` - Full worker report body.
    /// - `usize` - Maximum UTF-8 character budget (`0` uses [`HARNESS_PYRAMID_MAX_CHARS`]).
    ///
    /// # Returns
    ///
    /// - `String` - Bounded pyramid brief string.
    #[must_use]
    pub fn format_pyramid_brief(headline: &str, body: &str, max_chars: usize) -> String {
        format_pyramid_brief(headline, body, max_chars)
    }
}
