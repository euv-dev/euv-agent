use super::*;

/// Wraps `text` in the ANSI escape prefix and reset suffix corresponding to `tone` when `color_enabled` is `true`.
///
/// # Arguments
///
/// - `&str` - Plain text segment to style.
/// - `TerminalTone` - Desired semantic color tone.
/// - `bool` - Whether ANSI escape sequences are enabled.
///
/// # Returns
///
/// - `String` - Styled or plain UTF-8 string.
pub(crate) fn style_text(text: &str, tone: TerminalTone, color_enabled: bool) -> String {
    if !color_enabled || tone == TerminalTone::Neutral {
        return text.to_string();
    }
    let code: &str = match tone {
        TerminalTone::Neutral => "",
        TerminalTone::Bold => ANSI_BOLD,
        TerminalTone::Dim => ANSI_DIM,
        TerminalTone::Cyan => ANSI_CYAN,
        TerminalTone::Green => ANSI_GREEN,
        TerminalTone::Yellow => ANSI_YELLOW,
        TerminalTone::Red => ANSI_RED,
    };
    format!("{code}{text}{ANSI_RESET}")
}

/// Maps an [`AgentCallStatus`] to its concise terminal badge string and semantic tone.
///
/// # Arguments
///
/// - `AgentCallStatus` - Completed or active tool call status.
///
/// # Returns
///
/// - `(&'static str, TerminalTone)` - Badge text and matching semantic color tone.
pub(crate) fn call_status_badge(status: AgentCallStatus) -> (&'static str, TerminalTone) {
    match status {
        AgentCallStatus::Running => (LABEL_CALL_RUNNING, TerminalTone::Cyan),
        AgentCallStatus::Succeeded => (LABEL_CALL_OK, TerminalTone::Green),
        AgentCallStatus::Failed => (LABEL_CALL_ERR, TerminalTone::Red),
        AgentCallStatus::AwaitingApproval => (LABEL_CALL_APPROVAL, TerminalTone::Yellow),
        AgentCallStatus::Cancelled => (LABEL_CALL_CANCELLED, TerminalTone::Yellow),
    }
}

/// Renders a plain-text terminal fallback representation for any [`DynamicUiBlock`] variant.
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Declarative dynamic UI component emitted by an agent turn.
///
/// # Returns
///
/// - `String` - Concise readable terminal fallback string.
pub(crate) fn format_dynamic_ui_block(block: &DynamicUiBlock) -> String {
    let kind: &str = block.component_kind();
    match block {
        DynamicUiBlock::MetricGrid { title, items } => {
            let mut lines: Vec<String> = vec![format!("[ui:{kind}] {title}")];
            for item in items.iter() {
                lines.push(format!("  - {}: {}", item.get_label(), item.get_value()));
            }
            lines.join("\n")
        }
        DynamicUiBlock::Callout {
            title, description, ..
        } => {
            if description.trim().is_empty() {
                format!("[ui:{kind}] {title}")
            } else {
                format!("[ui:{kind}] {title}: {description}")
            }
        }
        DynamicUiBlock::DataTable {
            title,
            columns,
            rows,
        } => {
            let mut lines: Vec<String> = vec![format!("[ui:{kind}] {title}")];
            if !columns.is_empty() {
                lines.push(format!("  | {} |", columns.join(" | ")));
            }
            for row in rows.iter().take(12) {
                lines.push(format!("  | {} |", row.join(" | ")));
            }
            lines.join("\n")
        }
        DynamicUiBlock::Chart { title, points, .. } => {
            format!("[ui:{kind}] {title} ({} point(s))", points.len())
        }
        DynamicUiBlock::Diagram { title, .. } => format!("[ui:{kind}] {title}"),
        DynamicUiBlock::CodePreview {
            title,
            filename,
            language,
            code,
            ..
        } => format!(
            "[ui:{kind}] {title} ({filename}, {language}, {} line(s))",
            code.lines().count()
        ),
        DynamicUiBlock::DiffPreview {
            title,
            old_title,
            new_title,
            ..
        } => format!("[ui:{kind}] {title} ({old_title} -> {new_title})"),
        DynamicUiBlock::JsonInspector { title, .. } => format!("[ui:{kind}] {title}"),
        DynamicUiBlock::Questionnaire {
            prompt, options, ..
        } => format!("[ui:{kind}] {prompt} [{}]", options.join(" / ")),
        DynamicUiBlock::ActionPanel {
            title, subtitle, ..
        } => format!("[ui:{kind}] {title} — {subtitle}"),
        DynamicUiBlock::WorkflowSteps {
            title,
            labels,
            active_index,
        } => format!(
            "[ui:{kind}] {title} (step {}/{})",
            active_index.saturating_add(1),
            labels.len()
        ),
        DynamicUiBlock::ExecutionTrace { title, spans } => {
            format!("[ui:{kind}] {title} ({} span(s))", spans.len())
        }
        DynamicUiBlock::ProgressCard {
            title,
            detail,
            progress,
            ..
        } => {
            let pct: u32 = (progress.clamp(0.0, 1.0) * 100.0).round() as u32;
            format!("[ui:{kind}] {title} ({pct}%) — {detail}")
        }
        DynamicUiBlock::KeyValues { title, items } => {
            let mut lines: Vec<String> = vec![format!("[ui:{kind}] {title}")];
            for kv in items.iter() {
                lines.push(format!("  {}: {}", kv.get_key(), kv.get_value()));
            }
            lines.join("\n")
        }
        DynamicUiBlock::ApprovalGate {
            approval_id,
            command_or_path,
            risk_summary,
            ..
        } => format!("[ui:{kind}] {approval_id}: `{command_or_path}` ({risk_summary})"),
        DynamicUiBlock::SwarmSummary {
            title,
            active_workers,
            waiting_workers,
            completed_tasks,
            ..
        } => format!(
            "[ui:{kind}] {title} (active={active_workers}, waiting={waiting_workers}, done={completed_tasks})"
        ),
        DynamicUiBlock::WebViewSurface { title, url, .. } => {
            format!("[ui:{kind}] {title}: {url}")
        }
        DynamicUiBlock::LiveEuvApp { app_id, title, .. } => {
            format!("[ui:{kind}] {title} ({app_id})")
        }
    }
}

/// Renders a [`QrCodeMatrix`] using compact Unicode half-block characters (`█`, `▀`, `▄`, ` `) with a 1-module quiet zone.
///
/// # Arguments
///
/// - `&QrCodeMatrix` - Encoded ISO/IEC 18004 QR code module matrix.
///
/// # Returns
///
/// - `String` - Multi-line terminal QR code art with uniform column width.
pub(crate) fn format_ascii_qr_matrix(matrix: &QrCodeMatrix) -> String {
    let size: usize = matrix.size();
    if size == 0 {
        return String::new();
    }
    let quiet: usize = 1;
    let padded: usize = size + quiet * 2;
    let mut lines: Vec<String> = Vec::with_capacity(padded.div_ceil(2));
    let mut row: usize = 0;
    while row < padded {
        let mut line: String = String::with_capacity(padded * 3);
        for col in 0..padded {
            let top_dark: bool =
                if row >= quiet && row < size + quiet && col >= quiet && col < size + quiet {
                    matrix.module(row - quiet, col - quiet)
                } else {
                    false
                };
            let bot_row: usize = row + 1;
            let bot_dark: bool =
                if bot_row >= quiet && bot_row < size + quiet && col >= quiet && col < size + quiet
                {
                    matrix.module(bot_row - quiet, col - quiet)
                } else {
                    false
                };
            let ch: char = match (top_dark, bot_dark) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            };
            line.push(ch);
        }
        lines.push(line);
        row += 2;
    }
    lines.join("\n")
}

/// Writes `text` followed by a newline to `writer` and flushes it.
///
/// # Arguments
///
/// - `&mut W` - Target output stream.
/// - `&str` - Line body to emit.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on success or I/O error diagnostic.
pub(crate) fn write_line_flushed<W>(writer: &mut W, text: &str) -> Result<(), String>
where
    W: Write,
{
    writeln!(writer, "{text}")
        .map_err(|err: io::Error| format!("{ERR_RENDER_WRITE_FAILED}: {err}"))?;
    writer
        .flush()
        .map_err(|err: io::Error| format!("{ERR_RENDER_WRITE_FAILED}: {err}"))
}
