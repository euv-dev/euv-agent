use super::*;

/// Estimates token count deterministically from UTF-8 character length using `HARNESS_CHARS_PER_TOKEN`.
///
/// # Arguments
///
/// - `&str` - Input UTF-8 text slice.
///
/// # Returns
///
/// - `u64` - Estimated token count (`0` for empty strings, at least `1` for non-empty strings).
#[must_use]
pub(crate) fn estimate_harness_tokens(text: &str) -> u64 {
    if text.is_empty() {
        return 0;
    }
    let chars: usize = if text.is_ascii() {
        text.len()
    } else {
        text.chars().count()
    };
    ((chars.saturating_add(HARNESS_CHARS_PER_TOKEN - 1)) / HARNESS_CHARS_PER_TOKEN).max(1) as u64
}

/// Estimates token footprint for a single borrowed [`LlmChatMessage`] without cloning.
///
/// # Arguments
///
/// - `&LlmChatMessage` - Single message to measure.
///
/// # Returns
///
/// - `u64` - Estimated token footprint across content, reasoning, and tool call JSON arguments.
#[must_use]
pub(crate) fn estimate_harness_message_tokens(msg: &LlmChatMessage) -> u64 {
    let mut total: u64 = 4;
    total = total.saturating_add(estimate_harness_tokens(msg.get_content()));
    total = total.saturating_add(estimate_harness_tokens(msg.get_reasoning_content()));
    for call in msg.get_tool_calls().iter() {
        total = total.saturating_add(estimate_harness_tokens(call.get_name()));
        total = total.saturating_add(estimate_harness_tokens(call.get_arguments_json()));
    }
    total
}

/// Estimates total token footprint across a slice of protocol [`LlmChatMessage`] turns.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Messages to measure.
///
/// # Returns
///
/// - `u64` - Sum of estimated tokens across content, reasoning, and tool call JSON arguments.
#[must_use]
pub(crate) fn estimate_harness_messages_tokens(messages: &[LlmChatMessage]) -> u64 {
    let mut total: u64 = 0;
    for msg in messages.iter() {
        total = total.saturating_add(estimate_harness_message_tokens(msg));
    }
    total
}

/// Estimates total token footprint directly across borrowed [`ProjectedSurfaceMessage`] entries without cloning [`LlmChatMessage`] payloads.
///
/// # Arguments
///
/// - `&[ProjectedSurfaceMessage]` - Projected surface messages to measure.
///
/// # Returns
///
/// - `u64` - Sum of estimated tokens across all projected messages.
#[must_use]
pub(crate) fn estimate_harness_surface_tokens(surface: &[ProjectedSurfaceMessage]) -> u64 {
    let mut total: u64 = 0;
    for item in surface.iter() {
        total = total.saturating_add(estimate_harness_message_tokens(item.get_message()));
    }
    total
}

/// Deterministically slices an oversized tool result by Unicode codepoints, preserving `head_chars` and `tail_chars` with `placeholder` in the middle.
///
/// # Arguments
///
/// - `&str` - Raw tool result text.
/// - `&ToolResultPrunerConfig` - Pruner threshold, head/tail codepoint counts, and middle placeholder.
///
/// # Returns
///
/// - `Option<String>` - Pruned string when `raw` exceeded `threshold_chars` and shrank strictly, or `None` when untouched.
#[must_use]
pub(crate) fn prune_tool_result_middle(raw: &str, cfg: &ToolResultPrunerConfig) -> Option<String> {
    let total_chars: usize = raw.chars().count();
    if total_chars <= cfg.get_threshold_chars() {
        return None;
    }
    let head_keep: usize = cfg.get_head_chars();
    let tail_keep: usize = cfg.get_tail_chars();
    let placeholder_chars: usize = cfg.get_placeholder().chars().count();
    if head_keep
        .saturating_add(tail_keep)
        .saturating_add(placeholder_chars)
        >= total_chars
    {
        return None;
    }
    let head_end: usize = raw
        .char_indices()
        .nth(head_keep)
        .map(|(byte_idx, _): (usize, char)| byte_idx)
        .unwrap_or(raw.len());
    let tail_start_char: usize = total_chars.saturating_sub(tail_keep);
    let tail_start: usize = raw
        .char_indices()
        .nth(tail_start_char)
        .map(|(byte_idx, _): (usize, char)| byte_idx)
        .unwrap_or(raw.len());
    if head_end >= tail_start {
        return None;
    }
    let mut out: String =
        String::with_capacity(head_end + cfg.get_placeholder().len() + (raw.len() - tail_start));
    out.push_str(&raw[..head_end]);
    out.push_str(cfg.get_placeholder());
    out.push_str(&raw[tail_start..]);
    Some(out)
}

/// Formats an append-only `<system-reminder>` block wrapping `body`.
///
/// # Arguments
///
/// - `&str` - Reminder text payload.
///
/// # Returns
///
/// - `String` - Text wrapped in `<system-reminder>...</system-reminder>` tags.
#[must_use]
pub(crate) fn wrap_system_reminder(body: &str) -> String {
    let trimmed: &str = body.trim();
    if trimmed.starts_with(HARNESS_SYSTEM_REMINDER_OPEN)
        && trimmed.ends_with(HARNESS_SYSTEM_REMINDER_CLOSE)
    {
        return trimmed.to_string();
    }
    format!("{HARNESS_SYSTEM_REMINDER_OPEN}\n{trimmed}\n{HARNESS_SYSTEM_REMINDER_CLOSE}")
}

/// Validates that `candidate` is wrapped in `<compacted-summary>...</compacted-summary>` and contains every mandatory section of the 8-section DSH template in order.
///
/// # Arguments
///
/// - `&str` - Raw compaction summary returned by an LLM or fallback generator.
///
/// # Returns
///
/// - `Result<String, String>` - Trimmed canonical `<compacted-summary>` block or validation failure diagnostic.
pub(crate) fn validate_compacted_summary(candidate: &str) -> Result<String, String> {
    let trimmed: &str = candidate.trim();
    let Some(open_pos) = trimmed.find(HARNESS_COMPACTED_SUMMARY_OPEN) else {
        return Err("missing <compacted-summary> opening tag".to_string());
    };
    let Some(close_pos) = trimmed.rfind(HARNESS_COMPACTED_SUMMARY_CLOSE) else {
        return Err("missing </compacted-summary> closing tag".to_string());
    };
    if close_pos <= open_pos {
        return Err("malformed <compacted-summary> tag ordering".to_string());
    }
    let end_idx: usize = close_pos + HARNESS_COMPACTED_SUMMARY_CLOSE.len();
    let block: &str = &trimmed[open_pos..end_idx];
    let mut cursor: usize = 0;
    for heading in HARNESS_COMPACT_REQUIRED_SECTIONS.iter() {
        let Some(rel_pos) = block[cursor..].find(heading) else {
            return Err(format!("missing required compaction section `{heading}`"));
        };
        cursor += rel_pos + heading.len();
    }
    Ok(block.to_string())
}

/// Validates a full-list replacement [`HarnessTodoItem`] batch against [`TodoWriteConfig`].
///
/// # Arguments
///
/// - `&[HarnessTodoItem]` - Proposed replacement checklist items.
/// - `TodoWriteConfig` - Active concurrency policy (`allow_parallel_in_progress`).
///
/// # Returns
///
/// - `Result<(), String>` - Unit when valid or crisp validation error string.
pub(crate) fn validate_todo_write_items(
    items: &[HarnessTodoItem],
    cfg: TodoWriteConfig,
) -> Result<(), String> {
    let mut active_count: usize = 0;
    for item in items.iter() {
        if item.get_content().trim().is_empty() {
            return Err(HARNESS_ERR_EMPTY_TODO_CONTENT.to_string());
        }
        if item.get_status() == HarnessTodoStatus::InProgress {
            active_count += 1;
        }
    }
    if !cfg.get_allow_parallel_in_progress() && active_count > 1 {
        return Err(HARNESS_ERR_PARALLEL_TODO_FORBIDDEN.to_string());
    }
    Ok(())
}

/// Parses a wire status string (`pending`, `in_progress`, `completed`) into [`HarnessTodoStatus`].
///
/// # Arguments
///
/// - `&str` - Raw status string from tool JSON.
///
/// # Returns
///
/// - `Option<HarnessTodoStatus>` - Parsed status variant or `None` when invalid.
#[must_use]
pub(crate) fn parse_harness_todo_status(raw: &str) -> Option<HarnessTodoStatus> {
    match raw.trim().to_ascii_lowercase().as_str() {
        HARNESS_TODO_STATUS_PENDING => Some(HarnessTodoStatus::Pending),
        HARNESS_TODO_STATUS_IN_PROGRESS => Some(HarnessTodoStatus::InProgress),
        HARNESS_TODO_STATUS_COMPLETED => Some(HarnessTodoStatus::Completed),
        _ => None,
    }
}

/// Formats a concise pyramid-structured user brief capped at `max_chars` UTF-8 codepoints (headline + first paragraph first).
///
/// # Arguments
///
/// - `&str` - Concise conclusion headline.
/// - `&str` - Full worker or coordinator report body.
/// - `usize` - Maximum UTF-8 character budget (`0` falls back to [`HARNESS_PYRAMID_MAX_CHARS`]).
///
/// # Returns
///
/// - `String` - Scannable pyramid brief never exceeding `max_chars`.
#[must_use]
pub(crate) fn format_pyramid_brief(headline: &str, body: &str, max_chars: usize) -> String {
    let cap: usize = if max_chars == 0 {
        HARNESS_PYRAMID_MAX_CHARS
    } else {
        max_chars
    };
    let clean_head: &str = headline.trim();
    let first_para: &str = body
        .split("\n\n")
        .map(str::trim)
        .find(|seg: &&str| !seg.is_empty())
        .unwrap_or("");
    let combined: String = if clean_head.is_empty() {
        first_para.to_string()
    } else if first_para.is_empty() {
        clean_head.to_string()
    } else {
        format!("{clean_head}\n\n{first_para}")
    };
    let char_len: usize = combined.chars().count();
    let has_more_paragraphs: bool = body
        .split("\n\n")
        .map(str::trim)
        .filter(|seg: &&str| !seg.is_empty())
        .count()
        > 1;
    if char_len <= cap && !has_more_paragraphs {
        return combined;
    }
    let suffix: &str = "...";
    let keep: usize = cap.saturating_sub(suffix.len());
    let truncated: String = combined.chars().take(keep).collect();
    format!("{}{suffix}", truncated.trim_end())
}

/// Extracts distinct lowercase search terms (`>= 3` chars, excluding common stopwords) from `query`.
///
/// # Arguments
///
/// - `&str` - Free-form query text.
///
/// # Returns
///
/// - `Vec<String>` - Ordered distinct query terms for zero-token archive scanning.
#[must_use]
pub(crate) fn extract_archive_query_terms(query: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for raw in query.split(|ch: char| !ch.is_alphanumeric() && ch != '_' && ch != '-') {
        let lower: String = raw.trim().to_ascii_lowercase();
        let len: usize = lower.chars().count();
        if len < 3 {
            continue;
        }
        let is_stop: bool = matches!(
            lower.as_str(),
            "the"
                | "and"
                | "for"
                | "with"
                | "that"
                | "this"
                | "from"
                | "into"
                | "about"
                | "what"
                | "when"
                | "where"
                | "have"
                | "will"
        );
        if !is_stop && seen.insert(lower.clone()) {
            terms.push(lower);
        }
    }
    terms
}

/// Extracts `(role_label, verbatim_text)` from a raw conversational [`SessionEventKind`].
///
/// # Arguments
///
/// - `&SessionEventKind` - Event payload reference.
///
/// # Returns
///
/// - `Option<(&'static str, &str)>` - Role tag and verbatim content for searchable conversational events.
#[must_use]
pub(crate) fn extract_verbatim_event_text(kind: &SessionEventKind) -> Option<(&'static str, &str)> {
    match kind {
        SessionEventKind::UserMessage { content } => Some(("user", content.as_str())),
        SessionEventKind::AssistantMessage { content, .. } => Some(("assistant", content.as_str())),
        SessionEventKind::SubagentReport { summary, .. } => Some(("subagent", summary.as_str())),
        _ => None,
    }
}

/// Trims `text` cleanly to at most `max_chars` Unicode scalar values.
///
/// # Arguments
///
/// - `&str` - Source text slice.
/// - `usize` - Maximum scalar count.
///
/// # Returns
///
/// - `String` - Bounded text string.
#[must_use]
pub(crate) fn clip_chars(text: &str, max_chars: usize) -> String {
    let trimmed: &str = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let keep: usize = max_chars.saturating_sub(3);
    let head: String = trimmed.chars().take(keep).collect();
    format!("{}...", head.trim_end())
}
