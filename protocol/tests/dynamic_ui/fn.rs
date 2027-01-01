use super::*;

#[test]
fn parses_dynamic_openui_blocks_and_rejects_legacy_json_fences() {
    let payload: &str = "Here is the live build status:\n\n```openui\nroot = Metric(\"FPS\", \"120\", \"success\")\n```\n\nNext step:\n\n```openui-lang\nroot = Button(\"Run Tests\", @ToAssistant(\"/exec cargo test\"), \"primary\")\n```\n\n```euv-ui\n{\"component\":\"callout\",\"title\":\"Legacy\"}\n```\n";
    let parsed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(payload);
    assert_eq!(parsed.get_ui_block_count(), 2);
    assert!(!parsed.get_has_pending_ui_stream());
    assert_eq!(parsed.get_segments().len(), 5);
    let partial: &str = "Streaming widget...\n```openui\nroot = Heading(\"Latency\", 2";
    let partial_parsed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(partial);
    assert!(partial_parsed.get_has_pending_ui_stream());
    let partial_empty: &str = "Streaming widget...\n```openui\n";
    let partial_empty_parsed: ParsedAiResponse =
        DynamicUiBlock::parse_ai_response_segments(partial_empty);
    assert!(partial_empty_parsed.get_has_pending_ui_stream());
    assert_eq!(partial_empty_parsed.get_ui_block_count(), 0);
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
    assert!(DynamicUiBlock::validate_block(&invalid).is_err());
    let invalid_progress: DynamicUiBlock = DynamicUiBlock::ProgressCard {
        title: "Bad".to_string(),
        detail: "Out of range".to_string(),
        progress: 1.5,
        tone: DynamicTone::Warning,
    };
    assert!(DynamicUiBlock::validate_block(&invalid_progress).is_err());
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
    assert!(DynamicUiBlock::validate_block(&gate).is_ok());
    let encoded_gate: String = to_string(&gate).expect("serialize approval gate");
    let decoded_gate: DynamicUiBlock = from_str(&encoded_gate).expect("deserialize approval gate");
    assert!(matches!(
        decoded_gate,
        DynamicUiBlock::ApprovalGate { approval_id, .. } if approval_id == "apr-99"
    ));
}

#[test]
fn parses_webview_surface_payloads_and_rejects_unsafe_urls() {
    let block: DynamicUiBlock = OpenUiLangParser::compile_to_block(
        "root = WebView(\"https://example.com\", \"Example Docs\", 480, true)",
        false,
    )
    .expect("parses openui webview");
    assert_eq!(block.component_kind(), "live_euv_app");
    assert_eq!(
        DynamicUiBlock::find_auto_open_webview(&block),
        Some((
            "https://example.com".to_string(),
            "Example Docs".to_string()
        ))
    );
    let encoded: String = to_string(&block).expect("serialize webview");
    let decoded: DynamicUiBlock = from_str(&encoded).expect("deserialize webview");
    assert_eq!(decoded, block);
    let bad_block: DynamicUiBlock = DynamicUiBlock::WebViewSurface {
        title: "Bad".to_string(),
        url: "javascript:alert(1)".to_string(),
        height_px: 420.0,
        auto_open_sheet: false,
    };
    assert!(DynamicUiBlock::validate_block(&bad_block).is_err());
    let fenced: &str = "Opening live page:\n```openui\nroot = WebView(\"https://www.rust-lang.org\", \"Rust\", 420, true)\n```";
    let segs: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(fenced);
    assert_eq!(segs.get_ui_block_count(), 1);
}

#[test]
fn parses_and_roundtrips_live_euv_app_with_components_and_logic() {
    let spec_json: &str = r#"{
        "component": "live_euv_app",
        "app_id": "calc-browser",
        "title": "Interactive Calculator & Browser",
        "initial_state": {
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
        "handlers": {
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
    let block: DynamicUiBlock = from_str(spec_json).expect("parses live app");
    assert!(DynamicUiBlock::validate_block(&block).is_ok());
    assert_eq!(block.component_kind(), "live_euv_app");
    let encoded: String = to_string(&block).expect("serialize live app");
    let decoded: DynamicUiBlock = from_str(&encoded).expect("deserialize live app");
    assert_eq!(decoded, block);
}

#[test]
fn evaluates_sandboxed_dynamic_expressions_and_templates() {
    let mut state: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = state.insert("count".to_string(), Value::from(7));
    let _: Option<Value> = state.insert("price".to_string(), Value::from(3.456));
    let _: Option<Value> = state.insert("name".to_string(), Value::from("euv-agent"));
    let _: Option<Value> = state.insert("active".to_string(), Value::from(true));
    let math_res: Value =
        DynamicUiBlock::evaluate_expr("(state.count + 3) * 4 / 2 - 5 % 3", &state)
            .expect("math expr");
    assert_eq!(math_res, Value::from(18));
    let round_res: Value =
        DynamicUiBlock::evaluate_expr("round(state.price, 2)", &state).expect("round expr");
    assert_eq!(round_res, Value::from(3.46));
    let len_res: Value =
        DynamicUiBlock::evaluate_expr("len({{state.name}})", &state).expect("len expr");
    assert_eq!(len_res, Value::from(9));
    let cmp_res: Value = DynamicUiBlock::evaluate_expr(
        "state.count >= 7 && !false && (state.name == 'euv-agent')",
        &state,
    )
    .expect("bool expr");
    assert_eq!(cmp_res, Value::Bool(true));
    let concat_res: Value =
        DynamicUiBlock::evaluate_expr("'Count=' + state.count", &state).expect("concat expr");
    assert_eq!(concat_res, Value::from("Count=7"));
    let templated: String =
        DynamicUiBlock::interpolate_template("App {{state.name}} has {{count}} items", &state);
    assert_eq!(templated, "App euv-agent has 7 items");
    assert!(DynamicUiBlock::evaluate_expr("10 / 0", &state).is_err());
    assert!(DynamicUiBlock::evaluate_expr("unknown_fn(1)", &state).is_err());
}

#[test]
fn dynamic_expressions_cover_unary_null_string_ordering_and_depth_errors() {
    let state: BTreeMap<String, Value> = BTreeMap::new();
    assert_eq!(
        DynamicUiBlock::evaluate_expr("+7", &state),
        Ok(Value::from(7))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("null", &state),
        Ok(Value::Null)
    );
    let comparisons: [(&str, bool); 3] = [
        ("'alpha' < 'beta'", true),
        ("'alpha' == 'alpha'", true),
        ("'beta' > 'alpha'", true),
    ];
    for (expr, expected) in comparisons {
        assert_eq!(
            DynamicUiBlock::evaluate_expr(expr, &state),
            Ok(Value::Bool(expected)),
            "{expr}"
        );
    }
    let depth: usize = MAX_DYNAMIC_EXPR_DEPTH + 1;
    let nested: String = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
    assert!(DynamicUiBlock::evaluate_expr(&nested, &state).is_err());
}

#[test]
fn rejects_live_euv_app_exceeding_nesting_depth_limit() {
    let mut node: EuvDynamicNode = EuvDynamicNode::Text {
        id: String::new(),
        text: "leaf".to_string(),
        muted: false,
        monospace: false,
        on_click_action: String::new(),
    };
    for _ in 0..20 {
        node = EuvDynamicNode::Column {
            id: String::new(),
            gap: 4.0,
            children: vec![node],
            on_click_action: String::new(),
        };
    }
    let deep_app: DynamicUiBlock = DynamicUiBlock::LiveEuvApp {
        app_id: "deep".to_string(),
        title: "Too Deep".to_string(),
        initial_state: BTreeMap::new(),
        root: Box::new(node),
        handlers: BTreeMap::new(),
    };
    assert!(DynamicUiBlock::validate_block(&deep_app).is_err());
}

#[test]
fn parses_enriched_control_flow_gpu_nodes_array_ops_fences_and_aliases() {
    let fenced_payload: &str = r##"{
            "component": "live_euv_app",
            "app_id": "enriched-studio",
            "title": "Enriched Euv Studio",
            "initial_state": {
                "show_details": true,
                "step": 1,
                "tasks": [
                    { "title": "Build GPU Canvas", "done": false },
                    { "title": "Wire 3D Viewport", "done": true }
                ]
            },
            "root": {
                "type": "column",
                "gap": 10,
                "children": [
                    {
                        "type": "row",
                        "wrap": true,
                        "children": [
                            { "type": "stat", "label": "Tasks", "value": "{{len(state.tasks)}}", "delta": "+2", "tone": "primary" },
                            { "type": "button", "label": "Add Task", "variant": "primary", "action_id": "add" },
                            { "type": "button", "label": "Reset", "variant": "outline", "action_id": "reset" }
                        ]
                    },
                    { "type": "steps", "items": ["Design", "Build", "Verify"], "active_expr": "state.step" },
                    {
                        "type": "conditional",
                        "when_expr": "state.show_details",
                        "then_nodes": [
                            {
                                "type": "collapsible",
                                "title": "Metadata & Visuals",
                                "default_open": true,
                                "children": [
                                    {
                                        "type": "key_value",
                                        "items": [
                                            { "key": "Engine", "value": "euv GPU" },
                                            { "key": "Step", "value": "{{state.step}}" }
                                        ]
                                    },
                                    {
                                        "type": "canvas2d",
                                        "width": 320,
                                        "height": 160,
                                        "background": "#101828",
                                        "commands": [
                                            { "op": "rect", "x": 10, "y": 10, "w": 60, "h": 30, "radius": 6, "tone": "primary" },
                                            { "op": "circle", "cx": 110, "cy": 40, "r": 16, "tone": "success" },
                                            { "op": "line", "x1": 10, "y1": 80, "x2": 200, "y2": 80, "width": 2, "tone": "warning" },
                                            { "op": "polyline", "points": [[20, 120], [80, 95], [150, 130], [220, 100]], "width": 2, "tone": "primary" },
                                            { "op": "text", "x": 14, "y": 140, "text": "Count={{len(state.tasks)}}", "size": 12, "tone": "neutral" }
                                        ]
                                    },
                                    {
                                        "type": "viewport3d",
                                        "title": "Interactive Cube",
                                        "shape": "cube",
                                        "accent_hex": "#3b82f6",
                                        "auto_rotate": true
                                    }
                                ]
                            }
                        ],
                        "else_nodes": [
                            { "type": "text", "text": "Hidden", "muted": true }
                        ]
                    },
                    {
                        "type": "repeat",
                        "items_key": "tasks",
                        "item_var": "task",
                        "index_var": "idx",
                        "empty_text": "No tasks yet",
                        "template": {
                            "type": "row",
                            "children": [
                                { "type": "text", "text": "{{idx}}: {{task.title}} ({{task.done}})" },
                                { "type": "button", "label": "Toggle", "action_id": "toggle_task" },
                                { "type": "button", "label": "Rename", "action_id": "rename_task" },
                                { "type": "button", "label": "Delete", "variant": "destructive", "action_id": "remove_task" }
                            ]
                        }
                    }
                ]
            },
            "handlers": {
                "add": [
                    { "op": "append_item", "key": "tasks", "value_expr": "{\"title\":\"Ship\",\"done\":false}" }
                ],
                "toggle_task": [
                    { "op": "toggle_item_field", "key": "tasks", "index_expr": "idx", "field": "done" }
                ],
                "rename_task": [
                    { "op": "update_item_field", "key": "tasks", "index_expr": "idx", "field": "title", "value_expr": "'Done #' + idx" }
                ],
                "remove_task": [
                    { "op": "remove_item", "key": "tasks", "index_expr": "idx" }
                ],
                "reset": [
                    { "op": "reset_state" }
                ]
            }
        }"##;
    let block: DynamicUiBlock = from_str(fenced_payload).expect("parses canonical enriched app");
    assert!(DynamicUiBlock::validate_block(&block).is_ok());
    assert_eq!(block.component_kind(), "live_euv_app");
    let DynamicUiBlock::LiveEuvApp { root, handlers, .. } = &block else {
        panic!("expected LiveEuvApp");
    };
    let EuvDynamicNode::Column { children, .. } = root.as_ref() else {
        panic!("vstack should normalize to Column");
    };
    assert_eq!(children.len(), 4);
    assert!(matches!(children[0], EuvDynamicNode::Row { .. }));
    assert!(matches!(children[1], EuvDynamicNode::Steps { .. }));
    assert!(matches!(children[2], EuvDynamicNode::Conditional { .. }));
    assert!(matches!(children[3], EuvDynamicNode::Repeat { .. }));
    assert!(matches!(
        handlers
            .get("add")
            .and_then(|v: &Vec<DynamicLogicOp>| v.first()),
        Some(DynamicLogicOp::AppendItem { .. })
    ));
    assert!(matches!(
        handlers
            .get("toggle_task")
            .and_then(|v: &Vec<DynamicLogicOp>| v.first()),
        Some(DynamicLogicOp::ToggleItemField { .. })
    ));
    assert!(matches!(
        handlers
            .get("rename_task")
            .and_then(|v: &Vec<DynamicLogicOp>| v.first()),
        Some(DynamicLogicOp::UpdateItemField { .. })
    ));
    assert!(matches!(
        handlers
            .get("remove_task")
            .and_then(|v: &Vec<DynamicLogicOp>| v.first()),
        Some(DynamicLogicOp::RemoveItem { .. })
    ));
    assert!(matches!(
        handlers
            .get("reset")
            .and_then(|v: &Vec<DynamicLogicOp>| v.first()),
        Some(DynamicLogicOp::ResetState)
    ));
    let shapes: [&str; 5] = ["cube", "octahedron", "sphere", "torus", "pyramid"];
    for shape_name in shapes {
        let shape_json: String = format!(
            "{{\"component\":\"live_euv_app\",\"app_id\":\"shape-{shape_name}\",\"title\":\"Shape\",\"root\":{{\"type\":\"viewport3d\",\"title\":\"Shape\",\"shape\":\"{shape_name}\",\"accent_hex\":\"#10b981\",\"auto_rotate\":false}}}}"
        );
        let parsed_shape: DynamicUiBlock = from_str(&shape_json).unwrap();
        assert!(DynamicUiBlock::validate_block(&parsed_shape).is_ok());
    }
    let encoded: String = to_string(&block).unwrap();
    let decoded: DynamicUiBlock = from_str(&encoded).unwrap();
    assert_eq!(decoded, block);
}

#[test]
fn evaluates_ternary_indexing_array_literals_and_new_builtins() {
    let mut state: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = state.insert(
        "items".to_string(),
        from_str("[{\"name\":\"Alpha\",\"score\":10,\"ok\":true},{\"name\":\"Beta\",\"score\":25,\"ok\":false},{\"name\":\"Gamma\",\"score\":15,\"ok\":true}]").unwrap(),
    );
    let _: Option<Value> = state.insert("nums".to_string(), from_str("[2, 4, 6, 8]").unwrap());
    let _: Option<Value> = state.insert("tag".to_string(), Value::from("euv-agent-runtime"));
    assert_eq!(
        DynamicUiBlock::evaluate_expr("state.items[1].name", &state),
        Ok(Value::from("Beta"))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("state.items[0].score > 5 ? 'high' : 'low'", &state),
        Ok(Value::from("high"))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("sum(state.nums)", &state),
        Ok(Value::from(20))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("avg(state.nums)", &state),
        Ok(Value::from(5))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("contains(state.tag, 'agent')", &state),
        Ok(Value::Bool(true))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("join(split(state.tag, '-'), '_')", &state),
        Ok(Value::from("euv_agent_runtime"))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("pluck(state.items, 'name')", &state),
        Ok(from_str("[\"Alpha\",\"Beta\",\"Gamma\"]").unwrap())
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("count_where(state.items, 'ok', true)", &state),
        Ok(Value::from(2))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("len(filter_eq(state.items, 'ok', true))", &state),
        Ok(Value::from(2))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("[1, 2, 3][2]", &state),
        Ok(Value::from(3))
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("clamp(120, 0, 100)", &state),
        Ok(Value::from(100))
    );
}

#[test]
fn executes_complex_dynamic_logic_pipeline_with_loops_transforms_handlers_and_events() {
    let mut state: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = state.insert(
        "items".to_string(),
        from_str("[{\"id\":1,\"title\":\"B\",\"score\":20},{\"id\":2,\"title\":\"A\",\"score\":50},{\"id\":3,\"title\":\"C\",\"score\":5}]").unwrap(),
    );
    let _: Option<Value> = state.insert("total".to_string(), Value::from(0));
    let _: Option<Value> = state.insert(
        "profile".to_string(),
        from_str("{\"meta\":{\"clicks\":0}}").unwrap(),
    );
    let mut handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    let _: Option<Vec<DynamicLogicOp>> = handlers.insert(
        "bump".to_string(),
        vec![DynamicLogicOp::SetPath {
            path: "profile.meta.clicks".to_string(),
            value_expr: "state.profile.meta.clicks + 1".to_string(),
        }],
    );
    let ops: Vec<DynamicLogicOp> = from_str(r#"[
        {"op":"filter_items","source_key":"items","target_key":"top_items","item_var":"it","predicate_expr":"it.score >= 10"},
        {"op":"sort_items","key":"top_items","by_field":"score","descending":true},
        {"op":"map_items","source_key":"top_items","target_key":"labels","item_var":"it","value_expr":"it.title + ':' + it.score"},
        {"op":"for_each","items_expr":"state.top_items","item_var":"it","index_var":"i","ops":[
            {"op":"eval_expr","target_key":"total","expr":"state.total + it.score"}
        ]},
        {"op":"call_handler","handler_id":"bump"},
        {"op":"emit_event","event_type":"custom","target_id":"list-1","payload_expr":"$event.clicked_label"},
        {"op":"return","value_expr":"state.total"}
    ]"#).expect("valid ops");
    let mut locals: BTreeMap<String, Value> = BTreeMap::new();
    let ev: Value = from_str("{\"clicked_label\":\"A\"}").unwrap();
    let _: Option<Value> = locals.insert(DYNAMIC_EVENT_VAR.to_string(), ev.clone());
    let _: Option<Value> = locals.insert(DYNAMIC_EVENT_DOLLAR_VAR.to_string(), ev);
    let report: DynamicLogicExecutionReport = DynamicUiBlock::execute_logic_pipeline(
        &ops,
        &state,
        &handlers,
        &BTreeMap::new(),
        &locals,
        "demo-app",
    );
    assert!(
        report.try_get_error().is_none(),
        "{:?}",
        report.try_get_error()
    );
    assert_eq!(report.get_result(), &Value::from(70));
    assert_eq!(report.get_state().get("total"), Some(&Value::from(70)));
    assert_eq!(
        report.get_state().get("labels"),
        Some(&from_str("[\"A:50\",\"B:20\"]").unwrap())
    );
    assert_eq!(
        DynamicUiBlock::evaluate_expr("state.profile.meta.clicks", report.get_state()),
        Ok(Value::from(1))
    );
    assert_eq!(report.get_emitted_events().len(), 1);
    assert_eq!(
        report.get_emitted_events()[0].get_payload(),
        &Value::from("A")
    );

    let infinite_ops: Vec<DynamicLogicOp> = vec![DynamicLogicOp::While {
        condition_expr: "true".to_string(),
        max_iterations: 5000,
        ops: vec![DynamicLogicOp::Increment {
            key: "total".to_string(),
            delta: 1.0,
        }],
    }];
    let err_report: DynamicLogicExecutionReport = DynamicUiBlock::execute_logic_pipeline(
        &infinite_ops,
        &state,
        &handlers,
        &BTreeMap::new(),
        &BTreeMap::new(),
        "demo-app",
    );
    assert!(err_report.try_get_error().is_some());
    assert_eq!(err_report.get_state(), &state);
}

#[test]
fn dynamic_logic_pipeline_rolls_back_state_and_side_effects_on_error() {
    let mut state: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = state.insert("count".to_string(), Value::from(10));
    let failing_ops: Vec<DynamicLogicOp> = vec![
        DynamicLogicOp::Increment {
            key: "count".to_string(),
            delta: 5.0,
        },
        DynamicLogicOp::CopyText {
            text_expr: "'should-not-emit'".to_string(),
        },
        DynamicLogicOp::EmitEvent {
            event_type: "custom".to_string(),
            target_id: "card-1".to_string(),
            payload_expr: "state.count".to_string(),
        },
        DynamicLogicOp::RunScript {
            code: "let broken = ;".to_string(),
            compiled: CompiledScriptCache::default(),
        },
        DynamicLogicOp::Increment {
            key: "count".to_string(),
            delta: 99.0,
        },
    ];
    let empty_handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    let empty_map: BTreeMap<String, Value> = BTreeMap::new();
    let mut committed_effects: Vec<DynamicLogicSideEffect> = Vec::new();
    let report: DynamicLogicExecutionReport = execute_dynamic_logic_pipeline_with_effects(
        &failing_ops,
        &state,
        (&empty_handlers, &empty_map, &empty_map, "tx-app"),
        0,
        &mut |effect: DynamicLogicSideEffect| {
            committed_effects.push(effect);
        },
    );
    assert!(report.try_get_error().is_some());
    assert_eq!(report.get_state().get("count"), Some(&Value::from(10)));
    assert!(report.get_toasts().is_empty());
    assert!(report.get_emitted_events().is_empty());
    assert!(committed_effects.is_empty());
    let ok_ops: Vec<DynamicLogicOp> = vec![
        DynamicLogicOp::Increment {
            key: "count".to_string(),
            delta: 2.0,
        },
        DynamicLogicOp::CopyText {
            text_expr: "'ok-copied'".to_string(),
        },
    ];
    let ok_report: DynamicLogicExecutionReport = execute_dynamic_logic_pipeline_with_effects(
        &ok_ops,
        &state,
        (&empty_handlers, &empty_map, &empty_map, "tx-app"),
        0,
        &mut |effect: DynamicLogicSideEffect| {
            committed_effects.push(effect);
        },
    );
    assert!(ok_report.try_get_error().is_none());
    assert_eq!(ok_report.get_state().get("count"), Some(&Value::from(12)));
    assert_eq!(committed_effects.len(), 1);
}

#[test]
fn compiled_script_cache_reuses_arc_and_slot_vm_handles_nested_scopes_and_cow_fences() {
    let cache: CompiledScriptCache = CompiledScriptCache::default();
    let script_a: &str = "let acc = 0; let i = 0; while (i < 5) { let step = i * 2; acc = acc + step; i = i + 1; } state.sum = acc; let obj = { a: 1 }; obj.a = obj.a + acc; state.nested = obj.a;";
    let compiled_first: Arc<CompiledScript> = cache.get_or_compile(script_a).unwrap();
    let ptr_first: *const CompiledScript = Arc::as_ptr(&compiled_first);
    let compiled_second: Arc<CompiledScript> = cache.get_or_compile(script_a).unwrap();
    let ptr_second: *const CompiledScript = Arc::as_ptr(&compiled_second);
    assert_eq!(ptr_first, ptr_second);
    let state_init: BTreeMap<String, Value> = BTreeMap::new();
    let ev_empty: BTreeMap<String, Value> = BTreeMap::new();
    let exec_res: DynamicScriptExecResult =
        DynamicScriptVm::execute_compiled(&compiled_first, &state_init, &ev_empty, (320.0, 240.0))
            .unwrap();
    assert_eq!(exec_res.get_next_state().get("sum"), Some(&Value::from(20)));
    assert_eq!(
        exec_res.get_next_state().get("nested"),
        Some(&Value::from(21))
    );
    let script_b: &str = "let x = 7; state.sum = x * 3;";
    let compiled_b: Arc<CompiledScript> = cache.get_or_compile(script_b).unwrap();
    let exec_b: DynamicScriptExecResult =
        DynamicScriptVm::execute_compiled(&compiled_b, &state_init, &ev_empty, (320.0, 240.0))
            .unwrap();
    assert_eq!(exec_b.get_next_state().get("sum"), Some(&Value::from(21)));
    let crlf_md: &str = "Header\r\n```openui\r\nroot = Badge(\"OK\", \"success\")\r\n```\r\n```euv-ui\r\nnot-valid-json\r\n```\r\nTail";
    let parsed_crlf: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(crlf_md);
    assert_eq!(parsed_crlf.get_ui_block_count(), 1);
    assert!(!parsed_crlf.get_has_pending_ui_stream());
    let lf_md: &str = "Plain line one\nPlain line two\n";
    let parsed_lf: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(lf_md);
    assert_eq!(parsed_lf.get_ui_block_count(), 0);
    assert_eq!(parsed_lf.get_segments().len(), 1);
}
