use super::*;

#[test]
fn parses_dynamic_euv_ui_blocks_and_handles_streaming_placeholders() {
    let payload: &str = "Here is the live build status:\n\n```euv-ui\n{\"component\":\"metric_grid\",\"title\":\"Build Telemetry\",\"items\":[{\"label\":\"FPS\",\"value\":\"120\",\"delta\":\"+0%\",\"tone\":\"success\"}]}\n```\n\nNext step:\n\n```ui-component\n{\"component\":\"action_panel\",\"title\":\"Quick Actions\",\"subtitle\":\"Execute directly\",\"actions\":[{\"label\":\"Run Tests\",\"command\":\"/exec cargo test\",\"variant\":\"primary\"},{\"label\":\"Enable YOLO\",\"command\":\"/yolo on\",\"variant\":\"outline\"}]}\n```\n";
    let parsed: ParsedAiResponse = parse_ai_response_segments(payload);
    assert_eq!(parsed.get_ui_block_count(), 2);
    assert!(!parsed.get_has_pending_ui_stream());
    assert_eq!(parsed.get_segments().len(), 4);
    let partial: &str =
        "Streaming widget...\n```euv-ui\n{\"component\":\"chart\",\"title\":\"Latency\"";
    let partial_parsed: ParsedAiResponse = parse_ai_response_segments(partial);
    assert!(partial_parsed.get_has_pending_ui_stream());
    assert_eq!(partial_parsed.get_ui_block_count(), 0);
}

#[test]
fn rejects_dynamic_action_panel_violating_single_primary_rule() {
    let invalid: DynamicUiBlock = DynamicUiBlock::ActionPanel {
        title: "Invalid".to_string(),
        subtitle: "Two primaries".to_string(),
        actions: vec![
            DynamicActionItem::new(
                "First".to_string(),
                "/status".to_string(),
                DynamicButtonVariant::Primary,
            ),
            DynamicActionItem::new(
                "Second".to_string(),
                "/help".to_string(),
                DynamicButtonVariant::Primary,
            ),
        ],
    };
    assert!(validate_dynamic_ui_block(&invalid).is_err());
    let invalid_progress: DynamicUiBlock = DynamicUiBlock::ProgressCard {
        title: "Bad".to_string(),
        detail: "Out of range".to_string(),
        progress: 1.5,
        tone: DynamicTone::Warning,
    };
    assert!(validate_dynamic_ui_block(&invalid_progress).is_err());
}

#[test]
fn approval_gate_validates_and_parses_even_with_empty_or_omitted_risk_summary() {
    let long_cmd: String = "echo ".to_string() + &"x".repeat(1200);
    let gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-99".to_string(),
        title: "Permission Required".to_string(),
        command_or_path: long_cmd,
        risk_summary: String::new(),
        allow_yolo_shortcut: true,
    };
    assert!(validate_dynamic_ui_block(&gate).is_ok());
    let markdown: &str = "```euv-ui\n{\"component\":\"approval_gate\",\"approval_id\":\"apr-100\",\"title\":\"Run Command\",\"command_or_path\":\"cargo test\",\"allow_yolo_shortcut\":true}\n```";
    let parsed: ParsedAiResponse = parse_ai_response_segments(markdown);
    assert_eq!(parsed.get_ui_block_count(), 1);
    assert!(matches!(
        parsed.get_segments().first(),
        Some(ParsedResponseSegment::UiBlock(DynamicUiBlock::ApprovalGate { approval_id, .. }))
            if approval_id == "apr-100"
    ));
}
