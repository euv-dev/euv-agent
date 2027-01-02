use super::*;

/// Appends a streaming text delta to `timeline`, coalescing adjacent `Text` segments.
///
/// # Arguments
///
/// - `&mut Vec<ChatTimelineSegment>` - Mutable live timeline segment list.
/// - `&str` - Incoming assistant Markdown text delta.
pub(crate) fn append_timeline_text_delta(timeline: &mut Vec<ChatTimelineSegment>, delta: &str) {
    if delta.is_empty() {
        return;
    }
    if let Some(ChatTimelineSegment::Text { markdown }) = timeline.last_mut() {
        markdown.push_str(delta);
    } else {
        timeline.push(ChatTimelineSegment::Text {
            markdown: delta.to_string(),
        });
    }
}

/// Appends a streaming reasoning delta to `timeline`, coalescing adjacent `Reasoning` segments.
///
/// # Arguments
///
/// - `&mut Vec<ChatTimelineSegment>` - Mutable live timeline segment list.
/// - `&str` - Incoming reasoning delta text.
pub(crate) fn append_timeline_reasoning_delta(
    timeline: &mut Vec<ChatTimelineSegment>,
    delta: &str,
) {
    if delta.is_empty() {
        return;
    }
    if let Some(ChatTimelineSegment::Reasoning { text }) = timeline.last_mut() {
        text.push_str(delta);
    } else {
        timeline.push(ChatTimelineSegment::Reasoning {
            text: delta.to_string(),
        });
    }
}

/// Formats a compact token usage label matching the GUI format (`↑P ↓C tok` or `~T tok`).
///
/// # Arguments
///
/// - `u64` - Prompt token count.
/// - `u64` - Completion token count.
/// - `&str` - Fallback assistant body used to approximate visible tokens when provider totals are zero.
///
/// # Returns
///
/// - `(String, u64)` - Tuple `(usage_label, total_tokens)`.
pub(crate) fn format_usage_badge(
    prompt_tok: u64,
    completion_tok: u64,
    body: &str,
) -> (String, u64) {
    let est_body: u64 = u64::try_from(body.chars().count().saturating_add(3) / 4).unwrap_or(0);
    if prompt_tok + completion_tok > 0 {
        let total: u64 = prompt_tok.saturating_add(completion_tok);
        (format!("↑{prompt_tok} ↓{completion_tok} tok"), total)
    } else if est_body > 0 {
        (format!("~{est_body} tok"), est_body)
    } else {
        (String::new(), 0)
    }
}
