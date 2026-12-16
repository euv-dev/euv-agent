use super::*;

/// Formats the current local wall-clock timestamp for inline Swarm board posts.
///
/// # Returns
///
/// - `String` - Formatted `HH:MM:SS` timestamp string.
#[must_use]
pub(crate) fn format_chat_mode_timestamp() -> String {
    Local::now().format(CHAT_MODE_BOARD_TS_FMT).to_string()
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
