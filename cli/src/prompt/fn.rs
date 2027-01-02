use super::*;

/// Parses a single user input string into an [`ApprovalPromptChoice`] when recognized.
///
/// # Arguments
///
/// - `&str` - Raw input line entered by the user.
///
/// # Returns
///
/// - `Option<ApprovalPromptChoice>` - Parsed choice or `None` when unrecognized.
pub(crate) fn parse_approval_choice(raw: &str) -> Option<ApprovalPromptChoice> {
    let norm: String = raw.trim().to_ascii_lowercase();
    match norm.as_str() {
        CHOICE_APPROVE_SHORT | CHOICE_APPROVE_LONG => Some(ApprovalPromptChoice::Approve),
        CHOICE_BYPASS_SHORT | CHOICE_BYPASS_MED | CHOICE_BYPASS_LONG => {
            Some(ApprovalPromptChoice::ApproveBypassSandbox)
        }
        CHOICE_DENY_SHORT | CHOICE_DENY_LONG | CHOICE_DENY_NO_SHORT | CHOICE_DENY_NO_LONG => {
            Some(ApprovalPromptChoice::Deny)
        }
        CHOICE_YOLO_SHORT | CHOICE_YOLO_LONG => Some(ApprovalPromptChoice::YoloThread),
        CHOICE_INSPECT_SHORT | CHOICE_INSPECT_LONG => Some(ApprovalPromptChoice::InspectJson),
        _ => None,
    }
}

/// Normalizes a slash command query prefix by trimming whitespace and trailing `?` help markers.
///
/// # Arguments
///
/// - `&str` - Raw slash prefix entered in the REPL.
///
/// # Returns
///
/// - `String` - Lowercased normalized slash prefix.
pub(crate) fn normalize_slash_prefix(raw: &str) -> String {
    let trimmed: &str = raw.trim().trim_end_matches('?').trim();
    let head: &str = trimmed.split_whitespace().next().unwrap_or("");
    head.to_ascii_lowercase()
}

/// Writes the approval summary header for `approval` to `writer`.
///
/// # Arguments
///
/// - `&mut W` - Output stream receiving the approval summary.
/// - `&LlmPendingApproval` - Pending approval descriptor.
/// - `bool` - When `true`, decorates the header with ANSI bold yellow.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on write success or I/O error diagnostic.
pub(crate) fn write_approval_banner<W>(
    writer: &mut W,
    approval: &LlmPendingApproval,
    color_enabled: bool,
) -> Result<(), String>
where
    W: Write,
{
    let open: &str = if color_enabled {
        PROMPT_ANSI_YELLOW
    } else {
        ""
    };
    let close: &str = if color_enabled { PROMPT_ANSI_RESET } else { "" };
    let tool_lbl: &str = if approval.get_tool_name().trim().is_empty() {
        approval.get_approval_id().as_str()
    } else {
        approval.get_tool_name().as_str()
    };
    writeln!(
        writer,
        "{open}[approval required]{close} id={} tool={} target=`{}` reason={}",
        approval.get_approval_id(),
        tool_lbl,
        approval.get_command_or_path(),
        approval.get_reason()
    )
    .map_err(|err: io::Error| format!("{ERR_WRITE_PROMPT_FAILED}: {err}"))?;
    writer
        .flush()
        .map_err(|err: io::Error| format!("{ERR_WRITE_PROMPT_FAILED}: {err}"))
}
