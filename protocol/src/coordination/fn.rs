use super::*;

/// Estimates approximate LLM token count for `text` using a deterministic 4-char heuristic.
///
/// # Arguments
///
/// - `&str` - Source text slice.
///
/// # Returns
///
/// - `u64` - Estimated token count (`0` for empty input).
#[must_use]
pub(crate) fn estimate_coordination_tokens(text: &str) -> u64 {
    let chars: usize = text.chars().count();
    if chars == 0 {
        return 0;
    }
    chars.div_ceil(COORD_CHARS_PER_TOKEN) as u64
}

/// Truncates `raw` safely at a UTF-8 character boundary within `max_chars` characters, appending `...` when truncated.
///
/// # Arguments
///
/// - `&str` - Source string slice.
/// - `usize` - Maximum output character count.
///
/// # Returns
///
/// - `String` - UTF-8-safe truncated string.
#[must_use]
pub(crate) fn truncate_chars_utf8(raw: &str, max_chars: usize) -> String {
    let count: usize = raw.chars().count();
    if max_chars == 0 || count <= max_chars {
        return raw.to_string();
    }
    let keep: usize = max_chars.saturating_sub(COORD_ELLIPSIS.len()).max(1);
    let byte_end: usize = raw
        .char_indices()
        .nth(keep)
        .map(|(idx, _): (usize, char)| idx)
        .unwrap_or(raw.len());
    format!("{}{COORD_ELLIPSIS}", &raw[..byte_end])
}

/// Collapses arbitrary whitespace in `raw` into single spaces and truncates cleanly to `max_chars`.
///
/// # Arguments
///
/// - `&str` - Source text slice.
/// - `usize` - Maximum output character length.
///
/// # Returns
///
/// - `String` - Normalized single-line string.
#[must_use]
pub(crate) fn normalize_single_line(raw: &str, max_chars: usize) -> String {
    let collapsed: String = raw.split_whitespace().collect::<Vec<&str>>().join(" ");
    truncate_chars_utf8(&collapsed, max_chars)
}

/// Joins ordered lines with newlines strictly within `max_chars` UTF-8 characters, truncating the final overflowing line when at least 16 characters remain.
///
/// # Arguments
///
/// - `&[String]` - Ordered candidate lines to pack.
/// - `usize` - Maximum total UTF-8 character budget.
///
/// # Returns
///
/// - `String` - Packed multi-line string within `max_chars`.
#[must_use]
pub(crate) fn pack_lines_within_chars(lines: &[String], max_chars: usize) -> String {
    let mut body: String = String::new();
    let mut body_chars: usize = 0;
    for line in lines.iter() {
        let line_chars: usize = line.chars().count();
        let sep_chars: usize = usize::from(!body.is_empty());
        let candidate_len: usize = body_chars
            .saturating_add(sep_chars)
            .saturating_add(line_chars);
        if candidate_len <= max_chars {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(line);
            body_chars = candidate_len;
        } else {
            let remaining: usize = max_chars.saturating_sub(body_chars.saturating_add(sep_chars));
            if remaining >= 16 {
                if !body.is_empty() {
                    body.push('\n');
                }
                body.push_str(&truncate_chars_utf8(line, remaining));
            }
            break;
        }
    }
    body
}
