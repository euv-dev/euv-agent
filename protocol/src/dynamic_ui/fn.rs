use super::*;

/// Returns `true` when a Markdown fence language tag denotes a dynamic `euv-ui` component payload.
///
/// # Arguments
///
/// - `&str` - Trimmed language info string following opening triple backticks.
///
/// # Returns
///
/// - `bool` - `true` for `euv-ui`, `ui-component`, or `json:ui`.
#[must_use]
pub fn is_dynamic_ui_fence_tag(tag: &str) -> bool {
    let lower: String = tag.trim().to_ascii_lowercase();
    lower == FENCE_TAG_EUV_UI || lower == FENCE_TAG_UI_COMPONENT || lower == FENCE_TAG_JSON_UI
}

/// Validates a parsed [`DynamicUiBlock`] against `euv-ui-standards` design and safety invariants.
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Candidate dynamic UI block emitted by an AI model or runtime.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when compliant or an explanation of the violated invariant.
pub fn validate_dynamic_ui_block(block: &DynamicUiBlock) -> Result<(), String> {
    match block {
        DynamicUiBlock::ActionPanel { actions, .. } => {
            let primary_count: usize = actions
                .iter()
                .filter(|item: &&DynamicActionItem| {
                    item.get_variant() == DynamicButtonVariant::Primary
                })
                .count();
            if primary_count > 1 {
                return Err(ERR_MULTI_PRIMARY_ACTION.to_string());
            }
            Ok(())
        }
        DynamicUiBlock::Questionnaire {
            prompt, options, ..
        } => {
            if prompt.trim().is_empty() || options.len() < 2 {
                return Err(ERR_INVALID_QUESTIONNAIRE.to_string());
            }
            Ok(())
        }
        DynamicUiBlock::ProgressCard { progress, .. } => {
            if !progress.is_finite() || *progress < 0.0 || *progress > 1.0 {
                return Err(ERR_INVALID_PROGRESS_RANGE.to_string());
            }
            Ok(())
        }
        DynamicUiBlock::ExecutionTrace { spans, .. } => {
            for span in spans.iter() {
                let off: f32 = span.get_offset_frac();
                let wid: f32 = span.get_width_frac();
                if !off.is_finite()
                    || !wid.is_finite()
                    || !(0.0..=1.0).contains(&off)
                    || !(0.0..=1.0).contains(&wid)
                {
                    return Err(ERR_INVALID_TRACE_SPAN.to_string());
                }
            }
            Ok(())
        }
        DynamicUiBlock::ApprovalGate { .. } => Ok(()),
        _ => Ok(()),
    }
}

/// Parses an AI response (complete or mid-stream) into ordered Markdown prose and validated native `DynamicUiBlock` segments.
///
/// # Arguments
///
/// - `&str` - Raw AI assistant response Markdown text.
///
/// # Returns
///
/// - `ParsedAiResponse` - Ordered segments, extracted UI block count, and streaming placeholder status.
#[must_use]
pub fn parse_ai_response_segments(raw_markdown: &str) -> ParsedAiResponse {
    let normalized: String = raw_markdown.replace("\r\n", "\n");
    let mut segments: Vec<ParsedResponseSegment> = Vec::new();
    let mut markdown_buf: Vec<String> = Vec::new();
    let mut in_ui_fence: bool = false;
    let mut active_tag: String = String::new();
    let mut ui_payload_lines: Vec<String> = Vec::new();
    let mut ui_block_count: usize = 0;
    let mut has_pending_ui_stream: bool = false;
    for line in normalized.lines() {
        let trimmed: &str = line.trim();
        if !in_ui_fence {
            if let Some(after_fence) = trimmed.strip_prefix(MARKDOWN_FENCE_PREFIX) {
                let tag: &str = after_fence.trim();
                if is_dynamic_ui_fence_tag(tag) {
                    if !markdown_buf.is_empty() {
                        let md_text: String = markdown_buf.join("\n").trim().to_string();
                        if !md_text.is_empty() {
                            segments.push(ParsedResponseSegment::Markdown(md_text));
                        }
                        markdown_buf.clear();
                    }
                    in_ui_fence = true;
                    active_tag = tag.to_string();
                    ui_payload_lines.clear();
                    continue;
                }
            }
            markdown_buf.push(line.to_string());
        } else if trimmed == MARKDOWN_FENCE_PREFIX {
            let payload: String = ui_payload_lines.join("\n");
            let parsed: Result<DynamicUiBlock, Error> = from_str(&payload);
            match parsed {
                Ok(block) if validate_dynamic_ui_block(&block).is_ok() => {
                    segments.push(ParsedResponseSegment::UiBlock(block));
                    ui_block_count += 1;
                }
                _ => {
                    markdown_buf.push(format!("{MARKDOWN_FENCE_PREFIX}{active_tag}"));
                    markdown_buf.extend(ui_payload_lines.iter().cloned());
                    markdown_buf.push(MARKDOWN_FENCE_PREFIX.to_string());
                }
            }
            in_ui_fence = false;
            active_tag.clear();
            ui_payload_lines.clear();
        } else {
            ui_payload_lines.push(line.to_string());
        }
    }
    if in_ui_fence {
        has_pending_ui_stream = true;
        let bytes_received: usize = ui_payload_lines
            .iter()
            .map(|entry: &String| entry.len() + 1)
            .sum();
        segments.push(ParsedResponseSegment::StreamingUiPlaceholder {
            tag: active_tag,
            bytes_received,
        });
    } else if !markdown_buf.is_empty() {
        let md_text: String = markdown_buf.join("\n").trim().to_string();
        if !md_text.is_empty() {
            segments.push(ParsedResponseSegment::Markdown(md_text));
        }
    }
    ParsedAiResponse::new(segments, ui_block_count, has_pending_ui_stream)
}
