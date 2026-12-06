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
pub fn validate_swarm_member_name(name: &str) -> Result<(), String> {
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

/// Extracts `@mention` targets and `@all` broadcast flag from a Swarm board message body.
///
/// # Arguments
///
/// - `&str` - Public board message text.
///
/// # Returns
///
/// - `(Vec<String>, bool)` - Deduplicated mentioned roster names and whether `@all` appeared.
#[must_use]
pub fn extract_board_mentions(body: &str) -> (Vec<String>, bool) {
    let mut mentions: Vec<String> = Vec::new();
    let mut broadcast_all: bool = false;
    for token in body.split_whitespace() {
        let Some(rest) = token.strip_prefix('@') else {
            continue;
        };
        let cleaned: &str = rest.trim_end_matches(|ch: char| {
            !(ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_')
        });
        if cleaned.is_empty() {
            continue;
        }
        if cleaned == SWARM_RESERVED_ALL {
            broadcast_all = true;
        } else if !mentions.iter().any(|item: &String| item == cleaned) {
            mentions.push(cleaned.to_string());
        }
    }
    (mentions, broadcast_all)
}
