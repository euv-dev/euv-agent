use super::*;

/// Formats the current local wall-clock timestamp for inline Swarm board posts.
///
/// # Returns
///
/// - `String` - Formatted `HH:MM:SS` timestamp string.
#[must_use]
pub(crate) fn format_chat_mode_timestamp() -> String {
    format_runtime_local_timestamp(CHAT_MODE_BOARD_TS_FMT)
}

/// Trims the retained inline Swarm board post history when it exceeds [`SWARM_MAX_BOARD_MESSAGES`].
///
/// # Arguments
///
/// - `&mut Vec<SwarmBoardPost>` - Mutable chronological board post buffer.
pub(crate) fn trim_swarm_board_messages(messages: &mut Vec<SwarmBoardPost>) {
    if messages.len() > SWARM_MAX_BOARD_MESSAGES {
        let excess: usize = messages.len().saturating_sub(SWARM_MAX_BOARD_MESSAGES);
        drop(messages.drain(0..excess));
    }
}

/// Parses a compact duration token (`<n>s`, `<n>m`, `<n>h`) into clamped seconds for `/loop`.
///
/// # Arguments
///
/// - `&str` - Single whitespace-delimited token to inspect.
///
/// # Returns
///
/// - `Option<u64>` - Parsed duration in seconds within `MIN_LOOP_INTERVAL_SECS..=MAX_LOOP_INTERVAL_SECS`.
#[must_use]
fn parse_loop_duration_secs(token: &str) -> Option<u64> {
    let lower: String = token.trim().to_ascii_lowercase();
    let (digits, multiplier): (&str, u64) = if let Some(d) = lower.strip_suffix('s') {
        (d, 1)
    } else if let Some(d) = lower.strip_suffix('m') {
        (d, 60)
    } else {
        let d = lower.strip_suffix('h')?;
        (d, 3_600)
    };
    if digits.is_empty() || !digits.chars().all(|ch: char| ch.is_ascii_digit()) {
        return None;
    }
    let base: u64 = digits.parse::<u64>().ok()?;
    if base == 0 {
        return None;
    }
    let total: u64 = base
        .saturating_mul(multiplier)
        .clamp(MIN_LOOP_INTERVAL_SECS, MAX_LOOP_INTERVAL_SECS);
    Some(total)
}

/// Parses a compact run-count token (`<n>x`) into a bounded `u32` iteration cap.
///
/// # Arguments
///
/// - `&str` - Single whitespace-delimited token to inspect.
///
/// # Returns
///
/// - `Option<u32>` - Parsed positive iteration count.
#[must_use]
fn parse_iteration_count_token(token: &str) -> Option<u32> {
    let lower: String = token.trim().to_ascii_lowercase();
    let digits: &str = lower.strip_suffix('x')?;
    if digits.is_empty() || !digits.chars().all(|ch: char| ch.is_ascii_digit()) {
        return None;
    }
    let count: u32 = digits.parse::<u32>().ok()?;
    if count == 0 {
        return None;
    }
    Some(count.clamp(1, MAX_GOAL_ITERATIONS_CAP))
}

/// Splits the first whitespace-delimited token from `text`, preserving the exact remainder string.
///
/// # Arguments
///
/// - `&str` - Trimmed input slice.
///
/// # Returns
///
/// - `(&str, &str)` - Tuple of `(head_token, trimmed_remainder)`.
#[must_use]
fn split_head_and_rest(text: &str) -> (&str, &str) {
    let trimmed: &str = text.trim();
    match trimmed.find(char::is_whitespace) {
        Some(idx) => {
            let head: &str = &trimmed[..idx];
            let rest: &str = trimmed[idx..].trim_start();
            (head, rest)
        }
        None => (trimmed, ""),
    }
}

/// Parses `/swarm`, `/goal`, `/loop`, and `/plan` slash commands typed inside Chat.
///
/// # Arguments
///
/// - `&str` - Raw user input line from the Chat composer.
///
/// # Returns
///
/// - `Option<ParsedChatModeCommand>` - Parsed chat mode command, or `None` for non-mode messages.
#[must_use]
pub(crate) fn parse_chat_mode_command(input: &str) -> Option<ParsedChatModeCommand> {
    let trimmed: &str = input.trim();
    if !trimmed.starts_with('/') {
        return None;
    }
    let (head, rest): (&str, &str) = split_head_and_rest(trimmed);
    let cmd_lower: String = head.to_ascii_lowercase();
    match cmd_lower.as_str() {
        CHAT_MODE_CMD_SWARM => parse_swarm_subcommand(rest),
        CHAT_MODE_CMD_GOAL => parse_goal_subcommand(rest),
        CHAT_MODE_CMD_LOOP => parse_loop_subcommand(rest),
        CHAT_MODE_CMD_PLAN => parse_plan_subcommand(rest),
        _ => None,
    }
}

/// Parses the argument tail of a `/swarm` slash command.
///
/// # Arguments
///
/// - `&str` - Trimmed arguments following `/swarm`.
///
/// # Returns
///
/// - `Option<ParsedChatModeCommand>` - Parsed Swarm subcommand or start objective.
#[must_use]
fn parse_swarm_subcommand(rest: &str) -> Option<ParsedChatModeCommand> {
    if rest.is_empty() {
        return Some(ParsedChatModeCommand::SwarmStatus);
    }
    let (sub, tail): (&str, &str) = split_head_and_rest(rest);
    let sub_lower: String = sub.to_ascii_lowercase();
    match sub_lower.as_str() {
        SUBCMD_STATUS => Some(ParsedChatModeCommand::SwarmStatus),
        SUBCMD_BOARD => Some(ParsedChatModeCommand::SwarmBoardToggle),
        SUBCMD_STOP | SUBCMD_CANCEL | SUBCMD_OFF => Some(ParsedChatModeCommand::SwarmStop),
        SUBCMD_TITLE => {
            if tail.is_empty() {
                Some(ParsedChatModeCommand::SwarmStatus)
            } else {
                Some(ParsedChatModeCommand::SwarmTitle(tail.to_string()))
            }
        }
        _ => Some(ParsedChatModeCommand::SwarmStart(rest.to_string())),
    }
}

/// Parses the argument tail of a `/goal` slash command.
///
/// # Arguments
///
/// - `&str` - Trimmed arguments following `/goal`.
///
/// # Returns
///
/// - `Option<ParsedChatModeCommand>` - Parsed Goal subcommand or start objective.
#[must_use]
fn parse_goal_subcommand(rest: &str) -> Option<ParsedChatModeCommand> {
    if rest.is_empty() {
        return Some(ParsedChatModeCommand::GoalStatus);
    }
    let (sub, tail): (&str, &str) = split_head_and_rest(rest);
    let sub_lower: String = sub.to_ascii_lowercase();
    match sub_lower.as_str() {
        SUBCMD_STATUS => Some(ParsedChatModeCommand::GoalStatus),
        SUBCMD_CANCEL | SUBCMD_STOP | SUBCMD_OFF => Some(ParsedChatModeCommand::GoalCancel),
        FLAG_GOAL_MAX => {
            let (max_tok, obj_tail): (&str, &str) = split_head_and_rest(tail);
            if let Ok(parsed_max) = max_tok.parse::<u32>()
                && parsed_max > 0
                && !obj_tail.is_empty()
            {
                return Some(ParsedChatModeCommand::GoalStart {
                    objective: obj_tail.to_string(),
                    max_iterations: parsed_max.clamp(1, MAX_GOAL_ITERATIONS_CAP),
                });
            }
            Some(ParsedChatModeCommand::GoalStatus)
        }
        _ => {
            if let Some(count_cap) = parse_iteration_count_token(sub)
                && !tail.is_empty()
            {
                return Some(ParsedChatModeCommand::GoalStart {
                    objective: tail.to_string(),
                    max_iterations: count_cap,
                });
            }
            Some(ParsedChatModeCommand::GoalStart {
                objective: rest.to_string(),
                max_iterations: DEFAULT_GOAL_MAX_ITERATIONS,
            })
        }
    }
}

/// Parses the argument tail of a `/loop` slash command (`30s`, `5m`, `1h`, `5x`, combinations, `status`, `stop`).
///
/// # Arguments
///
/// - `&str` - Trimmed arguments following `/loop`.
///
/// # Returns
///
/// - `Option<ParsedChatModeCommand>` - Parsed Loop subcommand or schedule specification.
#[must_use]
fn parse_loop_subcommand(rest: &str) -> Option<ParsedChatModeCommand> {
    if rest.is_empty() {
        return Some(ParsedChatModeCommand::LoopStatus);
    }
    let (sub, _tail): (&str, &str) = split_head_and_rest(rest);
    let sub_lower: String = sub.to_ascii_lowercase();
    match sub_lower.as_str() {
        SUBCMD_STATUS => return Some(ParsedChatModeCommand::LoopStatus),
        SUBCMD_STOP | SUBCMD_CANCEL | SUBCMD_OFF => return Some(ParsedChatModeCommand::LoopStop),
        _ => {}
    }
    let mut interval_secs: u64 = DEFAULT_LOOP_INTERVAL_SECS;
    let mut max_iterations: u32 = DEFAULT_LOOP_MAX_ITERATIONS;
    let mut cursor: &str = rest;
    let mut saw_interval: bool = false;
    let mut saw_count: bool = false;
    while !cursor.is_empty() {
        let (tok, next_rest): (&str, &str) = split_head_and_rest(cursor);
        if !saw_interval
            && !next_rest.is_empty()
            && let Some(secs) = parse_loop_duration_secs(tok)
        {
            interval_secs = secs;
            saw_interval = true;
            cursor = next_rest;
            continue;
        }
        if !saw_count
            && !next_rest.is_empty()
            && let Some(count) = parse_iteration_count_token(tok)
        {
            max_iterations = count;
            saw_count = true;
            cursor = next_rest;
            continue;
        }
        break;
    }
    let prompt_text: &str = cursor.trim();
    if prompt_text.is_empty() {
        return Some(ParsedChatModeCommand::LoopStatus);
    }
    Some(ParsedChatModeCommand::LoopStart {
        prompt: prompt_text.to_string(),
        interval_secs,
        max_iterations,
    })
}

/// Parses the argument tail of a `/plan` slash command.
///
/// # Arguments
///
/// - `&str` - Trimmed arguments following `/plan`.
///
/// # Returns
///
/// - `Option<ParsedChatModeCommand>` - Parsed Plan activation or exit command.
#[must_use]
fn parse_plan_subcommand(rest: &str) -> Option<ParsedChatModeCommand> {
    if rest.is_empty() {
        return Some(ParsedChatModeCommand::PlanStart(String::new()));
    }
    let (sub, _tail): (&str, &str) = split_head_and_rest(rest);
    let sub_lower: String = sub.to_ascii_lowercase();
    match sub_lower.as_str() {
        SUBCMD_OFF | SUBCMD_EXIT | SUBCMD_STOP | SUBCMD_CANCEL => {
            Some(ParsedChatModeCommand::PlanExit)
        }
        _ => Some(ParsedChatModeCommand::PlanStart(rest.to_string())),
    }
}

/// Strips Markdown fenced code blocks and inline backtick code spans from `text` so quoted sentinel documentation never triggers false completion or cancellation decisions.
///
/// # Arguments
///
/// - `&str` - Raw assistant response Markdown text.
///
/// # Returns
///
/// - `String` - Prose-only text outside code fences and inline code spans.
#[must_use]
pub(crate) fn strip_markdown_code_for_sentinel_scan(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    let mut in_fence: bool = false;
    let mut fence_is_tilde: bool = false;
    for line in text.lines() {
        let trimmed: &str = line.trim_start();
        if !in_fence {
            if trimmed.starts_with(SENTINEL_FENCE_BACKTICK) {
                in_fence = true;
                fence_is_tilde = false;
                continue;
            }
            if trimmed.starts_with(SENTINEL_FENCE_TILDE) {
                in_fence = true;
                fence_is_tilde = true;
                continue;
            }
        } else {
            let closes: bool = if fence_is_tilde {
                trimmed.starts_with(SENTINEL_FENCE_TILDE)
            } else {
                trimmed.starts_with(SENTINEL_FENCE_BACKTICK)
            };
            if closes {
                in_fence = false;
            }
            continue;
        }
        let mut in_inline: bool = false;
        for ch in line.chars() {
            if ch == '`' {
                in_inline = !in_inline;
                continue;
            }
            if !in_inline {
                out.push(ch);
            }
        }
        out.push('\n');
    }
    out
}

/// Resolves whether assistant prose outside code spans concludes with a completion (`Some(true)`) or cancellation (`Some(false)`) sentinel, preferring the latest emitted sentinel when both appear.
///
/// # Arguments
///
/// - `&str` - Raw assistant response text.
/// - `&[&str]` - Completion sentinel markers to detect.
/// - `&[&str]` - Cancellation sentinel markers to detect.
///
/// # Returns
///
/// - `Option<bool>` - `Some(true)` for completion, `Some(false)` for cancellation, or `None` when neither sentinel appears outside code spans.
#[must_use]
pub(crate) fn resolve_sentinel_decision(
    text: &str,
    complete_markers: &[&str],
    cancel_markers: &[&str],
) -> Option<bool> {
    let prose: String = strip_markdown_code_for_sentinel_scan(text);
    let last_complete: Option<usize> = complete_markers
        .iter()
        .filter_map(|marker: &&str| prose.rfind(marker))
        .max();
    let last_cancel: Option<usize> = cancel_markers
        .iter()
        .filter_map(|marker: &&str| prose.rfind(marker))
        .max();
    match (last_complete, last_cancel) {
        (Some(comp_idx), Some(cancel_idx)) => Some(comp_idx >= cancel_idx),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        (None, None) => None,
    }
}

/// Strips internal control sentinel markers from accumulated prose text and appends it to `out`.
///
/// # Arguments
///
/// - `&mut String` - Accumulated prose segment buffer to drain and sanitize.
/// - `&mut String` - Destination line output buffer.
/// - `&mut bool` - Flag set to `true` when any sentinel marker is removed.
fn flush_sentinel_prose(buf: &mut String, out: &mut String, hit: &mut bool) {
    if buf.is_empty() {
        return;
    }
    let mut cleaned: String = take(buf);
    for marker in CHAT_MODE_SENTINEL_MARKERS.iter() {
        if cleaned.contains(marker) {
            cleaned = cleaned.replace(marker, "");
            *hit = true;
        }
    }
    out.push_str(&cleaned);
}

/// Strips complete internal Swarm/Goal sentinel HTML comments outside fenced and inline Markdown code spans, borrowing `text` with zero allocation when no sentinel is present.
///
/// # Arguments
///
/// - `&'a str` - Raw assistant Markdown text.
///
/// # Returns
///
/// - `Cow<'a, str>` - Borrowed `text` when untouched, or owned cleaned string.
#[must_use]
pub(crate) fn strip_chat_mode_sentinel_markers_cow<'a>(text: &'a str) -> Cow<'a, str> {
    let mut contains_any: bool = false;
    for marker in CHAT_MODE_SENTINEL_MARKERS.iter() {
        if text.contains(marker) {
            contains_any = true;
            break;
        }
    }
    if !contains_any {
        return Cow::Borrowed(text);
    }
    let had_trailing_newline: bool = text.ends_with('\n');
    let mut kept_lines: Vec<String> = Vec::new();
    let mut in_fence: bool = false;
    let mut fence_is_tilde: bool = false;
    let mut stripped_any: bool = false;
    for raw_line in text.split('\n') {
        let trimmed: &str = raw_line.trim_start();
        if !in_fence {
            if trimmed.starts_with(SENTINEL_FENCE_BACKTICK) {
                in_fence = true;
                fence_is_tilde = false;
                kept_lines.push(raw_line.to_string());
                continue;
            }
            if trimmed.starts_with(SENTINEL_FENCE_TILDE) {
                in_fence = true;
                fence_is_tilde = true;
                kept_lines.push(raw_line.to_string());
                continue;
            }
        } else {
            let closes: bool = if fence_is_tilde {
                trimmed.starts_with(SENTINEL_FENCE_TILDE)
            } else {
                trimmed.starts_with(SENTINEL_FENCE_BACKTICK)
            };
            if closes {
                in_fence = false;
            }
            kept_lines.push(raw_line.to_string());
            continue;
        }
        let mut line_out: String = String::with_capacity(raw_line.len());
        let mut seg_buf: String = String::new();
        let mut in_inline: bool = false;
        let mut line_stripped: bool = false;
        for ch in raw_line.chars() {
            if ch == '`' {
                if !in_inline {
                    flush_sentinel_prose(&mut seg_buf, &mut line_out, &mut line_stripped);
                    in_inline = true;
                    line_out.push('`');
                } else {
                    in_inline = false;
                    line_out.push('`');
                }
            } else if in_inline {
                line_out.push(ch);
            } else {
                seg_buf.push(ch);
            }
        }
        flush_sentinel_prose(&mut seg_buf, &mut line_out, &mut line_stripped);
        if line_stripped {
            stripped_any = true;
            if line_out.trim().is_empty() {
                continue;
            }
            kept_lines.push(line_out.trim_end().to_string());
        } else {
            kept_lines.push(line_out);
        }
    }
    if !stripped_any {
        return Cow::Borrowed(text);
    }
    let mut joined: String = kept_lines.join("\n");
    while joined.ends_with('\n') {
        let _: Option<char> = joined.pop();
    }
    joined = joined.trim_end().to_string();
    if !stripped_any && had_trailing_newline && !joined.ends_with('\n') {
        joined.push('\n');
    }
    Cow::Owned(joined)
}

/// Strips complete internal Swarm/Goal sentinel HTML comments outside fenced and inline Markdown code spans.
///
/// # Arguments
///
/// - `&str` - Raw assistant Markdown text.
///
/// # Returns
///
/// - `String` - Clean user-facing Markdown text.
#[must_use]
pub(crate) fn strip_chat_mode_sentinel_markers(text: &str) -> String {
    strip_chat_mode_sentinel_markers_cow(text).into_owned()
}

/// Zero-copy streaming variant of `strip_chat_mode_sentinel_markers_cow` that checks only the trailing sentinel window first and skips full fence/code scanning when no partial sentinel prefix is present.
///
/// # Arguments
///
/// - `&'a str` - Live streaming assistant Markdown text.
///
/// # Returns
///
/// - `Cow<'a, str>` - Borrowed or cleaned streaming display text without complete or half-streamed control sentinels.
#[must_use]
pub(crate) fn strip_chat_mode_sentinel_markers_streaming_cow<'a>(text: &'a str) -> Cow<'a, str> {
    let cleaned_cow: Cow<'a, str> = strip_chat_mode_sentinel_markers_cow(text);
    let max_prefix_len: usize = CHAT_MODE_SENTINEL_MARKERS
        .iter()
        .map(|m: &&str| m.len().saturating_sub(1))
        .max()
        .unwrap_or(0);
    let trimmed_end: &str = cleaned_cow.trim_end_matches([' ', '\t']);
    let mut scan_start: usize = trimmed_end.len().saturating_sub(max_prefix_len);
    while scan_start < trimmed_end.len() && !trimmed_end.is_char_boundary(scan_start) {
        scan_start += 1;
    }
    let tail_window: &str = &trimmed_end[scan_start..];
    if !tail_window.as_bytes().contains(&b'<') {
        return cleaned_cow;
    }
    let mut cut_at: Option<usize> = None;
    for (rel_idx, ch) in tail_window.char_indices() {
        if ch != '<' {
            continue;
        }
        let pos: usize = scan_start + rel_idx;
        let tail: &str = &trimmed_end[pos..];
        if CHAT_MODE_SENTINEL_MARKERS
            .iter()
            .any(|marker: &&str| marker.starts_with(tail) && tail.len() < marker.len())
        {
            cut_at = Some(pos);
            break;
        }
    }
    let Some(pos) = cut_at else {
        return cleaned_cow;
    };
    let mut in_fence: bool = false;
    let mut fence_is_tilde: bool = false;
    let mut last_in_inline: bool = false;
    for raw_line in cleaned_cow.split('\n') {
        let trimmed: &str = raw_line.trim_start();
        if !in_fence {
            if trimmed.starts_with(SENTINEL_FENCE_BACKTICK) {
                in_fence = true;
                fence_is_tilde = false;
                continue;
            }
            if trimmed.starts_with(SENTINEL_FENCE_TILDE) {
                in_fence = true;
                fence_is_tilde = true;
                continue;
            }
        } else {
            let closes: bool = if fence_is_tilde {
                trimmed.starts_with(SENTINEL_FENCE_TILDE)
            } else {
                trimmed.starts_with(SENTINEL_FENCE_BACKTICK)
            };
            if closes {
                in_fence = false;
            }
            continue;
        }
        let mut inline_flag: bool = false;
        for ch in raw_line.chars() {
            if ch == '`' {
                inline_flag = !inline_flag;
            }
        }
        last_in_inline = inline_flag;
    }
    if in_fence || last_in_inline {
        return cleaned_cow;
    }
    match cleaned_cow {
        Cow::Borrowed(slice) => {
            Cow::Borrowed(slice[..pos].trim_end_matches([' ', '\t', '\n', '\r']))
        }
        Cow::Owned(mut owned) => {
            owned.truncate(pos);
            while owned.ends_with([' ', '\t', '\n', '\r']) {
                let _: Option<char> = owned.pop();
            }
            Cow::Owned(owned)
        }
    }
}

/// Streaming variant of `strip_chat_mode_sentinel_markers` that also suppresses an incomplete trailing sentinel prefix (such as `<!-- SWARM_`) outside code spans so partial tags never flicker during token streaming.
///
/// # Arguments
///
/// - `&str` - Live streaming assistant Markdown text.
///
/// # Returns
///
/// - `String` - Clean streaming display text without complete or half-streamed control sentinels.
#[must_use]
pub(crate) fn strip_chat_mode_sentinel_markers_streaming(text: &str) -> String {
    strip_chat_mode_sentinel_markers_streaming_cow(text).into_owned()
}
