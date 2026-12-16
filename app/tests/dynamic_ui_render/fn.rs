use super::*;

#[test]
fn renders_all_sixteen_dynamic_ai_ui_blocks_cleanly_in_euv_scene() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("dynui");
    seed_sample_workspace(&ws);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::Yolo,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let all_blocks: Vec<DynamicUiBlock> = vec![
        DynamicUiBlock::MetricGrid {
            title: "Telemetry".to_string(),
            items: vec![DynamicMetricItem::new(
                "Latency".to_string(),
                "1.2ms".to_string(),
                "p95".to_string(),
                DynamicTone::Success,
            )],
        },
        DynamicUiBlock::Callout {
            title: "Notice".to_string(),
            description: "Zero built-in skills active.".to_string(),
            tone: DynamicTone::Primary,
        },
        DynamicUiBlock::DataTable {
            title: "Agents".to_string(),
            columns: vec!["Name".to_string(), "State".to_string()],
            rows: vec![vec!["coder-1".to_string(), "Working".to_string()]],
        },
        DynamicUiBlock::Chart {
            title: "Throughput".to_string(),
            kind: DynamicChartKind::Bar,
            points: vec![
                DynamicChartDatum::new("T1".to_string(), 14.0),
                DynamicChartDatum::new("T2".to_string(), 28.0),
            ],
        },
        DynamicUiBlock::Diagram {
            title: "Flow".to_string(),
            mermaid_source: "flowchart LR\n  Mobile --> PC".to_string(),
        },
        DynamicUiBlock::CodePreview {
            title: "Snippet".to_string(),
            filename: "src/lib.rs".to_string(),
            language: "rust".to_string(),
            code: "pub fn ok() -> bool { true }".to_string(),
            highlight_lines: vec![1],
        },
        DynamicUiBlock::DiffPreview {
            title: "Patch".to_string(),
            old_title: "old".to_string(),
            new_title: "new".to_string(),
            old_text: "let x: u32 = 1;".to_string(),
            new_text: "let x: u32 = 2;".to_string(),
            side_by_side: false,
        },
        DynamicUiBlock::JsonInspector {
            title: "Payload".to_string(),
            json_source: "{\"yolo\":true,\"builtins\":0}".to_string(),
        },
        DynamicUiBlock::Questionnaire {
            id: "q-1".to_string(),
            prompt: "Select deployment target?".to_string(),
            options: vec!["PC".to_string(), "Mobile".to_string()],
        },
        DynamicUiBlock::ActionPanel {
            title: "Actions".to_string(),
            subtitle: "Single primary enforced".to_string(),
            actions: vec![
                DynamicActionItem::new(
                    "Status".to_string(),
                    "/status".to_string(),
                    DynamicButtonVariant::Primary,
                ),
                DynamicActionItem::new(
                    "Help".to_string(),
                    "/help".to_string(),
                    DynamicButtonVariant::Outline,
                ),
            ],
        },
        DynamicUiBlock::WorkflowSteps {
            title: "Pipeline".to_string(),
            labels: vec!["Scan".to_string(), "Edit".to_string(), "Verify".to_string()],
            active_index: 1,
        },
        DynamicUiBlock::ExecutionTrace {
            title: "Spans".to_string(),
            spans: vec![DynamicTraceSpan::new(
                "rpc.call".to_string(),
                2.4,
                0.0,
                0.6,
                DynamicTone::Success,
            )],
        },
        DynamicUiBlock::ProgressCard {
            title: "Clone".to_string(),
            detail: "Fetching objects".to_string(),
            progress: 0.75,
            tone: DynamicTone::Primary,
        },
        DynamicUiBlock::KeyValues {
            title: "Device".to_string(),
            items: vec![DynamicKeyValue::new("Role".to_string(), "Peer".to_string())],
        },
        DynamicUiBlock::ApprovalGate {
            approval_id: "apr-demo".to_string(),
            title: "Confirm Command".to_string(),
            command_or_path: "cargo test".to_string(),
            risk_summary: "Runs workspace suite".to_string(),
            allow_yolo_shortcut: true,
        },
        DynamicUiBlock::SwarmSummary {
            title: "Swarm".to_string(),
            goal: "Parallel audit".to_string(),
            active_workers: 2,
            waiting_workers: 1,
            completed_tasks: 0,
        },
    ];
    assert_eq!(all_blocks.len(), 16);
    for block in all_blocks.iter() {
        assert!(DynamicUiBlock::validate_block(block).is_ok());
    }
    let _: bool = state.get_dynamic_blocks().set(all_blocks);
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() > 20);
    assert!(stats.get_draw_commands() > 20);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Dynamic AI UI anomaly errors: {:?}",
        report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn renders_enriched_live_euv_app_nodes_executes_array_ops_and_client_controls() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("dynui-enriched-home");
    let ws: PathBuf = make_app_temp_dir("dynui-enriched-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        840,
        ws.clone(),
        PermissionMode::Yolo,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let payload: Value = from_str(
        r##"{
            "type": "live_euv_app",
            "app_id": "studio-rich",
            "title": "GPU Widget Studio",
            "initial_state": {
                "show": true,
                "active_step": 1,
                "items": [
                    { "name": "Alpha", "done": false },
                    { "name": "Beta", "done": true }
                ]
            },
            "root": {
                "type": "column",
                "gap": 8,
                "children": [
                    { "type": "stat", "label": "Total Items", "value": "{{len(state.items)}}", "delta": "live", "tone": "success" },
                    { "type": "steps", "items": ["Plan", "Render", "Ship"], "active_expr": "state.active_step" },
                    {
                        "type": "conditional",
                        "when_expr": "state.show",
                        "then_nodes": [
                            {
                                "type": "collapsible",
                                "title": "Inspect 2D & 3D",
                                "default_open": true,
                                "children": [
                                    {
                                        "type": "key_value",
                                        "items": [
                                            { "key": "Renderer", "value": "euv DisplayList" },
                                            { "key": "Items", "value": "{{len(state.items)}}" }
                                        ]
                                    },
                                    {
                                        "type": "canvas2d",
                                        "width": 280,
                                        "height": 140,
                                        "background": "#0f172a",
                                        "commands": [
                                            { "op": "rect", "x": 8, "y": 8, "w": 64, "h": 28, "radius": 4, "tone": "primary" },
                                            { "op": "circle", "cx": 110, "cy": 32, "r": 16, "tone": "success" },
                                            { "op": "line", "x1": 10, "y1": 70, "x2": 220, "y2": 70, "width": 2, "tone": "warning" },
                                            { "op": "polyline", "points": [[16, 110], [72, 85], [140, 118], [210, 90]], "width": 2, "tone": "primary" },
                                            { "op": "text", "x": 12, "y": 120, "text": "N={{len(state.items)}}", "size": 12, "tone": "neutral" }
                                        ]
                                    },
                                    {
                                        "type": "viewport3d",
                                        "title": "3D Octahedron",
                                        "shape": "octahedron",
                                        "accent_hex": "#22c55e",
                                        "auto_rotate": false
                                    }
                                ]
                            }
                        ],
                        "else_nodes": [
                            { "type": "text", "text": "Collapsed", "muted": true }
                        ]
                    },
                    {
                        "type": "repeat",
                        "items_key": "items",
                        "item_var": "item",
                        "index_var": "index",
                        "empty_text": "No items",
                        "template": {
                            "type": "row",
                            "children": [
                                { "type": "text", "text": "#{{index}} {{item.name}} [{{item.done}}]" }
                            ]
                        }
                    }
                ]
            },
            "handlers": {}
        }"##,
    )
    .unwrap();
    let block: DynamicUiBlock = DynamicUiBlock::parse_payload(&payload).unwrap();
    let _: bool = state.get_dynamic_blocks().set(vec![block]);
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() > 25);
    assert!(stats.get_draw_commands() > 30);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Enriched LiveEuvApp anomaly errors: {:?}",
        report.get_findings()
    );

    let mut init_map: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = init_map.insert(
        "items".to_string(),
        from_str::<Value>(r#"[{"name":"A","done":false}]"#).unwrap(),
    );
    let app_sig: Signal<BTreeMap<String, Value>> = Signal::new(init_map.clone());
    let toast_sig: Signal<String> = Signal::new(String::new());
    let init_rc: Rc<BTreeMap<String, Value>> = Rc::new(init_map);
    let locals: BTreeMap<String, Value> = BTreeMap::new();
    let ops: Vec<DynamicLogicOp> = vec![
        DynamicLogicOp::AppendItem {
            key: "items".to_string(),
            value_expr: r#"{"name":"B","done":false}"#.to_string(),
        },
        DynamicLogicOp::ToggleItemField {
            key: "items".to_string(),
            index_expr: "1".to_string(),
            field: "done".to_string(),
        },
        DynamicLogicOp::UpdateItemField {
            key: "items".to_string(),
            index_expr: "0".to_string(),
            field: "name".to_string(),
            value_expr: "'Alpha-Updated'".to_string(),
        },
    ];
    execute_dynamic_logic_ops_with_context(&ops, app_sig, toast_sig, &state, 0, &init_rc, &locals);
    let mutated: BTreeMap<String, Value> = app_sig.get_untracked();
    let arr: &Vec<Value> = mutated.get("items").unwrap().as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["name"], Value::String("Alpha-Updated".to_string()));
    assert_eq!(arr[1]["done"], Value::Bool(true));

    let rm_ops: Vec<DynamicLogicOp> = vec![DynamicLogicOp::RemoveItem {
        key: "items".to_string(),
        index_expr: "0".to_string(),
    }];
    execute_dynamic_logic_ops_with_context(
        &rm_ops, app_sig, toast_sig, &state, 0, &init_rc, &locals,
    );
    assert_eq!(
        app_sig
            .get_untracked()
            .get("items")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let reset_ops: Vec<DynamicLogicOp> = vec![DynamicLogicOp::ResetState];
    execute_dynamic_logic_ops_with_context(
        &reset_ops, app_sig, toast_sig, &state, 0, &init_rc, &locals,
    );
    let after_reset: BTreeMap<String, Value> = app_sig.get_untracked();
    assert_eq!(
        after_reset.get("items").unwrap().as_array().unwrap()[0]["name"],
        Value::String("A".to_string())
    );

    let locale_res: Value = state
        .execute_client_control_action(ClientControlAction::SetLocale {
            locale: AppLocale::Ja,
        })
        .unwrap();
    assert_eq!(locale_res["ok"], Value::Bool(true));
    assert_eq!(state.active_locale_untracked(), AppLocale::Ja);

    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Export token sk-proj-1234567890abcdef1234567890abcdef".to_string(),
        Vec::new(),
    );
    let export_res: Value = state
        .execute_client_control_action(ClientControlAction::ExportThread {
            format: ClientExportFormat::Markdown,
        })
        .unwrap();
    assert_eq!(export_res["ok"], Value::Bool(true));
    let exported_path: PathBuf = PathBuf::from(export_res["path"].as_str().unwrap());
    assert!(exported_path.exists());
    let exported_text: String = fs::read_to_string(&exported_path).unwrap();
    assert!(!exported_text.contains("sk-proj-1234567890abcdef"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
