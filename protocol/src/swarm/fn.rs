use super::*;

/// Validates a Swarm worker roster name against Antigravity naming rules.
///
/// # Arguments
///
/// - `&str` - Candidate roster name.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when valid or a descriptive validation error.
pub(crate) fn validate_swarm_member_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > SWARM_MAX_MEMBER_NAME_LEN {
        return Err(ERR_SWARM_NAME_LENGTH.to_string());
    }
    if name == SWARM_RESERVED_ALL
        || name == SWARM_COORDINATOR_NAME
        || name.starts_with(SWARM_COORDINATOR_PREFIX)
    {
        return Err(ERR_SWARM_NAME_RESERVED.to_string());
    }
    let mut chars: Chars<'_> = name.chars();
    let Some(first) = chars.next() else {
        return Err(ERR_SWARM_NAME_LENGTH.to_string());
    };
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return Err(ERR_SWARM_NAME_CHARS.to_string());
    }
    for ch in chars {
        if !(ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_') {
            return Err(ERR_SWARM_NAME_CHARS.to_string());
        }
    }
    Ok(())
}

/// Sanitizes an arbitrary label into a valid lowercase Swarm roster name (`<= 24` chars, non-reserved).
///
/// # Arguments
///
/// - `&str` - Raw user or AI-generated sub-agent name.
///
/// # Returns
///
/// - `String` - Valid lowercase roster identifier.
#[must_use]
pub(crate) fn normalize_subagent_name(raw: &str) -> String {
    let mut out: String = String::new();
    let mut prev_sep: bool = false;
    for ch in raw.trim().chars() {
        let lower: char = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() {
            out.push(lower);
            prev_sep = false;
        } else if (lower == '-' || lower == '_' || lower.is_whitespace())
            && !out.is_empty()
            && !prev_sep
        {
            out.push(if lower == '_' { '_' } else { '-' });
            prev_sep = true;
        }
        if out.len() >= SWARM_MAX_MEMBER_NAME_LEN {
            break;
        }
    }
    while out.ends_with('-') || out.ends_with('_') {
        let _: Option<char> = out.pop();
    }
    if out.is_empty()
        || out == SWARM_RESERVED_ALL
        || out == SWARM_COORDINATOR_NAME
        || out.starts_with(SWARM_COORDINATOR_PREFIX)
    {
        return SUBAGENT_FALLBACK_NAME.to_string();
    }
    out
}

/// Returns `true` when `ch` may appear inside a Swarm `@mention` roster handle.
///
/// # Arguments
///
/// - `char` - Candidate character after `@`.
///
/// # Returns
///
/// - `bool` - `true` for ASCII alphanumeric, `-`, or `_`.
fn is_mention_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'
}

/// Returns `true` when the character preceding `@` makes it part of an email address or path rather than a board mention.
///
/// # Arguments
///
/// - `char` - Character immediately before `@`.
///
/// # Returns
///
/// - `bool` - `true` when `@` is embedded inside a word or email local-part.
fn is_email_local_prev_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' || ch == '+' || ch == '%'
}

/// Strips fenced code blocks and inline backtick code spans from Markdown text before scanning `@mentions`.
///
/// # Arguments
///
/// - `&str` - Raw Markdown board message text.
///
/// # Returns
///
/// - `String` - Plain text outside Markdown code blocks and inline code spans.
fn strip_markdown_code_regions(body: &str) -> String {
    let mut cleaned: String = String::with_capacity(body.len());
    let mut in_fence: bool = false;
    for line in body.lines() {
        let trimmed: &str = line.trim_start();
        if trimmed.starts_with(CODE_FENCE_MARKER) {
            in_fence = !in_fence;
            cleaned.push('\n');
            continue;
        }
        if in_fence {
            cleaned.push('\n');
            continue;
        }
        let mut in_inline: bool = false;
        for ch in line.chars() {
            if ch == '`' {
                in_inline = !in_inline;
                cleaned.push(' ');
            } else if in_inline {
                cleaned.push(' ');
            } else {
                cleaned.push(ch);
            }
        }
        cleaned.push('\n');
    }
    cleaned
}

/// Extracts `@mention` targets and `@all` broadcast flag from a Swarm board message body, ignoring Markdown code blocks, inline backticks, and email addresses.
///
/// # Arguments
///
/// - `&str` - Public board message text.
///
/// # Returns
///
/// - `(Vec<String>, bool)` - Deduplicated mentioned roster names and whether `@all` appeared.
#[must_use]
pub(crate) fn extract_board_mentions(body: &str) -> (Vec<String>, bool) {
    let scrubbed: String = strip_markdown_code_regions(body);
    let chars: Vec<char> = scrubbed.chars().collect();
    let mut mentions: Vec<String> = Vec::new();
    let mut broadcast_all: bool = false;
    let mut idx: usize = 0;
    while idx < chars.len() {
        if chars[idx] != '@' {
            idx += 1;
            continue;
        }
        if idx > 0 && is_email_local_prev_char(chars[idx - 1]) {
            idx += 1;
            continue;
        }
        let start: usize = idx + 1;
        let mut end: usize = start;
        while end < chars.len() && is_mention_ident_char(chars[end]) {
            end += 1;
        }
        if end == start {
            idx += 1;
            continue;
        }
        if end < chars.len()
            && chars[end] == '.'
            && end + 1 < chars.len()
            && chars[end + 1].is_ascii_alphabetic()
        {
            idx = end;
            continue;
        }
        let candidate: String = chars[start..end]
            .iter()
            .map(|ch: &char| ch.to_ascii_lowercase())
            .collect();
        let trimmed: &str = candidate.trim_end_matches(['-', '_']);
        if !trimmed.is_empty() && trimmed.len() <= SWARM_MAX_MEMBER_NAME_LEN {
            if trimmed == SWARM_RESERVED_ALL {
                broadcast_all = true;
            } else if !mentions.iter().any(|item: &String| item == trimmed) {
                mentions.push(trimmed.to_string());
            }
        }
        idx = end;
    }
    (mentions, broadcast_all)
}

/// Returns a flat deduplicated list of mentioned roster names (including `"all"` when `@all` is present).
///
/// # Arguments
///
/// - `&str` - Board message or assistant output text.
///
/// # Returns
///
/// - `Vec<String>` - Ordered deduplicated list of `@mention` targets.
#[must_use]
pub(crate) fn extract_mention_targets(text: &str) -> Vec<String> {
    let (mut mentions, broadcast_all): (Vec<String>, bool) = extract_board_mentions(text);
    if broadcast_all && !mentions.iter().any(|m: &String| m == SWARM_RESERVED_ALL) {
        mentions.push(SWARM_RESERVED_ALL.to_string());
    }
    mentions
}

/// Builds a user-triggered starter [`SubAgentProfile`] template (`"researcher"`, `"coder"`, `"reviewer"`, or `"verifier"`).
///
/// # Arguments
///
/// - `&str` - Starter template kind identifier.
///
/// # Returns
///
/// - `SubAgentProfile` - Ready-to-save sanitized starter profile.
#[must_use]
pub(crate) fn starter_subagent_template(kind: &str) -> SubAgentProfile {
    let normalized: String = kind.trim().to_ascii_lowercase();
    match normalized.as_str() {
        SUBAGENT_TEMPLATE_RESEARCHER => {
            let mut prof: SubAgentProfile = SubAgentProfile::new(
                SUBAGENT_TEMPLATE_RESEARCHER.to_string(),
                SUBAGENT_TEMPLATE_RESEARCHER.to_string(),
                SUBAGENT_ROLE_RESEARCHER.to_string(),
                SwarmWorkspaceMode::Inherit,
                true,
            );
            let _: &mut SubAgentProfile = prof
                .set_description(SUBAGENT_DESC_RESEARCHER.to_string())
                .set_system_prompt(SUBAGENT_PROMPT_RESEARCHER.to_string())
                .set_allowed_tools(vec![
                    TOOL_NAME_READ_FILE.to_string(),
                    TOOL_NAME_LIST_DIR.to_string(),
                    TOOL_NAME_SEARCH.to_string(),
                ])
                .set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS)
                .set_enabled(true)
                .set_can_delegate(false);
            prof.sanitized()
        }
        SUBAGENT_TEMPLATE_CODER => {
            let mut prof: SubAgentProfile = SubAgentProfile::new(
                SUBAGENT_TEMPLATE_CODER.to_string(),
                SUBAGENT_TEMPLATE_CODER.to_string(),
                SUBAGENT_ROLE_CODER.to_string(),
                SwarmWorkspaceMode::Share,
                false,
            );
            let _: &mut SubAgentProfile = prof
                .set_description(SUBAGENT_DESC_CODER.to_string())
                .set_system_prompt(SUBAGENT_PROMPT_CODER.to_string())
                .set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS)
                .set_enabled(true)
                .set_can_delegate(true);
            prof.sanitized()
        }
        SUBAGENT_TEMPLATE_REVIEWER => {
            let mut prof: SubAgentProfile = SubAgentProfile::new(
                SUBAGENT_TEMPLATE_REVIEWER.to_string(),
                SUBAGENT_TEMPLATE_REVIEWER.to_string(),
                SUBAGENT_ROLE_REVIEWER.to_string(),
                SwarmWorkspaceMode::Inherit,
                true,
            );
            let _: &mut SubAgentProfile = prof
                .set_description(SUBAGENT_DESC_REVIEWER.to_string())
                .set_system_prompt(SUBAGENT_PROMPT_REVIEWER.to_string())
                .set_allowed_tools(vec![
                    TOOL_NAME_READ_FILE.to_string(),
                    TOOL_NAME_LIST_DIR.to_string(),
                    TOOL_NAME_SEARCH.to_string(),
                ])
                .set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS)
                .set_enabled(true)
                .set_can_delegate(false);
            prof.sanitized()
        }
        SUBAGENT_TEMPLATE_VERIFIER => {
            let mut prof: SubAgentProfile = SubAgentProfile::new(
                SUBAGENT_TEMPLATE_VERIFIER.to_string(),
                SUBAGENT_TEMPLATE_VERIFIER.to_string(),
                SUBAGENT_ROLE_VERIFIER.to_string(),
                SwarmWorkspaceMode::Inherit,
                false,
            );
            let _: &mut SubAgentProfile = prof
                .set_description(SUBAGENT_DESC_VERIFIER.to_string())
                .set_system_prompt(SUBAGENT_PROMPT_VERIFIER.to_string())
                .set_allowed_tools(vec![
                    TOOL_NAME_READ_FILE.to_string(),
                    TOOL_NAME_LIST_DIR.to_string(),
                    TOOL_NAME_RUN_CMD.to_string(),
                ])
                .set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS)
                .set_enabled(true)
                .set_can_delegate(false);
            prof.sanitized()
        }
        _ => {
            let slug: String = normalize_subagent_name(kind);
            let mut prof: SubAgentProfile = SubAgentProfile::new(
                slug.clone(),
                slug,
                SUBAGENT_ROLE_GENERAL.to_string(),
                SwarmWorkspaceMode::Inherit,
                false,
            );
            let _: &mut SubAgentProfile = prof
                .set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS)
                .set_enabled(true)
                .set_can_delegate(false);
            prof.sanitized()
        }
    }
}
