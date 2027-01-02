use super::*;

/// Child thread creation, inheritance, live streaming, finalization parity, and subtree traversal on [`SubagentTreeCoordinator`].
impl SubagentTreeCoordinator {
    /// Creates a new [`SubagentTreeCoordinator`] with empty live state.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized sub-agent tree coordinator.
    #[must_use]
    pub fn new() -> Self {
        Self {
            live_children: BTreeMap::new(),
            next_thread_seq: 1,
            next_msg_seq: 1,
        }
    }

    /// Allocates the next unique child conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Unique child thread identifier.
    pub fn next_child_thread_id(&mut self) -> String {
        let Self {
            next_thread_seq, ..
        } = self;
        let seq: u64 = *next_thread_seq;
        *next_thread_seq = seq.saturating_add(1);
        format!("{SUBAGENT_THREAD_ID_PREFIX}{seq}")
    }

    /// Allocates the next unique child message identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Unique child message identifier.
    pub fn next_child_message_id(&mut self) -> String {
        let Self { next_msg_seq, .. } = self;
        let seq: u64 = *next_msg_seq;
        *next_msg_seq = seq.saturating_add(1);
        format!("{SUBAGENT_MSG_ID_PREFIX}{seq}")
    }

    /// Creates a child sub-agent conversation thread beneath `parent_thread_id`, recording the sanitized task brief as a clean `ConversationRole::User` turn and inheriting model, source, output level, permission posture, workspace path, and execution target.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<ConversationThread>` - Thread store receiving the new child thread.
    /// - `(&str, &str)` - Tuple `(parent_thread_id, task_id)`.
    /// - `(&str, &str, &str)` - Tuple `(agent_name, role, initial_brief)`.
    /// - `Option<&str>` - Optional explicit worker model profile ID override from scheduler profile configuration.
    /// - `(Option<&str>, PermissionMode, ChatOutputLevel)` - Fallback `(workspace_path, permission_mode, output_level)` when parent omits overrides.
    /// - `(String, String, &str)` - Tuple `(child_thread_id, first_message_id, timestamp)`.
    ///
    /// # Returns
    ///
    /// - `String` - Newly created child conversation thread identifier.
    pub fn create_child_thread(
        threads: &mut Vec<ConversationThread>,
        parent_and_task: (&str, &str),
        agent_role_brief: (&str, &str, &str),
        worker_model_override: Option<&str>,
        fallbacks: (Option<&str>, PermissionMode, ChatOutputLevel),
        ids_and_ts: (String, String, &str),
    ) -> String {
        let (parent_thread_id, task_id): (&str, &str) = parent_and_task;
        let (agent_name, role, brief): (&str, &str, &str) = agent_role_brief;
        let (fallback_ws, fallback_perm, fallback_output): (
            Option<&str>,
            PermissionMode,
            ChatOutputLevel,
        ) = fallbacks;
        let (next_id, first_msg_id, timestamp): (String, String, &str) = ids_and_ts;
        let clean_parent: String = parent_thread_id.trim().to_string();
        let clean_agent: String = agent_name.trim().trim_start_matches('@').to_string();
        let clean_role: String = role.trim().to_string();
        let clean_task_id: String = task_id.trim().to_string();
        let title: String = if clean_agent.is_empty() {
            CONVERSATION_DEFAULT_THREAD_TITLE.to_string()
        } else if clean_role.is_empty() {
            format!("@{clean_agent}")
        } else {
            format!("@{clean_agent} · {clean_role}")
        };
        let parent_ref: Option<&ConversationThread> = threads
            .iter()
            .find(|t: &&ConversationThread| t.get_id().as_str() == clean_parent.as_str());
        let inherited_target: ThreadExecutionTarget = parent_ref
            .map(|p: &ConversationThread| p.get_execution_target().clone())
            .unwrap_or(ThreadExecutionTarget::Local);
        let inherited_ws: Option<String> = parent_ref
            .and_then(|p: &ConversationThread| p.try_get_workspace_path().clone())
            .filter(|s: &String| !s.trim().is_empty())
            .or_else(|| {
                fallback_ws
                    .map(str::trim)
                    .filter(|s: &&str| !s.is_empty())
                    .map(str::to_string)
            });
        let inherited_perm: Option<PermissionMode> = parent_ref
            .and_then(|p: &ConversationThread| p.try_get_permission_mode())
            .or(Some(fallback_perm));
        let inherited_model: Option<String> = worker_model_override
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                parent_ref
                    .and_then(|p: &ConversationThread| p.try_get_model_profile_id().clone())
                    .filter(|s: &String| !s.trim().is_empty())
            });
        let inherited_model_source: ThreadModelSource = parent_ref
            .map(|p: &ConversationThread| p.get_model_source().clone())
            .unwrap_or(ThreadModelSource::Local);
        let inherited_output_level: Option<ChatOutputLevel> = parent_ref
            .and_then(|p: &ConversationThread| p.try_get_output_level())
            .or(Some(fallback_output));
        let mut init_messages: Vec<ConversationMessage> = Vec::new();
        let clean_brief: String = WireHistoryBuilder::sanitize_user_display(brief);
        if !clean_brief.is_empty() {
            init_messages.push(ConversationMessage::new(
                first_msg_id,
                ConversationRole::User,
                CHAT_AUTHOR_USER.to_string(),
                timestamp.to_string(),
                clean_brief,
            ));
        }
        let mut child: ConversationThread = ConversationThread::new(
            next_id.clone(),
            title,
            timestamp.to_string(),
            init_messages,
            Vec::new(),
        );
        let parent_opt: Option<String> = if clean_parent.is_empty() || clean_parent == next_id {
            None
        } else {
            Some(clean_parent)
        };
        let task_opt: Option<String> = if clean_task_id.is_empty() {
            None
        } else {
            Some(clean_task_id)
        };
        let name_opt: Option<String> = if clean_agent.is_empty() {
            None
        } else {
            Some(clean_agent)
        };
        let _: &mut ConversationThread = child
            .set_created_at(timestamp.to_string())
            .set_last_run_status(ThreadRunStatus::Running)
            .set_execution_target(inherited_target)
            .set_workspace_path(inherited_ws)
            .set_permission_mode(inherited_perm)
            .set_model_profile_id(inherited_model)
            .set_model_source(inherited_model_source)
            .set_output_level(inherited_output_level)
            .set_parent_thread_id(parent_opt)
            .set_subagent_task_id(task_opt)
            .set_subagent_name(name_opt);
        threads.push(child);
        next_id
    }

    /// Finds an immutable child conversation thread by its associated `subagent_task_id`.
    ///
    /// # Arguments
    ///
    /// - `&'a [ConversationThread]` - Thread slice to search.
    /// - `&str` - Sub-agent task identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&'a ConversationThread>` - Matching child thread reference.
    #[must_use]
    pub fn find_child_thread_by_task_id<'a>(
        threads: &'a [ConversationThread],
        task_id: &str,
    ) -> Option<&'a ConversationThread> {
        threads.iter().find(|t: &&ConversationThread| {
            t.try_get_subagent_task_id().as_deref() == Some(task_id)
        })
    }

    /// Finds a mutable child conversation thread by its associated `subagent_task_id`.
    ///
    /// # Arguments
    ///
    /// - `&'a mut [ConversationThread]` - Mutable thread slice to search.
    /// - `&str` - Sub-agent task identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&'a mut ConversationThread>` - Matching mutable child thread reference.
    pub fn find_child_thread_mut_by_task_id<'a>(
        threads: &'a mut [ConversationThread],
        task_id: &str,
    ) -> Option<&'a mut ConversationThread> {
        threads.iter_mut().find(|t: &&mut ConversationThread| {
            t.try_get_subagent_task_id().as_deref() == Some(task_id)
        })
    }

    /// Applies a [`SubagentLifecycleEvent`] (`SubagentStarted` when `finished == false`, `SubagentFinished` when `finished == true`), creating or updating the nested child thread recursively beneath its parent.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<ConversationThread>` - Thread store updated in place.
    /// - `&str` - Root conversation thread executing the parent turn.
    /// - `bool` - `false` on start, `true` on completion.
    /// - `&SubagentLifecycleEvent` - Sub-agent lifecycle payload.
    /// - `Option<&AsyncSubAgentScheduler>` - Optional scheduler supplying worker profile model overrides.
    /// - `(&str, PermissionMode, ChatOutputLevel, &str)` - Fallback context `(workspace_path, permission_mode, output_level, formatted_timestamp)`.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Child conversation thread identifier when `agent_id` is non-empty.
    pub fn apply_subagent_lifecycle_event(
        &mut self,
        threads: &mut Vec<ConversationThread>,
        root_thread_id: &str,
        finished: bool,
        ev: &SubagentLifecycleEvent,
        scheduler: Option<&AsyncSubAgentScheduler>,
        context: (&str, PermissionMode, ChatOutputLevel, &str),
    ) -> Option<String> {
        let (def_ws, def_perm, def_out, timestamp): (&str, PermissionMode, ChatOutputLevel, &str) =
            context;
        let agent_id: &str = ev.get_agent_id().trim();
        if agent_id.is_empty() {
            return None;
        }
        let resolved_parent_id: String = ev
            .try_get_parent_agent_id()
            .and_then(|parent_aid: &str| {
                Self::find_child_thread_by_task_id(threads, parent_aid)
                    .map(|t: &ConversationThread| t.get_id().clone())
            })
            .unwrap_or_else(|| root_thread_id.to_string());
        let existing_child_id: Option<String> =
            Self::find_child_thread_by_task_id(threads, agent_id)
                .map(|t: &ConversationThread| t.get_id().clone());
        let child_tid: String = match existing_child_id {
            Some(id) => id,
            None => {
                let worker_model: Option<String> =
                    scheduler.and_then(|sched: &AsyncSubAgentScheduler| {
                        let clean_name: &str = ev.get_agent_name().trim().trim_start_matches('@');
                        let profile_model: Option<String> = sched
                            .find_profile(clean_name)
                            .map(|p: SubAgentProfile| p.get_model_profile_id().trim().to_string())
                            .filter(|s: &String| !s.is_empty());
                        profile_model.or_else(|| {
                            let def_worker: String = sched
                                .config_store_snapshot()
                                .get_default_worker_model_profile_id()
                                .trim()
                                .to_string();
                            if def_worker.is_empty() {
                                None
                            } else {
                                Some(def_worker)
                            }
                        })
                    });
                let next_tid: String = self.next_child_thread_id();
                let first_mid: String = self.next_child_message_id();
                Self::create_child_thread(
                    threads,
                    (&resolved_parent_id, agent_id),
                    (ev.get_agent_name(), ev.get_role(), ev.get_brief()),
                    worker_model.as_deref(),
                    (Some(def_ws), def_perm, def_out),
                    (next_tid, first_mid, timestamp),
                )
            }
        };
        if !finished {
            let Self { live_children, .. } = self;
            let _: &mut SubagentChildLiveState =
                live_children.entry(child_tid.clone()).or_default();
            if let Some(child) = threads
                .iter_mut()
                .find(|t: &&mut ConversationThread| t.get_id().as_str() == child_tid.as_str())
            {
                let _: &mut ConversationThread =
                    child.set_last_run_status(ThreadRunStatus::Running);
            }
            return Some(child_tid);
        }
        let msg_id: String = self.next_child_message_id();
        let _: Option<SessionUsageEvent> =
            self.finalize_child_thread(threads, &child_tid, ev, msg_id, timestamp);
        Some(child_tid)
    }

    /// Applies an incremental nested [`LlmStreamEvent`] emitted by a running sub-agent identified by `agent_id`.
    ///
    /// # Arguments
    ///
    /// - `&mut [ConversationThread]` - Mutable thread slice updated with live call records, charter, and metrics.
    /// - `&str` - Sub-agent task identifier routing the event.
    /// - `&LlmStreamEvent` - Nested streaming event emitted by the child sub-agent.
    pub fn apply_subagent_stream_event(
        &mut self,
        threads: &mut [ConversationThread],
        agent_id: &str,
        event: &LlmStreamEvent,
    ) {
        let Some(child) = Self::find_child_thread_mut_by_task_id(threads, agent_id) else {
            return;
        };
        let child_tid: String = child.get_id().clone();
        let Self { live_children, .. } = self;
        let live: &mut SubagentChildLiveState = live_children.entry(child_tid).or_default();
        match event {
            LlmStreamEvent::Delta(chunk) => {
                live.get_mut_streaming_text().push_str(chunk);
                append_timeline_text_delta(live.get_mut_live_timeline(), chunk);
            }
            LlmStreamEvent::ReasoningDelta(chunk) => {
                live.get_mut_streaming_reasoning().push_str(chunk);
                append_timeline_reasoning_delta(live.get_mut_live_timeline(), chunk);
            }
            LlmStreamEvent::CallStarted(rec) | LlmStreamEvent::CallFinished(rec) => {
                WireHistoryBuilder::upsert_call_record(live.get_mut_live_calls(), rec.clone());
                WireHistoryBuilder::upsert_call_record(child.get_mut_call_records(), rec.clone());
                push_unique_timeline_call(live.get_mut_live_timeline(), rec.get_id());
            }
            LlmStreamEvent::DynamicUiMounted(blk) => {
                let idx: usize = live.get_mounted_blocks().len();
                live.get_mut_mounted_blocks().push(blk.clone());
                live.get_mut_live_timeline()
                    .push(ChatTimelineSegment::DynamicBlock { block_index: idx });
            }
            LlmStreamEvent::CharterUpdated(charter) => {
                let _: &mut ConversationThread = child.set_task_charter(charter.clone());
            }
            LlmStreamEvent::MetricsUpdated(metrics) => {
                let _: &mut ConversationThread = child.set_coordination_metrics(metrics.clone());
            }
            _ => {}
        }
    }

    /// Finalizes a completed child sub-agent thread with full main-session parity (Markdown body, reasoning trace, dynamic blocks, call records, reconciled timeline, status/duration, and analytics event).
    ///
    /// # Arguments
    ///
    /// - `&mut [ConversationThread]` - Mutable thread slice containing `child_thread_id`.
    /// - `&str` - Target child conversation thread identifier.
    /// - `&SubagentLifecycleEvent` - Terminal sub-agent lifecycle event carrying outputs and telemetry.
    /// - `String` - Message identifier assigned to the persisted final assistant message.
    /// - `&str` - Formatted current timestamp string.
    ///
    /// # Returns
    ///
    /// - `Option<SessionUsageEvent>` - Populated sub-agent usage telemetry event ready for [`AnalyticsStore::record_event`].
    pub fn finalize_child_thread(
        &mut self,
        threads: &mut [ConversationThread],
        child_thread_id: &str,
        ev: &SubagentLifecycleEvent,
        msg_id: String,
        timestamp: &str,
    ) -> Option<SessionUsageEvent> {
        let live: SubagentChildLiveState = {
            let Self { live_children, .. } = self;
            live_children.remove(child_thread_id).unwrap_or_default()
        };
        let child: &mut ConversationThread = threads
            .iter_mut()
            .find(|t: &&mut ConversationThread| t.get_id().as_str() == child_thread_id)?;
        let raw_output: &str = if !ev.effective_full_output().trim().is_empty() {
            ev.effective_full_output()
        } else {
            live.get_streaming_text().as_str()
        };
        let clean_body: String = WireHistoryBuilder::sanitize_assistant_display(raw_output);
        let final_reasoning: String = if !ev.get_reasoning_content().trim().is_empty() {
            ev.get_reasoning_content().trim().to_string()
        } else {
            live.get_streaming_reasoning().trim().to_string()
        };
        let mut merged_calls: Vec<AgentCallRecord> = live.get_live_calls().clone();
        for rec in ev.get_call_records().iter() {
            WireHistoryBuilder::upsert_call_record(&mut merged_calls, rec.clone());
        }
        for rec in merged_calls.iter_mut() {
            let _: &mut AgentCallRecord = rec.set_message_id(msg_id.clone());
            WireHistoryBuilder::upsert_call_record(child.get_mut_call_records(), rec.clone());
        }
        let mut merged_blocks: Vec<DynamicUiBlock> = Vec::new();
        for blk in live
            .get_mounted_blocks()
            .iter()
            .chain(ev.get_dynamic_blocks().iter())
        {
            if !merged_blocks.contains(blk) {
                merged_blocks.push(blk.clone());
            }
        }
        let author_lbl: String = format!("@{}", ev.get_agent_name().trim_start_matches('@'));
        let prompt_tok: u64 = u64::from(ev.get_prompt_tokens());
        let completion_tok: u64 = u64::from(ev.get_completion_tokens());
        let (usage_label, total_tok): (String, u64) =
            format_usage_badge(prompt_tok, completion_tok, &clean_body);
        if !clean_body.is_empty()
            || !final_reasoning.is_empty()
            || !merged_calls.is_empty()
            || !merged_blocks.is_empty()
        {
            let mut msg: ConversationMessage = ConversationMessage::new(
                msg_id.clone(),
                ConversationRole::Assistant,
                author_lbl.clone(),
                timestamp.to_string(),
                clean_body.clone(),
            );
            let _: &mut ConversationMessage = msg.set_token_usage(usage_label);
            child.get_mut_messages().push(msg);
            if !final_reasoning.is_empty() {
                let _: Option<String> = child
                    .get_mut_message_reasonings()
                    .insert(msg_id.clone(), final_reasoning.clone());
            }
            if !merged_blocks.is_empty() {
                WireHistoryBuilder::push_dynamic_blocks_protecting_approvals(
                    child.get_mut_dynamic_blocks(),
                    &merged_blocks,
                    SUBAGENT_MAX_DYNAMIC_BLOCKS,
                );
                let _: Option<Vec<DynamicUiBlock>> = child
                    .get_mut_message_blocks()
                    .insert(msg_id.clone(), merged_blocks.clone());
            }
            let final_timeline: Vec<ChatTimelineSegment> =
                WireHistoryBuilder::reconcile_final_timeline(
                    live.get_live_timeline().clone(),
                    &clean_body,
                    &final_reasoning,
                    &merged_calls,
                    live.get_mounted_blocks(),
                    &merged_blocks,
                );
            if !final_timeline.is_empty() {
                let _: Option<Vec<ChatTimelineSegment>> = child
                    .get_mut_message_timelines()
                    .insert(msg_id, final_timeline);
            }
        }
        let final_status: ThreadRunStatus = if ev.get_succeeded() {
            ThreadRunStatus::Completed
        } else {
            ThreadRunStatus::Failed
        };
        let elapsed_secs: u64 = ev.get_elapsed_ms() / 1000;
        let _: &mut ConversationThread = child
            .set_updated_at(timestamp.to_string())
            .set_last_run_status(final_status)
            .set_last_run_duration_secs(elapsed_secs);
        let cache_tok: u64 = u64::from(ev.get_cache_read_tokens());
        let uncached_tok: u64 = prompt_tok.saturating_sub(cache_tok);
        let visible_est: u64 =
            u64::try_from(clean_body.chars().count().saturating_add(3) / 4).unwrap_or(0);
        let mut usage: SessionUsageEvent = SessionUsageEvent::default();
        let _: &mut SessionUsageEvent = usage
            .set_timestamp_epoch_secs(AgentRuntimeEngine::current_epoch_secs())
            .set_thread_id(child_thread_id.to_string())
            .set_thread_title(author_lbl)
            .set_parent_thread_id(child.try_get_parent_thread_id().clone())
            .set_provider_name(SUBAGENT_ANALYTICS_PROVIDER.to_string())
            .set_model_id(ev.get_model_id().clone())
            .set_prompt_tokens(prompt_tok)
            .set_cache_read_tokens(cache_tok)
            .set_uncached_prompt_tokens(uncached_tok)
            .set_completion_tokens(completion_tok)
            .set_total_tokens(total_tok)
            .set_visible_output_tokens(visible_est)
            .set_tool_calls(merged_calls.len())
            .set_elapsed_ms(ev.get_elapsed_ms())
            .set_success(ev.get_succeeded())
            .set_source(UsageEventSource::SubAgent);
        Some(usage)
    }

    /// Collects `root_thread_id` and all descendant child thread identifiers via breadth-first traversal capped at depth `16` and protected against parent cycles.
    ///
    /// # Arguments
    ///
    /// - `&[ConversationThread]` - All known conversation threads.
    /// - `&str` - Starting root conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Cycle-safe, depth-capped list of subtree thread IDs starting with `root_thread_id`.
    #[must_use]
    pub fn collect_subtree_ids(
        threads: &[ConversationThread],
        root_thread_id: &str,
    ) -> Vec<String> {
        let mut visited: BTreeSet<String> = BTreeSet::new();
        let mut result: Vec<String> = Vec::new();
        let mut queue: VecDeque<(String, usize)> = VecDeque::new();
        if visited.insert(root_thread_id.to_string()) {
            queue.push_back((root_thread_id.to_string(), 0));
        }
        while let Some((cur_id, depth)) = queue.pop_front() {
            result.push(cur_id.clone());
            if depth >= SUBAGENT_SUBTREE_MAX_DEPTH {
                continue;
            }
            for child in threads.iter() {
                if child.try_get_parent_thread_id().as_deref() == Some(cur_id.as_str()) {
                    let cid: String = child.get_id().clone();
                    if visited.insert(cid.clone()) {
                        queue.push_back((cid, depth.saturating_add(1)));
                    }
                }
            }
        }
        result
    }
}
