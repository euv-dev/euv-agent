use super::*;

/// Parses a persisted `UserPreferences::sandbox_network` string into a typed [`SandboxNetworkPolicy`].
///
/// # Arguments
///
/// - `&str` - Raw sandbox network policy preference string.
///
/// # Returns
///
/// - `SandboxNetworkPolicy` - Parsed egress policy (fail-closed to `DenyAll` when unrecognized).
pub(crate) fn parse_sandbox_network_pref(raw: &str) -> SandboxNetworkPolicy {
    let trimmed: &str = raw.trim();
    if trimmed.eq_ignore_ascii_case(SB_NET_ALLOW_ALL) {
        return SandboxNetworkPolicy::AllowAll;
    }
    if trimmed.eq_ignore_ascii_case(SB_NET_LOOPBACK_ONLY) {
        return SandboxNetworkPolicy::LoopbackOnly;
    }
    if trimmed.eq_ignore_ascii_case(SB_NET_DENY_ALL) {
        return SandboxNetworkPolicy::DenyAll;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.starts_with(SB_NET_ALLOW_HOSTS_PREFIX) {
        let tail: &str = trimmed
            .get(SB_NET_ALLOW_HOSTS_PREFIX.len()..)
            .unwrap_or("")
            .trim();
        let hosts: Vec<String> = tail
            .split(',')
            .map(str::trim)
            .filter(|h: &&str| !h.is_empty() && !h.contains('\0'))
            .map(str::to_ascii_lowercase)
            .collect();
        if hosts.is_empty() {
            return SandboxNetworkPolicy::DenyAll;
        }
        return SandboxNetworkPolicy::AllowHosts(hosts);
    }
    SandboxNetworkPolicy::DenyAll
}

/// Returns the current Unix epoch timestamp in milliseconds (`0` on WebAssembly).
///
/// # Returns
///
/// - `u64` - Whole milliseconds since `UNIX_EPOCH`.
pub(crate) fn current_session_epoch_ms() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d: Duration| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or(0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        0
    }
}

/// Builds a [`ConversationExportInput`] from `thread` suitable for two-pass privacy-redacted export.
///
/// # Arguments
///
/// - `&ConversationThread` - Source conversation thread.
/// - `&str` - Display workspace label.
/// - `&[String]` - Live known runtime secrets to scrub and verify absent.
///
/// # Returns
///
/// - `ConversationExportInput` - Complete unfiltered export request.
pub(crate) fn build_export_input(
    thread: &ConversationThread,
    workspace_label: &str,
    known_secrets: &[String],
) -> ConversationExportInput {
    let mut records: Vec<ExportMessageRecord> = Vec::with_capacity(thread.get_messages().len());
    for msg in thread.get_messages().iter() {
        let mut rec: ExportMessageRecord = ExportMessageRecord::new(
            msg.get_id().clone(),
            msg.get_role().as_str().to_string(),
            msg.get_author().clone(),
            msg.get_timestamp().clone(),
            msg.get_content().clone(),
        );
        let reasoning: String = thread
            .get_message_reasonings()
            .get(msg.get_id().as_str())
            .cloned()
            .unwrap_or_default();
        let timeline: Vec<ChatTimelineSegment> = thread
            .get_message_timelines()
            .get(msg.get_id().as_str())
            .cloned()
            .unwrap_or_default();
        let blocks: Vec<DynamicUiBlock> = thread
            .get_message_blocks()
            .get(msg.get_id().as_str())
            .cloned()
            .unwrap_or_default();
        let attachments: Vec<ExportAttachmentMeta> = msg
            .get_attachments()
            .iter()
            .map(|a: &ConversationAttachment| {
                ExportAttachmentMeta::new(a.get_name().clone(), a.get_mime().clone(), 0)
            })
            .collect();
        let citations: Vec<ExportCitation> = msg
            .get_citations()
            .iter()
            .map(|c: &ConversationCitation| {
                ExportCitation::new(c.get_title().clone(), c.get_url().clone())
            })
            .collect();
        let _: &mut ExportMessageRecord = rec
            .set_reasoning(reasoning)
            .set_timeline(timeline)
            .set_dynamic_blocks(blocks)
            .set_attachments(attachments)
            .set_citations(citations);
        records.push(rec);
    }
    let mut input: ConversationExportInput = ConversationExportInput::new(
        thread.get_id().clone(),
        thread.get_title().clone(),
        AgentRuntimeEngine::current_timestamp(),
        workspace_label.to_string(),
        records,
    );
    let _: &mut ConversationExportInput = input
        .set_call_records(thread.get_call_records().clone())
        .set_task_charter(Some(thread.get_task_charter().clone()))
        .set_coordination_metrics(Some(thread.get_coordination_metrics().clone()))
        .set_known_secrets(known_secrets.to_vec());
    input
}

/// Captures a complete point-in-time [`SessionSnapshotRecord`] from `thread`.
///
/// # Arguments
///
/// - `&ConversationThread` - Source thread state.
/// - `&str` - User-supplied or automatic label.
/// - `SessionSnapshotTrigger` - Trigger classifying snapshot origin.
/// - `usize` - Sequence hint used when normalizing blank labels.
///
/// # Returns
///
/// - `SessionSnapshotRecord` - Lossless point-in-time snapshot record.
pub(crate) fn build_snapshot_record(
    thread: &ConversationThread,
    label: &str,
    trigger: SessionSnapshotTrigger,
    seq_hint: usize,
) -> SessionSnapshotRecord {
    let now_ms: u64 = current_session_epoch_ms();
    let snap_id: String = format!("{SNAPSHOT_ID_PREFIX}{now_ms}-{seq_hint}");
    let norm_label: String = SessionSnapshotStore::normalize_label(label, trigger, seq_hint);
    let mut rec: SessionSnapshotRecord = SessionSnapshotRecord::new(
        SESSION_SNAPSHOT_SCHEMA_VERSION,
        snap_id,
        thread.get_id().clone(),
        thread.get_title().clone(),
        norm_label,
        trigger,
    );
    let raw_messages: Vec<Value> = thread
        .get_messages()
        .iter()
        .filter_map(|m: &ConversationMessage| to_value(m).ok())
        .collect();
    let proto_messages: Vec<AgentMessageRecord> = thread
        .get_messages()
        .iter()
        .map(|m: &ConversationMessage| {
            AgentMessageRecord::new(
                m.get_id().clone(),
                m.get_role().as_str().to_string(),
                m.get_author().clone(),
                m.get_timestamp().clone(),
                m.get_content().clone(),
                Vec::new(),
                String::new(),
            )
        })
        .collect();
    let mut cfg: SessionSnapshotConfig = SessionSnapshotConfig::default();
    let _: &mut SessionSnapshotConfig = cfg
        .set_workspace_path(thread.try_get_workspace_path().clone())
        .set_permission_mode(thread.try_get_permission_mode())
        .set_model_profile_id(thread.try_get_model_profile_id().clone())
        .set_output_level(thread.try_get_output_level())
        .set_chat_execution_mode(thread.get_chat_execution_mode().clone())
        .set_execution_target(thread.get_execution_target().clone());
    let _: &mut SessionSnapshotRecord = rec
        .set_created_at(AgentRuntimeEngine::current_timestamp())
        .set_created_epoch_ms(now_ms)
        .set_messages(proto_messages)
        .set_raw_messages_json(raw_messages)
        .set_dynamic_blocks(thread.get_dynamic_blocks().clone())
        .set_message_blocks(thread.get_message_blocks().clone())
        .set_message_reasonings(thread.get_message_reasonings().clone())
        .set_message_timelines(thread.get_message_timelines().clone())
        .set_message_wire_supplements(thread.get_message_wire_supplements().clone())
        .set_call_records(thread.get_call_records().clone())
        .set_task_charter(thread.get_task_charter().clone())
        .set_coordination_metrics(thread.get_coordination_metrics().clone())
        .set_queued_prompts(thread.get_queued_prompts().clone())
        .set_composer_draft(thread.get_composer_draft().clone())
        .set_config(cfg)
        .set_prompt_snapshot(thread.try_get_prompt_snapshot().clone());
    rec
}

/// Restores all persisted thread fields from `record` into `thread`.
///
/// # Arguments
///
/// - `&mut ConversationThread` - Target conversation thread to restore in place.
/// - `&SessionSnapshotRecord` - Snapshot record to apply.
pub(crate) fn apply_snapshot_record_to_thread(
    thread: &mut ConversationThread,
    record: &SessionSnapshotRecord,
) {
    let restored_messages: Vec<ConversationMessage> = if !record.get_raw_messages_json().is_empty()
    {
        record
            .get_raw_messages_json()
            .iter()
            .filter_map(|v: &Value| from_value::<ConversationMessage>(v.clone()).ok())
            .collect()
    } else {
        record
            .get_messages()
            .iter()
            .map(|m: &AgentMessageRecord| {
                let role: ConversationRole = ConversationRole::parse_wire(m.get_role());
                ConversationMessage::new(
                    m.get_id().clone(),
                    role,
                    m.get_author().clone(),
                    m.get_timestamp().clone(),
                    m.get_markdown().clone(),
                )
            })
            .collect()
    };
    let cfg: &SessionSnapshotConfig = record.get_config();
    let _: &mut ConversationThread = thread
        .set_title(record.get_thread_title().clone())
        .set_updated_at(AgentRuntimeEngine::current_timestamp())
        .set_messages(restored_messages)
        .set_dynamic_blocks(record.get_dynamic_blocks().clone())
        .set_message_blocks(record.get_message_blocks().clone())
        .set_message_reasonings(record.get_message_reasonings().clone())
        .set_message_timelines(record.get_message_timelines().clone())
        .set_message_wire_supplements(record.get_message_wire_supplements().clone())
        .set_call_records(record.get_call_records().clone())
        .set_task_charter(record.get_task_charter().clone())
        .set_coordination_metrics(record.get_coordination_metrics().clone())
        .set_queued_prompts(record.get_queued_prompts().clone())
        .set_composer_draft(record.get_composer_draft().clone())
        .set_workspace_path(cfg.workspace_path_str().map(str::to_string))
        .set_permission_mode(cfg.try_get_permission_mode())
        .set_model_profile_id(cfg.model_profile_id_str().map(str::to_string))
        .set_output_level(cfg.try_get_output_level())
        .set_chat_execution_mode(cfg.get_chat_execution_mode().clone())
        .set_execution_target(cfg.get_execution_target().clone())
        .set_prompt_snapshot(record.try_get_prompt_snapshot().cloned())
        .set_last_run_status(ThreadRunStatus::Idle);
}
