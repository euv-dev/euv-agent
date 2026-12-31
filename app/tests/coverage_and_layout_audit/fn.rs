use super::*;

fn collect_audit_errors(app: &App, tag: &str) -> Vec<String> {
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    report
        .get_findings()
        .iter()
        .filter(|finding: &&UiAnomalyFinding| finding.get_severity() == UiAnomalySeverity::Error)
        .map(|finding: &UiAnomalyFinding| format!("[{tag}] {finding:?}"))
        .collect()
}

fn find_button_center_by_text(app: &App, needle: &str) -> Option<(f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched_a11y: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_label() == needle || a.get_label().contains(needle)
                });
                let matched_text: bool = match node.get_kind() {
                    NodeKind::Text(txt) => txt.trim() == needle,
                    _ => false,
                };
                if !matched_a11y && !matched_text {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 4.0
                    && rect.get_height() > 4.0
                {
                    return Some((
                        rect.get_x() + rect.get_width() * 0.5,
                        rect.get_y() + rect.get_height() * 0.5,
                    ));
                }
            }
            None
        },
        None,
    )
}

fn click_point(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

#[test]
fn mobile_boot_hooks_and_state_management_apis_work_deterministically() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("mobile-boot-state");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        412,
        915,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!AgentClientState::has_mobile_background_work(&state));
    let _: bool = AgentClientState::on_mobile_foreground_resume(&state);
    let alt_ws: PathBuf = ws.join("alt-ws");
    fs::create_dir_all(&alt_ws).unwrap();
    assert!(AgentClientState::on_mobile_workspace_directory_picked(
        &state,
        alt_ws.to_string_lossy().as_ref()
    ));
    assert!(!AgentClientState::on_mobile_workspace_directory_picked(
        &state, "   "
    ));
    assert!(!AgentClientState::on_mobile_qr_code_scanned(&state, "   "));
    assert!(AgentClientState::on_mobile_qr_code_scanned(
        &state,
        "not-a-valid-qr"
    ));
    let qr_payload: String =
        "euv-agent://pair?v=1&endpoint=http%3A%2F%2F127.0.0.1%3A9999&token=tok-1&name=Desktop"
            .to_string();
    let _: bool = AgentClientState::on_mobile_qr_code_scanned(&state, &qr_payload);
    let next_home: PathBuf = ws.join("migrated-home");
    fs::create_dir_all(&next_home).unwrap();
    assert!(AgentClientState::on_mobile_persistent_storage_ready(
        &state,
        next_home.to_string_lossy().as_ref()
    ));
    assert!(!AgentClientState::on_mobile_persistent_storage_ready(
        &state, "   "
    ));
    let _: bool =
        AgentClientState::on_mobile_vision_frame_captured(&state, "camera", "front", "AAAA");
    assert!(!state.client_config_path_display().is_empty());
    assert!(!state.secrets_vault_path_display().is_empty());
    assert!(!state.active_preferences_path().to_string_lossy().is_empty());
    assert!(
        !state
            .active_schedule_config_path()
            .to_string_lossy()
            .is_empty()
    );
    assert!(
        !state
            .active_voice_config_path()
            .to_string_lossy()
            .is_empty()
    );
    let active_tid: String = state.get_active_thread_id().get_untracked();
    assert!(state.rename_thread(&active_tid, "Renamed Thread"));
    assert!(!state.rename_thread(&active_tid, "   "));
    assert!(!state.rename_thread("nonexistent-thread", "Other"));
    state.create_new_thread();
    let second_tid: String = state.get_active_thread_id().get_untracked();
    assert!(state.delete_thread(&second_tid));
    assert!(!state.delete_thread("nonexistent-thread"));
    state.clear_pending_attachments();
    state.select_analytics_granularity(AnalyticsGranularity::Hour);
    state.select_analytics_granularity(AnalyticsGranularity::Month);
    state.select_analytics_model_filter(Some("gpt-4.1".to_string()));
    state.select_analytics_model_filter(None);
    assert!(!state.is_top_overlay(OverlayLayer::SettingsModal));
    assert!(!state.is_scheduled_task_running("no-task"));
    assert!(!state.cancel_scheduled_task_run("no-task"));
    let _: Result<String, String> = state.toggle_a2a_server();
    let _: Result<String, String> = state.toggle_a2a_server();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn live_euv_app_renders_all_widget_nodes_and_logic_ops_with_zero_anomalies() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("dyn-ui-all-nodes");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Linux,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let app_state_sig: Signal<BTreeMap<String, Value>> = Signal::new(BTreeMap::from([
        ("count".to_string(), json!(2)),
        ("flag".to_string(), json!(false)),
        (
            "tasks".to_string(),
            json!([{"title":"Audit","done":false},{"title":"Ship","done":true}]),
        ),
    ]));
    let toast_sig: Signal<String> = Signal::new(String::new());
    let ops: Vec<DynamicLogicOp> = vec![
        DynamicLogicOp::Increment {
            key: "count".to_string(),
            delta: 3.0,
        },
        DynamicLogicOp::Increment {
            key: "count".to_string(),
            delta: -1.0,
        },
        DynamicLogicOp::ToggleState {
            key: "flag".to_string(),
        },
        DynamicLogicOp::SetState {
            key: "label".to_string(),
            value: json!("ready"),
        },
        DynamicLogicOp::AppendItem {
            key: "tasks".to_string(),
            value_expr: "'Verify'".to_string(),
        },
        DynamicLogicOp::ToggleItemField {
            key: "tasks".to_string(),
            index_expr: "0".to_string(),
            field: "done".to_string(),
        },
        DynamicLogicOp::UpdateItemField {
            key: "tasks".to_string(),
            index_expr: "0".to_string(),
            field: "title".to_string(),
            value_expr: "'Audited'".to_string(),
        },
        DynamicLogicOp::RemoveItem {
            key: "tasks".to_string(),
            index_expr: "1".to_string(),
        },
        DynamicLogicOp::If {
            condition_expr: "count >= 4".to_string(),
            then_ops: vec![DynamicLogicOp::Toast {
                message_expr: "'count=' + count".to_string(),
            }],
            else_ops: Vec::new(),
        },
    ];
    execute_dynamic_logic_ops(&ops, app_state_sig, toast_sig, &state, 0);
    assert_eq!(app_state_sig.get_untracked().get("count"), Some(&json!(4)));
    assert_eq!(
        app_state_sig.get_untracked().get("flag"),
        Some(&json!(true))
    );
    assert!(toast_sig.get_untracked().contains("count=4"));
    let live_spec_json: &str = r##"{
        "component": "live_euv_app",
        "app_id": "showcase-full",
        "title": "Full Widget Showcase",
        "initial_state": {
            "count": 2,
            "active_tab": 0,
            "step_idx": 1,
            "enabled": true,
            "slider_val": 60,
            "choice": "Beta",
            "query": "hello",
            "items": [{"name":"Alpha","done":false},{"name":"Beta","done":true}],
            "empty_list": []
        },
        "handlers": {
            "inc": [{"op": "increment", "key": "count", "delta": 1}, {"op": "toast", "message_expr": "'Tick ' + count"}],
            "reset": [{"op": "reset_state"}]
        },
        "root": {
            "type": "column",
            "gap": 8,
            "children": [
                {"type": "heading", "text": "Dashboard {{count}}", "level": 2},
                {"type": "text", "text": "Choice: {{choice}} ({{query}})", "muted": true},
                {"type": "divider"},
                {"type": "row", "gap": 8, "wrap": true, "children": [
                    {"type": "badge", "label": "Live", "tone": "success"},
                    {"type": "button", "label": "+1", "tone": "primary", "on_click": "inc"},
                    {"type": "button", "label": "Reset", "tone": "neutral", "on_click": "reset"}
                ]},
                {"type": "alert", "title": "System", "description": "Active count {{count}}", "tone": "primary"},
                {"type": "markdown", "source": "**Live** markdown with `count={{count}}`"},
                {"type": "code_block", "filename": "demo.rs", "language": "rust", "code": "fn ok() -> bool { true }"},
                {"type": "mermaid", "source": "flowchart LR\n  A --> B"},
                {"type": "chart", "title": "Metrics", "kind": "bar", "points": [{"label": "A", "value": 10.0}, {"label": "B", "value": 24.0}]},
                {"type": "table", "columns": ["Col", "Val"], "rows": [["Mode", "Auto"]]},
                {"type": "canvas", "width_px": 200, "height_px": 80, "ops": [
                    {"op": "rect", "x": 4, "y": 4, "w": 40, "h": 20, "color": "#38bdf8"},
                    {"op": "circle", "cx": 80, "cy": 24, "r": 12, "color": "#f472b6"},
                    {"op": "line", "x1": 10, "y1": 50, "x2": 180, "y2": 50, "width": 2, "color": "#22c55e"},
                    {"op": "text", "x": 12, "y": 68, "text": "Hi", "color": "#fff"}
                ]},
                {"type": "webview", "title": "Docs", "url": "https://example.com", "height_px": 140, "auto_open_sheet": false},
                {"type": "grid", "columns": 2, "gap": 8, "children": [
                    {"type": "stat", "label": "Count", "value": "{{count}}", "delta": "+1", "tone": "primary"},
                    {"type": "key_value", "items": [{"key": "Mode", "value": "{{choice}}"}, {"key": "Status", "value": "OK"}]}
                ]},
                {"type": "card", "title": "Interactive Controls", "subtitle": "All inputs", "children": [
                    {"type": "input", "state_key": "query", "placeholder": "Type here"},
                    {"type": "switch", "label": "Enabled", "state_key": "enabled"},
                    {"type": "slider", "label": "Progress", "state_key": "slider_val", "min": 0, "max": 100, "step": 5},
                    {"type": "select", "label": "Tier", "state_key": "choice", "options": ["Alpha", "Beta", "Gamma"]},
                    {"type": "progress", "label": "Completion", "value_expr": "slider_val"}
                ]},
                {"type": "steps", "items": ["Plan", "Build", "Verify"], "active_expr": "step_idx"},
                {"type": "collapsible", "title": "Details", "default_open": true, "children": [
                    {"type": "conditional", "when_expr": "enabled", "then_nodes": [
                        {"type": "text", "text": "Enabled branch active"}
                    ], "else_nodes": [
                        {"type": "text", "text": "Disabled branch"}
                    ]},
                    {"type": "repeat", "items_key": "items", "item_var": "item", "index_var": "idx", "template": {
                        "type": "text", "text": "{{idx}}: {{item.name}}"
                    }, "empty_text": "None"},
                    {"type": "repeat", "items_key": "empty_list", "template": {
                        "type": "text", "text": "Hidden"
                    }, "empty_text": "Empty fallback visible"}
                ]},
                {"type": "tabs", "state_key": "active_tab", "tabs": [
                    {"label": "2D", "children": [
                        {"type": "canvas2d", "width": 260, "height": 140, "background": "#1e293b", "commands": [
                            {"op": "rect", "x": 10, "y": 10, "w": 60, "h": 30, "radius": 4, "tone": "primary"},
                            {"op": "circle", "cx": 110, "cy": 50, "r": 20, "tone": "success"},
                            {"op": "line", "x1": 10, "y1": 80, "x2": 160, "y2": 80, "width": 2, "tone": "warning"},
                            {"op": "polyline", "points": [[10, 110], [60, 95], [120, 115]], "width": 2, "tone": "primary"},
                            {"op": "text", "x": 20, "y": 125, "text": "Chart OK", "size": 12, "tone": "neutral"}
                        ]}
                    ]},
                    {"label": "3D", "children": [
                        {"type": "viewport3d", "title": "3D Torus", "shape": "torus", "accent_hex": "#6366f1", "auto_rotate": false}
                    ]}
                ]},
                {"type": "scroll", "max_height_px": 140, "children": [
                    {"type": "viewport3d", "title": "Cube", "shape": "cube", "accent_hex": "#22c55e", "auto_rotate": false},
                    {"type": "viewport3d", "title": "Octa", "shape": "octahedron", "accent_hex": "#eab308", "auto_rotate": false},
                    {"type": "viewport3d", "title": "Sphere", "shape": "sphere", "accent_hex": "#ec4899", "auto_rotate": false},
                    {"type": "viewport3d", "title": "Pyramid", "shape": "pyramid", "accent_hex": "#06b6d4", "auto_rotate": false}
                ]}
            ]
        }
    }"##;
    let block: DynamicUiBlock = from_str::<DynamicUiBlock>(live_spec_json).unwrap();
    let msg_id: String = "msg-live-euv-all".to_string();
    let mut msg_blocks: BTreeMap<String, Vec<DynamicUiBlock>> =
        state.get_message_blocks().get_untracked();
    let _: Option<Vec<DynamicUiBlock>> = msg_blocks.insert(msg_id.clone(), vec![block]);
    let _: bool = state.get_message_blocks().set(msg_blocks);
    let mut msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    msgs.push(ChatMessageData::new(
        msg_id,
        ChatRole::Assistant,
        "Assistant".to_string(),
        "Interactive widget showcase mounted below.".to_string(),
        "12:00".to_string(),
    ));
    let _: bool = state.get_chat_messages().set(msgs);
    let _: FrameStats = settle_app_animations(&mut app);
    if let Some((bx, by)) = find_button_center_by_text(&app, "+1") {
        click_point(&mut app, bx, by);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    if let Some((tx, ty)) = find_button_center_by_text(&app, "3D") {
        click_point(&mut app, tx, ty);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    for (vw, vh) in [(1280_u32, 800_u32), (390_u32, 844_u32)] {
        app.dispatch_window_event(WindowEvent::Resized(
            app.get_window_state().get_id(),
            vw,
            vh,
            1.0,
        ));
        let _: FrameStats = settle_app_animations(&mut app);
        let v_light: Vec<String> = collect_audit_errors(&app, &format!("dyn-all-{vw}x{vh}-light"));
        assert!(v_light.is_empty(), "{v_light:?}");
        state.toggle_theme_mode();
        let _: FrameStats = settle_app_animations(&mut app);
        let v_dark: Vec<String> = collect_audit_errors(&app, &format!("dyn-all-{vw}x{vh}-dark"));
        assert!(v_dark.is_empty(), "{v_dark:?}");
        state.toggle_theme_mode();
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn multi_viewport_light_dark_layout_audit_across_schedules_swarm_skills_and_analytics() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("pages-layout-audit");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(ws.join(".agents/skills/demo-skill/references")).unwrap();
    fs::write(
        ws.join(".agents/skills/demo-skill/SKILL.md"),
        "---\nname: demo-skill\ndescription: Workspace demo skill\n---\n# Demo\n",
    )
    .unwrap();
    fs::write(
        ws.join(".agents/skills/demo-skill/references/guide.md"),
        "# Guide\n",
    )
    .unwrap();
    fs::create_dir_all(home.join(".agents/skills/demo-skill")).unwrap();
    fs::write(
        home.join(".agents/skills/demo-skill/SKILL.md"),
        "---\nname: demo-skill\ndescription: Global duplicate skill\n---\n# Global Demo\n",
    )
    .unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let mut sched: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-audit-1".to_string(),
        "Hourly Verification".to_string(),
        "Check workspace status".to_string(),
        3_600,
        true,
    );
    let mut run_ok: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-1".to_string(),
        "10:00".to_string(),
        "10:01".to_string(),
        "All checks passed".to_string(),
        1_250,
        ScheduledTaskRunState::Succeeded,
    );
    let _: &mut ScheduledTaskRunRecord = run_ok.set_retry_attempt(0);
    let mut run_fail: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-2".to_string(),
        "11:00".to_string(),
        "11:01".to_string(),
        "Step 2 failed".to_string(),
        65_000,
        ScheduledTaskRunState::Failed,
    );
    let _: &mut ScheduledTaskRunRecord = run_fail
        .set_error(Some("network timeout".to_string()))
        .set_retry_attempt(1);
    sched.record_run(run_ok);
    sched.record_run(run_fail);
    let _: bool = state.get_scheduled_tasks().set(vec![sched]);
    state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
    let _: FrameStats = settle_app_animations(&mut app);
    for btn_label in ["+ New Task", "Details", "run-1", "Copy"] {
        if let Some((bx, by)) = find_button_center_by_text(&app, btn_label) {
            click_point(&mut app, bx, by);
            let _: FrameStats = settle_app_animations(&mut app);
        }
    }
    state.select_plugin_view(VIEW_ID_BUILTIN_SWARM);
    let _: FrameStats = settle_app_animations(&mut app);
    for tab_label in ["+ Researcher", "Roster", "Board", "Profiles"] {
        if let Some((tx, ty)) = find_button_center_by_text(&app, tab_label) {
            click_point(&mut app, tx, ty);
            let _: FrameStats = settle_app_animations(&mut app);
        }
    }
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: FrameStats = settle_app_animations(&mut app);
    if let Some((fx, fy)) = find_button_center_by_text(&app, "1 file") {
        click_point(&mut app, fx, fy);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let views: [&str; 4] = [
        VIEW_ID_BUILTIN_SCHEDULES,
        VIEW_ID_BUILTIN_SWARM,
        VIEW_ID_BUILTIN_SKILLS,
        VIEW_ID_ANALYTICS,
    ];
    let viewports: [(u32, u32); 5] = [
        (320, 640),
        (412, 915),
        (768, 1024),
        (1280, 800),
        (1920, 1080),
    ];
    for view_id in views {
        state.select_plugin_view(view_id);
        for (vw, vh) in viewports {
            app.dispatch_window_event(WindowEvent::Resized(
                app.get_window_state().get_id(),
                vw,
                vh,
                1.0,
            ));
            let _: FrameStats = settle_app_animations(&mut app);
            let v_light: Vec<String> =
                collect_audit_errors(&app, &format!("{view_id}-{vw}x{vh}-light"));
            assert!(v_light.is_empty(), "{v_light:?}");
            state.toggle_theme_mode();
            let _: FrameStats = settle_app_animations(&mut app);
            let v_dark: Vec<String> =
                collect_audit_errors(&app, &format!("{view_id}-{vw}x{vh}-dark"));
            assert!(v_dark.is_empty(), "{v_dark:?}");
            state.toggle_theme_mode();
            let _: FrameStats = settle_app_animations(&mut app);
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn slash_commands_and_client_control_actions_cover_state_transitions_deterministically() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("slash-and-cc");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Linux,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    for cmd in [
        "/status",
        "/rules",
        "/skills",
        "/mcp",
        "/reload",
        "/diff",
        "/ls",
        "/read README.md",
        "/search euv",
        "/permissions ask",
        "/permissions plan",
        "/permissions auto",
        "/yolo on",
        "/yolo off",
        "/models",
        "/effort high",
        "/harness codex",
        "/charter",
        "/analytics",
        "/palette",
        "/theme",
        "/settings",
        "/plugins",
        "/voice",
        "/clear",
    ] {
        state.submit_user_input(cmd);
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let list_threads: Value = state
        .execute_client_control_action(ClientControlAction::ListThreads)
        .unwrap();
    assert!(list_threads.is_object() || list_threads.is_array());
    let created: Value = state
        .execute_client_control_action(ClientControlAction::CreateThread {
            title: Some("Audit Thread".to_string()),
            initial_message: Some("Bootstrap note".to_string()),
            execution_target: None,
        })
        .unwrap();
    let tid: String = created
        .get("thread_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    assert!(!tid.is_empty());
    let _: Value = state
        .execute_client_control_action(ClientControlAction::ReadThread {
            thread_id: tid.clone(),
            last_n: Some(5),
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::TakeoverThread {
            thread_id: tid,
            handoff_message: Some("Taking over".to_string()),
            switch_view: true,
        })
        .unwrap();
    let sched_created: Value = state
        .execute_client_control_action(ClientControlAction::ScheduleCreate {
            name: "Nightly".to_string(),
            prompt: "/status".to_string(),
            interval_secs: 3600,
            enabled: true,
        })
        .unwrap();
    let task_id: String = sched_created
        .get("task_id")
        .or_else(|| sched_created.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::ScheduleList)
        .unwrap();
    if !task_id.is_empty() {
        let _: Value = state
            .execute_client_control_action(ClientControlAction::ScheduleUpdate {
                task_id: task_id.clone(),
                name: Some("Nightly v2".to_string()),
                prompt: None,
                interval_secs: Some(7200),
                enabled: Some(false),
            })
            .unwrap();
        let _: Value = state
            .execute_client_control_action(ClientControlAction::ScheduleDelete { task_id })
            .unwrap();
    }
    let _: Value = state
        .execute_client_control_action(ClientControlAction::SetTheme {
            scheme: Some("linear".to_string()),
            mode: Some("dark".to_string()),
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::SwitchView {
            view_id: VIEW_ID_CORE_CHAT.to_string(),
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::OpenFile {
            path: "README.md".to_string(),
            mode: ClientFileOpenMode::Preview,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::TogglePane {
            pane: ClientPaneTarget::Right,
            open: true,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::TogglePane {
            pane: ClientPaneTarget::Left,
            open: true,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::ListPlugins)
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::TogglePlugin {
            plugin_id: PLUGIN_ID_BUILTIN_ANALYTICS.to_string(),
            enabled: false,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::TogglePlugin {
            plugin_id: PLUGIN_ID_BUILTIN_ANALYTICS.to_string(),
            enabled: true,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::ListModels)
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::SetPermissionMode {
            mode: PermissionMode::AutoSafe,
        })
        .unwrap();
    let compact_out: Value = state
        .execute_client_control_action(ClientControlAction::CompactContext {
            keep_ratio_pct: Some(25),
        })
        .unwrap();
    assert_eq!(
        compact_out.get("keep_ratio_pct").and_then(Value::as_u64),
        Some(25)
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_auto_compact_keep_ratio_pct(),
        25
    );
    let _: Value = state
        .execute_client_control_action(ClientControlAction::VoiceStop)
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::SetLocale {
            locale: AppLocale::Ja,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::SetLocale {
            locale: AppLocale::En,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::ExportThread {
            format: ClientExportFormat::Markdown,
        })
        .unwrap();
    let _: Value = state
        .execute_client_control_action(ClientControlAction::ExportThread {
            format: ClientExportFormat::Json,
        })
        .unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn card_header_and_action_rows_stay_single_line_across_schedules_skills_models_and_plugins() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("single-line-card-rows");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Linux,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: ScheduledAgentTask = state
        .add_scheduled_task("Nightly Health Check", "/status", 300)
        .unwrap();
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "m-single-line".to_string(),
        "Single Line Model".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk-test-single-line".to_string(),
        "gpt-4.1".to_string(),
    );
    store.upsert_profile(profile, true).unwrap();
    let _: bool = state.get_model_store().set(store);
    state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
    let _: FrameStats = settle_app_animations(&mut app);
    let sched_title_pt: (f32, f32) =
        find_button_center_by_text(&app, "Nightly Health Check").expect("schedule title");
    let sched_run_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_SCHEDULES_BTN_RUN))
            .expect("schedule run button");
    let sched_pause_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_SCHEDULES_BTN_PAUSE))
            .expect("schedule pause button");
    let sched_del_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_SCHEDULES_BTN_DELETE))
            .expect("schedule delete button");
    assert!(
        (sched_title_pt.1 - sched_run_pt.1).abs() <= 10.0,
        "schedule header title y={} and run btn y={} must stay on one line",
        sched_title_pt.1,
        sched_run_pt.1
    );
    assert!(
        (sched_run_pt.1 - sched_pause_pt.1).abs() <= 6.0
            && (sched_run_pt.1 - sched_del_pt.1).abs() <= 6.0,
        "schedule action buttons must stay aligned on one line"
    );
    assert!(collect_audit_errors(&app, "schedules-single-line").is_empty());
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: FrameStats = settle_app_animations(&mut app);
    let skills_hdr_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_SKILLS_MGR_TITLE))
            .expect("skills manager title");
    let skills_scope_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_SKILLS_A11Y_TOGGLE_SCOPE))
            .expect("skills scope toggle button");
    let skills_refresh_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_SKILLS_A11Y_REFRESH))
            .expect("skills refresh button");
    assert!(
        (skills_hdr_pt.1 - skills_scope_pt.1).abs() <= 12.0
            && (skills_hdr_pt.1 - skills_refresh_pt.1).abs() <= 12.0,
        "skills manager header title y={}, scope y={}, refresh y={} must stay on one line",
        skills_hdr_pt.1,
        skills_scope_pt.1,
        skills_refresh_pt.1
    );
    assert!(collect_audit_errors(&app, "skills-single-line").is_empty());
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(collect_audit_errors(&app, "plugins-single-line").is_empty());
    state.open_models_settings();
    let _: FrameStats = settle_app_animations(&mut app);
    let edit_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_MODELS_BTN_EDIT))
            .expect("model edit button");
    let del_pt: (f32, f32) =
        find_button_center_by_text(&app, t(AppLocale::En, I18N_KEY_MODELS_BTN_DELETE))
            .expect("model delete button");
    assert!(
        (edit_pt.1 - del_pt.1).abs() <= 6.0,
        "model row edit y={} and delete y={} must stay on one line",
        edit_pt.1,
        del_pt.1
    );
    assert!(collect_audit_errors(&app, "models-single-line").is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn client_set_theme_and_update_preferences_validate_all_17_design_schemes() {
    let ws: PathBuf = make_app_temp_dir("theme-scheme-validation");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(ws.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let all_schemes: [DesignScheme; 17] = DesignScheme::all();
    for scheme in all_schemes.iter() {
        assert_eq!(
            try_resolve_design_scheme_by_name(scheme.as_str()),
            Some(*scheme)
        );
        let upper: String = format!("  {}  ", scheme.as_str().to_ascii_uppercase());
        assert_eq!(try_resolve_design_scheme_by_name(&upper), Some(*scheme));
    }
    for invalid in ["nord", "catppuccin", "tokyo_night", "", "   "] {
        assert_eq!(try_resolve_design_scheme_by_name(invalid), None);
        assert_eq!(resolve_design_scheme_by_name(invalid), DesignScheme::Shadcn);
    }
    let ok_initial: Value = state
        .execute_client_control_action(ClientControlAction::SetTheme {
            scheme: Some("Linear".to_string()),
            mode: Some("light".to_string()),
        })
        .unwrap();
    assert_eq!(ok_initial["ok"], json!(true));
    assert_eq!(ok_initial["design_scheme"], json!("linear"));
    let err_theme: String = state
        .execute_client_control_action(ClientControlAction::SetTheme {
            scheme: Some("nord".to_string()),
            mode: Some("dark".to_string()),
        })
        .unwrap_err();
    assert!(err_theme.contains("nord"));
    for scheme in all_schemes.iter() {
        assert!(err_theme.contains(scheme.as_str()));
    }
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "linear"
    );
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    let mut bad_patch: ClientPreferencesPatch = ClientPreferencesPatch::default();
    let _: &mut ClientPreferencesPatch =
        bad_patch.set_design_scheme(Some("catppuccin".to_string()));
    let err_prefs: String = state
        .execute_client_control_action(ClientControlAction::UpdatePreferences(bad_patch))
        .unwrap_err();
    assert!(err_prefs.contains("catppuccin"));
    for scheme in all_schemes.iter() {
        assert!(err_prefs.contains(scheme.as_str()));
    }
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "linear"
    );
    let mut good_patch: ClientPreferencesPatch = ClientPreferencesPatch::default();
    let _: &mut ClientPreferencesPatch = good_patch.set_design_scheme(Some("supabase".to_string()));
    let ok_prefs: Value = state
        .execute_client_control_action(ClientControlAction::UpdatePreferences(good_patch))
        .unwrap();
    assert_eq!(ok_prefs["ok"], json!(true));
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "supabase"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
