use super::*;

/// Strips all delimited XML-like blocks delimited by `open_tag` and `close_tag` from `raw`.
///
/// # Arguments
///
/// - `&str` - Input text possibly containing internal XML blocks.
/// - `&str` - Exact opening tag string.
/// - `&str` - Exact closing tag string.
///
/// # Returns
///
/// - `String` - Text with all matching blocks removed.
pub(crate) fn strip_xml_blocks(raw: &str, open_tag: &str, close_tag: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut cursor: usize = 0;
    while let Some(rel_start) = raw[cursor..].find(open_tag) {
        let abs_start: usize = cursor + rel_start;
        out.push_str(&raw[cursor..abs_start]);
        let search_from: usize = abs_start + open_tag.len();
        if let Some(rel_end) = raw[search_from..].find(close_tag) {
            cursor = search_from + rel_end + close_tag.len();
        } else {
            cursor = raw.len();
            break;
        }
    }
    if cursor < raw.len() {
        out.push_str(&raw[cursor..]);
    }
    out
}

/// Removes bracketed directive spans beginning with `prefix` up through the closing `']'` from `line`.
///
/// # Arguments
///
/// - `&mut String` - Mutable line text to scrub in place.
/// - `&str` - Opening bracket prefix to locate.
pub(crate) fn strip_bracket_directives_in_line(line: &mut String, prefix: &str) {
    while let Some(pos) = line.find(prefix) {
        let tail: &str = &line[pos..];
        let end_pos: usize = tail
            .find(']')
            .map(|idx: usize| pos + idx + 1)
            .unwrap_or(line.len());
        line.replace_range(pos..end_pos, "");
    }
}

/// Compacts runs of three or more consecutive newlines down to at most two newlines and trims outer whitespace.
///
/// # Arguments
///
/// - `&str` - Joined text lines.
///
/// # Returns
///
/// - `String` - Normalized trimmed display text.
pub(crate) fn compact_blank_runs(raw: &str) -> String {
    let mut compact: String = String::with_capacity(raw.len());
    let mut blank_run: usize = 0;
    for ch in raw.chars() {
        if ch == '\n' {
            blank_run = blank_run.saturating_add(1);
            if blank_run <= 2 {
                compact.push(ch);
            }
        } else {
            blank_run = 0;
            compact.push(ch);
        }
    }
    compact.trim().to_string()
}

/// Returns `true` when `text` contains any line opening an internal `subagent` or `agent-spawn` code fence without allocating.
///
/// # Arguments
///
/// - `&str` - Candidate message text to inspect.
///
/// # Returns
///
/// - `bool` - `true` if an internal subagent dispatch fence is present.
pub(crate) fn has_internal_subagent_fence(text: &str) -> bool {
    if !text.contains(WIRE_FENCE_DELIM) {
        return false;
    }
    for line in text.lines() {
        let trimmed: &str = line.trim();
        let Some(after) = trimmed.strip_prefix(WIRE_FENCE_DELIM) else {
            continue;
        };
        let subagent_tail: &str = &WIRE_FENCE_SUBAGENT[WIRE_FENCE_DELIM.len()..];
        let spawn_tail: &str = &WIRE_FENCE_AGENT_SPAWN[WIRE_FENCE_DELIM.len()..];
        let matches_subagent: bool = after
            .get(..subagent_tail.len())
            .is_some_and(|pfx: &str| pfx.eq_ignore_ascii_case(subagent_tail));
        let matches_spawn: bool = after
            .get(..spawn_tail.len())
            .is_some_and(|pfx: &str| pfx.eq_ignore_ascii_case(spawn_tail));
        if matches_subagent || matches_spawn {
            return true;
        }
    }
    false
}

/// Returns `true` when `text` contains any internal wire XML block, directive prefix, internal subagent fence, or triple newline requiring full sanitization.
///
/// # Arguments
///
/// - `&str` - Candidate text already stripped of Swarm sentinel markers.
///
/// # Returns
///
/// - `bool` - `true` when full line-by-line wire notice stripping is required.
pub(crate) fn text_needs_wire_notice_sanitization(text: &str) -> bool {
    let has_xml: bool = text.contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
        || text.contains(WIRE_LIVE_VISION_HINT_OPEN)
        || text.contains(WIRE_SYSTEM_REMINDER_OPEN);
    if has_xml {
        return true;
    }
    let has_prefix: bool = text.contains(WIRE_REMOTE_PC_HEADER_PREFIX)
        || text.contains(WIRE_SWARM_AUTO_PREFIX)
        || text.contains(WIRE_GOAL_MODE_PREFIX)
        || text.contains(WIRE_GOAL_AUDIT_PREFIX)
        || text.contains(WIRE_LOOP_RUN_PREFIX)
        || text.contains(LIVE_SCREEN_SHARE_USER_HINT)
        || text.contains(LIVE_CAMERA_USER_HINT);
    if has_prefix || has_internal_subagent_fence(text) {
        return true;
    }
    text.as_bytes()
        .windows(3)
        .any(|win: &[u8]| win == b"\n\n\n")
}

/// Borrow-preserving wire notice and sentinel sanitizer returning `Cow::Borrowed` with zero heap allocations on clean text.
///
/// # Arguments
///
/// - `&'a str` - Raw user or assistant message content.
/// - `bool` - `true` when sanitizing an in-flight streaming buffer.
///
/// # Returns
///
/// - `Cow<'a, str>` - Borrowed clean slice or owned sanitized display Markdown.
pub(crate) fn strip_internal_wire_notices_cow<'a>(text: &'a str, streaming: bool) -> Cow<'a, str> {
    let no_sentinels: Cow<'a, str> = if streaming {
        SwarmBoardEngine::strip_sentinel_markers_streaming_cow(text)
    } else {
        SwarmBoardEngine::strip_sentinel_markers_cow(text)
    };
    if !text_needs_wire_notice_sanitization(no_sentinels.as_ref()) {
        if streaming {
            return no_sentinels;
        }
        return match no_sentinels {
            Cow::Borrowed(borrowed) => Cow::Borrowed(borrowed.trim()),
            Cow::Owned(owned) => {
                let trimmed: &str = owned.trim();
                if trimmed.len() == owned.len() {
                    Cow::Owned(owned)
                } else {
                    Cow::Owned(trimmed.to_string())
                }
            }
        };
    }
    Cow::Owned(strip_internal_wire_notices_impl(no_sentinels.as_ref()))
}

/// Strips internal wire notices, XML tags, bracketed directive headers, and internal subagent fences from `text`.
///
/// # Arguments
///
/// - `&str` - Raw user or assistant message content.
///
/// # Returns
///
/// - `String` - Display-safe Markdown text.
pub(crate) fn strip_internal_wire_notices_impl(text: &str) -> String {
    let no_sentinels: String = SwarmBoardEngine::strip_sentinel_markers(text);
    let no_avail: String = strip_xml_blocks(
        no_sentinels.as_str(),
        PROMPT_AVAILABILITY_NOTICE_OPEN,
        PROMPT_AVAILABILITY_NOTICE_CLOSE,
    );
    let no_vision: String = strip_xml_blocks(
        no_avail.as_str(),
        WIRE_LIVE_VISION_HINT_OPEN,
        WIRE_LIVE_VISION_HINT_CLOSE,
    );
    let no_rem: String = strip_xml_blocks(
        no_vision.as_str(),
        WIRE_SYSTEM_REMINDER_OPEN,
        WIRE_SYSTEM_REMINDER_CLOSE,
    );
    let line_prefixes: [&str; 6] = [
        LIVE_SCREEN_SHARE_USER_HINT,
        LIVE_CAMERA_USER_HINT,
        WIRE_SWARM_AUTO_PREFIX,
        WIRE_GOAL_MODE_PREFIX,
        WIRE_GOAL_AUDIT_PREFIX,
        WIRE_LOOP_RUN_PREFIX,
    ];
    let mut kept_lines: Vec<String> = Vec::new();
    let mut inside_internal_fence: bool = false;
    for line in no_rem.lines() {
        let trimmed: &str = line.trim();
        let trimmed_lower: String = trimmed.to_ascii_lowercase();
        if !inside_internal_fence {
            if trimmed_lower.starts_with(WIRE_FENCE_SUBAGENT)
                || trimmed_lower.starts_with(WIRE_FENCE_AGENT_SPAWN)
            {
                inside_internal_fence = true;
                continue;
            }
            if line_prefixes
                .iter()
                .any(|pfx: &&str| trimmed.starts_with(*pfx))
            {
                continue;
            }
            let mut cleaned: String = line.to_string();
            for pfx in line_prefixes.iter() {
                strip_bracket_directives_in_line(&mut cleaned, pfx);
            }
            strip_bracket_directives_in_line(&mut cleaned, WIRE_REMOTE_PC_HEADER_PREFIX);
            let cleaned_trim: &str = cleaned.trim();
            if cleaned_trim.is_empty() && !trimmed.is_empty() {
                continue;
            }
            if cleaned.starts_with(' ')
                && line.trim_start().starts_with(WIRE_REMOTE_PC_HEADER_PREFIX)
            {
                cleaned = cleaned.trim_start().to_string();
            }
            kept_lines.push(cleaned);
        } else if trimmed_lower == WIRE_FENCE_DELIM {
            inside_internal_fence = false;
        }
    }
    let joined: String = kept_lines.join("\n");
    compact_blank_runs(&joined)
}

/// Appends a [`ChatTimelineSegment::Call`] to `out` unless an identical `call_id` is already present.
///
/// # Arguments
///
/// - `&mut Vec<ChatTimelineSegment>` - Target timeline segment list.
/// - `&str` - Call record correlation identifier.
pub(crate) fn push_unique_timeline_call(out: &mut Vec<ChatTimelineSegment>, call_id: &str) {
    let trimmed: &str = call_id.trim();
    if trimmed.is_empty() {
        return;
    }
    let exists: bool = out.iter().any(|seg: &ChatTimelineSegment| {
        matches!(seg, ChatTimelineSegment::Call { call_id: existing } if existing.as_str() == trimmed)
    });
    if !exists {
        out.push(ChatTimelineSegment::Call {
            call_id: trimmed.to_string(),
        });
    }
}

/// Builds the outbound [`LlmChatMessage`] wire history from persisted messages, wire-only supplements, trailing attachments, and optional fallback prompt.
///
/// # Arguments
///
/// - `&[ConversationMessage]` - Stored thread messages.
/// - `&BTreeMap<String, Vec<String>>` - Wire-only supplements keyed by message ID.
/// - `&[LlmMediaAttachment]` - Trailing multimodal attachments to attach to the final user turn.
/// - `Option<&str>` - Optional fallback prompt appended when history is empty or ends on non-user.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Strictly alternating protocol history ready for LLM dispatch.
pub(crate) fn build_llm_history_impl(
    messages: &[ConversationMessage],
    wire_supplements: &BTreeMap<String, Vec<String>>,
    trailing_attachments: &[LlmMediaAttachment],
    fallback_prompt: Option<&str>,
) -> Vec<LlmChatMessage> {
    let mut llm_history: Vec<LlmChatMessage> = Vec::with_capacity(messages.len().saturating_add(1));
    for msg in messages.iter() {
        let trimmed: &str = msg.get_content().trim();
        let has_attachments: bool = !msg.get_attachments().is_empty();
        let msg_supplements: Option<&Vec<String>> = wire_supplements.get(msg.get_id().as_str());
        let has_supplements: bool =
            msg_supplements.is_some_and(|items: &Vec<String>| !items.is_empty());
        if trimmed.is_empty() && !has_attachments && !has_supplements {
            continue;
        }
        let next_pair: Option<(LlmMessageRole, String)> = match msg.get_role() {
            ConversationRole::User => {
                if trimmed.starts_with('/') {
                    None
                } else {
                    let mut base_content: String = if trimmed.is_empty() && has_attachments {
                        let names: String = msg
                            .get_attachments()
                            .iter()
                            .map(|a: &ConversationAttachment| a.get_name().as_str())
                            .collect::<Vec<&str>>()
                            .join(", ");
                        format!("[Attached files: {names}]")
                    } else {
                        msg.get_content().clone()
                    };
                    if let Some(supps) = msg_supplements {
                        for item in supps.iter() {
                            let clean_item: &str = item.trim();
                            if !clean_item.is_empty() && !base_content.contains(clean_item) {
                                if base_content.trim().is_empty() {
                                    base_content = clean_item.to_string();
                                } else {
                                    base_content = format!("{base_content}\n\n{clean_item}");
                                }
                            }
                        }
                    }
                    Some((LlmMessageRole::User, base_content))
                }
            }
            ConversationRole::Assistant => {
                let is_client_banner: bool = msg.get_author().as_str() == CHAT_AUTHOR_CLIENT
                    && !trimmed.contains(COMPACT_SUMMARY_MARKER);
                if is_client_banner {
                    None
                } else if llm_history.is_empty() {
                    Some((LlmMessageRole::User, msg.get_content().clone()))
                } else {
                    Some((LlmMessageRole::Assistant, msg.get_content().clone()))
                }
            }
            ConversationRole::System => None,
        };
        if let Some((role, content)) = next_pair {
            if let Some(last) = llm_history.last_mut()
                && last.get_role() == role
            {
                let merged: String = format!("{}\n\n{content}", last.get_content());
                let _: &mut LlmChatMessage = last.set_content(merged);
            } else {
                llm_history.push(LlmChatMessage::new(role, content));
            }
        }
    }
    if let Some(fallback) = fallback_prompt
        && !fallback.trim().is_empty()
        && (llm_history.is_empty()
            || llm_history
                .last()
                .is_some_and(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::User))
    {
        llm_history.push(LlmChatMessage::new(
            LlmMessageRole::User,
            fallback.to_string(),
        ));
    }
    if !trailing_attachments.is_empty() {
        if let Some(last_user) = llm_history
            .iter_mut()
            .rev()
            .find(|m: &&mut LlmChatMessage| m.get_role() == LlmMessageRole::User)
        {
            last_user
                .get_mut_attachments()
                .extend(trailing_attachments.iter().cloned());
        } else {
            let names: String = trailing_attachments
                .iter()
                .map(|a: &LlmMediaAttachment| a.get_filename().as_str())
                .collect::<Vec<&str>>()
                .join(", ");
            let mut user_msg: LlmChatMessage =
                LlmChatMessage::new(LlmMessageRole::User, format!("[Attached files: {names}]"));
            let _: &mut LlmChatMessage = user_msg.set_attachments(trailing_attachments.to_vec());
            llm_history.push(user_msg);
        }
    }
    ProviderStepResponse::ensure_complete_trailing_tool_results(&mut llm_history);
    llm_history
}
