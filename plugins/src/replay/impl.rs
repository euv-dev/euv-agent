use super::*;

/// Construction, recording, and GenUI rendering helpers for [`ReplayPlugin`].
impl ReplayPlugin {
    /// Creates the optional `builtin.replay` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`ReplayPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_REPLAY.to_string(),
            REPLAY_NAME.to_string(),
            REPLAY_DESC.to_string(),
            PluginCategory::Orchestration,
            REPLAY_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
            PluginCapability::LifecycleHooks,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_REPLAY,
            REPLAY_VIEW_TITLE,
            REPLAY_ICON,
            SIDEBAR_ORDER_REPLAY,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_REPLAY, CMD_REPLAY_USAGE, CMD_REPLAY_DESC, &[]),
            make_slash_command(CMD_EVALS, CMD_EVALS_USAGE, CMD_EVALS_DESC, &[]),
        ];
        let tools: Vec<PluginToolSpec> = vec![
            make_tool_spec(
                TOOL_REPLAY_SUMMARY,
                TOOL_REPLAY_SUMMARY_DESC,
                EMPTY_JSON_OBJECT_SCHEMA,
                0,
            ),
            make_tool_spec(
                TOOL_EVAL_RECORD,
                TOOL_EVAL_RECORD_DESC,
                SCHEMA_EVAL_RECORD,
                1,
            ),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self {
            manifest,
            spans: Vec::new(),
            evals: Vec::new(),
            next_span_seq: 1,
            next_eval_seq: 1,
            engram_index: EngramMemoryIndex::new(),
        }
    }

    /// Recalls top-ranked verified passing evaluations and successful tool execution spans matching `query`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Natural-language or keyword recall cue.
    /// - `usize` - Maximum number of verified experience hits to return.
    ///
    /// # Returns
    ///
    /// - `Vec<EngramRecallHit>` - Ranked verified experience hits with provenance tags and confidence scores.
    #[must_use]
    pub fn recall_verified_experience(&self, query: &str, top_k: usize) -> Vec<EngramRecallHit> {
        self.get_engram_index().recall_text(query, top_k)
    }

    /// Appends a new execution audit span into the bounded ledger.
    ///
    /// # Arguments
    ///
    /// - `&str` - Span kind label.
    /// - `&str` - Command or tool subject.
    /// - `&str` - Raw detail payload text.
    /// - `f32` - Estimated duration in milliseconds.
    /// - `bool` - Whether the audited operation succeeded.
    pub fn record_span(
        &mut self,
        kind: &str,
        subject: &str,
        detail: &str,
        duration_ms: f32,
        ok: bool,
    ) {
        let seq: u64 = self.get_next_span_seq();
        let _: &mut Self = self.set_next_span_seq(seq.saturating_add(1));
        let rec: ReplaySpanRecord = ReplaySpanRecord::new(
            format!("{SPAN_ID_PREFIX}{seq}"),
            kind.to_string(),
            subject.to_string(),
            summarize_span_detail(detail),
            duration_ms.max(1.0),
            ok,
            current_epoch_ms(),
        );
        let is_tool_ok: bool = is_verified_tool_span(rec.get_kind(), rec.get_ok());
        let observed_id: String = rec.get_id().clone();
        let observed_text: String = format!(
            "tool {} {}: {}",
            rec.get_kind(),
            rec.get_subject(),
            rec.get_detail()
        );
        let spans: &mut Vec<ReplaySpanRecord> = self.get_mut_spans();
        if spans.len() >= MAX_REPLAY_SPANS {
            let _: ReplaySpanRecord = spans.remove(0);
        }
        spans.push(rec);
        if is_tool_ok {
            let _: Option<String> = self.get_mut_engram_index().observe_entry(
                &observed_id,
                EXPERIENCE_TAG_TOOL,
                &observed_text,
            );
        }
    }

    /// Appends a new evaluation run score into the eval scorecard.
    ///
    /// # Arguments
    ///
    /// - `String` - Evaluation suite name.
    /// - `f32` - Score in `0.0..=100.0`.
    /// - `String` - Evaluation summary note.
    ///
    /// # Returns
    ///
    /// - `EvalScoreRecord` - Newly recorded evaluation entry.
    pub fn record_eval(&mut self, suite: String, score: f32, note: String) -> EvalScoreRecord {
        let clamped: f32 = clamp_eval_score(score, 0.0, 100.0);
        let passed: bool = clamped >= EVAL_PASS_THRESHOLD;
        let seq: u64 = self.get_next_eval_seq();
        let _: &mut Self = self.set_next_eval_seq(seq.saturating_add(1));
        let rec: EvalScoreRecord = EvalScoreRecord::new(
            format!("{EVAL_ID_PREFIX}{seq}"),
            suite,
            clamped,
            passed,
            note,
            current_epoch_ms(),
        );
        self.get_mut_evals().push(rec.clone());
        if rec.get_passed() {
            let content: String = format!(
                "eval {} passed ({:.1}): {}",
                rec.get_suite(),
                rec.get_score(),
                rec.get_note()
            );
            let _: Option<String> = self.get_mut_engram_index().observe_entry(
                rec.get_id(),
                EXPERIENCE_TAG_EVAL,
                &content,
            );
        }
        rec
    }

    /// Builds a cited verified experience callout block when verified evals or tool spans match `filter`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Optional replay filter or search query used as recall cue.
    ///
    /// # Returns
    ///
    /// - `Option<DynamicUiBlock>` - Callout summarizing top recalled verified experiences, or `None` when empty.
    #[must_use]
    fn build_verified_experience_callout(&self, filter: &str) -> Option<DynamicUiBlock> {
        if self.get_engram_index().is_empty() {
            return None;
        }
        let trimmed: &str = filter.trim();
        let mut hits: Vec<EngramRecallHit> = if trimmed.is_empty() {
            Vec::new()
        } else {
            self.recall_verified_experience(trimmed, MAX_EXPERIENCE_CITATIONS)
        };
        if hits.is_empty() {
            let filter_lower: String = trimmed.to_ascii_lowercase();
            let cue: String = if !filter_lower.is_empty()
                && let Some(span) =
                    self.get_spans()
                        .iter()
                        .rev()
                        .find(|item: &&ReplaySpanRecord| {
                            is_verified_tool_span(item.get_kind(), item.get_ok())
                                && (item
                                    .get_subject()
                                    .to_ascii_lowercase()
                                    .contains(&filter_lower)
                                    || item
                                        .get_detail()
                                        .to_ascii_lowercase()
                                        .contains(&filter_lower))
                        }) {
                format!("{} {}", span.get_subject(), span.get_detail())
            } else if !filter_lower.is_empty()
                && let Some(eval) = self
                    .get_evals()
                    .iter()
                    .rev()
                    .find(|item: &&EvalScoreRecord| {
                        item.get_passed()
                            && (item
                                .get_suite()
                                .to_ascii_lowercase()
                                .contains(&filter_lower)
                                || item.get_note().to_ascii_lowercase().contains(&filter_lower))
                    })
            {
                format!("{} {}", eval.get_suite(), eval.get_note())
            } else if let Some(eval) = self
                .get_evals()
                .iter()
                .rev()
                .find(|item: &&EvalScoreRecord| item.get_passed())
            {
                format!("{} {}", eval.get_suite(), eval.get_note())
            } else if let Some(span) =
                self.get_spans()
                    .iter()
                    .rev()
                    .find(|item: &&ReplaySpanRecord| {
                        is_verified_tool_span(item.get_kind(), item.get_ok())
                    })
            {
                format!("{} {}", span.get_subject(), span.get_detail())
            } else {
                EXPERIENCE_FALLBACK_CUE.to_string()
            };
            hits = self.recall_verified_experience(&cue, MAX_EXPERIENCE_CITATIONS);
        }
        if hits.is_empty() {
            return None;
        }
        let citations: Vec<String> = hits
            .iter()
            .map(|hit: &EngramRecallHit| {
                let pct: u16 = hit.get_score_bps() / EXPERIENCE_CONFIDENCE_DIVISOR;
                format!("[{} {pct}%] {}", hit.get_tag(), hit.get_text())
            })
            .collect();
        Some(DynamicUiBlock::Callout {
            title: CALLOUT_VERIFIED_EXPERIENCE_TITLE.to_string(),
            description: citations.join(EXPERIENCE_JOIN_SEP),
            tone: DynamicTone::Primary,
        })
    }

    /// Builds [`DynamicUiBlock`] audit cards (`MetricGrid`, `ExecutionTrace`, `DataTable`) for `/replay`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Optional case-insensitive filter matched against span subject or kind.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiBlock>` - Rendered replay audit blocks.
    #[must_use]
    fn build_replay_blocks(&self, filter: &str) -> Vec<DynamicUiBlock> {
        let filter_lower: String = filter.trim().to_ascii_lowercase();
        let filtered: Vec<ReplaySpanRecord> = self
            .get_spans()
            .iter()
            .filter(|s: &&ReplaySpanRecord| {
                filter_lower.is_empty()
                    || s.get_subject().to_ascii_lowercase().contains(&filter_lower)
                    || s.get_kind().to_ascii_lowercase().contains(&filter_lower)
            })
            .cloned()
            .collect();
        let total: usize = filtered.len();
        let cmd_count: usize = filtered
            .iter()
            .filter(|s: &&ReplaySpanRecord| s.get_kind() == SPAN_KIND_COMMAND)
            .count();
        let tool_count: usize = filtered
            .iter()
            .filter(|s: &&ReplaySpanRecord| {
                s.get_kind() == SPAN_KIND_TOOL_START || s.get_kind() == SPAN_KIND_TOOL_END
            })
            .count();
        let ok_count: usize = filtered
            .iter()
            .filter(|s: &&ReplaySpanRecord| s.get_ok())
            .count();
        let success_pct: f32 = if total == 0 {
            100.0
        } else {
            (ok_count as f32 / total as f32) * 100.0
        };
        let metrics: DynamicUiBlock = DynamicUiBlock::MetricGrid {
            title: METRIC_REPLAY_TITLE.to_string(),
            items: vec![
                DynamicMetricItem::new(
                    LABEL_TOTAL_SPANS.to_string(),
                    total.to_string(),
                    DELTA_LEDGER.to_string(),
                    DynamicTone::Primary,
                ),
                DynamicMetricItem::new(
                    LABEL_COMMANDS.to_string(),
                    cmd_count.to_string(),
                    DELTA_DISPATCHED.to_string(),
                    DynamicTone::Neutral,
                ),
                DynamicMetricItem::new(
                    LABEL_TOOL_CALLS.to_string(),
                    tool_count.to_string(),
                    DELTA_HOOKED.to_string(),
                    DynamicTone::Neutral,
                ),
                DynamicMetricItem::new(
                    LABEL_SUCCESS_RATE.to_string(),
                    format!("{success_pct:.0}%"),
                    DELTA_HEALTH.to_string(),
                    DynamicTone::Success,
                ),
            ],
        };
        let trace: DynamicUiBlock = DynamicUiBlock::ExecutionTrace {
            title: TRACE_REPLAY_TITLE.to_string(),
            spans: build_execution_trace_spans(&filtered),
        };
        let columns: Vec<String> = vec![
            COL_SPAN_ID.to_string(),
            COL_SPAN_KIND.to_string(),
            COL_SPAN_SUBJECT.to_string(),
            COL_SPAN_DURATION.to_string(),
            COL_SPAN_STATUS.to_string(),
        ];
        let rows: Vec<Vec<String>> = filtered
            .iter()
            .map(|s: &ReplaySpanRecord| {
                let status: &str = if s.get_ok() {
                    SPAN_STATUS_OK
                } else {
                    SPAN_STATUS_ERR
                };
                vec![
                    s.get_id().clone(),
                    s.get_kind().clone(),
                    s.get_subject().clone(),
                    format!("{:.1}ms", s.get_duration_ms()),
                    status.to_string(),
                ]
            })
            .collect();
        let table: DynamicUiBlock = DynamicUiBlock::DataTable {
            title: TABLE_REPLAY_TITLE.to_string(),
            columns,
            rows,
        };
        let mut blocks: Vec<DynamicUiBlock> = vec![metrics, trace, table];
        if let Some(experience_callout) = self.build_verified_experience_callout(filter) {
            blocks.push(experience_callout);
        }
        blocks
    }

    /// Builds [`DynamicUiBlock`] eval scorecard cards (`MetricGrid`, `ExecutionTrace`, `DataTable`) for `/evals`.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiBlock>` - Rendered eval scorecard blocks.
    #[must_use]
    fn build_evals_blocks(&self) -> Vec<DynamicUiBlock> {
        let evals: &Vec<EvalScoreRecord> = self.get_evals();
        let (mean_score, pass_rate): (f32, f32) = compute_eval_summary(evals);
        let (status_label, status_tone): (&str, DynamicTone) = if evals.is_empty() {
            (STATUS_EMPTY, DynamicTone::Neutral)
        } else if pass_rate >= EVAL_PASS_THRESHOLD {
            (STATUS_PASSING, DynamicTone::Success)
        } else {
            (STATUS_DEGRADED, DynamicTone::Warning)
        };
        let metrics: DynamicUiBlock = DynamicUiBlock::MetricGrid {
            title: METRIC_EVALS_TITLE.to_string(),
            items: vec![
                DynamicMetricItem::new(
                    LABEL_EVAL_RUNS.to_string(),
                    evals.len().to_string(),
                    DELTA_SCORECARD.to_string(),
                    DynamicTone::Primary,
                ),
                DynamicMetricItem::new(
                    LABEL_MEAN_SCORE.to_string(),
                    format!("{mean_score:.1}"),
                    DELTA_AVERAGE.to_string(),
                    status_tone,
                ),
                DynamicMetricItem::new(
                    LABEL_PASS_RATE.to_string(),
                    format!("{pass_rate:.0}%"),
                    DELTA_THRESHOLD.to_string(),
                    status_tone,
                ),
                DynamicMetricItem::new(
                    LABEL_EVAL_STATUS.to_string(),
                    status_label.to_string(),
                    DELTA_GATE.to_string(),
                    status_tone,
                ),
            ],
        };
        let trace: DynamicUiBlock = DynamicUiBlock::ExecutionTrace {
            title: TRACE_REPLAY_TITLE.to_string(),
            spans: build_execution_trace_spans(self.get_spans()),
        };
        let columns: Vec<String> = vec![
            COL_EVAL_ID.to_string(),
            COL_EVAL_SUITE.to_string(),
            COL_EVAL_SCORE.to_string(),
            COL_EVAL_VERDICT.to_string(),
            COL_EVAL_NOTE.to_string(),
        ];
        let rows: Vec<Vec<String>> = evals
            .iter()
            .map(|e: &EvalScoreRecord| {
                let verdict: &str = if e.get_passed() {
                    VERDICT_PASS
                } else {
                    VERDICT_FAIL
                };
                vec![
                    e.get_id().clone(),
                    e.get_suite().clone(),
                    format!("{:.1}", e.get_score()),
                    verdict.to_string(),
                    e.get_note().clone(),
                ]
            })
            .collect();
        let table: DynamicUiBlock = DynamicUiBlock::DataTable {
            title: TABLE_EVALS_TITLE.to_string(),
            columns,
            rows,
        };
        vec![metrics, trace, table]
    }
}

/// [`AgentPlugin`] implementation for [`ReplayPlugin`].
impl AgentPlugin for ReplayPlugin {
    /// Returns the immutable manifest for `builtin.replay`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles `/replay` and `/evals` slash commands, emitting native `MetricGrid`, `ExecutionTrace`, and `DataTable` blocks.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured replay or eval scorecard result.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let args: &str = request.get_args().trim();
        match trigger.as_str() {
            CMD_REPLAY => {
                if args.eq_ignore_ascii_case(SUBCMD_REPLAY_CLEAR) {
                    self.get_mut_spans().clear();
                    let rebuilt: EngramMemoryIndex =
                        rebuild_replay_engram_index(self.get_spans(), self.get_evals());
                    let _: &mut Self = self.set_engram_index(rebuilt);
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            true,
                            format!("Cleared execution replay ledger (`{VIEW_ID_REPLAY}`)."),
                            CALLOUT_REPLAY_TITLE,
                            REPLAY_CLEARED_MSG.to_string(),
                            DynamicTone::Neutral,
                            Some(VIEW_ID_REPLAY),
                        ),
                        I18N_PLUGIN_REPLY_REPLAY_CLEARED,
                        &[],
                    ));
                }
                let blocks: Vec<DynamicUiBlock> = self.build_replay_blocks(args);
                let count: usize = self.get_spans().len();
                let count_str: String = count.to_string();
                let mut res: PluginCommandResult = PluginCommandResult::new(
                    true,
                    format!("Session replay ledger contains {count} recorded audit span(s)."),
                );
                let _: &mut PluginCommandResult = res
                    .set_blocks(blocks)
                    .set_focus_view_id(Some(VIEW_ID_REPLAY.to_string()))
                    .set_i18n_payload(
                        I18N_PLUGIN_REPLY_REPLAY_COUNT,
                        &[(I18N_ARG_COUNT, count_str.as_str())],
                    );
                Some(res)
            }
            CMD_EVALS => {
                let mut parts: SplitWhitespace<'_> = args.split_whitespace();
                let sub: &str = parts.next().unwrap_or("");
                let mut recorded_eval: Option<(String, String)> = None;
                if sub.eq_ignore_ascii_case(SUBCMD_REPLAY_CLEAR) {
                    self.get_mut_evals().clear();
                    let rebuilt: EngramMemoryIndex =
                        rebuild_replay_engram_index(self.get_spans(), self.get_evals());
                    let _: &mut Self = self.set_engram_index(rebuilt);
                } else if sub.eq_ignore_ascii_case(SUBCMD_EVALS_ADD) {
                    let Some(suite) = parts.next() else {
                        return Some(with_plugin_i18n(
                            make_callout_result(
                                false,
                                format!("Usage: `{CMD_EVALS_USAGE}`"),
                                CALLOUT_REPLAY_TITLE,
                                format!("Missing eval suite name. Usage: {CMD_EVALS_USAGE}"),
                                DynamicTone::Warning,
                                Some(VIEW_ID_REPLAY),
                            ),
                            I18N_PLUGIN_REPLY_USAGE,
                            &[(I18N_ARG_CMD, CMD_EVALS_USAGE)],
                        ));
                    };
                    let Some(score) = parts.next().and_then(|s: &str| s.parse::<f32>().ok()) else {
                        return Some(with_plugin_i18n(
                            make_callout_result(
                                false,
                                format!("Usage: `{CMD_EVALS_USAGE}`"),
                                CALLOUT_REPLAY_TITLE,
                                format!("Missing numeric score (0..100). Usage: {CMD_EVALS_USAGE}"),
                                DynamicTone::Warning,
                                Some(VIEW_ID_REPLAY),
                            ),
                            I18N_PLUGIN_REPLY_USAGE,
                            &[(I18N_ARG_CMD, CMD_EVALS_USAGE)],
                        ));
                    };
                    let note_text: String = parts.collect::<Vec<&str>>().join(" ");
                    let note: String = if note_text.is_empty() {
                        DEFAULT_EVAL_NOTE.to_string()
                    } else {
                        note_text
                    };
                    let rec: EvalScoreRecord = self.record_eval(suite.to_string(), score, note);
                    recorded_eval =
                        Some((rec.get_suite().clone(), format!("{:.1}", rec.get_score())));
                }
                let blocks: Vec<DynamicUiBlock> = self.build_evals_blocks();
                let (mean_score, pass_rate): (f32, f32) = compute_eval_summary(self.get_evals());
                let mut res: PluginCommandResult = PluginCommandResult::new(
                    true,
                    format!(
                        "Agent Evals: {} run(s), mean score {:.1}, pass rate {:.0}%.",
                        self.get_evals().len(),
                        mean_score,
                        pass_rate
                    ),
                );
                let _: &mut PluginCommandResult = res
                    .set_blocks(blocks)
                    .set_focus_view_id(Some(VIEW_ID_REPLAY.to_string()));
                if let Some((suite_name, score_str)) = recorded_eval {
                    let _: &mut PluginCommandResult = res.set_i18n_payload(
                        I18N_PLUGIN_REPLY_REPLAY_EVAL_RECORDED,
                        &[
                            (I18N_ARG_NAME, suite_name.as_str()),
                            (I18N_ARG_VALUE, score_str.as_str()),
                        ],
                    );
                }
                Some(res)
            }
            _ => None,
        }
    }

    /// Executes `replay_summary` and `eval_record` LLM tool calls.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Structured tool result with emitted audit blocks.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let _: &mut PluginHostContext = host;
        match request.get_tool_name().as_str() {
            TOOL_REPLAY_SUMMARY => {
                let query: String =
                    extract_json_string(request.get_arguments_json(), JSON_KEY_REPLAY_QUERY)
                        .unwrap_or_default();
                let blocks: Vec<DynamicUiBlock> = self.build_replay_blocks(&query);
                let payload: String = to_string(self.get_spans()).unwrap_or_default();
                let mut res: PluginToolCallResult = PluginToolCallResult::new(true, payload);
                let _: &mut PluginToolCallResult = res.set_blocks(blocks);
                Some(res)
            }
            TOOL_EVAL_RECORD => {
                let args_json: &str = request.get_arguments_json().as_str();
                let Some(suite) = extract_json_string(args_json, JSON_KEY_SUITE) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{JSON_KEY_SUITE}` argument."),
                    ));
                };
                let Some(score) = extract_json_f32(args_json, JSON_KEY_SCORE) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing numeric `{JSON_KEY_SCORE}` argument."),
                    ));
                };
                let note: String = extract_json_string(args_json, JSON_KEY_NOTE)
                    .unwrap_or_else(|| DEFAULT_EVAL_NOTE.to_string());
                let rec: EvalScoreRecord = self.record_eval(suite, score, note);
                let blocks: Vec<DynamicUiBlock> = self.build_evals_blocks();
                let payload: String = to_string(&rec).unwrap_or_default();
                let mut res: PluginToolCallResult = PluginToolCallResult::new(true, payload);
                let _: &mut PluginToolCallResult = res.set_blocks(blocks);
                Some(res)
            }
            _ => None,
        }
    }

    /// Automatically captures every session, command, and tool lifecycle hook into the execution audit ledger.
    ///
    /// # Arguments
    ///
    /// - `&PluginHookEvent` - Lifecycle hook payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `PluginHookDecision` - Always [`PluginHookDecision::Allow`] (non-intrusive observer).
    fn on_hook(
        &mut self,
        event: &PluginHookEvent,
        host: &mut PluginHostContext,
    ) -> PluginHookDecision {
        let _: &mut PluginHostContext = host;
        let kind_label: &str = hook_kind_label(event.get_kind());
        let duration: f32 =
            DEFAULT_SPAN_DURATION_MS + ((event.get_payload_json().len().min(400)) as f32 * 0.05);
        self.record_span(
            kind_label,
            event.get_subject(),
            event.get_payload_json(),
            duration,
            true,
        );
        PluginHookDecision::Allow
    }
}
