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

#[test]
fn parses_webview_surface_payloads_and_rejects_unsafe_urls() {
    let raw_val: serde_json::Value = from_str(
        "{\"type\":\"webview\",\"title\":\"Example Docs\",\"url\":\"https://example.com\",\"height_px\":480,\"auto_open_sheet\":true}",
    )
    .expect("valid json");
    let block: DynamicUiBlock = parse_dynamic_ui_payload(&raw_val).expect("parses webview");
    assert_eq!(block.component_kind(), "webview_surface");
    assert_eq!(
        find_auto_open_webview(&block),
        Some((
            "https://example.com".to_string(),
            "Example Docs".to_string()
        ))
    );
    let encoded: String = to_string(&block).expect("serialize webview");
    let decoded: DynamicUiBlock = from_str(&encoded).expect("deserialize webview");
    assert_eq!(decoded, block);
    let wrapped_val: serde_json::Value =
        from_str("{\"spec\":{\"type\":\"webview\",\"url\":\"https://rust-lang.org\"}}")
            .expect("wrapped json");
    let wrapped_block: DynamicUiBlock =
        parse_dynamic_ui_payload(&wrapped_val).expect("parses wrapped webview");
    assert!(matches!(
        wrapped_block,
        DynamicUiBlock::WebViewSurface {
            ref url,
            auto_open_sheet: true,
            ..
        } if url == "https://rust-lang.org"
    ));
    let bad_val: serde_json::Value =
        from_str("{\"type\":\"webview\",\"url\":\"javascript:alert(1)\"}").expect("bad json");
    assert!(parse_dynamic_ui_payload(&bad_val).is_err());
    let fenced: &str = "Opening live page:\n```euv-ui\n{\"type\":\"webview\",\"title\":\"Rust\",\"url\":\"https://www.rust-lang.org\"}\n```";
    let segs: ParsedAiResponse = parse_ai_response_segments(fenced);
    assert_eq!(segs.get_ui_block_count(), 1);
}

#[test]
fn parses_and_roundtrips_live_euv_app_with_components_and_logic() {
    let spec_json: &str = r#"{
        "type": "live_euv_app",
        "app_id": "calc-browser",
        "title": "Interactive Calculator & Browser",
        "state": {
            "count": 2,
            "target_url": "https://example.com",
            "enabled": true,
            "choice": "Fast",
            "ratio": 40
        },
        "root": {
            "type": "column",
            "gap": 8,
            "children": [
                { "type": "heading", "text": "Count: {{state.count}}", "level": 2 },
                { "type": "text", "text": "URL: {{state.target_url}}", "muted": true },
                { "type": "badge", "label": "Mode: {{state.choice}}", "tone": "primary" },
                { "type": "alert", "title": "Status", "description": "Ready", "tone": "success" },
                { "type": "progress", "value_expr": "state.ratio / 100", "label": "Completion" },
                { "type": "divider" },
                { "type": "input", "state_key": "target_url", "placeholder": "Enter URL" },
                { "type": "switch", "state_key": "enabled", "label": "Active" },
                { "type": "slider", "state_key": "ratio", "min": 0, "max": 100, "step": 5 },
                { "type": "select", "state_key": "choice", "options": ["Fast", "Thorough"] },
                {
                    "type": "canvas",
                    "width_px": 240,
                    "height_px": 100,
                    "ops": [
                        { "op": "rect", "x": 8, "y": 8, "w": 80, "h": 40, "radius": 6, "tone": "primary" },
                        { "op": "circle", "cx": 140, "cy": 40, "r": 18, "tone": "success" },
                        { "op": "line", "x1": 10, "y1": 75, "x2": 220, "y2": 75, "width": 2, "tone": "warning" },
                        { "op": "text", "x": 12, "y": 90, "text": "Val={{state.count}}", "size": 12, "tone": "neutral" }
                    ]
                },
                {
                    "type": "tabs",
                    "state_key": "tab_idx",
                    "tabs": [
                        { "label": "Overview", "children": [{ "type": "markdown", "source": "**Live**" }] },
                        { "label": "Web", "children": [{ "type": "webview", "title": "Docs", "url": "{{state.target_url}}", "auto_open_sheet": false }] }
                    ]
                },
                {
                    "type": "row",
                    "children": [
                        { "type": "button", "label": "+1", "variant": "primary", "action_id": "inc" },
                        { "type": "button", "label": "Open WebView", "variant": "outline", "action_id": "open_web" }
                    ]
                }
            ]
        },
        "logic": {
            "inc": [
                { "op": "increment", "key": "count", "delta": 1 },
                { "op": "eval_expr", "target_key": "doubled", "expr": "state.count * 2" },
                {
                    "op": "if",
                    "condition_expr": "state.count >= 3",
                    "then_ops": [{ "op": "toast", "message_expr": "Reached {{state.count}}!" }],
                    "else_ops": [{ "op": "toggle_state", "key": "enabled" }]
                }
            ],
            "open_web": [
                { "op": "open_webview", "url_expr": "{{state.target_url}}", "title_expr": "Live Page" }
            ]
        }
    }"#;
    let raw_val: serde_json::Value = from_str(spec_json).expect("valid app json");
    let block: DynamicUiBlock = parse_dynamic_ui_payload(&raw_val).expect("parses live app");
    assert_eq!(block.component_kind(), "live_euv_app");
    let encoded: String = to_string(&block).expect("serialize live app");
    let decoded: DynamicUiBlock = from_str(&encoded).expect("deserialize live app");
    assert_eq!(decoded, block);
}

#[test]
fn evaluates_sandboxed_dynamic_expressions_and_templates() {
    let mut state: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    let _: Option<serde_json::Value> =
        state.insert("count".to_string(), serde_json::Value::from(7));
    let _: Option<serde_json::Value> =
        state.insert("price".to_string(), serde_json::Value::from(3.456));
    let _: Option<serde_json::Value> =
        state.insert("name".to_string(), serde_json::Value::from("euv-agent"));
    let _: Option<serde_json::Value> =
        state.insert("active".to_string(), serde_json::Value::from(true));
    let math_res: serde_json::Value =
        evaluate_dynamic_expr("(state.count + 3) * 4 / 2 - 5 % 3", &state).expect("math expr");
    assert_eq!(math_res, serde_json::Value::from(18));
    let round_res: serde_json::Value =
        evaluate_dynamic_expr("round(state.price, 2)", &state).expect("round expr");
    assert_eq!(round_res, serde_json::Value::from(3.46));
    let len_res: serde_json::Value =
        evaluate_dynamic_expr("len({{state.name}})", &state).expect("len expr");
    assert_eq!(len_res, serde_json::Value::from(9));
    let cmp_res: serde_json::Value = evaluate_dynamic_expr(
        "state.count >= 7 && !false && (state.name == 'euv-agent')",
        &state,
    )
    .expect("bool expr");
    assert_eq!(cmp_res, serde_json::Value::Bool(true));
    let concat_res: serde_json::Value =
        evaluate_dynamic_expr("'Count=' + state.count", &state).expect("concat expr");
    assert_eq!(concat_res, serde_json::Value::from("Count=7"));
    let templated: String =
        interpolate_dynamic_template("App {{state.name}} has {{count}} items", &state);
    assert_eq!(templated, "App euv-agent has 7 items");
    assert!(evaluate_dynamic_expr("10 / 0", &state).is_err());
    assert!(evaluate_dynamic_expr("unknown_fn(1)", &state).is_err());
}

#[test]
fn rejects_live_euv_app_exceeding_nesting_depth_limit() {
    let mut node: EuvDynamicNode = EuvDynamicNode::Text {
        text: "leaf".to_string(),
        muted: false,
        monospace: false,
    };
    for _ in 0..20 {
        node = EuvDynamicNode::Column {
            gap: 4.0,
            children: vec![node],
        };
    }
    let deep_app: DynamicUiBlock = DynamicUiBlock::LiveEuvApp {
        app_id: "deep".to_string(),
        title: "Too Deep".to_string(),
        initial_state: BTreeMap::new(),
        root: Box::new(node),
        handlers: BTreeMap::new(),
    };
    assert!(validate_dynamic_ui_block(&deep_app).is_err());
}
