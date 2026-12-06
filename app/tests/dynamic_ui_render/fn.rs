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
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
        assert!(validate_dynamic_ui_block(block).is_ok());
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
