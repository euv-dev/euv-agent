use super::*;

/// Exports a complete conversation transcript in Markdown or JSON format with a code-level two-pass privacy redaction guarantee and post-condition verification.
///
/// # Arguments
///
/// - `&ConversationExportInput` - Complete unfiltered conversation messages, timelines, tool calls, dynamic blocks, charter, metrics, and known runtime secrets.
/// - `ExportFormat` - Target serialized output format (`Markdown` or `Json`).
///
/// # Returns
///
/// - `Result<SanitizedExportPayload, String>` - Verified non-bypassable [`SanitizedExportPayload`] or diagnostic error if serialization or post-condition verification failed.
pub(crate) fn export_sanitized_transcript(
    input: &ConversationExportInput,
    format: ExportFormat,
) -> Result<SanitizedExportPayload, String> {
    let redactor: PrivacyRedactor = PrivacyRedactor::from_known_secrets(input.get_known_secrets());
    let mut stats: RedactionStats = RedactionStats::default();
    let (sanitized_input, sanitized_blocks): (ConversationExportInput, Vec<Vec<Value>>) =
        sanitize_export_input(input, &redactor, &mut stats);
    let rendered: String =
        render_export_document(&sanitized_input, &sanitized_blocks, &stats, format)?;
    let mut pass2_stats: RedactionStats = RedactionStats::default();
    let mut final_output: String = redactor.redact_text(&rendered, &mut pass2_stats);
    if !pass2_stats.is_empty() {
        stats.merge(&pass2_stats);
        let rerendered: String =
            render_export_document(&sanitized_input, &sanitized_blocks, &stats, format)?;
        let mut discard_stats: RedactionStats = RedactionStats::default();
        final_output = redactor.redact_text(&rerendered, &mut discard_stats);
    }
    redactor.verify_no_known_secrets_remain(&final_output)?;
    Ok(SanitizedExportPayload {
        content: final_output,
        format,
        stats,
    })
}

/// Atomically writes a verified [`SanitizedExportPayload`] into `dir`, creating `dir` when needed.
///
/// # Arguments
///
/// - `&Path` - Destination directory path (for example `<workspace>/exports`).
/// - `&str` - Base filename stem without extension.
/// - `&SanitizedExportPayload` - Non-bypassable verified transcript payload.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Final written file path on success or filesystem error message.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_sanitized_export_to_dir(
    dir: &Path,
    filename_stem: &str,
    payload: &SanitizedExportPayload,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|err: io::Error| err.to_string())?;
    let safe_stem: String = sanitize_filename_stem(filename_stem);
    let ext: &str = payload.format().file_extension();
    let final_path: PathBuf = dir.join(format!("{safe_stem}.{ext}"));
    let tmp_path: PathBuf = dir.join(format!("{safe_stem}.{ext}{EXPORT_TMP_SUFFIX}"));
    fs::write(&tmp_path, payload.as_str().as_bytes()).map_err(|err: io::Error| err.to_string())?;
    fs::rename(&tmp_path, &final_path).map_err(|err: io::Error| err.to_string())?;
    Ok(final_path)
}

/// Computes the virtual export path on WebAssembly targets without touching a host filesystem.
///
/// # Arguments
///
/// - `&Path` - Destination directory label.
/// - `&str` - Base filename stem without extension.
/// - `&SanitizedExportPayload` - Non-bypassable verified transcript payload.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Virtual destination path matching native naming.
#[cfg(target_arch = "wasm32")]
pub(crate) fn write_sanitized_export_to_dir(
    dir: &Path,
    filename_stem: &str,
    payload: &SanitizedExportPayload,
) -> Result<PathBuf, String> {
    let safe_stem: String = sanitize_filename_stem(filename_stem);
    let ext: &str = payload.format().file_extension();
    Ok(dir.join(format!("{safe_stem}.{ext}")))
}

/// Normalizes an export filename stem to safe ASCII alphanumeric, dash, and underscore characters.
///
/// # Arguments
///
/// - `&str` - Raw filename stem candidate.
///
/// # Returns
///
/// - `String` - Safe non-empty filename stem.
fn sanitize_filename_stem(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    let trimmed: &str = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        DEFAULT_FILENAME_STEM.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Performs Pass 1 structured redaction across every field of [`ConversationExportInput`], returning a clean copy and sanitized JSON representations of all dynamic UI blocks.
///
/// # Arguments
///
/// - `&ConversationExportInput` - Unfiltered conversation export input.
/// - `&PrivacyRedactor` - Configured deterministic redactor.
/// - `&mut RedactionStats` - Mutable cumulative redaction statistics.
///
/// # Returns
///
/// - `(ConversationExportInput, Vec<Vec<Value>>)` - Sanitized export input and parallel sanitized dynamic UI block JSON values per message.
fn sanitize_export_input(
    input: &ConversationExportInput,
    redactor: &PrivacyRedactor,
    stats: &mut RedactionStats,
) -> (ConversationExportInput, Vec<Vec<Value>>) {
    let clean_thread_id: String = redactor.redact_text(input.get_thread_id(), stats);
    let raw_title: &str = if input.get_title().trim().is_empty() {
        PE_DEFAULT_TITLE
    } else {
        input.get_title().as_str()
    };
    let clean_title: String = redactor.redact_text(raw_title, stats);
    let clean_exported_at: String = redactor.redact_text(input.get_exported_at(), stats);
    let clean_workspace: String = redactor.redact_text(input.get_workspace_label(), stats);
    let mut clean_messages: Vec<ExportMessageRecord> =
        Vec::with_capacity(input.get_messages().len());
    let mut clean_blocks_by_msg: Vec<Vec<Value>> = Vec::with_capacity(input.get_messages().len());
    for msg in input.get_messages().iter() {
        let (clean_msg, clean_blocks): (ExportMessageRecord, Vec<Value>) =
            sanitize_message_record(msg, redactor, stats);
        clean_messages.push(clean_msg);
        clean_blocks_by_msg.push(clean_blocks);
    }
    let mut clean_calls: Vec<AgentCallRecord> = Vec::with_capacity(input.get_call_records().len());
    for call in input.get_call_records().iter() {
        clean_calls.push(sanitize_call_record(call, redactor, stats));
    }
    let clean_charter: Option<TaskCharter> = input
        .task_charter()
        .map(|charter: &TaskCharter| sanitize_task_charter(charter, redactor, stats));
    let mut clean_input: ConversationExportInput = ConversationExportInput::new(
        clean_thread_id,
        clean_title,
        clean_exported_at,
        clean_workspace,
        clean_messages,
    );
    let _: &mut ConversationExportInput = clean_input
        .set_call_records(clean_calls)
        .set_task_charter(clean_charter)
        .set_coordination_metrics(input.coordination_metrics().cloned());
    (clean_input, clean_blocks_by_msg)
}

/// Sanitizes a single [`ExportMessageRecord`] and converts its dynamic UI blocks into recursively scrubbed JSON values.
///
/// # Arguments
///
/// - `&ExportMessageRecord` - Raw message record.
/// - `&PrivacyRedactor` - Configured deterministic redactor.
/// - `&mut RedactionStats` - Mutable cumulative redaction statistics.
///
/// # Returns
///
/// - `(ExportMessageRecord, Vec<Value>)` - Sanitized message record and sanitized JSON values for its dynamic blocks.
fn sanitize_message_record(
    msg: &ExportMessageRecord,
    redactor: &PrivacyRedactor,
    stats: &mut RedactionStats,
) -> (ExportMessageRecord, Vec<Value>) {
    let clean_id: String = redactor.redact_text(msg.get_id(), stats);
    let clean_role: String = redactor.redact_text(msg.get_role(), stats);
    let clean_author: String = redactor.redact_text(msg.get_author(), stats);
    let clean_ts: String = redactor.redact_text(msg.get_timestamp(), stats);
    let clean_content: String = redactor.redact_text(msg.get_content(), stats);
    let clean_reasoning: String = redactor.redact_text(msg.get_reasoning(), stats);
    let mut clean_timeline: Vec<ChatTimelineSegment> = Vec::with_capacity(msg.get_timeline().len());
    for seg in msg.get_timeline().iter() {
        let next_seg: ChatTimelineSegment = match seg {
            ChatTimelineSegment::Reasoning { text } => ChatTimelineSegment::Reasoning {
                text: redactor.redact_text(text, stats),
            },
            ChatTimelineSegment::Text { markdown } => ChatTimelineSegment::Text {
                markdown: redactor.redact_text(markdown, stats),
            },
            ChatTimelineSegment::Call { call_id } => ChatTimelineSegment::Call {
                call_id: redactor.redact_text(call_id, stats),
            },
            ChatTimelineSegment::DynamicBlock { block_index } => {
                ChatTimelineSegment::DynamicBlock {
                    block_index: *block_index,
                }
            }
        };
        clean_timeline.push(next_seg);
    }
    let mut clean_blocks: Vec<Value> = Vec::with_capacity(msg.get_dynamic_blocks().len());
    for block in msg.get_dynamic_blocks().iter() {
        let raw_val: Value = to_value(block).unwrap_or(Value::Null);
        clean_blocks.push(sanitize_json_value(&raw_val, redactor, stats));
    }
    let mut clean_attachments: Vec<ExportAttachmentMeta> =
        Vec::with_capacity(msg.get_attachments().len());
    for att in msg.get_attachments().iter() {
        clean_attachments.push(ExportAttachmentMeta::new(
            redactor.redact_text(att.get_filename(), stats),
            redactor.redact_text(att.get_mime_type(), stats),
            att.get_byte_size(),
        ));
    }
    let mut clean_citations: Vec<ExportCitation> = Vec::with_capacity(msg.get_citations().len());
    for cit in msg.get_citations().iter() {
        clean_citations.push(ExportCitation::new(
            redactor.redact_text(cit.get_label(), stats),
            redactor.redact_text(cit.get_url(), stats),
        ));
    }
    let mut clean_msg: ExportMessageRecord =
        ExportMessageRecord::new(clean_id, clean_role, clean_author, clean_ts, clean_content);
    let _: &mut ExportMessageRecord = clean_msg
        .set_reasoning(clean_reasoning)
        .set_timeline(clean_timeline)
        .set_attachments(clean_attachments)
        .set_citations(clean_citations)
        .set_token_usage(msg.token_usage().cloned());
    (clean_msg, clean_blocks)
}

/// Sanitizes all text fields inside an [`AgentCallRecord`].
///
/// # Arguments
///
/// - `&AgentCallRecord` - Raw tool, MCP, client-control, or skill call record.
/// - `&PrivacyRedactor` - Configured deterministic redactor.
/// - `&mut RedactionStats` - Mutable cumulative redaction statistics.
///
/// # Returns
///
/// - `AgentCallRecord` - Privacy-redacted call record.
fn sanitize_call_record(
    call: &AgentCallRecord,
    redactor: &PrivacyRedactor,
    stats: &mut RedactionStats,
) -> AgentCallRecord {
    let mut clean: AgentCallRecord = AgentCallRecord::new(
        redactor.redact_text(call.get_id(), stats),
        call.get_category(),
        redactor.redact_text(call.get_source_label(), stats),
        redactor.redact_text(call.get_name(), stats),
        redactor.redact_text(call.get_arguments_json(), stats),
        call.get_status(),
    );
    let _: &mut AgentCallRecord = clean
        .set_message_id(redactor.redact_text(call.get_message_id(), stats))
        .set_output_text(redactor.redact_text(call.get_output_text(), stats))
        .set_duration_ms(call.get_duration_ms())
        .set_timestamp(redactor.redact_text(call.get_timestamp(), stats));
    clean
}

/// Sanitizes every text field inside a [`TaskCharter`].
///
/// # Arguments
///
/// - `&TaskCharter` - Raw Mission Charter snapshot.
/// - `&PrivacyRedactor` - Configured deterministic redactor.
/// - `&mut RedactionStats` - Mutable cumulative redaction statistics.
///
/// # Returns
///
/// - `TaskCharter` - Privacy-redacted Mission Charter snapshot.
fn sanitize_task_charter(
    charter: &TaskCharter,
    redactor: &PrivacyRedactor,
    stats: &mut RedactionStats,
) -> TaskCharter {
    let mut clean: TaskCharter = TaskCharter::new(redactor.redact_text(charter.get_goal(), stats));
    let clean_constraints: Vec<String> = charter
        .get_hard_constraints()
        .iter()
        .map(|item: &String| redactor.redact_text(item, stats))
        .collect();
    let clean_milestones: Vec<CharterMilestone> = charter
        .get_milestones()
        .iter()
        .map(|ms: &CharterMilestone| {
            let mut next_ms: CharterMilestone = CharterMilestone::new(
                redactor.redact_text(ms.get_id(), stats),
                redactor.redact_text(ms.get_title(), stats),
                ms.get_status(),
            );
            let _: &mut CharterMilestone = next_ms
                .set_owner(redactor.redact_text(ms.get_owner(), stats))
                .set_evidence(redactor.redact_text(ms.get_evidence(), stats));
            next_ms
        })
        .collect();
    let clean_decisions: Vec<String> = charter
        .get_decisions_made()
        .iter()
        .map(|item: &String| redactor.redact_text(item, stats))
        .collect();
    let clean_facts: Vec<BlackboardFact> = charter
        .get_verified_facts()
        .iter()
        .map(|fact: &BlackboardFact| {
            BlackboardFact::new(
                redactor.redact_text(fact.get_key(), stats),
                redactor.redact_text(fact.get_value(), stats),
                redactor.redact_text(fact.get_source_agent(), stats),
                fact.get_revision(),
            )
        })
        .collect();
    let _: &mut TaskCharter = clean
        .set_hard_constraints(clean_constraints)
        .set_milestones(clean_milestones)
        .set_decisions_made(clean_decisions)
        .set_verified_facts(clean_facts)
        .set_current_focus(redactor.redact_text(charter.get_current_focus(), stats))
        .set_compaction_count(charter.get_compaction_count())
        .set_revision(charter.get_revision());
    clean
}

/// Recursively scrubs every JSON string value inside `value`, preserving structure and non-string types.
///
/// # Arguments
///
/// - `&Value` - Arbitrary serialized JSON tree (for example a [`DynamicUiBlock`]).
/// - `&PrivacyRedactor` - Configured deterministic redactor.
/// - `&mut RedactionStats` - Mutable cumulative redaction statistics.
///
/// # Returns
///
/// - `Value` - Recursively privacy-redacted JSON tree.
fn sanitize_json_value(
    value: &Value,
    redactor: &PrivacyRedactor,
    stats: &mut RedactionStats,
) -> Value {
    match value {
        Value::String(text) => Value::String(redactor.redact_text(text, stats)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item: &Value| sanitize_json_value(item, redactor, stats))
                .collect(),
        ),
        Value::Object(map) => {
            let mut next_map: Map<String, Value> = Map::with_capacity(map.len());
            for (key, entry_val) in map.iter() {
                let clean_key: String = redactor.redact_text(key, stats);
                let clean_val: Value = sanitize_json_value(entry_val, redactor, stats);
                let _: Option<Value> = next_map.insert(clean_key, clean_val);
            }
            Value::Object(next_map)
        }
        _ => value.clone(),
    }
}

/// Dispatches rendering to Markdown or JSON format for the sanitized export data.
///
/// # Arguments
///
/// - `&ConversationExportInput` - Pass-1 sanitized export input.
/// - `&[Vec<Value>]` - Pass-1 sanitized dynamic UI block JSON values per message.
/// - `&RedactionStats` - Current redaction statistics.
/// - `ExportFormat` - Requested serialization format.
///
/// # Returns
///
/// - `Result<String, String>` - Rendered document string or serialization error.
fn render_export_document(
    input: &ConversationExportInput,
    blocks_by_msg: &[Vec<Value>],
    stats: &RedactionStats,
    format: ExportFormat,
) -> Result<String, String> {
    match format {
        ExportFormat::Markdown => Ok(render_export_markdown(input, blocks_by_msg, stats)),
        ExportFormat::Json => render_export_json(input, blocks_by_msg, stats),
    }
}

/// Renders a complete, chronological, sanitized Markdown transcript document.
///
/// # Arguments
///
/// - `&ConversationExportInput` - Pass-1 sanitized export input.
/// - `&[Vec<Value>]` - Pass-1 sanitized dynamic UI block JSON values per message.
/// - `&RedactionStats` - Cumulative redaction statistics included in the header.
///
/// # Returns
///
/// - `String` - Complete Markdown transcript document.
fn render_export_markdown(
    input: &ConversationExportInput,
    blocks_by_msg: &[Vec<Value>],
    stats: &RedactionStats,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("# {}", input.get_title()));
    lines.push(String::new());
    lines.push(format!("- **Thread ID:** `{}`", input.get_thread_id()));
    lines.push(format!("- **Exported At:** {}", input.get_exported_at()));
    lines.push(format!("- **Format:** {}", ExportFormat::Markdown.label()));
    if !input.get_workspace_label().is_empty() {
        lines.push(format!(
            "- **Workspace:** `{}`",
            input.get_workspace_label()
        ));
    }
    lines.push(format!("- **Messages:** {}", input.get_messages().len()));
    lines.push(format!(
        "- **Tool Calls:** {}",
        input.get_call_records().len()
    ));
    lines.push(format!(
        "- **Privacy Redaction Summary:** {}",
        stats.summary_text()
    ));
    lines.push(String::new());
    if let Some(charter) = input.task_charter()
        && charter_has_content(charter)
    {
        append_charter_markdown(&mut lines, charter);
    }
    if let Some(metrics) = input.coordination_metrics()
        && metrics_has_content(metrics)
    {
        append_metrics_markdown(&mut lines, metrics);
    }
    lines.push(MD_SECTION_TRANSCRIPT.to_string());
    lines.push(String::new());
    let mut calls_by_id: HashMap<&str, &AgentCallRecord> = HashMap::new();
    for call in input.get_call_records().iter() {
        let _: Option<&AgentCallRecord> = calls_by_id.insert(call.get_id().as_str(), call);
    }
    let mut emitted_calls: HashSet<String> = HashSet::new();
    for (msg_idx, msg) in input.get_messages().iter().enumerate() {
        let msg_blocks: &[Value] = blocks_by_msg
            .get(msg_idx)
            .map(|vec_val: &Vec<Value>| vec_val.as_slice())
            .unwrap_or(&[]);
        append_message_markdown(
            &mut lines,
            msg,
            msg_blocks,
            input.get_call_records(),
            &calls_by_id,
            &mut emitted_calls,
        );
    }
    let remaining_calls: Vec<&AgentCallRecord> = input
        .get_call_records()
        .iter()
        .filter(|call: &&AgentCallRecord| !emitted_calls.contains(call.get_id()))
        .collect();
    if !remaining_calls.is_empty() {
        lines.push(MD_SECTION_EXTRA_CALLS.to_string());
        lines.push(String::new());
        for call in remaining_calls.iter() {
            append_call_record_markdown(&mut lines, call);
        }
    }
    lines.join("\n")
}

/// Appends the formatted Mission Charter section to the Markdown output buffer.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Output Markdown line buffer.
/// - `&TaskCharter` - Sanitized Mission Charter.
fn append_charter_markdown(lines: &mut Vec<String>, charter: &TaskCharter) {
    lines.push(MD_SECTION_CHARTER.to_string());
    lines.push(String::new());
    if !charter.get_goal().is_empty() {
        lines.push(format!("- **Goal:** {}", charter.get_goal()));
    }
    if !charter.get_current_focus().is_empty() {
        lines.push(format!(
            "- **Current Focus:** {}",
            charter.get_current_focus()
        ));
    }
    if !charter.get_hard_constraints().is_empty() {
        lines.push(MD_LABEL_HARD_CONSTRAINTS.to_string());
        for item in charter.get_hard_constraints().iter() {
            lines.push(format!("  - {item}"));
        }
    }
    if !charter.get_milestones().is_empty() {
        lines.push(MD_LABEL_MILESTONES.to_string());
        for ms in charter.get_milestones().iter() {
            let status_dbg: String = format!("{:?}", ms.get_status());
            if ms.get_evidence().is_empty() {
                lines.push(format!(
                    "  - `[{}]` {} — {}",
                    status_dbg,
                    ms.get_id(),
                    ms.get_title()
                ));
            } else {
                lines.push(format!(
                    "  - `[{}]` {} — {} ({})",
                    status_dbg,
                    ms.get_id(),
                    ms.get_title(),
                    ms.get_evidence()
                ));
            }
        }
    }
    if !charter.get_decisions_made().is_empty() {
        lines.push(MD_LABEL_DECISIONS.to_string());
        for item in charter.get_decisions_made().iter() {
            lines.push(format!("  - {item}"));
        }
    }
    if !charter.get_verified_facts().is_empty() {
        lines.push(MD_LABEL_VERIFIED_FACTS.to_string());
        for fact in charter.get_verified_facts().iter() {
            lines.push(format!(
                "  - `{}` = {} (source: `{}`)",
                fact.get_key(),
                fact.get_value(),
                fact.get_source_agent()
            ));
        }
    }
    lines.push(String::new());
}

/// Appends the formatted Coordination Metrics section to the Markdown output buffer.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Output Markdown line buffer.
/// - `&CoordinationMetrics` - Cumulative coordination metrics.
fn append_metrics_markdown(lines: &mut Vec<String>, metrics: &CoordinationMetrics) {
    lines.push(MD_SECTION_METRICS.to_string());
    lines.push(String::new());
    lines.push(format!(
        "- **Tool Calls:** {} attempted / {} succeeded / {} repaired",
        metrics.get_tool_calls_attempted(),
        metrics.get_tool_calls_succeeded(),
        metrics.get_tool_calls_repaired()
    ));
    lines.push(format!(
        "- **Tokens Saved:** schema={}, folded={}, compaction={}",
        metrics.get_schema_tokens_saved(),
        metrics.get_folded_tokens_saved(),
        metrics.get_compaction_tokens_saved()
    ));
    lines.push(format!(
        "- **Prompt Cache:** total={}, cache_read={}, cache_creation={}",
        metrics.get_total_prompt_tokens(),
        metrics.get_cache_read_tokens(),
        metrics.get_cache_creation_tokens()
    ));
    lines.push(format!(
        "- **Doom Loops Prevented:** {} | **Active Tools:** {}/{} | **Budget Tier:** {:?}",
        metrics.get_doom_loops_prevented(),
        metrics.get_active_tool_count(),
        metrics.get_total_tool_count(),
        metrics.get_budget_tier()
    ));
    lines.push(String::new());
}

/// Appends a single message and its exact chronological timeline to the Markdown output buffer.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Output Markdown line buffer.
/// - `&ExportMessageRecord` - Sanitized message record.
/// - `&[Value]` - Sanitized dynamic UI block JSON values owned by this message.
/// - `&[AgentCallRecord]` - Full sanitized thread call records list.
/// - `&HashMap<&str, &AgentCallRecord>` - Call record lookup map by call identifier.
/// - `&mut HashSet<String>` - Tracking set of call identifiers already rendered.
fn append_message_markdown(
    lines: &mut Vec<String>,
    msg: &ExportMessageRecord,
    msg_blocks: &[Value],
    all_calls: &[AgentCallRecord],
    calls_by_id: &HashMap<&str, &AgentCallRecord>,
    emitted_calls: &mut HashSet<String>,
) {
    lines.push(format!(
        "### {} ({}) — {}",
        msg.get_author(),
        msg.get_role(),
        msg.get_timestamp()
    ));
    lines.push(String::new());
    if !msg.get_attachments().is_empty() {
        for att in msg.get_attachments().iter() {
            lines.push(format!(
                "- **Attachment:** `{}` (`{}`, {} bytes, binary omitted)",
                att.get_filename(),
                att.get_mime_type(),
                att.get_byte_size()
            ));
        }
        lines.push(String::new());
    }
    let mut emitted_blocks: HashSet<usize> = HashSet::new();
    if !msg.get_timeline().is_empty() {
        for seg in msg.get_timeline().iter() {
            match seg {
                ChatTimelineSegment::Reasoning { text } => {
                    append_reasoning_markdown(lines, text);
                }
                ChatTimelineSegment::Text { markdown } => {
                    if !markdown.is_empty() {
                        lines.push(markdown.clone());
                        lines.push(String::new());
                    }
                }
                ChatTimelineSegment::Call { call_id } => {
                    if let Some(call) = calls_by_id.get(call_id.as_str()) {
                        append_call_record_markdown(lines, call);
                        let _: bool = emitted_calls.insert(call.get_id().clone());
                    }
                }
                ChatTimelineSegment::DynamicBlock { block_index } => {
                    if let Some(block_val) = msg_blocks.get(*block_index) {
                        append_dynamic_block_markdown(lines, *block_index, block_val);
                        let _: bool = emitted_blocks.insert(*block_index);
                    }
                }
            }
        }
    } else {
        if !msg.get_reasoning().is_empty() {
            append_reasoning_markdown(lines, msg.get_reasoning());
        }
        if !msg.get_content().is_empty() {
            lines.push(msg.get_content().clone());
            lines.push(String::new());
        }
    }
    if !msg.get_id().is_empty() {
        for call in all_calls.iter() {
            if call.get_message_id() == msg.get_id() && !emitted_calls.contains(call.get_id()) {
                append_call_record_markdown(lines, call);
                let _: bool = emitted_calls.insert(call.get_id().clone());
            }
        }
    }
    for (idx, block_val) in msg_blocks.iter().enumerate() {
        if !emitted_blocks.contains(&idx) {
            append_dynamic_block_markdown(lines, idx, block_val);
        }
    }
    if !msg.get_citations().is_empty() {
        lines.push(MD_LABEL_CITATIONS.to_string());
        for cit in msg.get_citations().iter() {
            lines.push(format!("- [{}]({})", cit.get_label(), cit.get_url()));
        }
        lines.push(String::new());
    }
    if let Some(usage) = msg.token_usage() {
        lines.push(format!(
            "> Token Usage: prompt={}, completion={}, total={}",
            usage.get_prompt_tokens(),
            usage.get_completion_tokens(),
            usage.get_total_tokens()
        ));
        lines.push(String::new());
    }
}

/// Appends a collapsible reasoning block to the Markdown output buffer.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Output Markdown line buffer.
/// - `&str` - Sanitized reasoning prose text.
fn append_reasoning_markdown(lines: &mut Vec<String>, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    lines.push(MD_DETAILS_OPEN.to_string());
    lines.push(MD_SUMMARY_REASONING.to_string());
    lines.push(String::new());
    lines.push(text.to_string());
    lines.push(String::new());
    lines.push(MD_DETAILS_CLOSE.to_string());
    lines.push(String::new());
}

/// Appends a collapsible tool, MCP, client-control, or skill call block to the Markdown output buffer.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Output Markdown line buffer.
/// - `&AgentCallRecord` - Sanitized call record.
fn append_call_record_markdown(lines: &mut Vec<String>, call: &AgentCallRecord) {
    lines.push(MD_DETAILS_OPEN.to_string());
    lines.push(format!(
        "<summary>Tool Call: `{}` (`{}`, {:?}, {}ms)</summary>",
        call.get_name(),
        call.get_source_label(),
        call.get_status(),
        call.get_duration_ms()
    ));
    lines.push(String::new());
    lines.push(format!("- **Category:** {:?}", call.get_category()));
    if !call.get_timestamp().is_empty() {
        lines.push(format!("- **Timestamp:** {}", call.get_timestamp()));
    }
    if !call.get_arguments_json().is_empty() {
        lines.push(MD_LABEL_CALL_INPUT.to_string());
        lines.push(MD_FENCE_JSON.to_string());
        lines.push(call.get_arguments_json().clone());
        lines.push(MD_FENCE_CLOSE.to_string());
    }
    if !call.get_output_text().is_empty() {
        lines.push(MD_LABEL_CALL_OUTPUT.to_string());
        lines.push(MD_FENCE_TEXT.to_string());
        lines.push(call.get_output_text().clone());
        lines.push(MD_FENCE_CLOSE.to_string());
    }
    lines.push(String::new());
    lines.push(MD_DETAILS_CLOSE.to_string());
    lines.push(String::new());
}

/// Appends a collapsible dynamic UI block JSON snapshot to the Markdown output buffer.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Output Markdown line buffer.
/// - `usize` - Zero-based dynamic block index within the owning message.
/// - `&Value` - Sanitized JSON representation of the dynamic UI block.
fn append_dynamic_block_markdown(lines: &mut Vec<String>, index: usize, block_val: &Value) {
    let pretty: String = to_string_pretty(block_val).unwrap_or_default();
    lines.push(MD_DETAILS_OPEN.to_string());
    lines.push(format!(
        "<summary>Dynamic UI Block #{}</summary>",
        index + 1
    ));
    lines.push(String::new());
    lines.push(MD_FENCE_JSON.to_string());
    lines.push(pretty);
    lines.push(MD_FENCE_CLOSE.to_string());
    lines.push(String::new());
    lines.push(MD_DETAILS_CLOSE.to_string());
    lines.push(String::new());
}

/// Renders a complete, chronological, sanitized JSON transcript document.
///
/// # Arguments
///
/// - `&ConversationExportInput` - Pass-1 sanitized export input.
/// - `&[Vec<Value>]` - Pass-1 sanitized dynamic UI block JSON values per message.
/// - `&RedactionStats` - Cumulative redaction statistics included in `redaction_summary`.
///
/// # Returns
///
/// - `Result<String, String>` - Pretty-printed JSON transcript string or serialization error.
fn render_export_json(
    input: &ConversationExportInput,
    blocks_by_msg: &[Vec<Value>],
    stats: &RedactionStats,
) -> Result<String, String> {
    let mut calls_by_id: HashMap<&str, &AgentCallRecord> = HashMap::new();
    for call in input.get_call_records().iter() {
        let _: Option<&AgentCallRecord> = calls_by_id.insert(call.get_id().as_str(), call);
    }
    let mut msg_vals: Vec<Value> = Vec::with_capacity(input.get_messages().len());
    for (msg_idx, msg) in input.get_messages().iter().enumerate() {
        let msg_blocks: &[Value] = blocks_by_msg
            .get(msg_idx)
            .map(|vec_val: &Vec<Value>| vec_val.as_slice())
            .unwrap_or(&[]);
        msg_vals.push(build_message_json(msg, msg_blocks, &calls_by_id)?);
    }
    let mut root: Map<String, Value> = Map::new();
    let _: Option<Value> = root.insert(
        PE_JKEY_SCHEMA_VERSION.to_string(),
        Value::from(PRIVACY_EXPORT_SCHEMA_VERSION),
    );
    let _: Option<Value> = root.insert(
        PE_JKEY_FORMAT.to_string(),
        Value::String(ExportFormat::Json.label().to_string()),
    );
    let _: Option<Value> = root.insert(
        PE_JKEY_THREAD_ID.to_string(),
        Value::String(input.get_thread_id().clone()),
    );
    let _: Option<Value> = root.insert(
        PE_JKEY_TITLE.to_string(),
        Value::String(input.get_title().clone()),
    );
    let _: Option<Value> = root.insert(
        PE_JKEY_EXPORTED_AT.to_string(),
        Value::String(input.get_exported_at().clone()),
    );
    let _: Option<Value> = root.insert(
        PE_JKEY_WORKSPACE_LABEL.to_string(),
        Value::String(input.get_workspace_label().clone()),
    );
    let _: Option<Value> = root.insert(
        PE_JKEY_MESSAGE_COUNT.to_string(),
        Value::from(input.get_messages().len() as u64),
    );
    let _: Option<Value> = root.insert(
        PE_JKEY_TOOL_CALL_COUNT.to_string(),
        Value::from(input.get_call_records().len() as u64),
    );
    let mut summary_val: Value = to_value(stats).map_err(|err: Error| err.to_string())?;
    if let Some(summary_obj) = summary_val.as_object_mut() {
        let _: Option<Value> =
            summary_obj.insert(PE_JKEY_TOTAL.to_string(), Value::from(stats.total() as u64));
    }
    let _: Option<Value> = root.insert(PE_JKEY_REDACTION_SUMMARY.to_string(), summary_val);
    if let Some(charter) = input.task_charter() {
        let charter_val: Value = to_value(charter).map_err(|err: Error| err.to_string())?;
        let _: Option<Value> = root.insert(PE_JKEY_TASK_CHARTER.to_string(), charter_val);
    }
    if let Some(metrics) = input.coordination_metrics() {
        let metrics_val: Value = to_value(metrics).map_err(|err: Error| err.to_string())?;
        let _: Option<Value> = root.insert(PE_JKEY_COORDINATION_METRICS.to_string(), metrics_val);
    }
    let _: Option<Value> = root.insert(PE_JKEY_MESSAGES.to_string(), Value::Array(msg_vals));
    let calls_val: Value =
        to_value(input.get_call_records()).map_err(|err: Error| err.to_string())?;
    let _: Option<Value> = root.insert(PE_JKEY_CALL_RECORDS.to_string(), calls_val);
    to_string_pretty(&Value::Object(root)).map_err(|err: Error| err.to_string())
}

/// Builds the structured JSON representation for a single sanitized message including inline resolved chronological timeline entries.
///
/// # Arguments
///
/// - `&ExportMessageRecord` - Sanitized message record.
/// - `&[Value]` - Sanitized dynamic UI block JSON values owned by this message.
/// - `&HashMap<&str, &AgentCallRecord>` - Call record lookup map by call identifier.
///
/// # Returns
///
/// - `Result<Value, String>` - JSON object value for the message or serialization error.
fn build_message_json(
    msg: &ExportMessageRecord,
    msg_blocks: &[Value],
    calls_by_id: &HashMap<&str, &AgentCallRecord>,
) -> Result<Value, String> {
    let mut obj: Map<String, Value> = Map::new();
    let _: Option<Value> = obj.insert(PE_JKEY_ID.to_string(), Value::String(msg.get_id().clone()));
    let _: Option<Value> = obj.insert(
        PE_JKEY_ROLE.to_string(),
        Value::String(msg.get_role().clone()),
    );
    let _: Option<Value> = obj.insert(
        PE_JKEY_AUTHOR.to_string(),
        Value::String(msg.get_author().clone()),
    );
    let _: Option<Value> = obj.insert(
        PE_JKEY_TIMESTAMP.to_string(),
        Value::String(msg.get_timestamp().clone()),
    );
    let _: Option<Value> = obj.insert(
        PE_JKEY_CONTENT.to_string(),
        Value::String(msg.get_content().clone()),
    );
    let _: Option<Value> = obj.insert(
        PE_JKEY_REASONING.to_string(),
        Value::String(msg.get_reasoning().clone()),
    );
    let mut timeline_vals: Vec<Value> = Vec::with_capacity(msg.get_timeline().len());
    for seg in msg.get_timeline().iter() {
        let mut seg_obj: Map<String, Value> = Map::new();
        match seg {
            ChatTimelineSegment::Reasoning { text } => {
                let _: Option<Value> = seg_obj.insert(
                    PE_JKEY_KIND.to_string(),
                    Value::String(SEG_KIND_REASONING.to_string()),
                );
                let _: Option<Value> =
                    seg_obj.insert(PE_JKEY_TEXT.to_string(), Value::String(text.clone()));
            }
            ChatTimelineSegment::Text { markdown } => {
                let _: Option<Value> = seg_obj.insert(
                    PE_JKEY_KIND.to_string(),
                    Value::String(SEG_KIND_TEXT.to_string()),
                );
                let _: Option<Value> = seg_obj.insert(
                    PE_JKEY_MARKDOWN.to_string(),
                    Value::String(markdown.clone()),
                );
            }
            ChatTimelineSegment::Call { call_id } => {
                let _: Option<Value> = seg_obj.insert(
                    PE_JKEY_KIND.to_string(),
                    Value::String(SEG_KIND_CALL.to_string()),
                );
                let _: Option<Value> =
                    seg_obj.insert(PE_JKEY_CALL_ID.to_string(), Value::String(call_id.clone()));
                if let Some(call) = calls_by_id.get(call_id.as_str()) {
                    let call_val: Value = to_value(call).map_err(|err: Error| err.to_string())?;
                    let _: Option<Value> = seg_obj.insert(PE_JKEY_CALL.to_string(), call_val);
                }
            }
            ChatTimelineSegment::DynamicBlock { block_index } => {
                let _: Option<Value> = seg_obj.insert(
                    PE_JKEY_KIND.to_string(),
                    Value::String(SEG_KIND_DYNAMIC_BLOCK.to_string()),
                );
                let _: Option<Value> = seg_obj.insert(
                    PE_JKEY_BLOCK_INDEX.to_string(),
                    Value::from(*block_index as u64),
                );
                if let Some(block_val) = msg_blocks.get(*block_index) {
                    let _: Option<Value> =
                        seg_obj.insert(PE_JKEY_BLOCK.to_string(), block_val.clone());
                }
            }
        }
        timeline_vals.push(Value::Object(seg_obj));
    }
    let _: Option<Value> = obj.insert(PE_JKEY_TIMELINE.to_string(), Value::Array(timeline_vals));
    let _: Option<Value> = obj.insert(
        PE_JKEY_DYNAMIC_BLOCKS.to_string(),
        Value::Array(msg_blocks.to_vec()),
    );
    let att_val: Value = to_value(msg.get_attachments()).map_err(|err: Error| err.to_string())?;
    let _: Option<Value> = obj.insert(PE_JKEY_ATTACHMENTS.to_string(), att_val);
    let cit_val: Value = to_value(msg.get_citations()).map_err(|err: Error| err.to_string())?;
    let _: Option<Value> = obj.insert(PE_JKEY_CITATIONS.to_string(), cit_val);
    if let Some(usage) = msg.token_usage() {
        let usage_val: Value = to_value(usage).map_err(|err: Error| err.to_string())?;
        let _: Option<Value> = obj.insert(PE_JKEY_TOKEN_USAGE.to_string(), usage_val);
    }
    Ok(Value::Object(obj))
}

/// Checks whether a [`TaskCharter`] carries any non-empty user goal, focus, constraint, milestone, decision, or fact.
///
/// # Arguments
///
/// - `&TaskCharter` - Charter snapshot to inspect.
///
/// # Returns
///
/// - `bool` - `true` when the charter has displayable content.
fn charter_has_content(charter: &TaskCharter) -> bool {
    !charter.get_goal().is_empty()
        || !charter.get_current_focus().is_empty()
        || !charter.get_hard_constraints().is_empty()
        || !charter.get_milestones().is_empty()
        || !charter.get_decisions_made().is_empty()
        || !charter.get_verified_facts().is_empty()
}

/// Checks whether a [`CoordinationMetrics`] snapshot records any non-zero activity.
///
/// # Arguments
///
/// - `&CoordinationMetrics` - Metrics snapshot to inspect.
///
/// # Returns
///
/// - `bool` - `true` when any recorded counter is non-zero.
fn metrics_has_content(metrics: &CoordinationMetrics) -> bool {
    metrics.get_tool_calls_attempted() > 0
        || metrics.get_tool_calls_succeeded() > 0
        || metrics.get_schema_tokens_saved() > 0
        || metrics.get_folded_tokens_saved() > 0
        || metrics.get_compaction_tokens_saved() > 0
        || metrics.get_total_prompt_tokens() > 0
        || metrics.get_doom_loops_prevented() > 0
}

/// Replaces every exact occurrence of configured runtime secrets (raw and JSON-escaped forms) with [`REDACTED_SECRET_MARKER`].
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&[String]` - Normalized longest-first known runtime secrets (`len >= 6`).
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with all exact runtime secrets scrubbed.
pub(crate) fn redact_known_secrets(
    input: &str,
    secrets: &[String],
    stats: &mut RedactionStats,
) -> String {
    if secrets.is_empty() {
        return input.to_string();
    }
    let mut current: String = input.to_string();
    for secret in secrets.iter() {
        if secret.len() < MIN_KNOWN_SECRET_LEN {
            continue;
        }
        let (replaced, count): (String, usize) =
            replace_exact_needle(&current, secret.as_str(), REDACTED_SECRET_MARKER);
        if count > 0 {
            let next_count: usize = stats.get_known_secrets() + count;
            let _: &mut RedactionStats = stats.set_known_secrets(next_count);
            current = replaced;
        }
        if let Ok(escaped_quoted) = to_string(secret)
            && escaped_quoted.len() >= 2
        {
            let escaped_inner: &str = &escaped_quoted[1..escaped_quoted.len() - 1];
            if escaped_inner != secret.as_str() && escaped_inner.len() >= MIN_KNOWN_SECRET_LEN {
                let (esc_replaced, esc_count): (String, usize) =
                    replace_exact_needle(&current, escaped_inner, REDACTED_SECRET_MARKER);
                if esc_count > 0 {
                    let next_count: usize = stats.get_known_secrets() + esc_count;
                    let _: &mut RedactionStats = stats.set_known_secrets(next_count);
                    current = esc_replaced;
                }
            }
        }
    }
    current
}

/// Replaces all non-overlapping occurrences of `needle` in `haystack` with `replacement`, returning the result and replacement count.
///
/// # Arguments
///
/// - `&str` - Source text to search.
/// - `&str` - Exact non-empty substring to replace.
/// - `&str` - Replacement marker string.
///
/// # Returns
///
/// - `(String, usize)` - Rewritten text and exact number of replacements performed.
fn replace_exact_needle(haystack: &str, needle: &str, replacement: &str) -> (String, usize) {
    if needle.is_empty() || !haystack.contains(needle) {
        return (haystack.to_string(), 0);
    }
    let mut out: String = String::with_capacity(haystack.len());
    let mut cursor: usize = 0;
    let mut count: usize = 0;
    while let Some(rel_pos) = haystack[cursor..].find(needle) {
        let abs_pos: usize = cursor + rel_pos;
        out.push_str(&haystack[cursor..abs_pos]);
        out.push_str(replacement);
        cursor = abs_pos + needle.len();
        count += 1;
    }
    out.push_str(&haystack[cursor..]);
    (out, count)
}

/// Checks whether `input` still contains any PEM private key header line (`-----BEGIN ... PRIVATE KEY-----`).
///
/// # Arguments
///
/// - `&str` - Serialized transcript text to inspect.
///
/// # Returns
///
/// - `bool` - `true` if any PEM private key header remains.
pub(crate) fn contains_pem_private_key_header(input: &str) -> bool {
    let mut cursor: usize = 0;
    while let Some(rel_pos) = input[cursor..].find(PEM_BEGIN_PREFIX) {
        let header_start: usize = cursor + rel_pos;
        if parse_pem_private_header_end(input, header_start).is_some() {
            return true;
        }
        cursor = header_start + PEM_BEGIN_PREFIX.len();
    }
    false
}

/// Redacts complete and truncated PEM private key blocks with [`REDACTED_PRIVATE_KEY_MARKER`].
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with all PEM private key material removed.
pub(crate) fn redact_pem_private_keys(input: &str, stats: &mut RedactionStats) -> String {
    if !input.contains(PEM_BEGIN_PREFIX) {
        return input.to_string();
    }
    let mut out: String = String::with_capacity(input.len());
    let mut cursor: usize = 0;
    while let Some(rel_pos) = input[cursor..].find(PEM_BEGIN_PREFIX) {
        let start: usize = cursor + rel_pos;
        out.push_str(&input[cursor..start]);
        if let Some(header_end) = parse_pem_private_header_end(input, start) {
            let block_end: usize = find_pem_private_footer_end(input, header_end)
                .unwrap_or_else(|| consume_unterminated_pem_body(input, header_end));
            out.push_str(REDACTED_PRIVATE_KEY_MARKER);
            let next_count: usize = stats.get_private_keys() + 1;
            let _: &mut RedactionStats = stats.set_private_keys(next_count);
            cursor = block_end;
        } else {
            out.push_str(PEM_BEGIN_PREFIX);
            cursor = start + PEM_BEGIN_PREFIX.len();
        }
    }
    out.push_str(&input[cursor..]);
    out
}

/// Validates a `-----BEGIN ... PRIVATE KEY-----` header starting at `start`, returning the byte index immediately after the closing `-----`.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Byte offset of `-----BEGIN `.
///
/// # Returns
///
/// - `Option<usize>` - End offset of the private key header line, or `None` for non-private PEM blocks.
fn parse_pem_private_header_end(input: &str, start: usize) -> Option<usize> {
    let after_begin: usize = start + PEM_BEGIN_PREFIX.len();
    let tail: &str = &input[after_begin..];
    let closer_rel: usize = tail.find(PEM_HEADER_CLOSER)?;
    let label: &str = &tail[..closer_rel];
    if label.contains('\n') || label.contains('\r') || label.contains(ESCAPED_NEWLINE) {
        return None;
    }
    if !label.to_ascii_uppercase().contains(PEM_PRIVATE_KEY_TAG) {
        return None;
    }
    Some(after_begin + closer_rel + PEM_HEADER_CLOSER.len())
}

/// Finds the end offset of the matching `-----END ... PRIVATE KEY-----` footer starting at or after `from`.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Byte offset immediately after the PEM opening header.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset immediately after the closing `-----`, if found.
fn find_pem_private_footer_end(input: &str, from: usize) -> Option<usize> {
    let mut search: usize = from;
    while let Some(rel_end) = input[search..].find(PEM_END_PREFIX) {
        let end_start: usize = search + rel_end;
        let after_end: usize = end_start + PEM_END_PREFIX.len();
        if let Some(closer_rel) = input[after_end..].find(PEM_HEADER_CLOSER) {
            let label: &str = &input[after_end..after_end + closer_rel];
            if !label.contains('\n')
                && !label.contains('\r')
                && !label.contains(ESCAPED_NEWLINE)
                && label.to_ascii_uppercase().contains(PEM_PRIVATE_KEY_TAG)
            {
                return Some(after_end + closer_rel + PEM_HEADER_CLOSER.len());
            }
        }
        search = after_end;
    }
    None
}

/// Advances past any trailing base64 lines of an unterminated PEM private key block so no key material survives.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Byte offset immediately after the opening header.
///
/// # Returns
///
/// - `usize` - Byte offset where the unterminated PEM body ends.
fn consume_unterminated_pem_body(input: &str, header_end: usize) -> usize {
    let bytes: &[u8] = input.as_bytes();
    let mut pos: usize = header_end;
    while pos < bytes.len() {
        let b: u8 = bytes[pos];
        if b.is_ascii_alphanumeric()
            || b == BYTE_PLUS
            || b == BYTE_SLASH
            || b == BYTE_EQ
            || b == b'\n'
            || b == b'\r'
        {
            pos += 1;
        } else if input[pos..].starts_with(ESCAPED_NEWLINE) {
            pos += ESCAPED_NEWLINE.len();
        } else {
            break;
        }
    }
    pos
}

/// Redacts provider, cloud, VCS API tokens and `euv-pair://` URIs with [`REDACTED_TOKEN_MARKER`].
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with matched provider/cloud/VCS tokens replaced.
pub(crate) fn redact_provider_tokens(input: &str, stats: &mut RedactionStats) -> String {
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if is_token_start_boundary(bytes, i)
            && let Some(end_idx) = match_provider_token_at(input, i)
        {
            out.push_str(REDACTED_TOKEN_MARKER);
            let next_count: usize = stats.get_provider_tokens() + 1;
            let _: &mut RedactionStats = stats.set_provider_tokens(next_count);
            i = end_idx;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Attempts to match a provider token, AWS access key ID, or `euv-pair://` URI starting at byte offset `start`.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Char-aligned byte offset to inspect.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset if a token matched.
fn match_provider_token_at(input: &str, start: usize) -> Option<usize> {
    let rest: &str = &input[start..];
    if rest.starts_with(EUV_PAIR_URI_PREFIX) {
        let end_idx: usize = scan_uri_token_end(input, start + EUV_PAIR_URI_PREFIX.len());
        if end_idx > start + EUV_PAIR_URI_PREFIX.len() {
            return Some(end_idx);
        }
    }
    for prefix in AWS_ACCESS_KEY_PREFIXES.iter() {
        if rest.starts_with(prefix) {
            let suffix_start: usize = start + prefix.len();
            let suffix_end: usize = suffix_start + 16;
            if suffix_end <= input.len() {
                let bytes: &[u8] = input.as_bytes();
                let all_aws_chars: bool = bytes[suffix_start..suffix_end]
                    .iter()
                    .all(|b: &u8| b.is_ascii_uppercase() || b.is_ascii_digit());
                let valid_after: bool = suffix_end == bytes.len()
                    || (!bytes[suffix_end].is_ascii_alphanumeric()
                        && bytes[suffix_end] != BYTE_UNDERSCORE);
                if all_aws_chars && valid_after {
                    return Some(suffix_end);
                }
            }
        }
    }
    for &(prefix, min_suffix, allow_dash) in PROVIDER_TOKEN_RULES.iter() {
        if rest.starts_with(prefix) {
            let suffix_start: usize = start + prefix.len();
            let bytes: &[u8] = input.as_bytes();
            let mut end_idx: usize = suffix_start;
            while end_idx < bytes.len() {
                let b: u8 = bytes[end_idx];
                let allowed: bool = b.is_ascii_alphanumeric()
                    || b == BYTE_UNDERSCORE
                    || (allow_dash && b == BYTE_DASH);
                if allowed {
                    end_idx += 1;
                } else {
                    break;
                }
            }
            if end_idx - suffix_start >= min_suffix {
                return Some(end_idx);
            }
        }
    }
    None
}

/// Scans until the end of a URI token (used for `euv-pair://...` redaction).
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Starting byte offset immediately after the URI prefix.
///
/// # Returns
///
/// - `usize` - Exclusive byte offset where the URI token terminates.
fn scan_uri_token_end(input: &str, start: usize) -> usize {
    let bytes: &[u8] = input.as_bytes();
    let mut pos: usize = start;
    while pos < bytes.len() {
        if input[pos..].starts_with(ESCAPED_QUOTE) || input[pos..].starts_with(ESCAPED_NEWLINE) {
            break;
        }
        let b: u8 = bytes[pos];
        if b.is_ascii_whitespace() || URI_STOP_BYTES.contains(&b) {
            break;
        }
        if let Some(ch) = input[pos..].chars().next() {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    pos
}

/// Redacts three-segment JSON Web Tokens (`eyJ... .eyJ... .sig`) with [`REDACTED_JWT_MARKER`].
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with all matched JWTs redacted.
pub(crate) fn redact_jwt_tokens(input: &str, stats: &mut RedactionStats) -> String {
    if !input.contains(JWT_SEGMENT_PREFIX) {
        return input.to_string();
    }
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if input[i..].starts_with(JWT_SEGMENT_PREFIX)
            && is_jwt_boundary_before(bytes, i)
            && let Some(end_idx) = match_jwt_at(input, i)
        {
            out.push_str(REDACTED_JWT_MARKER);
            let next_count: usize = stats.get_jwt_tokens() + 1;
            let _: &mut RedactionStats = stats.set_jwt_tokens(next_count);
            i = end_idx;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Matches a three-segment base64url JWT starting at `start`, returning its exclusive end byte offset.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Byte offset of the leading `eyJ`.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset if a valid three-part JWT matched.
fn match_jwt_at(input: &str, start: usize) -> Option<usize> {
    let bytes: &[u8] = input.as_bytes();
    let seg1_end: usize = scan_base64url_end(bytes, start);
    if seg1_end - start < 4 || seg1_end >= bytes.len() || bytes[seg1_end] != BYTE_DOT {
        return None;
    }
    let seg2_start: usize = seg1_end + 1;
    if !input[seg2_start..].starts_with(JWT_SEGMENT_PREFIX) {
        return None;
    }
    let seg2_end: usize = scan_base64url_end(bytes, seg2_start);
    if seg2_end - seg2_start < 4 || seg2_end >= bytes.len() || bytes[seg2_end] != BYTE_DOT {
        return None;
    }
    let seg3_start: usize = seg2_end + 1;
    let seg3_end: usize = scan_base64url_end(bytes, seg3_start);
    if seg3_end - seg3_start < 4 {
        return None;
    }
    Some(seg3_end)
}

/// Scans a contiguous ASCII base64url segment (`[A-Za-z0-9_-]`) starting at `start`.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `usize` - Exclusive end offset of the base64url run.
fn scan_base64url_end(bytes: &[u8], start: usize) -> usize {
    let mut pos: usize = start;
    while pos < bytes.len() {
        let b: u8 = bytes[pos];
        if b.is_ascii_alphanumeric() || b == BYTE_UNDERSCORE || b == BYTE_DASH {
            pos += 1;
        } else {
            break;
        }
    }
    pos
}

/// Redacts embedded `user:pass@` URL credentials (`scheme://user:pass@host`) to `scheme://[REDACTED_CREDENTIALS]@host`.
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with embedded URL credentials replaced.
pub(crate) fn redact_url_credentials(input: &str, stats: &mut RedactionStats) -> String {
    if !input.contains(URL_SCHEME_SEP) {
        return input.to_string();
    }
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut cursor: usize = 0;
    while let Some(rel_sep) = input[cursor..].find(URL_SCHEME_SEP) {
        let sep_idx: usize = cursor + rel_sep;
        let authority_start: usize = sep_idx + URL_SCHEME_SEP.len();
        out.push_str(&input[cursor..authority_start]);
        if !has_valid_url_scheme_before(bytes, sep_idx) {
            cursor = authority_start;
            continue;
        }
        let authority_end: usize = scan_url_authority_end(input, authority_start);
        let authority: &str = &input[authority_start..authority_end];
        if let Some(at_rel) = authority.rfind('@') {
            let userinfo: &str = &authority[..at_rel];
            let host_part: &str = &authority[at_rel..];
            if !userinfo.is_empty()
                && userinfo != REDACTED_CREDENTIALS_MARKER
                && !userinfo.starts_with(REDACTED_MARKER_PREFIX)
                && host_part.len() > 1
            {
                out.push_str(REDACTED_CREDENTIALS_MARKER);
                out.push_str(host_part);
                let next_count: usize = stats.get_url_credentials() + 1;
                let _: &mut RedactionStats = stats.set_url_credentials(next_count);
                cursor = authority_end;
                continue;
            }
        }
        out.push_str(authority);
        cursor = authority_end;
    }
    out.push_str(&input[cursor..]);
    out
}

/// Checks that a valid RFC 3986 URL scheme precedes `://` at `sep_idx`.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Byte offset of `://`.
///
/// # Returns
///
/// - `bool` - `true` if a valid scheme precedes `://`.
fn has_valid_url_scheme_before(bytes: &[u8], sep_idx: usize) -> bool {
    if sep_idx == 0 {
        return false;
    }
    let mut pos: usize = sep_idx;
    while pos > 0 {
        let b: u8 = bytes[pos - 1];
        if b.is_ascii_alphanumeric() || b == BYTE_PLUS || b == BYTE_DASH || b == BYTE_DOT {
            pos -= 1;
        } else {
            break;
        }
    }
    pos < sep_idx && bytes[pos].is_ascii_alphabetic()
}

/// Scans until the end of a URL authority section (stopping before `/`, `?`, `#`, whitespace, quotes, or brackets).
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Starting byte offset right after `://`.
///
/// # Returns
///
/// - `usize` - Exclusive byte offset of the authority section.
fn scan_url_authority_end(input: &str, start: usize) -> usize {
    let bytes: &[u8] = input.as_bytes();
    let mut pos: usize = start;
    while pos < bytes.len() {
        if input[pos..].starts_with(ESCAPED_QUOTE) || input[pos..].starts_with(ESCAPED_NEWLINE) {
            break;
        }
        let b: u8 = bytes[pos];
        if b.is_ascii_whitespace() || URL_AUTHORITY_STOP_BYTES.contains(&b) {
            break;
        }
        if let Some(ch) = input[pos..].chars().next() {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    pos
}

/// Redacts `Authorization: Bearer/Basic`, standalone `Bearer`/`Basic` tokens, and sensitive key-value secret assignments while preserving key names.
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with auth headers and sensitive key-value secret values scrubbed.
pub(crate) fn redact_auth_and_kv_secrets(input: &str, stats: &mut RedactionStats) -> String {
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if is_kv_start_boundary(bytes, i) {
            if let Some(next_i) = try_redact_auth_scheme(input, i, &mut out, stats) {
                i = next_i;
                continue;
            }
            if let Some(next_i) = try_redact_sensitive_kv(input, i, &mut out, stats) {
                i = next_i;
                continue;
            }
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Attempts to match and redact a `Bearer <token>` or `Basic <b64>` auth credential at byte offset `start`.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Char-aligned byte offset to inspect.
/// - `&mut String` - Output buffer receiving the preserved scheme prefix and redaction marker.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `Option<usize>` - Next scan byte offset when a credential was redacted.
fn try_redact_auth_scheme(
    input: &str,
    start: usize,
    out: &mut String,
    stats: &mut RedactionStats,
) -> Option<usize> {
    let rest: &str = &input[start..];
    let (scheme_len, is_basic): (usize, bool) = if starts_with_ascii_ci(rest, AUTH_SCHEME_BEARER) {
        (AUTH_SCHEME_BEARER.len(), false)
    } else if starts_with_ascii_ci(rest, AUTH_SCHEME_BASIC) {
        (AUTH_SCHEME_BASIC.len(), true)
    } else {
        return None;
    };
    let bytes: &[u8] = input.as_bytes();
    let after_scheme: usize = start + scheme_len;
    if after_scheme >= bytes.len() || !matches!(bytes[after_scheme], b' ' | b'\t') {
        return None;
    }
    let mut val_start: usize = after_scheme;
    while val_start < bytes.len() && matches!(bytes[val_start], b' ' | b'\t') {
        val_start += 1;
    }
    let val_end: usize = scan_auth_token_end(input, val_start);
    let val: &str = &input[val_start..val_end];
    if val.is_empty()
        || val.starts_with(REDACTED_MARKER_PREFIX)
        || val.starts_with(VAULT_SECRET_REF_PREFIX)
        || val.starts_with(VAULT_ENV_REF_PREFIX)
    {
        return None;
    }
    if is_basic {
        let after_auth_hdr: bool = ends_with_authorization_header(out);
        let valid_basic: bool = if after_auth_hdr {
            val.len() >= 4
        } else {
            val.len() >= 8 && looks_like_base64_credential(val)
        };
        if !valid_basic {
            return None;
        }
    } else if val.len() < 6 || val.starts_with('<') || val.starts_with('[') {
        return None;
    }
    out.push_str(&input[start..val_start]);
    out.push_str(REDACTED_SECRET_MARKER);
    let next_count: usize = stats.get_auth_secrets() + 1;
    let _: &mut RedactionStats = stats.set_auth_secrets(next_count);
    Some(val_end)
}

/// Attempts to match and redact a sensitive key-value assignment (such as `api_key=...`, `api-key: ...`, or `"password": "..."`) at `start`.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Char-aligned byte offset to inspect.
/// - `&mut String` - Output buffer receiving preserved key, separator, quotes, and redaction marker.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `Option<usize>` - Next scan byte offset when a key-value secret was redacted.
fn try_redact_sensitive_kv(
    input: &str,
    start: usize,
    out: &mut String,
    stats: &mut RedactionStats,
) -> Option<usize> {
    let rest: &str = &input[start..];
    let bytes: &[u8] = input.as_bytes();
    let matched_key_len: usize = SENSITIVE_KV_KEYS.iter().find_map(|key: &&str| {
        if starts_with_ascii_ci(rest, key) {
            let end: usize = start + key.len();
            if end < bytes.len() && is_kv_end_boundary(bytes, end) {
                return Some(key.len());
            }
        }
        None
    })?;
    let mut pos: usize = start + matched_key_len;
    if input[pos..].starts_with(ESCAPED_QUOTE) {
        pos += ESCAPED_QUOTE.len();
    } else if pos < bytes.len() && matches!(bytes[pos], b'"' | b'\'') {
        pos += 1;
    }
    while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
        pos += 1;
    }
    if pos >= bytes.len() || !matches!(bytes[pos], b'=' | b':') {
        return None;
    }
    pos += 1;
    while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
        pos += 1;
    }
    if pos >= bytes.len() {
        return None;
    }
    let (val_start, val_end, after_val, closing_quote): (usize, usize, usize, &str) =
        if input[pos..].starts_with(ESCAPED_QUOTE) {
            let inner_start: usize = pos + ESCAPED_QUOTE.len();
            let inner_end: usize = scan_until_escaped_quote(input, inner_start)?;
            (
                inner_start,
                inner_end,
                inner_end + ESCAPED_QUOTE.len(),
                ESCAPED_QUOTE,
            )
        } else if bytes[pos] == BYTE_QUOTE {
            let inner_start: usize = pos + 1;
            let inner_end: usize = scan_until_quote(input, inner_start, BYTE_QUOTE)?;
            (inner_start, inner_end, inner_end + 1, "\"")
        } else if bytes[pos] == BYTE_SQUOTE {
            let inner_start: usize = pos + 1;
            let inner_end: usize = scan_until_quote(input, inner_start, BYTE_SQUOTE)?;
            (inner_start, inner_end, inner_end + 1, "'")
        } else {
            let unquoted_end: usize = scan_unquoted_kv_value_end(input, pos);
            (pos, unquoted_end, unquoted_end, "")
        };
    let raw_val: &str = &input[val_start..val_end];
    if !should_redact_kv_value(raw_val) {
        return None;
    }
    out.push_str(&input[start..val_start]);
    out.push_str(REDACTED_SECRET_MARKER);
    out.push_str(closing_quote);
    let next_count: usize = stats.get_auth_secrets() + 1;
    let _: &mut RedactionStats = stats.set_auth_secrets(next_count);
    Some(after_val)
}

/// Checks whether a candidate key-value secret value should be redacted rather than preserved as a placeholder or non-secret literal.
///
/// # Arguments
///
/// - `&str` - Extracted raw value slice.
///
/// # Returns
///
/// - `bool` - `true` when the value must be redacted.
fn should_redact_kv_value(raw: &str) -> bool {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with(REDACTED_MARKER_PREFIX)
        || trimmed.starts_with(VAULT_SECRET_REF_PREFIX)
        || trimmed.starts_with(VAULT_ENV_REF_PREFIX)
        || trimmed.starts_with('{')
        || trimmed.starts_with('[')
    {
        return false;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    !(lower == LITERAL_NULL
        || lower == LITERAL_TRUE
        || lower == LITERAL_FALSE
        || lower == LITERAL_NONE
        || lower == LITERAL_EMPTY
        || trimmed == "0"
        || trimmed == "1")
}

/// Checks whether `out` ends with an `Authorization:` header prefix (ignoring trailing spaces and tabs).
///
/// # Arguments
///
/// - `&str` - Accumulated output prefix before a `Basic` scheme token.
///
/// # Returns
///
/// - `bool` - `true` when preceded by `Authorization:`.
fn ends_with_authorization_header(out: &str) -> bool {
    let trimmed: &str = out.trim_end_matches([' ', '\t']);
    let without_colon: &str = match trimmed.strip_suffix(':') {
        Some(prefix) => prefix.trim_end_matches([' ', '\t', '"', '\'']),
        None => return false,
    };
    let lower_tail_len: usize = AUTH_HEADER_NAME.len();
    if without_colon.len() < lower_tail_len {
        return false;
    }
    let candidate_start: usize = without_colon.len() - lower_tail_len;
    without_colon.is_char_boundary(candidate_start)
        && without_colon[candidate_start..].eq_ignore_ascii_case(AUTH_HEADER_NAME)
}

/// Heuristically distinguishes Base64 HTTP Basic credentials from ordinary English prose words.
///
/// # Arguments
///
/// - `&str` - Candidate credential value following `Basic `.
///
/// # Returns
///
/// - `bool` - `true` when `val` matches a realistic Base64 credential token.
fn looks_like_base64_credential(val: &str) -> bool {
    let bytes: &[u8] = val.as_bytes();
    if !bytes.iter().all(|b: &u8| {
        b.is_ascii_alphanumeric()
            || *b == BYTE_PLUS
            || *b == BYTE_SLASH
            || *b == BYTE_EQ
            || *b == BYTE_DASH
            || *b == BYTE_UNDERSCORE
    }) {
        return false;
    }
    let has_upper: bool = bytes.iter().any(|b: &u8| b.is_ascii_uppercase());
    let has_lower: bool = bytes.iter().any(|b: &u8| b.is_ascii_lowercase());
    let has_digit: bool = bytes.iter().any(|b: &u8| b.is_ascii_digit());
    let has_pad: bool = val.ends_with('=');
    if has_pad || has_digit {
        return true;
    }
    has_upper && has_lower
}

/// Scans until the end of a `Bearer` or `Basic` credential value.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Starting byte offset of the credential value.
///
/// # Returns
///
/// - `usize` - Exclusive end byte offset of the credential value.
fn scan_auth_token_end(input: &str, start: usize) -> usize {
    let bytes: &[u8] = input.as_bytes();
    let mut pos: usize = start;
    while pos < bytes.len() {
        if input[pos..].starts_with(ESCAPED_QUOTE) || input[pos..].starts_with(ESCAPED_NEWLINE) {
            break;
        }
        let b: u8 = bytes[pos];
        if b.is_ascii_whitespace() || AUTH_TOKEN_STOP_BYTES.contains(&b) {
            break;
        }
        if let Some(ch) = input[pos..].chars().next() {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    pos
}

/// Scans until the end of an unquoted key-value secret value.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Starting byte offset of the unquoted value.
///
/// # Returns
///
/// - `usize` - Exclusive end byte offset of the value.
fn scan_unquoted_kv_value_end(input: &str, start: usize) -> usize {
    let bytes: &[u8] = input.as_bytes();
    let mut pos: usize = start;
    while pos < bytes.len() {
        if input[pos..].starts_with(ESCAPED_QUOTE) || input[pos..].starts_with(ESCAPED_NEWLINE) {
            break;
        }
        let b: u8 = bytes[pos];
        if b.is_ascii_whitespace() || UNQUOTED_KV_STOP_BYTES.contains(&b) {
            break;
        }
        if let Some(ch) = input[pos..].chars().next() {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    pos
}

/// Scans a quoted value starting at `start` until a matching unescaped `quote` byte on the same line.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Byte offset immediately after the opening quote.
/// - `u8` - Closing quote byte (`b'"'` or `b'\''`).
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the closing quote, if found on the same line.
fn scan_until_quote(input: &str, start: usize, quote: u8) -> Option<usize> {
    let bytes: &[u8] = input.as_bytes();
    let mut pos: usize = start;
    while pos < bytes.len() {
        let b: u8 = bytes[pos];
        if b == b'\n' || b == b'\r' {
            return None;
        }
        if b == BYTE_BACKSLASH && pos + 1 < bytes.len() {
            pos += 2;
            continue;
        }
        if b == quote {
            return Some(pos);
        }
        if let Some(ch) = input[pos..].chars().next() {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    None
}

/// Scans an escaped JSON string value starting at `start` until the next `\"` on the same line.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Byte offset immediately after the opening `\"`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the closing `\"`, if found.
fn scan_until_escaped_quote(input: &str, start: usize) -> Option<usize> {
    let bytes: &[u8] = input.as_bytes();
    let mut pos: usize = start;
    while pos < bytes.len() {
        if bytes[pos] == b'\n' || bytes[pos] == b'\r' || input[pos..].starts_with(ESCAPED_NEWLINE) {
            return None;
        }
        if input[pos..].starts_with(ESCAPED_QUOTE) {
            return Some(pos);
        }
        if let Some(ch) = input[pos..].chars().next() {
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    None
}

/// Rewrites local OS user home directory paths (`/Users/<name>/...`, `/home/<name>/...`, `C:\Users\<name>\...`) to `~/...`.
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with OS user home directory prefixes anonymized to `~`.
pub(crate) fn redact_home_paths(input: &str, stats: &mut RedactionStats) -> String {
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if let Some((next_i, emit_slash)) = match_home_path_at(input, i) {
            out.push_str(REDACTED_HOME_PATH_PREFIX);
            if emit_slash {
                out.push('/');
            }
            let next_count: usize = stats.get_home_paths() + 1;
            let _: &mut RedactionStats = stats.set_home_paths(next_count);
            i = next_i;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Attempts to match a macOS, Linux, or Windows user home prefix at byte offset `start`.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Char-aligned byte offset to inspect.
///
/// # Returns
///
/// - `Option<(usize, bool)>` - `(next_byte_offset, emit_forward_slash)` when a home directory path matched.
fn match_home_path_at(input: &str, start: usize) -> Option<(usize, bool)> {
    let bytes: &[u8] = input.as_bytes();
    let rest: &str = &input[start..];
    if rest.starts_with(MACOS_USERS_PREFIX) && is_path_start_boundary(bytes, start) {
        let user_start: usize = start + MACOS_USERS_PREFIX.len();
        let user_end: usize = scan_username_segment_end(input, user_start);
        if user_end > user_start {
            return Some((user_end, false));
        }
    }
    if rest.starts_with(LINUX_HOME_PREFIX) && is_path_start_boundary(bytes, start) {
        let user_start: usize = start + LINUX_HOME_PREFIX.len();
        let user_end: usize = scan_username_segment_end(input, user_start);
        if user_end > user_start {
            return Some((user_end, false));
        }
    }
    if bytes[start].is_ascii_alphabetic() && is_path_start_boundary(bytes, start) {
        let after_drive: &str = &input[start + 1..];
        let win_prefix_len: Option<(usize, bool)> =
            if after_drive.starts_with(WINDOWS_USERS_ESCAPED) {
                Some((1 + WINDOWS_USERS_ESCAPED.len(), true))
            } else if after_drive.starts_with(WINDOWS_USERS_BACKSLASH) {
                Some((1 + WINDOWS_USERS_BACKSLASH.len(), false))
            } else if after_drive.starts_with(WINDOWS_USERS_SLASH) {
                Some((1 + WINDOWS_USERS_SLASH.len(), false))
            } else {
                None
            };
        if let Some((prefix_len, is_escaped)) = win_prefix_len {
            let user_start: usize = start + prefix_len;
            let user_end: usize = scan_username_segment_end(input, user_start);
            if user_end > user_start {
                if is_escaped && input[user_end..].starts_with(ESCAPED_BACKSLASH) {
                    return Some((user_end + ESCAPED_BACKSLASH.len(), true));
                }
                if !is_escaped && user_end < bytes.len() && bytes[user_end] == BYTE_BACKSLASH {
                    return Some((user_end + 1, true));
                }
                return Some((user_end, false));
            }
        }
    }
    None
}

/// Consumes a single OS username path segment starting at `start`.
///
/// # Arguments
///
/// - `&str` - Full input text.
/// - `usize` - Starting byte offset of the username segment.
///
/// # Returns
///
/// - `usize` - Exclusive byte offset immediately after the username segment.
fn scan_username_segment_end(input: &str, start: usize) -> usize {
    let mut pos: usize = start;
    while let Some(ch) = input[pos..].chars().next() {
        if ch.is_whitespace() || USERNAME_STOP_CHARS.contains(&ch) {
            break;
        }
        pos += ch.len_utf8();
    }
    pos
}

/// Redacts email addresses (`local@domain.tld`) with [`REDACTED_EMAIL_MARKER`].
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with matched email addresses redacted.
pub(crate) fn redact_emails(input: &str, stats: &mut RedactionStats) -> String {
    if !input.contains('@') {
        return input.to_string();
    }
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if is_email_start_boundary(bytes, i)
            && let Some(end_idx) = match_email_at(bytes, i)
        {
            out.push_str(REDACTED_EMAIL_MARKER);
            let next_count: usize = stats.get_emails() + 1;
            let _: &mut RedactionStats = stats.set_emails(next_count);
            i = end_idx;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Matches a valid email address starting at byte offset `start`.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset of the local part.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset if a valid email matched.
fn match_email_at(bytes: &[u8], start: usize) -> Option<usize> {
    let mut pos: usize = start;
    if pos >= bytes.len() || !bytes[pos].is_ascii_alphanumeric() {
        return None;
    }
    while pos < bytes.len() && is_email_local_byte(bytes[pos]) {
        pos += 1;
    }
    if pos == start || pos >= bytes.len() || bytes[pos] != BYTE_AT || bytes[pos - 1] == BYTE_DOT {
        return None;
    }
    let domain_start: usize = pos + 1;
    let mut dpos: usize = domain_start;
    while dpos < bytes.len() && is_email_domain_byte(bytes[dpos]) {
        dpos += 1;
    }
    while dpos > domain_start && bytes[dpos - 1] == BYTE_DOT {
        dpos -= 1;
    }
    if dpos <= domain_start {
        return None;
    }
    if dpos < bytes.len() && (bytes[dpos].is_ascii_alphanumeric() || bytes[dpos] == BYTE_UNDERSCORE)
    {
        return None;
    }
    let domain_slice: &[u8] = &bytes[domain_start..dpos];
    if !is_valid_email_domain(domain_slice) {
        return None;
    }
    Some(dpos)
}

/// Validates domain labels and an alphabetic top-level domain (`2..=24` ASCII letters).
///
/// # Arguments
///
/// - `&[u8]` - Candidate ASCII domain byte slice.
///
/// # Returns
///
/// - `bool` - `true` when the domain has at least two valid labels and an alphabetic TLD.
fn is_valid_email_domain(domain: &[u8]) -> bool {
    let mut label_count: usize = 0;
    let mut last_label: &[u8] = &[];
    for label in domain.split(|b: &u8| *b == BYTE_DOT) {
        if label.is_empty() || label[0] == BYTE_DASH || label[label.len() - 1] == BYTE_DASH {
            return false;
        }
        label_count += 1;
        last_label = label;
    }
    if label_count < 2 || last_label.len() < 2 || last_label.len() > 24 {
        return false;
    }
    last_label.iter().all(|b: &u8| b.is_ascii_alphabetic())
}

/// Redacts 18-digit China resident IDs and US Social Security Numbers (`ddd-dd-dddd`) with [`REDACTED_ID_MARKER`].
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with matched personal IDs redacted.
pub(crate) fn redact_personal_ids(input: &str, stats: &mut RedactionStats) -> String {
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if let Some(end_idx) = match_china_id_at(bytes, i).or_else(|| match_us_ssn_at(bytes, i)) {
            out.push_str(REDACTED_ID_MARKER);
            let next_count: usize = stats.get_personal_ids() + 1;
            let _: &mut RedactionStats = stats.set_personal_ids(next_count);
            i = end_idx;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Matches a China 18-digit resident identity number with valid birth date digits and clean token boundaries.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset to test.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset (`start + 18`) on match.
fn match_china_id_at(bytes: &[u8], start: usize) -> Option<usize> {
    if start + 18 > bytes.len() {
        return None;
    }
    if start > 0
        && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == BYTE_UNDERSCORE)
    {
        return None;
    }
    let end: usize = start + 18;
    if end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == BYTE_UNDERSCORE) {
        return None;
    }
    let slice: &[u8] = &bytes[start..end];
    if !(b'1'..=b'9').contains(&slice[0]) {
        return None;
    }
    if !slice[1..17].iter().all(|b: &u8| b.is_ascii_digit()) {
        return None;
    }
    let last: u8 = slice[17];
    if !(last.is_ascii_digit() || last == b'X' || last == b'x') {
        return None;
    }
    let year: u16 = parse_ascii_u16(&slice[6..10])?;
    let month: u16 = parse_ascii_u16(&slice[10..12])?;
    let day: u16 = parse_ascii_u16(&slice[12..14])?;
    if !(1900..=2099).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(end)
}

/// Matches a US Social Security Number (`ddd-dd-dddd`) while rejecting UUIDs, versions, and zeroed groups.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset to test.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset (`start + 11`) on match.
fn match_us_ssn_at(bytes: &[u8], start: usize) -> Option<usize> {
    if start + 11 > bytes.len() {
        return None;
    }
    if start > 0
        && (bytes[start - 1].is_ascii_alphanumeric()
            || SSN_FORBIDDEN_ADJ_BYTES.contains(&bytes[start - 1]))
    {
        return None;
    }
    let end: usize = start + 11;
    let blocked_after_dot: bool = end < bytes.len()
        && bytes[end] == BYTE_DOT
        && end + 1 < bytes.len()
        && bytes[end + 1].is_ascii_alphanumeric();
    if end < bytes.len()
        && (bytes[end].is_ascii_alphanumeric()
            || SSN_FORBIDDEN_ADJ_BYTES.contains(&bytes[end])
            || blocked_after_dot)
    {
        return None;
    }
    let s: &[u8] = &bytes[start..end];
    if s[3] != BYTE_DASH || s[6] != BYTE_DASH {
        return None;
    }
    let area_ok: bool = s[0..3].iter().all(|b: &u8| b.is_ascii_digit());
    let group_ok: bool = s[4..6].iter().all(|b: &u8| b.is_ascii_digit());
    let serial_ok: bool = s[7..11].iter().all(|b: &u8| b.is_ascii_digit());
    if !(area_ok && group_ok && serial_ok) {
        return None;
    }
    let area: u16 = parse_ascii_u16(&s[0..3])?;
    let group: u16 = parse_ascii_u16(&s[4..6])?;
    let serial: u16 = parse_ascii_u16(&s[7..11])?;
    if area == 0 || area == 666 || area >= 900 || group == 0 || serial == 0 {
        return None;
    }
    Some(end)
}

/// Redacts China mobile phone numbers (`1[3-9]\d{9}`) and international phone numbers (`+\d{1,3}[- ]?\d{7,14}`) with [`REDACTED_PHONE_MARKER`].
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with matched telephone numbers redacted.
pub(crate) fn redact_phone_numbers(input: &str, stats: &mut RedactionStats) -> String {
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if let Some(end_idx) =
            match_international_phone_at(bytes, i).or_else(|| match_china_mobile_at(bytes, i))
        {
            out.push_str(REDACTED_PHONE_MARKER);
            let next_count: usize = stats.get_phone_numbers() + 1;
            let _: &mut RedactionStats = stats.set_phone_numbers(next_count);
            i = end_idx;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Matches an international phone number (`+<cc>[- ]?<subscriber digits>`) starting at `start`.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset of `+`.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset on match.
fn match_international_phone_at(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes[start] != BYTE_PLUS {
        return None;
    }
    if start > 0
        && (bytes[start - 1].is_ascii_alphanumeric()
            || INTL_PHONE_PRECEDING_FORBIDDEN_BYTES.contains(&bytes[start - 1]))
    {
        return None;
    }
    let mut pos: usize = start + 1;
    let mut cc_digits: usize = 0;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() && cc_digits < 3 {
        pos += 1;
        cc_digits += 1;
    }
    if cc_digits == 0 {
        return None;
    }
    let has_cc_sep: bool = pos < bytes.len() && matches!(bytes[pos], b'-' | b' ');
    if has_cc_sep {
        pos += 1;
    }
    let mut sub_digits: usize = 0;
    let mut last_was_sep: bool = has_cc_sep;
    let mut last_digit_end: usize = pos;
    while pos < bytes.len() {
        let b: u8 = bytes[pos];
        if b.is_ascii_digit() {
            sub_digits += 1;
            pos += 1;
            last_digit_end = pos;
            last_was_sep = false;
            if cc_digits + sub_digits > 15 {
                return None;
            }
        } else if matches!(b, b'-' | b' ') && !last_was_sep && sub_digits > 0 {
            if pos + 1 < bytes.len() && bytes[pos + 1].is_ascii_digit() {
                pos += 1;
                last_was_sep = true;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    if !(7..=14).contains(&sub_digits) {
        return None;
    }
    if last_digit_end < bytes.len()
        && (bytes[last_digit_end].is_ascii_alphanumeric()
            || bytes[last_digit_end] == BYTE_UNDERSCORE)
    {
        return None;
    }
    Some(last_digit_end)
}

/// Matches a China 11-digit mobile phone number (`1[3-9]\d{9}`) starting at `start`.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset to inspect.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset (`start + 11`) on match.
fn match_china_mobile_at(bytes: &[u8], start: usize) -> Option<usize> {
    if start + 11 > bytes.len() {
        return None;
    }
    if start > 0
        && (bytes[start - 1].is_ascii_alphanumeric()
            || PHONE_PRECEDING_FORBIDDEN_BYTES.contains(&bytes[start - 1]))
    {
        return None;
    }
    let end: usize = start + 11;
    let blocked_after_dot: bool = end < bytes.len()
        && bytes[end] == BYTE_DOT
        && end + 1 < bytes.len()
        && bytes[end + 1].is_ascii_alphanumeric();
    if end < bytes.len()
        && (bytes[end].is_ascii_alphanumeric()
            || SSN_FORBIDDEN_ADJ_BYTES.contains(&bytes[end])
            || blocked_after_dot)
    {
        return None;
    }
    let s: &[u8] = &bytes[start..end];
    if s[0] != b'1' || !(b'3'..=b'9').contains(&s[1]) {
        return None;
    }
    if !s[2..11].iter().all(|b: &u8| b.is_ascii_digit()) {
        return None;
    }
    Some(end)
}

/// Redacts non-loopback IPv4 addresses (LAN and public) with [`REDACTED_IP_MARKER`] while preserving version strings (`v0.1.0`) and loopback (`127.0.0.1`).
///
/// # Arguments
///
/// - `&str` - Input text to scan.
/// - `&mut RedactionStats` - Mutable redaction counters.
///
/// # Returns
///
/// - `String` - Text with non-loopback IPv4 addresses redacted.
pub(crate) fn redact_ipv4_addresses(input: &str, stats: &mut RedactionStats) -> String {
    let bytes: &[u8] = input.as_bytes();
    let mut out: String = String::with_capacity(input.len());
    let mut i: usize = 0;
    while i < bytes.len() {
        if let Some(end_idx) = match_non_loopback_ipv4_at(bytes, i) {
            out.push_str(REDACTED_IP_MARKER);
            let next_count: usize = stats.get_ip_addresses() + 1;
            let _: &mut RedactionStats = stats.set_ip_addresses(next_count);
            i = end_idx;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Matches a valid non-loopback IPv4 address (`a.b.c.d`) starting at `start`, excluding loopback (`127.0.0.0/8`), unspecified (`0.0.0.0`), and version literals (`v1.2.3.4`).
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset to test.
///
/// # Returns
///
/// - `Option<usize>` - Exclusive end byte offset on match.
fn match_non_loopback_ipv4_at(bytes: &[u8], start: usize) -> Option<usize> {
    if !bytes[start].is_ascii_digit() {
        return None;
    }
    if start > 0
        && (bytes[start - 1].is_ascii_alphanumeric()
            || IPV4_PRECEDING_FORBIDDEN_BYTES.contains(&bytes[start - 1]))
    {
        return None;
    }
    let mut pos: usize = start;
    let mut octets: [u8; 4] = [0; 4];
    for (idx, slot) in octets.iter_mut().enumerate() {
        let (octet_val, next_pos): (u8, usize) = parse_ipv4_octet(bytes, pos)?;
        *slot = octet_val;
        pos = next_pos;
        if idx < 3 {
            if pos >= bytes.len() || bytes[pos] != BYTE_DOT {
                return None;
            }
            pos += 1;
        }
    }
    if pos < bytes.len()
        && (bytes[pos].is_ascii_alphanumeric()
            || (bytes[pos] == BYTE_DOT
                && pos + 1 < bytes.len()
                && bytes[pos + 1].is_ascii_alphanumeric()))
    {
        return None;
    }
    if octets[0] == 127 || (octets[0] == 0 && octets[1] == 0 && octets[2] == 0 && octets[3] == 0) {
        return None;
    }
    Some(pos)
}

/// Parses a single decimal IPv4 octet (`0..=255`) without leading zeros starting at `start`.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Starting byte offset of the octet.
///
/// # Returns
///
/// - `Option<(u8, usize)>` - Parsed octet value and next byte offset.
fn parse_ipv4_octet(bytes: &[u8], start: usize) -> Option<(u8, usize)> {
    let mut pos: usize = start;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() && pos - start < 3 {
        pos += 1;
    }
    let len: usize = pos - start;
    if len == 0 {
        return None;
    }
    if len > 1 && bytes[start] == b'0' {
        return None;
    }
    let val: u16 = parse_ascii_u16(&bytes[start..pos])?;
    if val > 255 {
        return None;
    }
    Some((val as u8, pos))
}

/// Parses an ASCII decimal digit slice into `u16`.
///
/// # Arguments
///
/// - `&[u8]` - Non-empty ASCII digit slice.
///
/// # Returns
///
/// - `Option<u16>` - Parsed integer value.
fn parse_ascii_u16(digits: &[u8]) -> Option<u16> {
    let mut acc: u16 = 0;
    for &b in digits.iter() {
        if !b.is_ascii_digit() {
            return None;
        }
        acc = acc.checked_mul(10)?.checked_add((b - b'0') as u16)?;
    }
    Some(acc)
}

/// Checks case-insensitive ASCII prefix matching without allocating.
///
/// # Arguments
///
/// - `&str` - Candidate string slice.
/// - `&str` - ASCII prefix to test.
///
/// # Returns
///
/// - `bool` - `true` when `haystack` begins with `prefix` ignoring ASCII case.
fn starts_with_ascii_ci(haystack: &str, prefix: &str) -> bool {
    haystack.len() >= prefix.len()
        && haystack.is_char_boundary(prefix.len())
        && haystack[..prefix.len()].eq_ignore_ascii_case(prefix)
}

/// Checks whether byte offset `idx` sits at a clean token start boundary.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Candidate token start offset.
///
/// # Returns
///
/// - `bool` - `true` when preceded by start-of-string or a non-identifier byte.
fn is_token_start_boundary(bytes: &[u8], idx: usize) -> bool {
    idx == 0 || (!bytes[idx - 1].is_ascii_alphanumeric() && bytes[idx - 1] != BYTE_UNDERSCORE)
}

/// Checks whether byte offset `idx` sits at a clean JWT start boundary.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Candidate JWT start offset.
///
/// # Returns
///
/// - `bool` - `true` when not preceded by a base64url character.
fn is_jwt_boundary_before(bytes: &[u8], idx: usize) -> bool {
    idx == 0
        || (!bytes[idx - 1].is_ascii_alphanumeric()
            && bytes[idx - 1] != BYTE_UNDERSCORE
            && bytes[idx - 1] != BYTE_DASH)
}

/// Checks whether byte offset `idx` sits at a clean key-value or auth scheme start boundary.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Candidate start offset.
///
/// # Returns
///
/// - `bool` - `true` when not preceded by an ASCII identifier or dash character.
fn is_kv_start_boundary(bytes: &[u8], idx: usize) -> bool {
    idx == 0
        || (!bytes[idx - 1].is_ascii_alphanumeric()
            && bytes[idx - 1] != BYTE_UNDERSCORE
            && bytes[idx - 1] != BYTE_DASH)
}

/// Checks whether byte offset `idx` sits at a clean key name end boundary.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Candidate end offset immediately after a key name.
///
/// # Returns
///
/// - `bool` - `true` when not followed by an ASCII identifier or dash character.
fn is_kv_end_boundary(bytes: &[u8], idx: usize) -> bool {
    idx >= bytes.len()
        || (!bytes[idx].is_ascii_alphanumeric()
            && bytes[idx] != BYTE_UNDERSCORE
            && bytes[idx] != BYTE_DASH)
}

/// Checks whether byte offset `idx` sits at a clean OS filesystem path start boundary.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Candidate path start offset.
///
/// # Returns
///
/// - `bool` - `true` when preceded by start-of-string or a non-alphanumeric byte.
fn is_path_start_boundary(bytes: &[u8], idx: usize) -> bool {
    idx == 0 || !bytes[idx - 1].is_ascii_alphanumeric()
}

/// Checks whether byte offset `idx` sits at a clean email local-part start boundary.
///
/// # Arguments
///
/// - `&[u8]` - Full input byte slice.
/// - `usize` - Candidate email start offset.
///
/// # Returns
///
/// - `bool` - `true` when not preceded by an email local-part or `@` byte.
fn is_email_start_boundary(bytes: &[u8], idx: usize) -> bool {
    idx == 0 || (!is_email_local_byte(bytes[idx - 1]) && bytes[idx - 1] != BYTE_AT)
}

/// Checks whether `b` is a valid ASCII email local-part character.
///
/// # Arguments
///
/// - `u8` - Byte to test.
///
/// # Returns
///
/// - `bool` - `true` for `[A-Za-z0-9._%+-]`.
fn is_email_local_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || EMAIL_LOCAL_EXTRA_BYTES.contains(&b)
}

/// Checks whether `b` is a valid ASCII email domain character.
///
/// # Arguments
///
/// - `u8` - Byte to test.
///
/// # Returns
///
/// - `bool` - `true` for `[A-Za-z0-9.-]`.
fn is_email_domain_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == BYTE_DOT || b == BYTE_DASH
}
