use super::*;

#[test]
fn declarative_components_lifecycle_freeze_and_event_store_work() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("declarative_lifecycle");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let root_comp: AgentWorkspaceRoot = AgentWorkspaceRoot::init_props().state(state.clone());
    const {
        assert!(AgentWorkspaceRoot::NEEDS_LIFECYCLE);
        assert!(ChatPanel::NEEDS_LIFECYCLE);
        assert!(PluginsPanel::NEEDS_LIFECYCLE);
        assert!(SchedulesPanel::NEEDS_LIFECYCLE);
        assert!(AnalyticsDashboardView::NEEDS_LIFECYCLE);
        assert!(ProgressivePanel::NEEDS_LIFECYCLE);
        assert!(SwarmPanel::NEEDS_LIFECYCLE);
        assert!(TerminalPanel::NEEDS_LIFECYCLE);
    };
    assert_eq!(root_comp.retention_policy(), PageRetention::Freeze);
    assert_eq!(
        ChatPanel::init_props().retention_policy(),
        PageRetention::Freeze
    );
    assert_eq!(
        PluginsPanel::init_props().retention_policy(),
        PageRetention::Freeze
    );
    assert_eq!(
        SchedulesPanel::init_props().retention_policy(),
        PageRetention::Freeze
    );
    assert_eq!(
        AnalyticsDashboardView::init_props().retention_policy(),
        PageRetention::Freeze
    );
    assert_eq!(
        ProgressivePanel::init_props().retention_policy(),
        PageRetention::Freeze
    );
    assert_eq!(
        SwarmPanel::init_props().retention_policy(),
        PageRetention::Freeze
    );
    assert_eq!(
        TerminalPanel::init_props().retention_policy(),
        PageRetention::Freeze
    );
    assert!((SHELL_WORKSPACE_BORDER_PX - 1.0).abs() < f32::EPSILON);
    assert!((SHELL_WORKSPACE_FULL_PERCENT - 100.0).abs() < f32::EPSILON);
    let store_after_mount: WorkspaceRuntimeStore =
        WorkspaceRuntimeStore::get_global().expect("global WorkspaceRuntimeStore initialized");
    assert_eq!(store_after_mount.get_mount_count(), 1);
    let initial_activates: u32 = store_after_mount.get_activate_count();
    assert!(initial_activates >= 1);
    root_comp.on_activate(NodeId::default());
    root_comp.on_freeze(NodeId::default());
    emit!(WorkspaceNoticeEvent {
        source: "declarative_test".to_string(),
        message: "v0.3.0-ok".to_string(),
        seq: 1,
    });
    let store_after_events: WorkspaceRuntimeStore =
        WorkspaceRuntimeStore::get_global().expect("global WorkspaceRuntimeStore readable");
    assert_eq!(
        store_after_events.get_activate_count(),
        initial_activates + 1
    );
    assert_eq!(store_after_events.get_freeze_count(), 1);
    assert_eq!(store_after_events.get_notice_count(), 1);
    assert_eq!(
        store_after_events.get_last_notice_source(),
        "declarative_test"
    );
    assert_eq!(store_after_events.get_last_notice_message(), "v0.3.0-ok");
    let stats: FrameStats = settle_app_animations(&mut app);
    assert_ne!(stats.get_frame_hash(), 0);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    let errors: Vec<&UiAnomalyFinding> = report
        .get_findings()
        .iter()
        .filter(|f: &&UiAnomalyFinding| f.get_severity() == UiAnomalySeverity::Error)
        .collect();
    assert!(
        errors.is_empty(),
        "expected zero anomaly errors, got: {errors:?}"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn declarative_components_render_populated_and_default_props_cleanly() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("declarative_props");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let state_for_mount: AgentClientState = state.clone();
    let root_node: NodeId = app.mount(move || {
        let local_counter: LocalState<u32> = state!(1u32);
        let doubled: Memo<u32> = computed!((local_counter) -> u32 => move |v: u32| v * 2);
        assert_eq!(ReactiveRuntime::untracked(|| doubled.get()), 2);
        let fallback_nodes: Vec<NodeId> = vec![
            view! { AgentWorkspaceRoot {} },
            view! { ChatPanel { tokens: tokens } },
            view! { AgentCallTopologyPanel { tokens: tokens } },
            view! { HistoryPane { tokens: tokens } },
            view! { CodeTreePane { tokens: tokens } },
            view! { CodeEditorSurface { tokens: tokens } },
            view! { CodeViewerModal { tokens: tokens } },
            view! { MobileFilesDrawer { tokens: tokens } },
            view! { ModelsModalBody { tokens: tokens } },
            view! { SettingsModalBody { tokens: tokens } },
            view! { PluginsPanel { tokens: tokens } },
            view! { SchedulesPanel { tokens: tokens } },
            view! { AnalyticsDashboardView { tokens: tokens } },
            view! { ProgressivePanel { tokens: tokens } },
            view! { CommandPaletteBody { tokens: tokens } },
            view! { SkillsManagerSection { tokens: tokens } },
            view! { SwarmPanel { tokens: tokens } },
            view! { TerminalPanel { tokens: tokens } },
            view! { VoiceCallOverlay { tokens: tokens } },
            view! { VoiceCallMiniPill { tokens: tokens } },
            view! { ActiveChatModeBanner { tokens: tokens } },
            view! { DynamicUiBlockView { tokens: tokens } },
            view! { ApprovalGateCard { tokens: tokens } },
            view! { PendingApprovalDock { tokens: tokens } },
            view! { WebviewSurfaceCard { tokens: tokens } },
            view! { LiveEuvAppView { tokens: tokens } },
            view! { PluginView { tokens: tokens } },
            view! { DynamicPluginView { tokens: tokens } },
        ];
        assert_eq!(fallback_nodes.len(), 28);
        let sample_block: DynamicUiBlock = DynamicUiBlock::Callout {
            title: "Info".to_string(),
            description: "Declarative test".to_string(),
            tone: DynamicTone::Primary,
        };
        let sample_live_root: EuvDynamicNode = EuvDynamicNode::Divider;
        let topo_graph: AgentCallTopologyGraph = AgentCallTopologyGraph::default();
        let gran_sig: Signal<AnalyticsGranularity> = state_for_mount.get_analytics_granularity();
        let filter_sig: Signal<Option<String>> = state_for_mount.get_analytics_model_filter();
        let avail_sig: Signal<Vec<String>> = state_for_mount.get_analytics_available_models();
        let snap_sig: Signal<AnalyticsDashboardSnapshot> = state_for_mount.get_analytics_snapshot();
        let vc_snap: Signal<VoiceCallSnapshot> = state_for_mount.get_voice_call_snapshot();
        let vc_spk: Signal<bool> = state_for_mount.get_voice_call_speaker_enabled();
        let vc_elapsed: Signal<u64> = state_for_mount.get_voice_call_elapsed_secs();
        let mode_sig: Signal<ChatExecutionMode> = state_for_mount.get_chat_execution_mode();
        let board_sig: Signal<SwarmBoardSnapshot> = state_for_mount.get_swarm_board_snapshot();
        let populated_nodes: Vec<NodeId> = vec![
            view! {
                ChatPanel {
                    state: state_for_mount.clone()
                    tokens: tokens
                    is_compact: false
                    vp_height: 820.0
                }
            },
            view! {
                AgentCallTopologyPanel {
                    graph: topo_graph
                    state: state_for_mount.clone()
                    is_compact: false
                    tokens: tokens
                }
            },
            view! { HistoryPane { state: state_for_mount.clone() tokens: tokens } },
            view! { CodeTreePane { state: state_for_mount.clone() tokens: tokens } },
            view! {
                CodeEditorSurface {
                    state: state_for_mount.clone()
                    tokens: tokens
                    is_mobile: false
                }
            },
            view! { CodeViewerModal { state: state_for_mount.clone() tokens: tokens } },
            view! { MobileFilesDrawer { state: state_for_mount.clone() tokens: tokens } },
            view! { ModelsModalBody { state: state_for_mount.clone() tokens: tokens } },
            view! { SettingsModalBody { state: state_for_mount.clone() tokens: tokens } },
            view! { PluginsPanel { state: state_for_mount.clone() tokens: tokens } },
            view! { SchedulesPanel { state: state_for_mount.clone() tokens: tokens } },
            view! {
                AnalyticsDashboardView {
                    snapshot_sig: snap_sig
                    gran_sig: gran_sig
                    model_filter_sig: filter_sig
                    available_models_sig: avail_sig
                    on_select_thread: move |_tid: &str| {}
                    on_refresh: move || {}
                    tokens: tokens
                }
            },
            view! { ProgressivePanel { state: state_for_mount.clone() tokens: tokens } },
            view! { CommandPaletteBody { state: state_for_mount.clone() tokens: tokens } },
            view! { SkillsManagerSection { state: state_for_mount.clone() tokens: tokens } },
            view! { SwarmPanel { state: state_for_mount.clone() tokens: tokens } },
            view! { TerminalPanel { state: state_for_mount.clone() tokens: tokens } },
            view! {
                VoiceCallOverlay {
                    snapshot_sig: vc_snap
                    speaker_sig: vc_spk
                    elapsed_sig: vc_elapsed
                    caller_title: "Agent"
                    on_minimize: move |_: &Event| {}
                    on_toggle_speaker: move |_: &Event| {}
                    on_end_call: move |_: &Event| {}
                    on_toggle_mute: move |_: &Event| {}
                    on_download_models: move |_: &Event| {}
                    tokens: tokens
                    reduced_motion: true
                }
            },
            view! { VoiceCallMiniPill { state: state_for_mount.clone() tokens: tokens } },
            view! {
                ActiveChatModeBanner {
                    mode_sig: mode_sig
                    board_sig: board_sig
                    tokens: tokens
                    on_toggle_board: move || {}
                    on_stop_mode: move || {}
                    on_exit_plan: move || {}
                }
            },
            view! {
                DynamicUiBlockView {
                    block: sample_block
                    state: state_for_mount.clone()
                    tokens: tokens
                }
            },
            view! {
                ApprovalGateCard {
                    approval_id: "appr-1"
                    title: "Run check"
                    command_or_path: "cargo check"
                    risk_summary: "Low"
                    allow_yolo_shortcut: true
                    state: state_for_mount.clone()
                    tokens: tokens
                }
            },
            view! { PendingApprovalDock { state: state_for_mount.clone() tokens: tokens } },
            view! {
                StreamingUiPlaceholder {
                    tag: "metric_grid"
                    bytes_received: 128
                    tokens: tokens
                }
            },
            view! {
                WebviewSurfaceCard {
                    title: "Preview"
                    url: "https://example.com"
                    height_px: 320.0
                    state: state_for_mount.clone()
                    tokens: tokens
                }
            },
            view! {
                LiveEuvAppView {
                    app_id: "live-1"
                    title: "MiniApp"
                    initial_state: BTreeMap::new()
                    root: sample_live_root
                    handlers: BTreeMap::new()
                    state: state_for_mount.clone()
                    tokens: tokens
                }
            },
            view! {
                PluginView {
                    view_id: VIEW_ID_CORE_CHAT
                    state: state_for_mount.clone()
                    tokens: tokens
                    is_compact: false
                    vp_height: 820.0
                }
            },
            view! {
                DynamicPluginView {
                    state: state_for_mount.clone()
                    view_id: VIEW_ID_VOICE
                    tokens: tokens
                }
            },
        ];
        assert_eq!(populated_nodes.len(), 28);
        let default_cb_nodes: Vec<NodeId> = vec![
            view! {
                AnalyticsDashboardView {
                    snapshot_sig: snap_sig
                    gran_sig: gran_sig
                    model_filter_sig: filter_sig
                    available_models_sig: avail_sig
                    tokens: tokens
                }
            },
            view! {
                VoiceCallOverlay {
                    snapshot_sig: vc_snap
                    speaker_sig: vc_spk
                    elapsed_sig: vc_elapsed
                    caller_title: "Agent"
                    tokens: tokens
                    reduced_motion: true
                }
            },
            view! {
                ActiveChatModeBanner {
                    mode_sig: mode_sig
                    board_sig: board_sig
                    tokens: tokens
                }
            },
        ];
        assert_eq!(default_cb_nodes.len(), 3);
        let container_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: container_style
                ..populated_nodes
            }
        }
    });
    assert_ne!(root_node, NodeId::default());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn declarative_compat_wrappers_and_dynamic_blocks_render_cleanly() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("declarative_compat");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let diff_summary: FileDiffPayload = FileDiffPayload::new(
        "src/lib.rs".to_string(),
        "fn a() {}\n".to_string(),
        "fn a() { let x: i32 = 1; }\n".to_string(),
        1,
        1,
    );
    state.open_file_preview("src/lib.rs");
    let _: bool = state.get_latest_diff().set(Some(diff_summary));
    let _: bool = state.get_code_stage_mode().set(CodeStageMode::Diff);
    state.dispatch_swarm_command(
        SwarmCommand::Post {
            sender: SWARM_COORDINATOR_NAME.to_string(),
            message: "@worker-1 verify declarative UI".to_string(),
        },
        SWARM_COORDINATOR_NAME,
    );
    let st_mount: AgentClientState = state.clone();
    let root_node: NodeId = app.mount(move || {
        let mut init_map: BTreeMap<String, Value> = BTreeMap::new();
        let _: Option<Value> = init_map.insert("url".to_string(), json!("https://example.com"));
        let _: Option<Value> = init_map.insert("title".to_string(), json!("Dynamic Page"));
        let live_tree: EuvDynamicNode = EuvDynamicNode::Column {
            id: String::new(),
            gap: 6.0,
            on_click_action: String::new(),
            children: vec![
                EuvDynamicNode::CodeBlock {
                    filename: String::new(),
                    language: "rust".to_string(),
                    code: "let a: i32 = 1;".to_string(),
                },
                EuvDynamicNode::CodeBlock {
                    filename: "demo.rs".to_string(),
                    language: "rust".to_string(),
                    code: "let b: i32 = 2;".to_string(),
                },
                EuvDynamicNode::KeyValues {
                    title: "Meta".to_string(),
                    items: vec![DynamicKeyValue::new("k".to_string(), "v".to_string())],
                },
                EuvDynamicNode::WebView {
                    title: "{{title}}".to_string(),
                    url: "{{url}}".to_string(),
                    height_px: 240.0,
                    auto_open_sheet: false,
                },
                EuvDynamicNode::Button {
                    id: String::new(),
                    label: "Primary".to_string(),
                    variant: DynamicButtonVariant::Primary,
                    action_id: "act".to_string(),
                    payload: Value::Null,
                },
                EuvDynamicNode::Button {
                    id: String::new(),
                    label: "Secondary".to_string(),
                    variant: DynamicButtonVariant::Secondary,
                    action_id: "act".to_string(),
                    payload: Value::Null,
                },
                EuvDynamicNode::Button {
                    id: String::new(),
                    label: "Outline".to_string(),
                    variant: DynamicButtonVariant::Outline,
                    action_id: "act".to_string(),
                    payload: Value::Null,
                },
                EuvDynamicNode::Button {
                    id: String::new(),
                    label: "Destructive".to_string(),
                    variant: DynamicButtonVariant::Destructive,
                    action_id: "act".to_string(),
                    payload: Value::Null,
                },
                EuvDynamicNode::Button {
                    id: String::new(),
                    label: "Ghost".to_string(),
                    variant: DynamicButtonVariant::Ghost,
                    action_id: "act".to_string(),
                    payload: Value::Null,
                },
            ],
        };
        let blocks: Vec<DynamicUiBlock> = vec![
            DynamicUiBlock::Questionnaire {
                id: "q-cov".to_string(),
                prompt: "Pick mode".to_string(),
                options: vec!["Fast".to_string(), "Thorough".to_string()],
            },
            DynamicUiBlock::CodePreview {
                title: "Snippet".to_string(),
                filename: "main.rs".to_string(),
                language: "rust".to_string(),
                code: "fn main() {}".to_string(),
                highlight_lines: vec![1],
            },
            DynamicUiBlock::DiffPreview {
                title: "Diff".to_string(),
                old_title: "Before".to_string(),
                new_title: "After".to_string(),
                old_text: "a\n".to_string(),
                new_text: "b\n".to_string(),
                side_by_side: false,
            },
            DynamicUiBlock::JsonInspector {
                title: "JSON".to_string(),
                json_source: "{\"ok\":true}".to_string(),
            },
            DynamicUiBlock::ActionPanel {
                title: "Actions".to_string(),
                subtitle: "Pick one".to_string(),
                actions: vec![
                    DynamicActionItem::new(
                        "P1".to_string(),
                        "/help".to_string(),
                        DynamicButtonVariant::Primary,
                    ),
                    DynamicActionItem::new(
                        "P2".to_string(),
                        "/help".to_string(),
                        DynamicButtonVariant::Primary,
                    ),
                    DynamicActionItem::new(
                        "Sec".to_string(),
                        "/help".to_string(),
                        DynamicButtonVariant::Secondary,
                    ),
                    DynamicActionItem::new(
                        "Out".to_string(),
                        "/help".to_string(),
                        DynamicButtonVariant::Outline,
                    ),
                    DynamicActionItem::new(
                        "Del".to_string(),
                        "/help".to_string(),
                        DynamicButtonVariant::Destructive,
                    ),
                    DynamicActionItem::new(
                        "Gho".to_string(),
                        "/help".to_string(),
                        DynamicButtonVariant::Ghost,
                    ),
                ],
            },
            DynamicUiBlock::ApprovalGate {
                approval_id: "g-1".to_string(),
                title: "Approve".to_string(),
                command_or_path: "echo ok".to_string(),
                risk_summary: "Safe".to_string(),
                allow_yolo_shortcut: false,
            },
            DynamicUiBlock::SwarmSummary {
                title: "Swarm".to_string(),
                goal: "Ship".to_string(),
                active_workers: 1,
                waiting_workers: 2,
                completed_tasks: 3,
            },
            DynamicUiBlock::WebViewSurface {
                title: "Web".to_string(),
                url: "https://example.com".to_string(),
                height_px: 300.0,
                auto_open_sheet: false,
            },
            DynamicUiBlock::LiveEuvApp {
                app_id: "app-cov".to_string(),
                title: "Live".to_string(),
                initial_state: init_map.clone(),
                root: Box::new(live_tree.clone()),
                handlers: BTreeMap::new(),
            },
        ];
        let mut nodes: Vec<NodeId> = Vec::new();
        for blk in blocks.iter() {
            nodes.push(mount_dynamic_ui_block(blk, &st_mount, tokens));
        }
        nodes.push(mount_approval_gate_card(
            "g-2", "Gate", "ls", "Low", true, &st_mount, tokens,
        ));
        nodes.push(mount_pending_approval_dock(&st_mount, tokens));
        nodes.push(mount_streaming_ui_placeholder("code_snippet", 64, tokens));
        nodes.push(mount_webview_surface_card(
            "Site",
            "https://example.com",
            280.0,
            &st_mount,
            tokens,
        ));
        nodes.push(mount_live_euv_app(
            "app-2",
            "Live2",
            &init_map,
            &live_tree,
            &BTreeMap::new(),
            &st_mount,
            tokens,
        ));
        nodes.push(mount_agent_root(&st_mount));
        nodes.push(mount_chat_panel(&st_mount, tokens, false, 820.0));
        nodes.push(mount_history_pane(&st_mount, tokens));
        nodes.push(mount_code_tree_pane(&st_mount, tokens));
        nodes.push(mount_code_editor_surface(&st_mount, tokens, false));
        nodes.push(mount_code_viewer_modal(&st_mount, tokens));
        nodes.push(mount_mobile_files_drawer(&st_mount, tokens));
        nodes.push(mount_models_modal_body(&st_mount, tokens));
        nodes.push(mount_settings_modal_body(&st_mount, tokens));
        nodes.push(mount_plugins_panel(&st_mount, tokens));
        nodes.push(mount_schedules_panel(&st_mount, tokens));
        nodes.push(mount_analytics_dashboard_view(
            st_mount.get_analytics_snapshot(),
            st_mount.get_analytics_granularity(),
            st_mount.get_analytics_model_filter(),
            st_mount.get_analytics_available_models(),
            move |_tid: &str| {},
            move || {},
            tokens,
        ));
        nodes.push(mount_progressive_panel(&st_mount, tokens));
        nodes.push(mount_command_palette_body(&st_mount, tokens));
        nodes.push(mount_skills_manager_section(&st_mount, tokens));
        nodes.push(mount_swarm_panel(&st_mount, tokens));
        nodes.push(mount_terminal_panel(&st_mount, tokens));
        nodes.push(mount_voice_call_overlay(
            st_mount.get_voice_call_snapshot(),
            st_mount.get_voice_call_speaker_enabled(),
            st_mount.get_voice_call_elapsed_secs(),
            "Agent".to_string(),
            (
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
            ),
            tokens,
            true,
        ));
        nodes.push(mount_voice_call_mini_pill(&st_mount, tokens));
        nodes.push(mount_active_chat_mode_banner(
            st_mount.get_chat_execution_mode(),
            st_mount.get_swarm_board_snapshot(),
            tokens,
            move || {},
            move || {},
            move || {},
        ));
        nodes.push(mount_plugin_view(
            VIEW_ID_CORE_CHAT,
            &st_mount,
            tokens,
            false,
            820.0,
        ));
        nodes.push(mount_dynamic_plugin_view(
            &st_mount,
            "view.nonexistent.fallback",
            tokens,
        ));
        assert!(nodes.len() >= 30);
        let col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: col_style
                ..nodes
            }
        }
    });
    assert_ne!(root_node, NodeId::default());
    let st_btn_test: AgentClientState = state.clone();
    let noop_btn_app: NodeId = app.mount(move || {
        let btn_node: EuvDynamicNode = EuvDynamicNode::Button {
            id: String::new(),
            label: "TriggerNoop".to_string(),
            variant: DynamicButtonVariant::Primary,
            action_id: "unregistered_action".to_string(),
            payload: Value::Null,
        };
        view! {
            LiveEuvAppView {
                app_id: "noop-btn-test"
                title: "Noop Test"
                initial_state: BTreeMap::new()
                root: btn_node
                handlers: BTreeMap::new()
                state: st_btn_test.clone()
                tokens: tokens
            }
        }
    });
    assert_ne!(noop_btn_app, NodeId::default());
    let _: FrameStats = settle_app_animations(&mut app);
    let click_target: Option<Rect> = app.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains("TriggerNoop")
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some(bounds);
                    }
                }
            }
            None
        },
        None,
    );
    let rect: Rect = click_target.expect("TriggerNoop button rect must exist");
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
