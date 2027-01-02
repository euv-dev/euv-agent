use super::*;

/// Commits a successful or approval-paused [`LlmAgentTurnResult`] onto its owning [`ConversationThread`], registers pending approvals, records analytics, revokes any ephemeral lease, and pops any queued prompt.
///
/// # Arguments
///
/// - `&str` - Owning conversation thread identifier.
/// - `TurnLiveProgress` - Accumulated live streaming state from this turn.
/// - `LlmAgentTurnResult` - Finalized agent turn result returned by the runtime or remote bridge.
/// - `&mut TurnPollTargets<'_>` - Mutable subsystem targets.
/// - `(&str, &str)` - Tuple `(assistant_message_id, formatted_timestamp)`.
/// - `&mut Vec<SessionEvent>` - Outbound event buffer receiving terminal and approval events.
///
/// # Returns
///
/// - `Option<(String, String)>` - Optional `(thread_id, next_queued_prompt)` to auto-dispatch when the turn completed cleanly.
pub(crate) fn commit_completed_turn(
    thread_id: &str,
    progress: TurnLiveProgress,
    result: LlmAgentTurnResult,
    targets: &mut TurnPollTargets<'_>,
    msg_id_and_ts: (&str, &str),
    events: &mut Vec<SessionEvent>,
) -> Option<(String, String)> {
    let (threads, _, approvals, remote, analytics, _): &mut TurnPollTargets<'_> = targets;
    let (msg_id, timestamp): (&str, &str) = msg_id_and_ts;
    let raw_body: &str = if !result.get_assistant_markdown().trim().is_empty() {
        result.get_assistant_markdown().as_str()
    } else {
        progress.get_streaming_text().as_str()
    };
    let clean_body: String = WireHistoryBuilder::sanitize_assistant_display(raw_body);
    let final_reasoning: String = if !result.get_reasoning_content().trim().is_empty() {
        result.get_reasoning_content().trim().to_string()
    } else {
        progress.get_streaming_reasoning().trim().to_string()
    };
    let mut merged_calls: Vec<AgentCallRecord> = progress.get_live_calls().clone();
    for rec in result.get_call_records().iter() {
        WireHistoryBuilder::upsert_call_record(&mut merged_calls, rec.clone());
    }
    let mut merged_blocks: Vec<DynamicUiBlock> = Vec::new();
    for blk in progress
        .get_mounted_blocks()
        .iter()
        .chain(result.get_dynamic_blocks().iter())
    {
        if !merged_blocks.contains(blk) {
            merged_blocks.push(blk.clone());
        }
    }
    let awaiting_approval: bool = !result.get_pending_approvals().is_empty();
    for pending in result.get_pending_approvals().iter() {
        let op_name: String = if pending.get_tool_name().trim().is_empty() {
            DEFAULT_APPROVAL_OPERATION.to_string()
        } else {
            pending.get_tool_name().clone()
        };
        let gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
            approval_id: pending.get_approval_id().clone(),
            title: op_name,
            command_or_path: pending.get_command_or_path().clone(),
            risk_summary: pending.get_reason().clone(),
            allow_yolo_shortcut: true,
        };
        if !merged_blocks.contains(&gate) {
            merged_blocks.push(gate);
        }
    }
    let p_tok: u64 = u64::from(result.get_prompt_tokens());
    let c_tok: u64 = u64::from(result.get_completion_tokens());
    let (usage_label, total_tok): (String, u64) = format_usage_badge(p_tok, c_tok, &clean_body);
    let mut thread_title_for_analytics: String = String::new();
    let mut parent_id_for_analytics: Option<String> = None;
    let mut next_queued: Option<(String, String)> = None;
    if let Some(thread) = threads
        .iter_mut()
        .find(|t: &&mut ConversationThread| t.get_id().as_str() == thread_id)
    {
        thread_title_for_analytics = thread.get_title().clone();
        parent_id_for_analytics = thread.try_get_parent_thread_id().clone();
        if let Some(charter) = result.try_get_updated_charter() {
            let _: &mut ConversationThread = thread.set_task_charter(charter.clone());
        }
        if let Some(snap) = result.try_get_committed_prompt_snapshot() {
            let _: &mut ConversationThread = thread.set_prompt_snapshot(Some(snap.clone()));
        }
        let _: &mut ConversationThread =
            thread.set_coordination_metrics(result.get_coordination_metrics().clone());
        for rec in merged_calls.iter_mut() {
            let _: &mut AgentCallRecord = rec.set_message_id(msg_id.to_string());
            WireHistoryBuilder::upsert_call_record(thread.get_mut_call_records(), rec.clone());
        }
        if !clean_body.is_empty()
            || !final_reasoning.is_empty()
            || !merged_calls.is_empty()
            || !merged_blocks.is_empty()
        {
            let mut msg: ConversationMessage = ConversationMessage::new(
                msg_id.to_string(),
                ConversationRole::Assistant,
                CHAT_AUTHOR_ASSISTANT.to_string(),
                timestamp.to_string(),
                clean_body.clone(),
            );
            let _: &mut ConversationMessage = msg.set_token_usage(usage_label);
            thread.get_mut_messages().push(msg);
            if !final_reasoning.is_empty() {
                let _: Option<String> = thread
                    .get_mut_message_reasonings()
                    .insert(msg_id.to_string(), final_reasoning.clone());
            }
            if !merged_blocks.is_empty() {
                WireHistoryBuilder::push_dynamic_blocks_protecting_approvals(
                    thread.get_mut_dynamic_blocks(),
                    &merged_blocks,
                    TURN_MAX_DYNAMIC_BLOCKS,
                );
                let _: Option<Vec<DynamicUiBlock>> = thread
                    .get_mut_message_blocks()
                    .insert(msg_id.to_string(), merged_blocks.clone());
            }
            let final_timeline: Vec<ChatTimelineSegment> =
                WireHistoryBuilder::reconcile_final_timeline(
                    progress.get_live_timeline().clone(),
                    &clean_body,
                    &final_reasoning,
                    &merged_calls,
                    progress.get_mounted_blocks(),
                    &merged_blocks,
                );
            if !final_timeline.is_empty() {
                let _: Option<Vec<ChatTimelineSegment>> = thread
                    .get_mut_message_timelines()
                    .insert(msg_id.to_string(), final_timeline);
            }
        }
        let status: ThreadRunStatus = if awaiting_approval {
            ThreadRunStatus::AwaitingApproval
        } else {
            ThreadRunStatus::Completed
        };
        let elapsed_secs: u64 = result.get_elapsed_ms() / 1000;
        let _: &mut ConversationThread = thread
            .set_updated_at(timestamp.to_string())
            .set_last_run_status(status)
            .set_last_run_duration_secs(elapsed_secs);
        if !awaiting_approval && !thread.get_queued_prompts().is_empty() {
            let queued_prompt: String = thread.get_mut_queued_prompts().remove(0);
            if !queued_prompt.trim().is_empty() {
                next_queued = Some((thread_id.to_string(), queued_prompt));
            }
        }
    }
    if awaiting_approval {
        let pending_state: PendingToolResumeState = PendingToolResumeState::new(
            thread_id.to_string(),
            result.get_suspended_convo().clone(),
            result.get_pending_approvals().clone(),
        );
        approvals.register_suspended_turn(pending_state);
        for pending in result.get_pending_approvals().iter() {
            events.push(SessionEvent::ApprovalRequired {
                thread_id: thread_id.to_string(),
                approval: pending.clone(),
            });
        }
    } else if let Some(lease) = remote.active_lease_for_thread(thread_id).cloned() {
        let revoked: bool = remote
            .revoke_ephemeral_lease_for_thread(thread_id)
            .unwrap_or(false);
        events.push(SessionEvent::EphemeralLeaseRevoked {
            thread_id: thread_id.to_string(),
            lease_id: lease.get_lease_id().clone(),
            revoked,
        });
    }
    let eff_model: String = if !result.get_model_id().trim().is_empty() {
        result.get_model_id().clone()
    } else {
        progress.get_model_id().clone()
    };
    let eff_provider: String = if !progress.get_provider_name().trim().is_empty() {
        progress.get_provider_name().clone()
    } else {
        TURN_FALLBACK_PROVIDER_NAME.to_string()
    };
    let cache_read: u64 = result.get_cache_read_tokens();
    let uncached_prompt: u64 = p_tok.saturating_sub(cache_read);
    let visible_est: u64 =
        u64::try_from(clean_body.chars().count().saturating_add(3) / 4).unwrap_or(0);
    let mut usage: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = usage
        .set_timestamp_epoch_secs(AgentRuntimeEngine::current_epoch_secs())
        .set_thread_id(thread_id.to_string())
        .set_thread_title(thread_title_for_analytics)
        .set_parent_thread_id(parent_id_for_analytics)
        .set_provider_name(eff_provider)
        .set_model_id(eff_model.clone())
        .set_prompt_tokens(p_tok)
        .set_cache_read_tokens(cache_read)
        .set_cache_creation_tokens(result.get_cache_creation_tokens())
        .set_uncached_prompt_tokens(uncached_prompt)
        .set_completion_tokens(c_tok)
        .set_total_tokens(total_tok)
        .set_visible_output_tokens(visible_est)
        .set_tool_calls(result.get_tool_calls_executed())
        .set_elapsed_ms(result.get_elapsed_ms())
        .set_success(true)
        .set_source(UsageEventSource::Chat)
        .set_model_request_count(result.get_model_request_count())
        .set_retry_count(result.get_retry_count())
        .set_prompt_epoch(result.get_prompt_epoch())
        .set_remote_pc_id(progress.try_get_remote_pc_id().map(str::to_string));
    let _: Result<(), String> = analytics.record_event(usage);
    events.push(SessionEvent::TurnCompleted {
        thread_id: thread_id.to_string(),
        message_id: msg_id.to_string(),
        assistant_markdown: clean_body,
        model_id: eff_model,
        prompt_tokens: result.get_prompt_tokens(),
        completion_tokens: result.get_completion_tokens(),
        elapsed_ms: result.get_elapsed_ms(),
        awaiting_approval,
    });
    next_queued
}

/// Commits a failed turn onto its owning thread, preserves partial streamed output and [`FailedTurnResumeCheckpoint`], revokes any active ephemeral lease, and emits [`SessionEvent::TurnFailed`].
///
/// # Arguments
///
/// - `&str` - Owning conversation thread identifier.
/// - `TurnLiveProgress` - Accumulated live progress captured prior to error.
/// - `(String, u64)` - Tuple `(error_text, elapsed_secs)`.
/// - `&mut TurnPollTargets<'_>` - Mutable subsystem targets.
/// - `(&str, &str, &str)` - Tuple `(partial_msg_id, error_msg_id, formatted_timestamp)`.
/// - `&mut BTreeMap<String, FailedTurnResumeCheckpoint>` - Checkpoint store receiving reusable retry state.
/// - `&mut Vec<SessionEvent>` - Outbound event buffer receiving terminal failure event.
pub(crate) fn commit_failed_turn(
    thread_id: &str,
    progress: TurnLiveProgress,
    failure: (String, u64),
    targets: &mut TurnPollTargets<'_>,
    ids_and_ts: (&str, &str, &str),
    failed_checkpoints: &mut BTreeMap<String, FailedTurnResumeCheckpoint>,
    events: &mut Vec<SessionEvent>,
) {
    let (error_text, elapsed_secs): (String, u64) = failure;
    let (threads, _, _, remote, _, _): &mut TurnPollTargets<'_> = targets;
    let (partial_msg_id, error_msg_id, timestamp): (&str, &str, &str) = ids_and_ts;
    let clean_partial: String =
        WireHistoryBuilder::sanitize_assistant_display(progress.get_streaming_text());
    let mut stored_partial_id: Option<String> = None;
    if let Some(thread) = threads
        .iter_mut()
        .find(|t: &&mut ConversationThread| t.get_id().as_str() == thread_id)
    {
        if !clean_partial.is_empty() {
            thread.get_mut_messages().push(ConversationMessage::new(
                partial_msg_id.to_string(),
                ConversationRole::Assistant,
                CHAT_AUTHOR_ASSISTANT.to_string(),
                timestamp.to_string(),
                clean_partial.clone(),
            ));
            stored_partial_id = Some(partial_msg_id.to_string());
        }
        thread.get_mut_messages().push(ConversationMessage::new(
            error_msg_id.to_string(),
            ConversationRole::Assistant,
            CHAT_AUTHOR_CLIENT.to_string(),
            timestamp.to_string(),
            format!("{TURN_ERROR_MSG_PREFIX}{error_text}"),
        ));
        let _: &mut ConversationThread = thread
            .set_updated_at(timestamp.to_string())
            .set_last_run_status(ThreadRunStatus::Failed)
            .set_last_run_duration_secs(elapsed_secs);
    }
    let has_checkpoint: bool =
        !progress.get_last_checkpoint_convo().is_empty() || !clean_partial.is_empty();
    let checkpoint: FailedTurnResumeCheckpoint = FailedTurnResumeCheckpoint::new(
        error_msg_id.to_string(),
        stored_partial_id,
        progress.get_last_checkpoint_convo().clone(),
        clean_partial,
        progress.get_live_calls().len(),
    );
    let _: Option<FailedTurnResumeCheckpoint> =
        failed_checkpoints.insert(thread_id.to_string(), checkpoint);
    if let Some(lease) = remote.active_lease_for_thread(thread_id).cloned() {
        let revoked: bool = remote
            .revoke_ephemeral_lease_for_thread(thread_id)
            .unwrap_or(false);
        events.push(SessionEvent::EphemeralLeaseRevoked {
            thread_id: thread_id.to_string(),
            lease_id: lease.get_lease_id().clone(),
            revoked,
        });
    }
    events.push(SessionEvent::TurnFailed {
        thread_id: thread_id.to_string(),
        error: error_text,
        resumable: has_checkpoint,
    });
}
