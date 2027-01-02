use super::*;

fn find_node_id_and_bounds_by_a11y(app: &App, label: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label);
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let Some(bounds) = tree.node_screen_bounds(nid) {
                        return Some((nid, bounds));
                    }
                }
            }
            None
        },
        None,
    )
}

fn find_visible_node_by_a11y_prefix(app: &App, prefix: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().starts_with(prefix));
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((nid, bounds));
                    }
                }
            }
            None
        },
        None,
    )
}

fn count_visible_a11y_role(app: &App, role: A11yRole) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| -> usize {
            let mut count: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == role);
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        count = count.saturating_add(1);
                    }
                }
            }
            count
        },
        0,
    )
}

fn find_visible_text_bounds(app: &App, needle: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains(needle)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((nid, bounds));
                    }
                }
            }
            None
        },
        None,
    )
}

fn click_rect_center(app: &mut App, rect: Rect) {
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    let ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

fn fire_system_back(app: &mut App) {
    let next_seq: u64 = app
        .get_context()
        .get_system_back()
        .get_untracked()
        .saturating_add(1);
    let _: bool = app.get_context().get_system_back().set(next_seq);
    let _: FrameStats = settle_app_animations(app);
}

fn collect_visible_a11y_prefix(app: &App, prefix: &str) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<String> {
            let mut labels: Vec<String> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_label().starts_with(prefix)
                {
                    labels.push(a11y.get_label().to_string());
                }
            }
            labels
        },
        Vec::new(),
    )
}

fn enter_terminal_search(app: &mut App, query: &str) {
    let input: (NodeId, Rect) = find_node_id_and_bounds_by_a11y(app, "Filter logs...")
        .expect("terminal search input must be visible");
    click_rect_center(app, input.1);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, query.to_string()));
    let _: FrameStats = settle_app_animations(app);
}

#[test]
fn terminal_log_rows_keep_newest_250_order_and_expand_collapse_interactions() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-terminal-log-order");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        900,
        ws.clone(),
        PermissionMode::Yolo,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let mut entries: Vec<LogEntry> = Vec::with_capacity(260);
    for index in 0..260 {
        entries.push(LogEntry::new(
            index,
            "12:00:00".to_string(),
            LogLevel::Info,
            "test".to_string(),
            format!("ordered-log-{index}"),
        ));
    }
    let _: bool = state.get_log_entries().set(entries);
    let mount_state: AgentClientState = state.clone();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let _: NodeId = app.mount(move || mount_terminal_panel(&mount_state, tokens));
    let _: FrameStats = settle_app_animations(&mut app);
    let labels: Vec<String> = collect_visible_a11y_prefix(&app, "Expand log entry #");
    assert_eq!(labels.len(), 250);
    assert_eq!(
        labels.first().map(String::as_str),
        Some("Expand log entry #259")
    );
    assert_eq!(
        labels.last().map(String::as_str),
        Some("Expand log entry #10")
    );
    assert!(find_visible_text_bounds(&app, "250 entries").is_some());
    let newest: (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, "Expand log entry #259")
        .expect("newest log row must be visible");
    click_rect_center(&mut app, newest.1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "Collapse All").is_some());
    assert!(find_node_id_and_bounds_by_a11y(&app, "Collapse log entry #259").is_some());
    let collapse: (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, "Collapse All")
        .expect("collapse-all action must be visible");
    click_rect_center(&mut app, collapse.1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(collect_visible_a11y_prefix(&app, "Collapse log entry #").is_empty());
    assert_eq!(
        collect_visible_a11y_prefix(&app, "Expand log entry #").len(),
        250
    );
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn terminal_log_search_preserves_case_insensitive_fields_and_id_matches() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-terminal-log-case");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    for query in [
        "  netWORK timeout  ",
        "workerABC",
        "12:34:56",
        "#42",
        "42",
        "#",
    ] {
        ReactiveRuntime::reset();
        let spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::MacOs,
            RenderMode::Software,
            1280,
            900,
            ws.clone(),
            PermissionMode::Yolo,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
        let entry: LogEntry = LogEntry::new(
            42,
            "12:34:56".to_string(),
            LogLevel::Warn,
            "WorkerAbC".to_string(),
            "NETWORK Timeout".to_string(),
        );
        let _: bool = state.get_log_entries().set(vec![entry]);
        let tokens: ThemeTokens =
            ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
        let _: NodeId = app.mount(move || mount_terminal_panel(&state, tokens));
        let _: FrameStats = settle_app_animations(&mut app);
        enter_terminal_search(&mut app, query);
        assert_eq!(
            collect_visible_a11y_prefix(&app, "Expand log entry #"),
            vec!["Expand log entry #42".to_string()],
            "query {query:?} must find the original formatted log entry"
        );
        assert!(find_visible_text_bounds(&app, "NETWORK Timeout").is_some());
    }
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn terminal_log_level_unicode_search_empty_and_clear_stay_consistent() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-terminal-log-search");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        900,
        ws.clone(),
        PermissionMode::Yolo,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let entries: Vec<LogEntry> = vec![
        LogEntry::new(
            0,
            "12:00:00".to_string(),
            LogLevel::Info,
            "test".to_string(),
            "plain info".to_string(),
        ),
        LogEntry::new(
            1,
            "12:00:01".to_string(),
            LogLevel::Warn,
            "test".to_string(),
            "plain warning".to_string(),
        ),
        LogEntry::new(
            2,
            "12:00:02".to_string(),
            LogLevel::Error,
            "test".to_string(),
            "Unicode Straße completed".to_string(),
        ),
    ];
    let _: bool = state.get_log_entries().set(entries);
    let mount_state: AgentClientState = state.clone();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let _: NodeId = app.mount(move || mount_terminal_panel(&mount_state, tokens));
    let _: FrameStats = settle_app_animations(&mut app);
    let error: (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, "Error")
        .expect("terminal Error filter must be visible");
    click_rect_center(&mut app, error.1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        collect_visible_a11y_prefix(&app, "Expand log entry #"),
        vec!["Expand log entry #2".to_string()]
    );
    let all: (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, "All").expect("terminal All filter must be visible");
    click_rect_center(&mut app, all.1);
    let _: FrameStats = settle_app_animations(&mut app);
    enter_terminal_search(&mut app, "straße");
    assert_eq!(
        collect_visible_a11y_prefix(&app, "Expand log entry #"),
        vec!["Expand log entry #2".to_string()]
    );
    assert!(find_visible_text_bounds(&app, "Unicode Straße completed").is_some());
    assert!(find_visible_text_bounds(&app, "plain warning").is_none());
    enter_terminal_search(&mut app, "no-such-log");
    assert!(
        find_visible_text_bounds(
            &app,
            "No log entries match the active level or search filter."
        )
        .is_some()
    );
    let clear: (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, "Clear")
        .expect("terminal Clear action must be visible");
    click_rect_center(&mut app, clear.1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_log_entries().get_untracked().is_empty());
    assert!(collect_visible_a11y_prefix(&app, "Expand log entry #").is_empty());
    assert!(
        find_visible_text_bounds(
            &app,
            "No execution logs yet. Run a command above — click any entry to expand full output."
        )
        .is_some()
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn settings_decluttered_three_tabs_and_output_level_persisted() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-settings-3tabs");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    assert!(find_visible_text_bounds(&app, t(loc, I18N_KEY_SETTINGS_TAB_GENERAL)).is_some());
    assert!(find_visible_text_bounds(&app, t(loc, I18N_KEY_SETTINGS_TAB_MODELS)).is_some());
    assert!(find_visible_text_bounds(&app, t(loc, I18N_KEY_SETTINGS_TAB_AGENT)).is_some());
    assert!(find_visible_text_bounds(&app, t(loc, I18N_KEY_SETTINGS_TAB_VOICE)).is_none());
    assert!(find_visible_text_bounds(&app, t(loc, I18N_KEY_SETTINGS_TAB_EXTENSIONS)).is_none());
    assert!(find_visible_text_bounds(&app, "Layout").is_none());
    assert!(find_visible_text_bounds(&app, "110%").is_none());
    assert!(find_visible_text_bounds(&app, "Reduced Motion").is_none());
    assert!(find_visible_text_bounds(&app, "Auto-Hide").is_none());
    assert!(
        find_visible_text_bounds(&app, t(loc, I18N_KEY_SET_SEC_OUTPUT_LEVEL)).is_some(),
        "Output Display Level section must be visible in General tab"
    );
    assert!(find_visible_text_bounds(&app, t(loc, I18N_KEY_SET_OUTPUT_AI_ONLY_DESC)).is_some());
    assert!(find_visible_text_bounds(&app, t(loc, I18N_KEY_SET_OUTPUT_TOOL_CALLS_DESC)).is_some());
    assert!(
        find_visible_text_bounds(&app, t(loc, I18N_KEY_SET_OUTPUT_FULL_PROCESS_DESC)).is_some()
    );
    let (_, ai_only_rect): (NodeId, Rect) =
        find_visible_text_bounds(&app, t(loc, I18N_KEY_SET_OUTPUT_AI_ONLY))
            .expect("AI Only segmented option must be clickable");
    click_rect_center(&mut app, ai_only_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::AiOnly
    );
    assert_eq!(
        state.cycle_chat_output_level(),
        ChatOutputLevel::FullProcess
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::FullProcess
    );
    assert_eq!(state.cycle_chat_output_level(), ChatOutputLevel::ToolCalls);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::ToolCalls
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_output_level_filters_timeline_and_streaming_while_preserving_approval_gate() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-output-level-filter");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "FinalReplyMarkerAlpha".to_string(),
        Vec::new(),
    );
    let msg_id: String = state
        .get_chat_messages()
        .get_untracked()
        .last()
        .expect("pushed assistant message")
        .get_id()
        .clone();
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "tc-filter-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        "{\"command\":\"echo ToolProbeGamma\"}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec
        .set_message_id(msg_id.clone())
        .set_duration_ms(14)
        .set_output_text("ToolProbeGamma".to_string());
    let _: bool = state.get_thread_call_records().set(vec![call_rec]);
    let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
        state.get_message_timelines().get_untracked();
    let _: Option<Vec<ChatTimelineSegment>> = timelines.insert(
        msg_id,
        vec![
            ChatTimelineSegment::Reasoning {
                text: "HiddenReasoningTraceBeta".to_string(),
            },
            ChatTimelineSegment::Call {
                call_id: "tc-filter-1".to_string(),
            },
            ChatTimelineSegment::Text {
                markdown: "FinalReplyMarkerAlpha".to_string(),
            },
        ],
    );
    let _: bool = state.get_message_timelines().set(timelines);
    let _: bool = state
        .get_dynamic_blocks()
        .set(vec![DynamicUiBlock::ApprovalGate {
            approval_id: "gate-filter-1".to_string(),
            title: "ApproveCriticalGateDelta".to_string(),
            command_or_path: "rm -rf /tmp/demo-safe".to_string(),
            risk_summary: "Gate must stay visible in AI Only mode".to_string(),
            allow_yolo_shortcut: false,
        }]);
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_reasoning_content()
        .set("LiveThinkingProbeEpsilon".to_string());
    let _: bool = state
        .get_streaming_msg_content()
        .set("LiveStreamReplyZeta".to_string());
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "FinalReplyMarkerAlpha").is_some());
    assert!(find_visible_text_bounds(&app, "ApproveCriticalGateDelta").is_some());
    assert!(find_visible_text_bounds(&app, "LiveStreamReplyZeta").is_some());
    assert!(find_visible_text_bounds(&app, "$ echo ToolProbeGamma").is_some());
    state.set_chat_output_level(ChatOutputLevel::ToolCalls);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "LiveThinkingProbeEpsilon").is_none());
    assert!(find_visible_text_bounds(&app, "$ echo ToolProbeGamma").is_some());
    assert!(find_visible_text_bounds(&app, "FinalReplyMarkerAlpha").is_some());
    assert!(find_visible_text_bounds(&app, "ApproveCriticalGateDelta").is_some());
    state.set_chat_output_level(ChatOutputLevel::AiOnly);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "LiveThinkingProbeEpsilon").is_none());
    assert!(find_visible_text_bounds(&app, "$ echo ToolProbeGamma").is_none());
    assert!(find_visible_text_bounds(&app, "FinalReplyMarkerAlpha").is_some());
    assert!(find_visible_text_bounds(&app, "LiveStreamReplyZeta").is_some());
    assert!(find_visible_text_bounds(&app, "ApproveCriticalGateDelta").is_some());
    let loc: AppLocale = state.active_locale_untracked();
    assert!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_RUN_DETAILS_TOGGLE_A11Y).is_none(),
        "Run Details toggle must be removed from the chat surface"
    );
    let (_, overflow_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
            .expect("More Actions button must be mounted in top-right header");
    click_rect_center(&mut app, overflow_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, full_tab_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, t(loc, I18N_KEY_SET_OUTPUT_FULL_PROCESS))
            .expect("Output Display Level Full Process tab must mount in More Actions menu");
    click_rect_center(&mut app, full_tab_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::FullProcess
    );
    let (_, ai_tab_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, t(loc, I18N_KEY_SET_OUTPUT_AI_ONLY))
            .expect("Output Display Level AI Only tab must mount in More Actions menu");
    click_rect_center(&mut app, ai_tab_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::AiOnly
    );
    let _: bool = state.get_composer_streaming().set(false);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn system_back_three_tier_hierarchy_and_double_back_exit_window() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-system-back");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_settings_modal_open().get_untracked());
    fire_system_back(&mut app);
    assert!(!state.get_settings_modal_open().get_untracked());
    assert!(!app.get_context().get_exit_requested().get_untracked());
    state.push_overlay(OverlayLayer::ExportModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_export_modal_open().get_untracked());
    fire_system_back(&mut app);
    assert!(!state.get_export_modal_open().get_untracked());
    state.open_attach_file_sheet();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_attach_modal_open().get_untracked());
    fire_system_back(&mut app);
    assert!(!state.get_attach_modal_open().get_untracked());
    state.select_plugin_view(VIEW_ID_MEMORY);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_MEMORY
    );
    fire_system_back(&mut app);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    assert!(!app.get_context().get_exit_requested().get_untracked());
    fire_system_back(&mut app);
    assert!(
        !app.get_context().get_exit_requested().get_untracked(),
        "first root back press must arm double-back exit without immediately exiting"
    );
    let loc: AppLocale = state.active_locale_untracked();
    assert!(
        find_visible_text_bounds(&app, t(loc, I18N_KEY_SHELL_DOUBLE_BACK_EXIT)).is_some(),
        "first root back press must display the localized double-back exit toast pill"
    );
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    fire_system_back(&mut app);
    assert!(!state.get_settings_modal_open().get_untracked());
    assert!(
        !app.get_context().get_exit_requested().get_untracked(),
        "consumed overlay back press must disarm prior root exit arming"
    );
    fire_system_back(&mut app);
    assert!(!app.get_context().get_exit_requested().get_untracked());
    fire_system_back(&mut app);
    assert!(
        app.get_context().get_exit_requested().get_untracked(),
        "second root back press within 2000ms must trigger ctx.request_exit()"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn export_modal_format_switch_copy_save_fallback_and_share() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-export-modal");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let secret_tok: &str = "sk-ant-api03-secretTokenNeverExported99999999";
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        format!("Please redact key {secret_tok} safely"),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, more_btn_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
            .expect("topbar More Actions button must be mounted");
    click_rect_center(&mut app, more_btn_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, exp_btn_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_EXPORT)
        .expect("Export button must be visible inside header overflow menu");
    click_rect_center(&mut app, exp_btn_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_export_modal_open().get_untracked());
    let md_payload: SanitizedExportPayload = state
        .build_sanitized_export_payload(ExportFormat::Markdown)
        .unwrap();
    assert!(!md_payload.as_str().contains(secret_tok));
    let loc: AppLocale = state.active_locale_untracked();
    let (_, json_opt_rect): (NodeId, Rect) =
        find_visible_text_bounds(&app, t(loc, I18N_KEY_EXPORT_FORMAT_JSON))
            .expect("JSON format option must be visible in Export modal");
    click_rect_center(&mut app, json_opt_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let json_payload: SanitizedExportPayload = state
        .build_sanitized_export_payload(ExportFormat::Json)
        .unwrap();
    assert!(!json_payload.as_str().contains(secret_tok));
    let (_, copy_rect): (NodeId, Rect) =
        find_visible_text_bounds(&app, t(loc, I18N_KEY_EXPORT_BTN_COPY))
            .expect("Copy button must be visible in Export modal");
    click_rect_center(&mut app, copy_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_export_notice().get_untracked().is_empty());
    let share_res: Result<bool, String> =
        state.share_active_thread_sanitized(ExportFormat::Markdown);
    assert!(share_res.is_ok());
    #[cfg(unix)]
    {
        let _: Result<(), io::Error> = fs::set_permissions(&ws, fs::Permissions::from_mode(0o555));
        let fallback_res: Result<(PathBuf, RedactionStats), String> =
            state.export_active_thread_sanitized(ExportFormat::Markdown);
        let _: Result<(), io::Error> = fs::set_permissions(&ws, fs::Permissions::from_mode(0o755));
        let (saved_path, _): (PathBuf, RedactionStats) =
            fallback_res.expect("read-only workspace must fallback to home exports");
        assert!(saved_path.is_file());
        assert!(saved_path.starts_with(&home));
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn composer_permanent_nodes_attach_sheet_and_ptt_hold_threshold() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-ptt-attach");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let (more_id_0, _): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("permanent composer plus menu button must be mounted");
    let (mic_id_0, mic_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_A11Y_MIC)
            .expect("permanent mic button must be mounted");
    let (call_id_0, _): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_CALL_A11Y_BTN)
            .expect("permanent call button must be mounted");
    let _: bool = state
        .get_queued_user_prompts()
        .set(vec!["queued stability check".to_string()]);
    let _: FrameStats = settle_app_animations(&mut app);
    let (mode_id_0, _): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_DISPATCH_A11Y_TOGGLE)
            .expect("send mode chip must be visible while prompts are queued");
    state.toggle_send_dispatch_mode();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN).map(|v: (NodeId, Rect)| v.0),
        Some(more_id_0)
    );
    assert_eq!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_A11Y_MIC).map(|v: (NodeId, Rect)| v.0),
        Some(mic_id_0)
    );
    assert_eq!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_CALL_A11Y_BTN)
            .map(|v: (NodeId, Rect)| v.0),
        Some(call_id_0)
    );
    assert_eq!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_DISPATCH_A11Y_TOGGLE)
            .map(|v: (NodeId, Rect)| v.0),
        Some(mode_id_0)
    );
    let wid: WindowId = app.get_window_state().get_id();
    let mic_ev: PointerEvent = PointerEvent::mouse(
        mic_rect.get_x() + mic_rect.get_width() * 0.5,
        mic_rect.get_y() + mic_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, mic_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, mic_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, mic_ev));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        !state.get_voice_is_recording().get_untracked(),
        "quick tap under 180ms must cancel without starting voice recording"
    );
    let loc: AppLocale = state.active_locale_untracked();
    assert_eq!(
        state.get_voice_notice().get_untracked(),
        t(loc, I18N_KEY_VOICE_HOLD_TO_SPEAK)
    );
    assert_eq!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_A11Y_MIC).map(|v: (NodeId, Rect)| v.0),
        Some(mic_id_0)
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, mic_ev));
    let _: FrameStats = app.step_frame().unwrap();
    sleep(Duration::from_millis(PTT_HOLD_ARM_THRESHOLD_MS + 40));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(wid, mic_ev));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_voice_is_recording().get_untracked());
    assert_eq!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_A11Y_MIC).map(|v: (NodeId, Rect)| v.0),
        Some(mic_id_0)
    );
    state.open_attach_file_sheet();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_attach_modal_open().get_untracked());
    let workspace_files: Vec<(String, PathBuf)> = state.list_workspace_attachable_files();
    assert!(!workspace_files.is_empty());
    let first_rel: &str = workspace_files[0].0.as_str();
    let (_, file_row_rect): (NodeId, Rect) = find_visible_text_bounds(&app, first_rel)
        .expect("workspace file row must appear in Attach modal");
    click_rect_center(&mut app, file_row_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_attach_modal_open().get_untracked());
    assert!(!state.get_pending_attachments().get_untracked().is_empty());
    assert!(!AgentClientState::on_mobile_attachment_picked(
        &state, "   "
    ));
    let second_file: PathBuf = ws.join("Cargo.toml");
    fs::write(&second_file, "[package]\nname = \"demo\"\n").unwrap();
    assert!(AgentClientState::on_mobile_attachment_picked(
        &state,
        second_file.to_string_lossy().as_ref()
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_call_auto_greeting_dispatches_once_and_is_idempotent() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-voice-greeting");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let mut store: ModelConfigStore = ModelConfigStore::default();
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "voice-greet-mock".to_string(),
        "Voice Greet Mock".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:9/v1".to_string(),
        "sk-mock-voice".to_string(),
        "mock-voice-model".to_string(),
    );
    store.upsert_profile(profile, true).unwrap();
    let _: bool = state.get_model_store().set(store);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let expected_greeting: &str = t(loc, I18N_KEY_VOICE_CALL_AUTO_GREETING);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_voice_call_open().get_untracked());
    let greeting_count_after_first: usize = state
        .get_chat_messages()
        .get_untracked()
        .iter()
        .filter(|m: &&ChatMessageData| {
            m.get_role() == ChatRole::User && m.get_content().contains(expected_greeting)
        })
        .count();
    assert_eq!(
        greeting_count_after_first, 1,
        "fresh voice call with configured model must auto-dispatch localized greeting once"
    );
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_voice_call_minimized().get_untracked());
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_voice_call_minimized().get_untracked());
    let greeting_count_after_second: usize = state
        .get_chat_messages()
        .get_untracked()
        .iter()
        .filter(|m: &&ChatMessageData| {
            m.get_role() == ChatRole::User && m.get_content().contains(expected_greeting)
        })
        .count();
    assert_eq!(
        greeting_count_after_second, 1,
        "calling start_voice_call while active must restore idempotently without re-greeting"
    );
    state.end_voice_call();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn topbar_icon_buttons_and_theme_toggle_zero_remount_parity() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-topbar-theme");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_NEW_CHAT).is_none(),
        "topbar New Chat button must hide while desktop sidebar is open"
    );
    let _: bool = state.get_left_pane_open().set_if_changed(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let (new_chat_id_0, _): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_NEW_CHAT)
            .expect("topbar New Chat button must be mounted when sidebar is collapsed");
    let (more_id_0, more_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
            .expect("topbar More Actions button must be mounted");
    assert!((more_rect.get_width() - SHELL_ICON_BTN_SIZE_PX).abs() <= 0.5);
    assert!((more_rect.get_height() - SHELL_ICON_BTN_SIZE_PX).abs() <= 0.5);
    let is_focusable: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_node(more_id_0)
                .is_some_and(|n: &SceneNode| n.get_interaction().get_focusable())
        },
        false,
    );
    assert!(is_focusable);
    click_rect_center(&mut app, more_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, theme_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_THEME)
        .expect("Theme toggle button must be visible inside overflow popover");
    let dark_before: bool = state.get_user_preferences().get_untracked().is_dark_mode();
    click_rect_center(&mut app, theme_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_ne!(
        state.get_user_preferences().get_untracked().is_dark_mode(),
        dark_before
    );
    let (more_id_1, _): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
            .expect("topbar More Actions button must remain mounted after toggle");
    assert_eq!(
        more_id_1, more_id_0,
        "More Actions button must dynamically repaint in place with zero remounting"
    );
    let (new_chat_id_1, _): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_NEW_CHAT)
            .expect("topbar New Chat button must remain mounted after theme toggle");
    assert_eq!(
        new_chat_id_1, new_chat_id_0,
        "New Chat button must dynamically repaint in place with zero remounting"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn approval_gate_card_and_dock_are_bounded_and_scrollable() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-approval-scroll");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let long_cmd: String = (0..40)
        .map(|i: usize| format!("echo approval_payload_line_{i}_long_command_segment"))
        .collect::<Vec<String>>()
        .join("\n");
    let mut blocks: Vec<DynamicUiBlock> = Vec::new();
    for idx in 0..3 {
        blocks.push(DynamicUiBlock::ApprovalGate {
            approval_id: format!("approval-scroll-{idx}"),
            title: format!("Approve Command #{idx}"),
            command_or_path: long_cmd.clone(),
            risk_summary: "Review bounded scrollable payload".to_string(),
            allow_yolo_shortcut: false,
        });
    }
    let _: bool = state.get_dynamic_blocks().set(blocks);
    let _: FrameStats = settle_app_animations(&mut app);
    let dock_a11y: &str = t(state.active_locale_untracked(), I18N_KEY_DYN_GATE_DOCK_A11Y);
    let dock_scroll_opt: Option<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node.layout_ref().get_overflow() == Overflow::Scroll
                    && node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == dock_a11y)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid)
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                        && let Length::Number(max_h) = node.layout_ref().get_max_height()
                        && (160.0..=305.0).contains(&max_h)
                        && bounds.get_height() > 10.0
                        && bounds.get_height() <= 305.0
                    {
                        return Some((nid, bounds));
                    }
                }
            }
            None
        },
        None,
    );
    let (dock_id, dock_rect): (NodeId, Rect) = dock_scroll_opt
        .expect("Pending approval dock must be a bounded Overflow::Scroll container <= 300px");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            dock_rect.get_x() + dock_rect.get_width() * 0.5,
            dock_rect.get_y() + dock_rect.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    let _: FrameStats = settle_app_animations(&mut app);
    let scroll_y_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            tree.get_node(dock_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        scroll_y_after > 0.0,
        "Scrolling the bounded pending approval dock must advance scroll_y to reveal long commands and buttons"
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "approval dock audit findings: {:?}",
        report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn drawer_drag_expand_collapse_and_cancel_gestures() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-drawer-gestures");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        768,
        1024,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::TabletHistoryDrawer);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    let wid: WindowId = app.get_window_state().get_id();
    let def_w: f32 = compute_drawer_width(768.0, DrawerSide::Left);
    let max_w: f32 = (768.0 * SHELL_DRAWER_MAX_EXPAND_RATIO).clamp(def_w, 744.0);
    let grab_x: f32 = def_w - 8.0;
    let exp_grab_x: f32 = max_w - 8.0;
    let grab_y: f32 = 512.0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(grab_x + 90.0, grab_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(grab_x + 90.0, grab_y),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(exp_grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(exp_grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(exp_grab_x - 18.0, grab_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(exp_grab_x - 18.0, grab_y),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(exp_grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(exp_grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(exp_grab_x - 90.0, grab_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(exp_grab_x - 90.0, grab_y),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(grab_x + 30.0, grab_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(grab_x, grab_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(grab_x - 100.0, grab_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(grab_x - 100.0, grab_y),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_tablet_history_drawer_open().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn system_back_covers_all_overlay_sheet_inspector_and_mobile_pane_tiers() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-back-all-tiers");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_new_chat_target_picker_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_new_chat_target_picker_open().get_untracked());
    let _: bool = state.get_dynamic_webview_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_dynamic_webview_open().get_untracked());
    let _: bool = state
        .get_chat_inspector_tab()
        .set(Some(ChatInspectorTab::Charter));
    assert!(state.handle_system_back_step());
    assert!(state.get_chat_inspector_tab().get_untracked().is_none());
    let _: bool = state.get_mobile_pane().set(MobileWorkspacePane::Tools);
    assert!(state.handle_system_back_step());
    assert_eq!(
        state.get_mobile_pane().get_untracked(),
        MobileWorkspacePane::Chat
    );
    let dismissed_top: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let dt_cb: Rc<Cell<bool>> = Rc::clone(&dismissed_top);
    let _top_id: u64 = EuvOverlayStack::push("test-top-overlay", 900, move || {
        dt_cb.set(true);
    });
    assert!(state.handle_system_back_step());
    assert!(dismissed_top.get());
    assert!(!state.handle_system_back_step());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn composer_toolbar_hover_press_cancel_export_share_and_settings_reset() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-hover-reset-mcp");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let wid: WindowId = app.get_window_state().get_id();
    for a11y_lbl in [
        CHAT_ATTACH_A11Y_BTN,
        CHAT_VOICE_A11Y_SPEAK,
        CHAT_VOICE_CALL_A11Y_BTN,
        CHAT_DISPATCH_A11Y_TOGGLE,
    ] {
        if let Some((_, rect)) = find_node_id_and_bounds_by_a11y(&app, a11y_lbl) {
            let ev: PointerEvent = PointerEvent::mouse(
                rect.get_x() + rect.get_width() * 0.5,
                rect.get_y() + rect.get_height() * 0.5,
            );
            app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
            let _: FrameStats = app.step_frame().unwrap();
            app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
            let _: FrameStats = app.step_frame().unwrap();
            app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
            let _: FrameStats = app.step_frame().unwrap();
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(4.0, 4.0)));
            let _: FrameStats = app.step_frame().unwrap();
        }
    }
    if let Some((_, mic_rect)) = find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_A11Y_MIC) {
        let ev: PointerEvent = PointerEvent::mouse(
            mic_rect.get_x() + mic_rect.get_width() * 0.5,
            mic_rect.get_y() + mic_rect.get_height() * 0.5,
        );
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
        let _: FrameStats = app.step_frame().unwrap();
    }
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    if let Some((_, reset_rect)) = find_visible_text_bounds(&app, t(loc, I18N_KEY_SET_BTN_RESET)) {
        click_rect_center(&mut app, reset_rect);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    if let Some((_, ctx_tab_rect)) =
        find_visible_text_bounds(&app, t(loc, I18N_KEY_SET_TAB_CONTEXT))
    {
        click_rect_center(&mut app, ctx_tab_rect);
        let _: FrameStats = settle_app_animations(&mut app);
        for level_key in [
            I18N_KEY_SET_OUTPUT_TOOL_CALLS,
            I18N_KEY_SET_OUTPUT_FULL_PROCESS,
            I18N_KEY_SET_OUTPUT_AI_ONLY,
        ] {
            if let Some((_, opt_rect)) = find_visible_text_bounds(&app, t(loc, level_key)) {
                click_rect_center(&mut app, opt_rect);
                let _: FrameStats = settle_app_animations(&mut app);
            }
        }
    }
    let _: bool = state.pop_top_overlay();
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::ExportModal);
    let _: FrameStats = settle_app_animations(&mut app);
    if let Some((_, share_rect)) = find_visible_text_bounds(&app, t(loc, I18N_KEY_EXPORT_BTN_SHARE))
    {
        click_rect_center(&mut app, share_rect);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let _: bool = state.pop_top_overlay();
    let _: FrameStats = settle_app_animations(&mut app);
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: FrameStats = settle_app_animations(&mut app);
    let mut mcp_srv: DiscoveredMcpServer = DiscoveredMcpServer::default();
    let _: &mut DiscoveredMcpServer = mcp_srv
        .set_name("demo-mcp".to_string())
        .set_command_or_url("echo".to_string())
        .set_source_path("mcp.json".to_string());
    let mut prog: ProgressiveContextState = state.get_progressive_state().get_untracked();
    let _: &mut ProgressiveContextState = prog.set_mcp_servers(vec![mcp_srv]);
    let _: bool = state.get_progressive_state().set(prog);
    let _: FrameStats = settle_app_animations(&mut app);
    let mcp_tab_opt: Option<Rect> = app.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt == PROG_TAB_MCP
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
    if let Some(mcp_tab_rect) = mcp_tab_opt {
        click_rect_center(&mut app, mcp_tab_rect);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    assert!(find_visible_text_bounds(&app, "demo-mcp").is_some());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_run_details_defaults_collapsed_and_toggles_all_six_inspector_controls() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-run-details-toggle");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let inspector_labels: [&str; 6] = [
        CHAT_INSPECTOR_A11Y_SKILLS,
        CHAT_INSPECTOR_A11Y_MCP,
        CHAT_INSPECTOR_A11Y_CALLS,
        t(loc, I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_A11Y),
        CHAT_INSPECTOR_A11Y_CHARTER,
        t(loc, I18N_KEY_CHAT_OUTPUT_LEVEL_A11Y),
    ];
    assert!(
        find_node_id_and_bounds_by_a11y(&app, CHAT_RUN_DETAILS_TOGGLE_A11Y).is_none(),
        "Run Details toggle must not mount in the chat surface"
    );
    let (_, overflow_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
            .expect("More Actions overflow button must be visible in top-right header");
    for label in inspector_labels {
        assert!(
            find_node_id_and_bounds_by_a11y(&app, label).is_none(),
            "inspector control {label} must stay hidden while overflow menu is closed"
        );
    }
    click_rect_center(&mut app, overflow_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    for label in inspector_labels {
        assert!(
            find_node_id_and_bounds_by_a11y(&app, label).is_some(),
            "inspector control {label} must be visible inside More Actions overflow menu"
        );
    }
    let (_, skills_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_INSPECTOR_A11Y_SKILLS)
            .expect("Skills inspector control must be clickable");
    click_rect_center(&mut app, skills_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Skills)
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_run_details_toggle_shows_concise_active_call_summary() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-run-details-summary");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let record: AgentCallRecord = AgentCallRecord::new(
        "run-details-summary-call".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        "{}".to_string(),
        AgentCallStatus::Running,
    );
    let _: bool = state.get_thread_call_records().set(vec![record]);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_node_id_and_bounds_by_a11y(&app, CHAT_RUN_DETAILS_TOGGLE_A11Y).is_none());
    let (_, overflow_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
            .expect("More Actions overflow button must mount in top-right header");
    click_rect_center(&mut app, overflow_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let calls_expected: String = format!(
        "{} 1",
        t(
            state.active_locale_untracked(),
            I18N_KEY_INSPECTOR_TITLE_CALLS
        )
    );
    assert!(find_visible_text_bounds(&app, &calls_expected).is_some());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn composer_more_tray_defaults_collapsed_and_preserves_secondary_actions() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-composer-more-tray");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences =
        prefs.set_telemetry(TelemetryVisibility::new(true, false, false, false));
    let _: bool = state.get_user_preferences().set(prefs);
    let _: bool = state
        .get_queued_user_prompts()
        .set(vec!["queued follow-up".to_string()]);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let popover_labels: [&str; 3] = [
        CHAT_PLUS_ACTION_ATTACH_A11Y,
        t(loc, I18N_KEY_VISION_CAMERA),
        t(loc, I18N_KEY_VISION_SCREEN_SHARE),
    ];
    let (_, more_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("composer + popover toggle must be mounted");
    for label in popover_labels {
        assert!(
            find_node_id_and_bounds_by_a11y(&app, label).is_none(),
            "composer popover action {label} must default collapsed"
        );
    }
    assert!(find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_A11Y_MIC).is_some());
    assert!(find_node_id_and_bounds_by_a11y(&app, CHAT_VOICE_CALL_A11Y_BTN).is_some());
    assert!(find_node_id_and_bounds_by_a11y(&app, CHAT_DISPATCH_A11Y_TOGGLE).is_some());
    assert!(find_node_id_and_bounds_by_a11y(&app, CHAT_DISPATCH_A11Y_CLEAR_QUEUE).is_some());
    assert!(find_visible_node_by_a11y_prefix(&app, CHAT_CONTEXT_RING_A11Y).is_none());
    let high_ctx_tokens: u64 = state.active_context_window_tokens() * 65 / 100;
    state.get_last_context_tokens().set(high_ctx_tokens);
    let _: bool = state.get_composer_telemetry().set("ctx 65%".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_node_by_a11y_prefix(&app, CHAT_CONTEXT_RING_A11Y).is_some());
    click_rect_center(&mut app, more_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    for label in popover_labels {
        assert!(
            find_node_id_and_bounds_by_a11y(&app, label).is_some(),
            "composer popover action {label} must be visible after expanding + menu"
        );
    }
    click_rect_center(&mut app, more_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, mode_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_DISPATCH_A11Y_TOGGLE)
            .expect("dispatch mode toggle must be clickable");
    click_rect_center(&mut app, mode_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_send_dispatch_mode(),
        SendDispatchMode::Interrupt
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mobile_omits_bottom_navigation_and_stays_clean() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-mobile-no-bottom-nav");
    seed_sample_workspace(&ws);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(3.0);
    spec.set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut app, _state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(count_visible_a11y_role(&app, A11yRole::Navigation), 0);
    assert!(find_node_id_and_bounds_by_a11y(&app, "Primary navigation").is_none());
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn narrow_desktop_keeps_sidebars_drawer_driven() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-narrow-desktop-drawers");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1100,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(count_visible_a11y_role(&app, A11yRole::Navigation), 0);
    assert!(!state.get_right_pane_open().get_untracked());
    let (_, history_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_HISTORY)
            .expect("narrow desktop history control must use the drawer");
    click_rect_center(&mut app, history_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    state.close_overlay(OverlayLayer::TabletHistoryDrawer);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, files_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_FILES)
        .expect("narrow desktop files control must use the drawer");
    click_rect_center(&mut app, files_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_mobile_files_drawer_open().get_untracked());
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mobile_ultra_narrow_phone_omits_bottom_navigation_without_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-mobile-no-bottom-nav-320");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        320,
        640,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, _state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(count_visible_a11y_role(&app, A11yRole::Navigation), 0);
    assert!(find_node_id_and_bounds_by_a11y(&app, "Primary navigation").is_none());
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn streaming_reasoning_preserves_scroll_offset_across_continuous_updates() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-reasoning-scroll-preserve");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_output_level(ChatOutputLevel::FullProcess);
    state.update_preferences(prefs);
    let long_reasoning: String = (0..40)
        .map(|i: usize| {
            format!("Step {i}: analyzing architecture and layout constraints in detail.")
        })
        .collect::<Vec<String>>()
        .join("\n");
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Reasoning {
            text: long_reasoning.clone(),
        }]);
    let _: bool = state
        .get_streaming_reasoning_content()
        .set(long_reasoning.clone());
    let _: FrameStats = settle_app_animations(&mut app);
    let find_reasoning_scroll: fn(&App) -> Option<(NodeId, f32, f32)> =
        |app_ref: &App| -> Option<(NodeId, f32, f32)> {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        if node.style_ref().get_layout().get_overflow() != Overflow::Scroll {
                            continue;
                        }
                        let lb: LayoutBox = node.get_layout_box();
                        let max_y: f32 = (lb.get_content_size().get_height()
                            - lb.get_bounds().get_height())
                        .max(0.0);
                        if lb.get_bounds().get_height() <= CHAT_REASONING_MAX_HEIGHT_PX + 2.0
                            && max_y > 40.0
                        {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            return Some((nid, lb.get_scroll_offset().get_y(), max_y));
                        }
                    }
                    None
                },
                None,
            )
        };
    let (scroll_nid, _, max_y): (NodeId, f32, f32) =
        find_reasoning_scroll(&app).expect("streaming reasoning scroll container must exist");
    let target_y: f32 = (max_y * 0.5).max(36.0).min(max_y);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_nid, Point::new(0.0, target_y));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let extended_reasoning: String =
        format!("{long_reasoning}\nStep 40: additional streaming reasoning token arrives.");
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Reasoning {
            text: extended_reasoning.clone(),
        }]);
    let _: bool = state
        .get_streaming_reasoning_content()
        .set(extended_reasoning);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, after_y, _): (NodeId, f32, f32) = find_reasoning_scroll(&app)
        .expect("streaming reasoning scroll container must still exist after delta");
    assert!(
        (after_y - target_y).abs() <= 1.0,
        "reasoning scroll_offset must be preserved across streaming updates: expected {target_y}, got {after_y}"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wide_desktop_hides_mobile_bottom_nav_and_keeps_explorer_collapsed() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-wide-desktop-nav-hidden");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1440,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(count_visible_a11y_role(&app, A11yRole::Navigation), 1);
    let only_nav_is_sidebar: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Navigation
                            && a.get_label() == t(AppLocale::En, I18N_KEY_SHELL_A11Y_SIDEBAR_NAV)
                    })
            })
        },
        false,
    );
    assert!(
        only_nav_is_sidebar,
        "wide desktop should show only the sidebar Navigation landmark and hide mobile bottom nav"
    );
    assert!(!state.get_right_pane_open().get_untracked());
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn schedules_view_renders_run_history_records_cleanly_without_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-schedules-history");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1440,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    let mut rec_ok: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-ok-1".to_string(),
        "sched-1".to_string(),
        "12:00:00".to_string(),
        "12:00:01".to_string(),
        1200,
        ScheduledTaskRunState::Succeeded,
    );
    let _: &mut ScheduledTaskRunRecord = rec_ok.set_output_preview("All checks passed".to_string());
    let mut rec_err: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-err-2".to_string(),
        "sched-1".to_string(),
        "12:05:00".to_string(),
        "12:05:02".to_string(),
        2100,
        ScheduledTaskRunState::Failed,
    );
    let _: &mut ScheduledTaskRunRecord = rec_err
        .set_retry_attempt(1)
        .set_error(Some("network timeout".to_string()));
    let mut task: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-1".to_string(),
        "Nightly Audit".to_string(),
        "Run quick workspace check".to_string(),
        300,
        true,
    );
    let _: &mut ScheduledAgentTask = task
        .set_last_run_at("12:05:02".to_string())
        .set_run_count(2)
        .set_run_history(vec![rec_ok, rec_err]);
    let _: bool = state.get_scheduled_tasks().set(vec![task]);
    state.switch_center_view(WorkspaceCenterView::Schedules);
    let _: FrameStats = settle_app_animations(&mut app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    for (file_name, expected_lang) in [
        ("run.sh", "bash"),
        ("cfg.json", "json"),
        ("Cargo.toml", "toml"),
        ("spec.yaml", "yaml"),
        ("index.html", "html"),
    ] {
        let sample_path: PathBuf = ws.join(file_name);
        let _: Result<(), io::Error> = fs::write(&sample_path, "sample content\n");
        let path_str: String = sample_path.to_string_lossy().to_string();
        state.open_local_file_preview(&path_str, file_name);
        let preview: FilePreviewPayload = state.get_file_preview().get_untracked().unwrap();
        assert_eq!(preview.get_language(), expected_lang);
    }
    state.push_log(LogLevel::Error, "exec", "Build failed detail".to_string());
    state.switch_center_view(WorkspaceCenterView::Terminal);
    let _: FrameStats = settle_app_animations(&mut app);
    if let Some((_, log_bounds)) = find_visible_text_bounds(&app, "Build failed detail") {
        click_rect_center(&mut app, log_bounds);
        let _: FrameStats = settle_app_animations(&mut app);
        let term_report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            term_report.get_error_count(),
            0,
            "{:?}",
            term_report.get_findings()
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn find_visible_exact_text_bounds_in_subtree(
    app: &App,
    root_id: NodeId,
    exact: &str,
) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid)
                    && node.get_alive()
                    && tree.is_node_visible(nid)
                {
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == exact
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((nid, bounds));
                    }
                    for child_id in tree.children_iter(nid) {
                        stack.push(child_id);
                    }
                }
            }
            None
        },
        None,
    )
}

fn find_visible_exact_text_bounds(app: &App, exact: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt == exact
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((nid, bounds));
                    }
                }
            }
            None
        },
        None,
    )
}

#[test]
fn code_viewer_binary_clipping_diff_toggle_and_tablet_shell_webview_parity() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let long_utf8_line: String = "中".repeat(EXP_PREVIEW_MAX_LINE_BYTES);
    let (clipped_code, clipped_trunc, clipped_lines, any_clipped): (String, bool, usize, bool) =
        bound_code_preview_for_render(&long_utf8_line);
    assert!(!clipped_trunc);
    assert!(any_clipped);
    assert_eq!(clipped_lines, 1);
    assert!(clipped_code.ends_with(EXP_PREVIEW_LINE_CLIP_SUFFIX));
    assert!(clipped_code.len() <= EXP_PREVIEW_MAX_LINE_BYTES + EXP_PREVIEW_LINE_CLIP_SUFFIX.len());
    let wide_chunk: String = "a".repeat(1_024);
    let many_lines_src: String = vec![wide_chunk; 200].join("\n");
    let (trunc_code, was_trunc, shown_lines, _): (String, bool, usize, bool) =
        bound_code_preview_for_render(&many_lines_src);
    assert!(was_trunc);
    assert!(shown_lines < 200);
    assert!(trunc_code.len() <= EXP_PREVIEW_MAX_BYTES);
    let ws: PathBuf = make_app_temp_dir("ux-parity-code-viewer-cov");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let bin_mib: FilePreviewPayload = FilePreviewPayload::new(
        "assets/blob.bin".to_string(),
        EXP_PREVIEW_BINARY_SENTINEL.to_string(),
        String::new(),
        0,
        2 * 1024 * 1024,
        false,
    );
    let _: bool = state.get_file_preview().set(Some(bin_mib));
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "2.0 MiB").is_some());
    let bin_bytes: FilePreviewPayload = FilePreviewPayload::new(
        "assets/tiny.bin".to_string(),
        EXP_PREVIEW_BINARY_SENTINEL.to_string(),
        String::new(),
        0,
        512,
        false,
    );
    let _: bool = state.get_file_preview().set(Some(bin_bytes));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "512 B").is_some());
    let close_lbl: &str = t(AppLocale::En, I18N_KEY_EXPLORER_CLOSE);
    let (_, empty_close_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, close_lbl)
        .expect("binary code viewer empty header must expose Close button");
    click_rect_center(&mut app, empty_close_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_code_modal_open().get_untracked());
    let clipped_preview: FilePreviewPayload = FilePreviewPayload::new(
        "src/wide.rs".to_string(),
        "rust".to_string(),
        long_utf8_line,
        1,
        (EXP_PREVIEW_MAX_LINE_BYTES * 3) as u64,
        false,
    );
    let _: bool = state.get_file_preview().set(Some(clipped_preview));
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Preview);
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "2.0 KiB").is_some());
    let short_preview: FilePreviewPayload = FilePreviewPayload::new(
        "src/lib.rs".to_string(),
        "rust".to_string(),
        "pub fn demo() -> i32 { 1 }\n".to_string(),
        1,
        27,
        false,
    );
    let sample_diff: FileDiffPayload = FileDiffPayload::new(
        "src/lib.rs".to_string(),
        "pub fn demo() -> i32 { 0 }\n".to_string(),
        "pub fn demo() -> i32 { 1 }\n".to_string(),
        1,
        1,
    );
    let _: bool = state.get_file_preview().set(Some(short_preview));
    let _: bool = state.get_latest_diff().set(Some(sample_diff));
    let _: FrameStats = settle_app_animations(&mut app);
    let diff_lbl: &str = t(AppLocale::En, I18N_KEY_EXPLORER_DIFF);
    let (_, diff_btn_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, diff_lbl)
        .or_else(|| find_visible_exact_text_bounds(&app, diff_lbl))
        .expect("code viewer header must expose Diff action when changes exist");
    click_rect_center(&mut app, diff_btn_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_code_stage_mode().get_untracked(),
        CodeStageMode::Diff
    );
    let _: bool = state.get_latest_diff().set(None);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_visible_text_bounds(&app, t(AppLocale::En, I18N_KEY_EXPLORER_DIFF_EMPTY_TITLE))
            .is_some()
    );
    let code_lbl: &str = t(AppLocale::En, I18N_KEY_EXPLORER_CODE);
    let (_, prev_btn_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, code_lbl)
        .or_else(|| find_visible_exact_text_bounds(&app, code_lbl))
        .expect("diff viewer header must expose Code preview toggle button");
    click_rect_center(&mut app, prev_btn_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_code_stage_mode().get_untracked(),
        CodeStageMode::Preview
    );
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Diff);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, diff_close_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, close_lbl)
        .expect("diff viewer header must expose Close button");
    click_rect_center(&mut app, diff_close_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_code_modal_open().get_untracked());
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 820, 900, 1.0));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_code_modal_open().get_untracked());
    state.close_overlay(OverlayLayer::CodeViewer);
    let _: bool = state.get_dynamic_webview_title().set("   ".to_string());
    let _: bool = state
        .get_dynamic_webview_url()
        .set("https://example.com".to_string());
    let _: bool = state.get_dynamic_webview_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_node_id_and_bounds_by_a11y(
            &app,
            t(AppLocale::En, I18N_KEY_STATE_DEFAULT_WEBVIEW_TITLE)
        )
        .is_some()
    );
    let _: bool = state.get_dynamic_webview_open().set(false);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn scroll_into_view_and_settle(app: &mut App, nid: NodeId) {
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.request_scroll_into_view(nid);
        },
        (),
    );
    let _: FrameStats = settle_app_animations(app);
}

#[test]
fn chat_model_picker_empty_nameless_slash_and_context_ring_parity() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-chat-picker-slash");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_model_store().set(ModelConfigStore::default());
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_visible_text_bounds(&app, t(AppLocale::En, I18N_KEY_MODELS_EMPTY_TITLE)).is_some()
    );
    let mut nameless: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = nameless
        .set_id("p-nameless".to_string())
        .set_name(String::new())
        .set_model_id("gpt-5-nano".to_string())
        .set_base_url("https://example.invalid/v1".to_string());
    let store: ModelConfigStore = ModelConfigStore::new("p-nameless".to_string(), vec![nameless]);
    let _: bool = state.get_model_store().set(store);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_node_id_and_bounds_by_a11y(&app, "gpt-5-nano · Active").is_some());
    let wid: WindowId = app.get_window_state().get_id();
    let bg_ev: PointerEvent = PointerEvent::mouse(640.0, 100.0);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, bg_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, bg_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, bg_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_composer_model_picker_open().get_untracked());
    let pill_label: String = state.composer_model_labels()[0].clone();
    let (_, pill_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, &pill_label)
        .expect("nameless model profile must render composer pill");
    click_rect_center(&mut app, pill_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_composer_model_picker_open().get_untracked());
    let input_id: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<NodeId> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if let Some(b) = tree.node_screen_bounds(nid)
                            && b.get_width() > 20.0
                            && b.get_height() > 10.0
                        {
                            return Some(nid);
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("composer input node must exist");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_composer_model_picker_open().get_untracked());
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_composer_draft().set("/mode".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_composer_model_picker_open().get_untracked());
    let (_, mode_row_rect): (NodeId, Rect) = find_visible_exact_text_bounds(&app, "/mode")
        .expect("slash menu must display /mode suggestion row");
    click_rect_center(&mut app, mode_row_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_composer_draft().get_untracked(), "/mode ");
    let _: bool = state
        .get_composer_draft()
        .set("/zzzz_nonexistent_cmd".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_node_id_and_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y).is_none());
    let _: bool = state.get_composer_draft().set("/swarm".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_composer_draft().get_untracked(), "/swarm ");
    let tid: String = state.get_active_thread_id().get_untracked();
    let _: String = state.append_message_to_thread_returning_id(
        &tid,
        ChatRole::System,
        "System",
        ("System notice for coverage".to_string(), String::new()),
        Vec::new(),
        None,
    );
    let next_id: String = format!("turn-{}", state.get_next_msg_seq().get());
    let _: bool = state.get_speaking_message_id().set(Some(next_id));
    let _: bool = state.get_voice_is_speaking().set(true);
    let _: String = state.append_message_to_thread_returning_id(
        &tid,
        ChatRole::Assistant,
        "Assistant",
        (
            "Assistant response currently reading aloud".to_string(),
            String::new(),
        ),
        Vec::new(),
        None,
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_node_id_and_bounds_by_a11y(
            &app,
            t(AppLocale::En, I18N_KEY_CHAT_A11Y_MSG_STOP_READING)
        )
        .is_some()
    );
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut TelemetryVisibility = prefs.get_mut_telemetry().set_show_composer_telemetry(true);
    let _: bool = state.get_user_preferences().set(prefs);
    state.get_last_context_tokens().set(1_000_000);
    let _: bool = state.get_composer_telemetry().set("99%".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let ring_prefix: &str = t(AppLocale::En, I18N_KEY_CHAT_A11Y_CONTEXT_RING);
    let (_, ring_rect): (NodeId, Rect) = find_visible_node_by_a11y_prefix(&app, ring_prefix)
        .expect("composer context occupancy ring pill must mount above threshold");
    click_rect_center(&mut app, ring_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn terminal_plugins_and_progressive_mcp_env_ux_parity() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-term-plugins-mcp");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let mut cp: TerminalSessionCheckpoint = TerminalSessionCheckpoint::default();
    let _: &mut TerminalSessionCheckpoint = cp
        .set_session_id("term-cov-1".to_string())
        .set_title("Restored Shell".to_string())
        .set_working_dir(ws.to_string_lossy().to_string())
        .set_command_history(vec!["ls -la".to_string(), "pwd".to_string()])
        .set_was_running_at_exit(false);
    let _: bool = state.get_recovered_terminal_sessions().set(vec![cp]);
    state.push_log(LogLevel::Warn, "exec", "Copyable terminal line".to_string());
    state.push_log(
        LogLevel::Custom("AUDIT"),
        "audit",
        "Custom audit level line".to_string(),
    );
    state.switch_center_view(WorkspaceCenterView::Terminal);
    let _: FrameStats = settle_app_animations(&mut app);
    let plan_a11y: &str = t(AppLocale::En, I18N_KEY_TERMINAL_A11Y_PLAN_READONLY);
    let (_, plan_rect_0): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, plan_a11y)
        .expect("terminal PlanReadOnly toggle pill must be visible");
    click_rect_center(&mut app, plan_rect_0);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::PlanReadOnly
    );
    let (_, plan_rect_1): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, plan_a11y)
        .expect("terminal PlanReadOnly toggle pill must remain visible");
    click_rect_center(&mut app, plan_rect_1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::AutoSafe
    );
    let (_, log_rect): (NodeId, Rect) = find_visible_text_bounds(&app, "Copyable terminal line")
        .expect("terminal log entry must be visible");
    click_rect_center(&mut app, log_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let copy_a11y: &str = t(AppLocale::En, I18N_KEY_TERMINAL_A11Y_COPY_ENTRY);
    let (_, copy_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, copy_a11y)
        .expect("expanded terminal log entry must expose Copy button");
    click_rect_center(&mut app, copy_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_visible_exact_text_bounds(&app, t(AppLocale::En, I18N_KEY_CHAT_BTN_COPIED)).is_some()
    );
    let (_, custom_log_rect): (NodeId, Rect) =
        find_visible_text_bounds(&app, "Custom audit level line")
            .expect("custom level terminal log entry must be visible");
    click_rect_center(&mut app, custom_log_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let manifest_json: &str = r#"{
        "schema_version": 1,
        "id": "ux.cov-ext",
        "name": "UX Coverage Pulse",
        "version": "1.0.0",
        "description": "Custom dynamic plugin for UX coverage parity.",
        "category": "custom",
        "author": "UX Suite",
        "icon": "sparkles",
        "default_enabled": true,
        "capabilities": ["slash_commands"],
        "views": [],
        "commands": [{
            "trigger": "/ux-cov-ping",
            "usage": "/ux-cov-ping",
            "description": "Ping coverage plugin.",
            "response_template": "pong",
            "blocks": []
        }]
    }"#;
    let _: DynamicImportOutcome = state.import_plugin_from_json(manifest_json, false).unwrap();
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: bool = state
        .get_plugin_search_query()
        .set("UX Coverage Pulse".to_string());
    let mut snaps: Vec<PluginStatusSnapshot> = state.get_plugin_snapshots().get_untracked();
    for snap in snaps.iter_mut() {
        if snap.get_manifest().get_id() == "ux.cov-ext" {
            let _: &mut PluginStatusSnapshot =
                snap.set_last_error(Some("Simulated load warning".to_string()));
        }
    }
    let _: bool = state.get_plugin_snapshots().set(snaps);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "Simulated load warning").is_some());
    let disable_a11y: String = format!(
        "{} UX Coverage Pulse",
        t(AppLocale::En, I18N_KEY_PLUGINS_BTN_DISABLE)
    );
    let (toggle_nid, _): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, &disable_a11y)
        .expect("custom plugin card must expose Disable switch");
    scroll_into_view_and_settle(&mut app, toggle_nid);
    let (_, toggle_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, &disable_a11y)
        .expect("custom plugin card Disable switch must be visible after scroll");
    click_rect_center(&mut app, toggle_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.is_plugin_enabled("ux.cov-ext"));
    let (reload_nid, _): (NodeId, Rect) =
        find_visible_exact_text_bounds(&app, t(AppLocale::En, I18N_KEY_PLUGINS_BTN_RELOAD))
            .expect("custom plugin card must expose Reload button");
    scroll_into_view_and_settle(&mut app, reload_nid);
    let (_, reload_rect): (NodeId, Rect) =
        find_visible_exact_text_bounds(&app, t(AppLocale::En, I18N_KEY_PLUGINS_BTN_RELOAD))
            .expect("custom plugin card Reload button must be visible after scroll");
    click_rect_center(&mut app, reload_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let (remove_nid, _): (NodeId, Rect) =
        find_visible_exact_text_bounds(&app, t(AppLocale::En, I18N_KEY_PLUGINS_BTN_REMOVE))
            .expect("custom plugin card must expose Remove button");
    scroll_into_view_and_settle(&mut app, remove_nid);
    let (_, remove_rect): (NodeId, Rect) =
        find_visible_exact_text_bounds(&app, t(AppLocale::En, I18N_KEY_PLUGINS_BTN_REMOVE))
            .expect("custom plugin card Remove button must be visible after scroll");
    click_rect_center(&mut app, remove_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !state
            .get_plugin_snapshots()
            .get_untracked()
            .iter()
            .any(|s: &PluginStatusSnapshot| s.get_manifest().get_id() == "ux.cov-ext")
    );
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let mut mcp_srv: DiscoveredMcpServer = DiscoveredMcpServer::default();
    let _: &mut DiscoveredMcpServer = mcp_srv
        .set_name("env-mcp".to_string())
        .set_transport("stdio".to_string())
        .set_command_or_url("node".to_string())
        .set_env_keys(vec!["API_TOKEN".to_string(), "REGION".to_string()])
        .set_source_path("mcp.json".to_string());
    let mut prog: ProgressiveContextState = state.get_progressive_state().get_untracked();
    let _: &mut ProgressiveContextState = prog.set_mcp_servers(vec![mcp_srv]);
    let _: bool = state.get_progressive_state().set(prog);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, mcp_tab_rect): (NodeId, Rect) = find_visible_exact_text_bounds(&app, PROG_TAB_MCP)
        .expect("progressive panel must expose MCP tab");
    click_rect_center(&mut app, mcp_tab_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "API_TOKEN, REGION").is_some());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sidebar_default_workspace_hides_unpinned_plugins_and_pin_switch_toggles_entry() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-sidebar-pin-v070");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.pinned_sidebar_plugin_views().is_empty());
    assert!(find_visible_exact_text_bounds(&app, "Hello Wave").is_none());
    assert!(find_visible_exact_text_bounds(&app, "Analytics").is_none());
    assert!(find_visible_exact_text_bounds(&app, "Chat").is_some());
    assert!(find_visible_exact_text_bounds(&app, "Plugins").is_some());
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_visible_text_bounds(&app, t(AppLocale::En, I18N_KEY_PLUGINS_PIN_SIDEBAR)).is_some()
    );
    state.set_plugin_pinned_in_sidebar(VIEW_ID_ANALYTICS, true);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.is_plugin_pinned_in_sidebar(VIEW_ID_ANALYTICS));
    assert!(
        state
            .pinned_sidebar_plugin_views()
            .iter()
            .any(|v: &PluginViewSpec| v.get_id().as_str() == VIEW_ID_ANALYTICS)
    );
    let (_, analytics_nav_rect): (NodeId, Rect) = find_visible_exact_text_bounds(&app, "Analytics")
        .expect("pinned Analytics plugin must appear in sidebar Workspace");
    click_rect_center(&mut app, analytics_nav_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked().as_str(),
        VIEW_ID_ANALYTICS
    );
    state.set_plugin_pinned_in_sidebar(VIEW_ID_ANALYTICS, false);
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.is_plugin_pinned_in_sidebar(VIEW_ID_ANALYTICS));
    assert!(find_visible_exact_text_bounds(&app, "Analytics").is_none());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sidebar_pinned_plugins_sort_in_lexicographical_order_across_locales() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-sidebar-lex-sort");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_TERMINAL, true);
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_SKILLS, true);
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, true);
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_ANALYTICS, true);
    state.set_plugin_pinned_in_sidebar(VIEW_ID_BUILTIN_TERMINAL, true);
    state.set_plugin_pinned_in_sidebar(VIEW_ID_BUILTIN_SKILLS, true);
    state.set_plugin_pinned_in_sidebar(VIEW_ID_MEMORY, true);
    state.set_plugin_pinned_in_sidebar(VIEW_ID_ANALYTICS, true);
    let _: FrameStats = settle_app_animations(&mut app);
    let en_views: Vec<PluginViewSpec> = state.pinned_sidebar_plugin_views();
    let en_titles: Vec<String> = en_views
        .iter()
        .map(|view: &PluginViewSpec| {
            localized_plugin_view_title(AppLocale::En, view.get_id(), view.get_title())
        })
        .collect();
    assert_eq!(en_titles.len(), 4);
    let mut en_expected: Vec<String> = en_titles.clone();
    en_expected.sort_by(|lhs: &String, rhs: &String| {
        lhs.to_lowercase()
            .cmp(&rhs.to_lowercase())
            .then_with(|| lhs.cmp(rhs))
    });
    assert_eq!(en_titles, en_expected);
    let (en_nav_id, _): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(
        &app,
        t(AppLocale::En, I18N_KEY_HISTORY_A11Y_WORKSPACE_SCROLL),
    )
    .expect("workspace sidebar scroll container must be visible");
    let mut prev_en_y: f32 = f32::NEG_INFINITY;
    for title in en_titles.iter() {
        let (_, rect): (NodeId, Rect) =
            find_visible_exact_text_bounds_in_subtree(&app, en_nav_id, title.as_str())
                .expect("pinned plugin title must be visible in sidebar");
        assert!(
            rect.get_y() > prev_en_y,
            "sidebar plugin '{title}' must render in lexicographical Y order"
        );
        prev_en_y = rect.get_y();
    }
    state.set_ui_locale(AppLocale::ZhCn);
    let _: FrameStats = settle_app_animations(&mut app);
    let zh_views: Vec<PluginViewSpec> = state.pinned_sidebar_plugin_views();
    let zh_titles: Vec<String> = zh_views
        .iter()
        .map(|view: &PluginViewSpec| {
            localized_plugin_view_title(AppLocale::ZhCn, view.get_id(), view.get_title())
        })
        .collect();
    assert_eq!(zh_titles.len(), 4);
    let mut zh_expected: Vec<String> = zh_titles.clone();
    zh_expected.sort_by(|lhs: &String, rhs: &String| {
        lhs.to_lowercase()
            .cmp(&rhs.to_lowercase())
            .then_with(|| lhs.cmp(rhs))
    });
    assert_eq!(zh_titles, zh_expected);
    let (zh_nav_id, _): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(
        &app,
        t(AppLocale::ZhCn, I18N_KEY_HISTORY_A11Y_WORKSPACE_SCROLL),
    )
    .expect("localized workspace sidebar scroll container must be visible");
    let mut prev_zh_y: f32 = f32::NEG_INFINITY;
    for title in zh_titles.iter() {
        let (_, rect): (NodeId, Rect) =
            find_visible_exact_text_bounds_in_subtree(&app, zh_nav_id, title.as_str())
                .expect("localized pinned plugin title must be visible in sidebar");
        assert!(
            rect.get_y() > prev_zh_y,
            "localized sidebar plugin '{title}' must render in lexicographical Y order"
        );
        prev_zh_y = rect.get_y();
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn recursive_subagent_sidebar_tree_expands_collapses_and_selects_nested_children() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-subagent-tree-v070");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let root_id: String = state.get_active_thread_id().get_untracked();
    let child_id: String = state.create_child_subagent_thread(
        &root_id,
        "planner",
        "Architect",
        "task-sub-1",
        "Draft architecture plan",
    );
    let grand_id: String = state.create_child_subagent_thread(
        &child_id,
        "auditor",
        "Verifier",
        "task-sub-2",
        "Verify security gates",
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    assert!(find_visible_exact_text_bounds(&app, "+2").is_some());
    assert!(find_visible_text_bounds(&app, "@planner").is_some());
    assert!(find_visible_text_bounds(&app, "@auditor").is_some());
    let collapse_child_lbl: String = t_replace(
        AppLocale::En,
        I18N_KEY_HISTORY_COLLAPSE_SUBAGENTS,
        &[(I18N_PH_COUNT, "1")],
    );
    let (_, collapse_child_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, &collapse_child_lbl)
            .expect("expanded child thread must expose subtree collapse chevron");
    click_rect_center(&mut app, collapse_child_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    assert!(find_visible_text_bounds(&app, "@planner").is_some());
    assert!(find_visible_text_bounds(&app, "@auditor").is_none());
    let collapse_root_lbl: String = t_replace(
        AppLocale::En,
        I18N_KEY_HISTORY_COLLAPSE_SUBAGENTS,
        &[(I18N_PH_COUNT, "2")],
    );
    let (_, collapse_root_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, &collapse_root_lbl)
            .expect("expanded root thread must expose subtree collapse chevron");
    click_rect_center(&mut app, collapse_root_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "@planner").is_none());
    assert!(find_visible_text_bounds(&app, "@auditor").is_none());
    let expand_root_lbl: String = t_replace(
        AppLocale::En,
        I18N_KEY_HISTORY_EXPAND_SUBAGENTS,
        &[(I18N_PH_COUNT, "2")],
    );
    let (_, expand_root_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, &expand_root_lbl)
            .expect("collapsed root thread must expose subtree expand chevron");
    click_rect_center(&mut app, expand_root_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    assert!(find_visible_text_bounds(&app, "@planner").is_some());
    assert!(find_visible_text_bounds(&app, "@auditor").is_none());
    let expand_child_lbl: String = t_replace(
        AppLocale::En,
        I18N_KEY_HISTORY_EXPAND_SUBAGENTS,
        &[(I18N_PH_COUNT, "1")],
    );
    let (_, expand_child_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, &expand_child_lbl)
            .expect("collapsed child thread must expose nested subtree expand chevron");
    click_rect_center(&mut app, expand_child_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, grand_rect): (NodeId, Rect) = find_visible_text_bounds(&app, "@auditor")
        .expect("grandchild sub-agent thread must render when child subtree expands");
    click_rect_center(&mut app, grand_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), grand_id);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn route_stack_header_back_chevron_and_lifted_overlays_dismiss_in_order() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-route-back-v070");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    state.select_plugin_view(VIEW_ID_BUILTIN_SWARM);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.can_go_back());
    let back_a11y: String = format!("‹ {}", t(AppLocale::En, I18N_KEY_SHELL_BTN_HOME_CHAT));
    assert!(find_node_id_and_bounds_by_a11y(&app, &back_a11y).is_some());
    let _: bool = state.get_header_overflow_menu_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state
        .get_history_context_menu()
        .set(Some(("thread-1".to_string(), Point::new(40.0, 120.0))));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.handle_system_back_step());
    assert!(state.get_history_context_menu().get_untracked().is_none());
    assert!(state.get_header_overflow_menu_open().get_untracked());
    assert!(state.handle_system_back_step());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_header_overflow_menu_open().get_untracked());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked().as_str(),
        VIEW_ID_BUILTIN_SWARM
    );
    assert!(state.handle_system_back_step());
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked().as_str(),
        VIEW_ID_CORE_PLUGINS
    );
    let (_, back_rect): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, &back_a11y)
        .expect("header back chevron must remain visible while route stack is non-empty");
    click_rect_center(&mut app, back_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked().as_str(),
        VIEW_ID_CORE_CHAT
    );
    assert!(!state.can_go_back());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn live_reactivity_updates_swarm_skills_explorer_and_locale_without_reload() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-live-reactivity-v070");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    state.select_plugin_view(VIEW_ID_BUILTIN_SWARM);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, roster_tab_rect): (NodeId, Rect) =
        find_visible_exact_text_bounds(&app, t(AppLocale::En, I18N_KEY_SWARM_TAB_ROSTER))
            .expect("swarm panel must expose Roster tab");
    click_rect_center(&mut app, roster_tab_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "live-worker".to_string(),
        "Verifier".to_string(),
        "Live task reactivity smoke".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let _: AsyncSubAgentTaskRecord = state.subagent_scheduler().spawn_board_task(req);
    state.bump_subagent_tasks_rev();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "@live-worker").is_some());
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    state.set_ui_locale(AppLocale::ZhCn);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, t(AppLocale::ZhCn, I18N_KEY_PLUGINS_TITLE)).is_some());
    state.set_ui_locale(AppLocale::En);
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    state.bump_skills_revision();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, t(AppLocale::En, I18N_KEY_SKILLS_TITLE)).is_some());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn ux_scene_contains_text(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains(needle)
                {
                    return true;
                }
            }
            false
        },
        false,
    )
}

fn ux_invoke_click_by_exact_text(app: &App, label: &str) -> bool {
    let found: Option<(NodeId, EventHandler)> = app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, EventHandler)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = matches!(node.get_kind(), NodeKind::Text(txt) if txt == label);
                if !matched {
                    continue;
                }
                let mut cur_opt: Option<NodeId> =
                    Some(NodeId::new(idx as u32, node.get_generation()));
                while let Some(cur) = cur_opt {
                    let Some(cur_node) = tree.get_node(cur) else {
                        break;
                    };
                    if let Some(cb) = cur_node
                        .get_handlers()
                        .handler_for(&EventKind::Click(Point::new(0.0, 0.0)))
                    {
                        return Some((cur, cb));
                    }
                    cur_opt = cur_node.parent_id();
                }
            }
            None
        },
        None,
    );
    if let Some((target_id, cb)) = found {
        let ev: Event = Event::new(target_id, EventKind::Click(Point::new(0.0, 0.0)));
        cb.borrow_mut()(&ev);
        return true;
    }
    false
}

#[test]
fn settings_hot_swap_controls_display_effective_version_rollback_and_restore() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-settings-hotswap-v070");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_EFFECTIVE_VERSION)
    ));
    assert!(!ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_ROLLBACK_WASM)
    ));
    assert!(!ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_RESTORE_BUILTIN)
    ));
    let mut active_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let prior_entry: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
        "0.7.0".to_string(),
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
        "github".to_string(),
        "euv-dev/euv-agent".to_string(),
        1024,
        1_700_000_000_000,
        false,
    );
    let current_entry: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
        "0.7.1".to_string(),
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string(),
        "github".to_string(),
        "euv-dev/euv-agent".to_string(),
        2048,
        1_700_000_100_000,
        true,
    );
    let _: &mut ReleaseUpdateSnapshot = active_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.7.0".to_string())
        .set_latest_version("0.7.1".to_string())
        .set_full_app_wasm_active(true)
        .set_sha256_verified(true)
        .set_version_history(vec![current_entry, prior_entry]);
    let _: bool = state.get_release_update_snapshot().set(active_snap.clone());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.is_guest_hot_swap_active());
    assert!(state.can_rollback_app_wasm());
    assert!(ux_scene_contains_text(&app, "v0.7.1 (WASM)"));
    assert!(ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_ROLLBACK_WASM)
    ));
    assert!(ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_RESTORE_BUILTIN)
    ));
    assert!(ux_invoke_click_by_exact_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_ROLLBACK_WASM)
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_release_update_snapshot().set(active_snap);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(ux_invoke_click_by_exact_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_RESTORE_BUILTIN)
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.is_guest_hot_swap_active());
    assert!(!ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPDATE_RESTORE_BUILTIN)
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn popover_motion_history_subtrees_and_explorer_selection_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-motion-history-explorer");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: bool = state.get_reduced_motion().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_header_overflow_menu_open().set(true);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_header_overflow_menu_open().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_reduced_motion().set(true);
    let _: bool = state.get_header_overflow_menu_open().set(true);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_header_overflow_menu_open().set(false);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_reduced_motion().set(false);
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    let _: FrameStats = settle_app_animations(&mut app);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
    let _: FrameStats = app.step_frame().unwrap();
    state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_reduced_motion().set(true);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Mcp);
    let _: FrameStats = app.step_frame().unwrap();
    state.toggle_chat_inspector_tab(ChatInspectorTab::Mcp);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_reduced_motion().set(false);
    let root_id: String = state.get_active_thread_id().get_untracked();
    let child_a: String =
        state.create_child_subagent_thread(&root_id, "worker-a", "Coder", "t1", "brief 1");
    let child_b: String =
        state.create_child_subagent_thread(&child_a, "worker-b", "Verifier", "t2", "brief 2");
    let child_c: String =
        state.create_child_subagent_thread(&child_b, "worker-c", "Auditor", "t3", "brief 3");
    let child_d: String =
        state.create_child_subagent_thread(&child_c, "worker-d", "Perf", "t4", "brief 4");
    let _: String =
        state.create_child_subagent_thread(&child_d, "worker-e", "Deep", "t5", "brief 5");
    let _: FrameStats = settle_app_animations(&mut app);
    state.toggle_thread_subtree_expanded(&root_id);
    state.toggle_thread_subtree_expanded(&child_a);
    state.toggle_thread_subtree_expanded(&child_b);
    state.toggle_thread_subtree_expanded(&child_c);
    state.toggle_thread_subtree_expanded(&child_d);
    let _: FrameStats = settle_app_animations(&mut app);
    state.enter_history_multi_select(&root_id);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_history_multi_select().get_untracked());
    state.exit_history_multi_select();
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_right_pane_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_workspace_tree().set(FileTreeNode::default());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_EXPLORER_EMPTY_WORKSPACE)
    ));
    state.refresh_workspace_tree();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state
        .get_tree_filter_query()
        .set("__zzz_no_match__".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(ux_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_EXPLORER_NO_MATCHES)
    ));
    let _: bool = state.get_tree_filter_query().set(String::new());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state
        .get_selected_file_path()
        .set(Some("AGENTS.md".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state
        .get_selected_file_path()
        .set(Some("src/lib.rs".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_selected_file_path().set(None);
    let _: FrameStats = app.step_frame().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn explorer_large_2000_line_file_mounts_virtualized_code_block_fast_with_zero_blur() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-explorer-2000-lines-v071");
    seed_sample_workspace(&ws);
    let mut big_src: String = String::with_capacity(2000 * 48);
    for idx in 1..=2000_usize {
        big_src.push_str(&format!(
            "pub fn line_{idx:04}(val: usize) -> usize {{ val + {idx} }}\n"
        ));
    }
    fs::write(ws.join("src/large_2000.rs"), &big_src).unwrap();
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: bool = state.get_right_pane_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    if !state.get_expanded_dirs().get_untracked().contains("src") {
        state.toggle_tree_dir("src");
    }
    let _: FrameStats = app.step_frame().unwrap();
    let mount_start: MonotonicInstant = MonotonicInstant::now();
    assert!(ux_invoke_click_by_exact_text(&app, "large_2000.rs"));
    let mount_ms: f64 = mount_start.elapsed_ms();
    let mount_limit_ms: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        1_200.0
    } else {
        250.0
    };
    assert!(
        mount_ms < mount_limit_ms,
        "2000-line virtualized EuvCodeBlock mount must finish in <{mount_limit_ms:.0}ms, took {mount_ms:.2}ms"
    );
    let _: FrameStats = app.step_frame().unwrap();
    let preview: FilePreviewPayload = state
        .get_file_preview()
        .get_untracked()
        .expect("clicking large_2000.rs must open FilePreviewPayload");
    assert_eq!(preview.get_line_count(), 2000);
    assert!(ux_scene_contains_text(&app, "line_0001"));
    let (alive_count, blurred_shadows): (usize, usize) = app.get_scene().with_read(
        |tree: &SceneTree| -> (usize, usize) {
            let mut alive: usize = 0;
            let mut blurred: usize = 0;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                alive += 1;
                if let Some(shadow) = node.style_ref().get_paint().box_shadow()
                    && shadow.get_blur_radius() > 0.0
                {
                    blurred += 1;
                }
            }
            (alive, blurred)
        },
        (0, 0),
    );
    assert_eq!(blurred_shadows, 0);
    assert!(
        alive_count < 2_500,
        "virtualized 2000-line EuvCodeBlock must stay bounded (<2500 live nodes), got {alive_count}"
    );
    let slider_bounds: Option<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let is_slider: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Slider);
                if is_slider {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(b) = tree.node_screen_bounds(nid)
                        && b.get_width() > 0.0
                        && b.get_height() > 0.0
                    {
                        return Some((nid, b));
                    }
                }
            }
            None
        },
        None,
    );
    if let Some((gutter_id, _)) = slider_bounds {
        let down_cb_opt: Option<EventHandler> = app.get_scene().with_read(
            |tree: &SceneTree| -> Option<EventHandler> {
                tree.get_node(gutter_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::PointerDown(Point::default()))
                })
            },
            None,
        );
        if let Some(down_cb) = down_cb_opt {
            let ev: Event = Event::new(gutter_id, EventKind::PointerDown(Point::new(4.0, 200.0)));
            down_cb.borrow_mut()(&ev);
            down_cb.borrow_mut()(&ev);
            down_cb.borrow_mut()(&ev);
            sleep(Duration::from_millis(380));
            down_cb.borrow_mut()(&ev);
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mobile_360x800_empty_chat_hero_unclipped_and_light_disabled_send_crisp() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-mobile-hero-and-send");
    seed_sample_workspace(&ws);
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        360,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(3.0);
    spec.set_safe_area(safe_insets);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_theme_mode_preference(ThemeModePreference::Light, false);
    let _: FrameStats = settle_app_animations(&mut app);
    for _ in 0..4 {
        let _: FrameStats = app.step_frame().unwrap();
    }
    let (_, hdr_btn_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_NEW_CHAT)
            .expect("mobile header New Chat button must be visible");
    let hdr_btn_bottom: f32 = hdr_btn_rect.get_y() + hdr_btn_rect.get_height();
    let (expected_hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(
            Size::new(360.0, 800.0),
            safe_insets,
            WorkspaceViewportMode::Mobile,
            false,
            PlatformKind::Android,
        );
    let top_header_bottom: f32 = hdr_btn_bottom.max(expected_hdr_h);
    let (_, hero_rect): (NodeId, Rect) = find_visible_text_bounds(&app, CHAT_WELCOME_HEADLINE)
        .expect("empty chat hero headline must be visible on 360x800 mobile");
    assert!(
        hero_rect.get_y() >= top_header_bottom,
        "hero heading top ({}) must stay >= mobile top header bottom ({})",
        hero_rect.get_y(),
        top_header_bottom
    );
    let scroll_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_label() == t(AppLocale::En, I18N_KEY_CHAT_A11Y_STREAM_SCROLL)
                }) {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    return tree
                        .get_node(nid)
                        .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                        .unwrap_or(-1.0);
                }
            }
            -1.0
        },
        -1.0,
    );
    assert!(
        scroll_y.abs() <= 0.5,
        "empty chat scroll_y must remain 0.0 on mobile boot, got {scroll_y}"
    );
    let light_tok: ThemeTokens = state.get_theme().get_tokens().get();
    let light_pal: ThemePalette = light_tok.get_palette();
    let (send_id, _): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, "Send")
        .expect("composer Send button must be mounted");
    let (dis_bg, dis_border, dis_opacity, dis_disabled, dis_cb): (
        Option<Color>,
        Border,
        f32,
        bool,
        Option<CanvasDrawCallback>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<Color>, Border, f32, bool, Option<CanvasDrawCallback>) {
            let btn: &SceneNode = tree.get_node(send_id).expect("send node alive");
            let paint: PaintStyle = btn.style_ref().get_paint();
            let is_dis: bool = btn
                .a11y_props_ref()
                .is_some_and(|a: &A11yProps| a.get_disabled());
            let cb: Option<CanvasDrawCallback> = tree
                .children_iter(send_id)
                .next()
                .and_then(|cid: NodeId| tree.get_node(cid))
                .and_then(|cn: &SceneNode| cn.canvas_callback());
            (
                paint.background_color(),
                paint.get_border(),
                paint.get_opacity(),
                is_dis,
                cb,
            )
        },
        (None, Border::default(), 0.0, false, None),
    );
    assert!(dis_disabled);
    assert_eq!(dis_bg, Some(light_pal.get_muted()));
    assert!(dis_border.get_width() >= 1.0);
    assert_eq!(dis_border.get_color(), light_pal.get_border());
    assert!(dis_opacity >= 0.99);
    let mut dis_dl: DisplayList = DisplayList::default();
    let dis_painter: CanvasDrawCallback = dis_cb.expect("disabled send icon canvas callback");
    dis_painter.borrow_mut()(Rect::new(0.0, 0.0, 15.0, 15.0), &mut dis_dl);
    let dis_line_colors: Vec<Color> = dis_dl
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::Line { color, .. } => Some(*color),
            _ => None,
        })
        .collect();
    assert_eq!(dis_line_colors.len(), 3);
    assert!(
        dis_line_colors
            .iter()
            .all(|c: &Color| *c == light_pal.get_muted_foreground())
    );

    let _: bool = state.get_composer_draft().set("Build it".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let primary_surf: SurfaceColors = light_pal.surface(SurfaceRole::Primary);
    let (en_send_id, _): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, "Send")
        .expect("enabled composer Send button must be mounted");
    let (en_bg, en_border, en_disabled, en_cb): (
        Option<Color>,
        Border,
        bool,
        Option<CanvasDrawCallback>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<Color>, Border, bool, Option<CanvasDrawCallback>) {
            let btn: &SceneNode = tree.get_node(en_send_id).expect("send node alive");
            let paint: PaintStyle = btn.style_ref().get_paint();
            let is_dis: bool = btn
                .a11y_props_ref()
                .is_some_and(|a: &A11yProps| a.get_disabled());
            let cb: Option<CanvasDrawCallback> = tree
                .children_iter(en_send_id)
                .next()
                .and_then(|cid: NodeId| tree.get_node(cid))
                .and_then(|cn: &SceneNode| cn.canvas_callback());
            (paint.background_color(), paint.get_border(), is_dis, cb)
        },
        (None, Border::default(), true, None),
    );
    assert!(!en_disabled);
    assert_eq!(en_bg, Some(primary_surf.get_bg()));
    assert!(en_border.get_width() <= 0.01);
    let mut en_dl: DisplayList = DisplayList::default();
    let en_painter: CanvasDrawCallback = en_cb.expect("enabled send icon canvas callback");
    en_painter.borrow_mut()(Rect::new(0.0, 0.0, 15.0, 15.0), &mut en_dl);
    let en_line_colors: Vec<Color> = en_dl
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::Line { color, .. } => Some(*color),
            _ => None,
        })
        .collect();
    assert_eq!(en_line_colors.len(), 3);
    assert!(
        en_line_colors
            .iter()
            .all(|c: &Color| *c == primary_surf.get_fg())
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mobile_360x800_composer_dock_is_opaque_and_flush_to_bottom_with_divider() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-mobile-opaque-dock");
    seed_sample_workspace(&ws);
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        360,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(3.0);
    spec.set_safe_area(safe_insets);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(ws.join("isolated-home")))
            .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_theme_mode_preference(ThemeModePreference::Light, false);
    let _: FrameStats = settle_app_animations(&mut app);

    let light_pal: ThemePalette = state.get_theme().get_tokens().get().get_palette();
    let (dock_id, dock_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, CHAT_COMPOSER_DOCK_A11Y)
            .expect("opaque chat composer dock must be mounted");
    let dock_bottom: f32 = dock_rect.get_y() + dock_rect.get_height();
    assert!(
        (dock_bottom - 800.0).abs() <= 1.0,
        "composer dock bottom ({dock_bottom}) must sit flush to viewport bottom (800.0)"
    );
    let (dock_bg, dock_opacity, div_bg, div_rect): (
        Option<Color>,
        f32,
        Option<Color>,
        Option<Rect>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<Color>, f32, Option<Color>, Option<Rect>) {
            let dock_node: &SceneNode = tree.get_node(dock_id).expect("dock node alive");
            let dock_paint: PaintStyle = dock_node.style_ref().get_paint();
            let div_id_opt: Option<NodeId> = tree.children_iter(dock_id).next();
            let (d_bg, d_rect): (Option<Color>, Option<Rect>) = div_id_opt
                .map(|did: NodeId| {
                    let bg_opt: Option<Color> = tree
                        .get_node(did)
                        .and_then(|dn: &SceneNode| dn.style_ref().get_paint().background_color());
                    (bg_opt, tree.node_screen_bounds(did))
                })
                .unwrap_or((None, None));
            (
                dock_paint.background_color(),
                dock_paint.get_opacity(),
                d_bg,
                d_rect,
            )
        },
        (None, 0.0, None, None),
    );
    let light_bg: Color = dock_bg.expect("composer dock must have solid background");
    assert_eq!(light_bg.get_alpha(), 255);
    assert_eq!(light_bg, light_pal.get_background());
    assert!(dock_opacity >= 0.99);
    assert_eq!(div_bg, Some(light_pal.get_border()));
    let top_div: Rect = div_rect.expect("composer dock top divider must have screen bounds");
    assert!(top_div.get_height() >= 1.0);
    assert!(top_div.get_width() >= 358.0);
    assert!((top_div.get_y() - dock_rect.get_y()).abs() <= 1.0);

    state.set_theme_mode_preference(ThemeModePreference::Dark, true);
    let _: FrameStats = settle_app_animations(&mut app);
    let dark_pal: ThemePalette = state.get_theme().get_tokens().get().get_palette();
    let (dark_dock_bg, dark_div_bg): (Option<Color>, Option<Color>) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<Color>, Option<Color>) {
            let d_bg: Option<Color> = tree
                .get_node(dock_id)
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color());
            let dv_bg: Option<Color> = tree
                .children_iter(dock_id)
                .next()
                .and_then(|did: NodeId| tree.get_node(did))
                .and_then(|dn: &SceneNode| dn.style_ref().get_paint().background_color());
            (d_bg, dv_bg)
        },
        (None, None),
    );
    let dark_bg: Color = dark_dock_bg.expect("dark composer dock background");
    assert_eq!(dark_bg.get_alpha(), 255);
    assert_eq!(dark_bg, dark_pal.get_background());
    assert_eq!(dark_div_bg, Some(dark_pal.get_border()));

    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn assert_zero_anomalies_and_zero_blur(app: &App, context_tag: &str) {
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "{context_tag}: expected 0 UI anomaly errors, got {:?}",
        report.get_findings()
    );
    let (alive_count, blurred_shadows): (usize, usize) = app.get_scene().with_read(
        |tree: &SceneTree| -> (usize, usize) {
            let mut alive: usize = 0;
            let mut blurred: usize = 0;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                alive += 1;
                if let Some(shadow) = node.style_ref().get_paint().box_shadow()
                    && shadow.get_blur_radius() > 0.0
                {
                    blurred += 1;
                }
            }
            (alive, blurred)
        },
        (0, 0),
    );
    assert!(
        alive_count > 0,
        "{context_tag}: scene must contain live mounted nodes"
    );
    assert_eq!(
        blurred_shadows, 0,
        "{context_tag}: expected 0 blurred box shadows (blur_radius > 0), got {blurred_shadows}"
    );
}

fn read_chat_stream_scroll_state(app: &App) -> Option<(NodeId, Rect, f32, f32)> {
    let target_a11y: &str = t(AppLocale::En, I18N_KEY_CHAT_A11Y_STREAM_SCROLL);
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect, f32, f32)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == target_a11y);
                if !matched {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let bounds: Rect = tree.node_screen_bounds(nid)?;
                let lb: LayoutBox = node.get_layout_box();
                let max_y: f32 =
                    (lb.get_content_size().get_height() - lb.get_bounds().get_height()).max(0.0);
                return Some((nid, bounds, lb.get_scroll_offset().get_y(), max_y));
            }
            None
        },
        None,
    )
}

#[test]
fn headless_e2e_full_matrix_all_pages_mobile_desktop_light_dark_zero_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-full-matrix-v080");
    seed_sample_workspace(&ws);
    let mut big_src: String = String::with_capacity(2000 * 48);
    for idx in 1..=2000_usize {
        big_src.push_str(&format!(
            "pub fn matrix_line_{idx:04}(val: usize) -> usize {{ val + {idx} }}\n"
        ));
    }
    fs::write(ws.join("src/large_2000.rs"), &big_src).unwrap();

    let viewports: [(PlatformKind, u32, u32, f32, SafeAreaInsets, bool, &str); 2] = [
        (
            PlatformKind::Android,
            360,
            800,
            3.0,
            SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0),
            true,
            "mobile-360x800",
        ),
        (
            PlatformKind::MacOs,
            1440,
            900,
            2.0,
            SafeAreaInsets::default(),
            false,
            "desktop-1440x900",
        ),
    ];
    let themes: [(ThemeModePreference, bool, &str); 2] = [
        (ThemeModePreference::Light, false, "light"),
        (ThemeModePreference::Dark, true, "dark"),
    ];
    let plugin_views: [(&str, &str); 6] = [
        (VIEW_ID_CORE_PLUGINS, "plugins"),
        (VIEW_ID_BUILTIN_SWARM, "swarm"),
        (VIEW_ID_MEMORY, "memory"),
        (VIEW_ID_ANALYTICS, "analytics"),
        (VIEW_ID_BUILTIN_SKILLS, "skills"),
        (VIEW_ID_BUILTIN_SCHEDULES, "schedules"),
    ];
    let pending_pill_text: &str = t(AppLocale::En, I18N_KEY_CHAT_PROMPT_REFRESH_PILL);

    for (platform, width, height, scale, safe_insets, is_mobile, vp_tag) in viewports.into_iter() {
        for (theme_pref, is_dark, theme_tag) in themes.into_iter() {
            ReactiveRuntime::reset();
            let home: PathBuf = ws.join(format!("home-{vp_tag}-{theme_tag}"));
            fs::create_dir_all(&home).unwrap();
            let mut spec: AgentBootSpec = AgentBootSpec::new(
                platform,
                RenderMode::Software,
                width,
                height,
                ws.clone(),
                PermissionMode::AutoSafe,
            );
            let _: &mut AgentBootSpec = spec.set_initial_scale(scale);
            let _: &mut AgentBootSpec = spec.set_safe_area(safe_insets);
            let (mut app, state): (App, AgentClientState) =
                AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
            state.set_ui_locale(AppLocale::En);
            state.set_theme_mode_preference(theme_pref, is_dark);
            let chat_stats: FrameStats = settle_app_animations(&mut app);
            assert_ne!(
                chat_stats.get_frame_hash(),
                0,
                "{vp_tag}/{theme_tag}/chat must render non-blank frame"
            );
            assert_zero_anomalies_and_zero_blur(&app, &format!("{vp_tag}/{theme_tag}/chat"));

            assert!(
                !state
                    .get_active_pending_prompt_refresh()
                    .get_untracked()
                    .any(),
                "{vp_tag}/{theme_tag}: fresh boot must have zero false-positive pending prompt refresh"
            );
            assert!(
                !ux_scene_contains_text(&app, pending_pill_text),
                "{vp_tag}/{theme_tag}: fresh boot must not render pending updates pill"
            );

            let live_pal: ThemePalette = state.get_theme().get_tokens().get().get_palette();
            if is_mobile {
                let (_, hdr_btn_rect): (NodeId, Rect) =
                    find_node_id_and_bounds_by_a11y(&app, SHELL_BTN_NEW_CHAT)
                        .expect("mobile header New Chat button must be visible");
                let hdr_btn_bottom: f32 = hdr_btn_rect.get_y() + hdr_btn_rect.get_height();
                let (expected_hdr_h, _, _, _): (f32, Edges, f32, f32) =
                    compute_workspace_header_geometry_for_platform(
                        Size::new(width as f32, height as f32),
                        safe_insets,
                        WorkspaceViewportMode::Mobile,
                        false,
                        platform,
                    );
                let top_header_bottom: f32 = hdr_btn_bottom.max(expected_hdr_h);
                let (_, hero_rect): (NodeId, Rect) =
                    find_visible_text_bounds(&app, CHAT_WELCOME_HEADLINE)
                        .expect("mobile empty chat hero must be visible");
                assert!(
                    hero_rect.get_y() >= top_header_bottom,
                    "{vp_tag}/{theme_tag}: mobile hero top ({}) must be >= header bottom ({top_header_bottom})",
                    hero_rect.get_y()
                );
                let (_, _, init_scroll_y, _): (NodeId, Rect, f32, f32) =
                    read_chat_stream_scroll_state(&app).expect("mobile chat scroll container");
                assert!(
                    init_scroll_y.abs() <= 0.5,
                    "{vp_tag}/{theme_tag}: empty mobile chat must boot at scroll_y=0, got {init_scroll_y}"
                );

                let (dock_id, dock_rect): (NodeId, Rect) =
                    find_node_id_and_bounds_by_a11y(&app, CHAT_COMPOSER_DOCK_A11Y)
                        .expect("mobile opaque composer dock must be visible");
                let dock_bottom: f32 = dock_rect.get_y() + dock_rect.get_height();
                assert!(
                    (dock_bottom - (height as f32)).abs() <= 1.0,
                    "{vp_tag}/{theme_tag}: composer dock bottom ({dock_bottom}) must be flush to {height}"
                );
                let (dock_bg_opt, dock_opacity, div_bg_opt, div_rect_opt): (
                    Option<Color>,
                    f32,
                    Option<Color>,
                    Option<Rect>,
                ) = app.get_scene().with_read(
                    |tree: &SceneTree| -> (Option<Color>, f32, Option<Color>, Option<Rect>) {
                        let dock_node: &SceneNode = tree.get_node(dock_id).expect("dock alive");
                        let dock_paint: PaintStyle = dock_node.style_ref().get_paint();
                        let div_pair: (Option<Color>, Option<Rect>) = tree
                            .children_iter(dock_id)
                            .next()
                            .map(|did: NodeId| {
                                let bg_opt: Option<Color> =
                                    tree.get_node(did).and_then(|dn: &SceneNode| {
                                        dn.style_ref().get_paint().background_color()
                                    });
                                (bg_opt, tree.node_screen_bounds(did))
                            })
                            .unwrap_or((None, None));
                        (
                            dock_paint.background_color(),
                            dock_paint.get_opacity(),
                            div_pair.0,
                            div_pair.1,
                        )
                    },
                    (None, 0.0, None, None),
                );
                let dock_bg: Color = dock_bg_opt.expect("composer dock background color");
                assert_eq!(dock_bg.get_alpha(), 255);
                assert_eq!(dock_bg, live_pal.get_background());
                assert!(dock_opacity >= 0.99);
                assert_eq!(div_bg_opt, Some(live_pal.get_border()));
                let div_rect: Rect = div_rect_opt.expect("composer dock top divider bounds");
                assert!(div_rect.get_height() >= 1.0);
            } else {
                assert!(state.pinned_sidebar_plugin_views().is_empty());
                assert!(
                    find_visible_exact_text_bounds(&app, "Hello Wave").is_none(),
                    "{vp_tag}/{theme_tag}: Hello Wave must not appear in default sidebar"
                );
                assert!(
                    find_visible_exact_text_bounds(&app, "Analytics").is_none(),
                    "{vp_tag}/{theme_tag}: unpinned Analytics must not appear in default sidebar"
                );
                assert!(find_visible_exact_text_bounds(&app, "Chat").is_some());
                assert!(find_visible_exact_text_bounds(&app, "Plugins").is_some());

                state.set_plugin_pinned_in_sidebar(VIEW_ID_ANALYTICS, true);
                let _: FrameStats = settle_app_animations(&mut app);
                assert!(
                    find_visible_exact_text_bounds(&app, "Analytics").is_some(),
                    "{vp_tag}/{theme_tag}: pinning Analytics must reveal sidebar nav item"
                );
                state.set_plugin_pinned_in_sidebar(VIEW_ID_ANALYTICS, false);
                let _: FrameStats = settle_app_animations(&mut app);
                assert!(
                    find_visible_exact_text_bounds(&app, "Analytics").is_none(),
                    "{vp_tag}/{theme_tag}: unpinning Analytics must hide sidebar nav item"
                );
            }

            if !is_dark {
                let (send_id, _): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, "Send")
                    .expect("light mode composer Send button must exist");
                let (dis_bg, dis_border, dis_opacity, dis_disabled): (
                    Option<Color>,
                    Border,
                    f32,
                    bool,
                ) = app.get_scene().with_read(
                    |tree: &SceneTree| -> (Option<Color>, Border, f32, bool) {
                        let btn: &SceneNode = tree.get_node(send_id).expect("send node alive");
                        let paint: PaintStyle = btn.style_ref().get_paint();
                        let is_dis: bool = btn
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_disabled());
                        (
                            paint.background_color(),
                            paint.get_border(),
                            paint.get_opacity(),
                            is_dis,
                        )
                    },
                    (None, Border::default(), 0.0, false),
                );
                assert!(dis_disabled);
                assert_eq!(dis_bg, Some(live_pal.get_muted()));
                assert!(dis_border.get_width() >= 1.0);
                assert_eq!(dis_border.get_color(), live_pal.get_border());
                assert!(dis_opacity >= 0.99);
            }

            for (view_id, view_tag) in plugin_views.into_iter() {
                state.select_plugin_view(view_id);
                let view_stats: FrameStats = settle_app_animations(&mut app);
                assert_ne!(
                    view_stats.get_frame_hash(),
                    0,
                    "{vp_tag}/{theme_tag}/{view_tag} must render non-blank frame"
                );
                assert_zero_anomalies_and_zero_blur(
                    &app,
                    &format!("{vp_tag}/{theme_tag}/{view_tag}"),
                );
            }

            state.select_plugin_view(VIEW_ID_CORE_CHAT);
            let _: FrameStats = settle_app_animations(&mut app);

            for tab_idx in 0..3_usize {
                state.open_settings_tab(tab_idx);
                let settings_stats: FrameStats = settle_app_animations(&mut app);
                assert_ne!(settings_stats.get_frame_hash(), 0);
                assert_zero_anomalies_and_zero_blur(
                    &app,
                    &format!("{vp_tag}/{theme_tag}/settings-tab-{tab_idx}"),
                );
            }
            state.close_overlay(OverlayLayer::SettingsModal);
            let _: FrameStats = settle_app_animations(&mut app);

            if is_mobile {
                state.push_overlay(OverlayLayer::MobileFilesDrawer);
            } else {
                let _: bool = state.get_right_pane_open().set(true);
            }
            let explorer_stats: FrameStats = settle_app_animations(&mut app);
            assert_ne!(explorer_stats.get_frame_hash(), 0);
            assert_zero_anomalies_and_zero_blur(&app, &format!("{vp_tag}/{theme_tag}/explorer"));

            state.open_file_preview("src/large_2000.rs");
            let code_stats: FrameStats = settle_app_animations(&mut app);
            assert_ne!(code_stats.get_frame_hash(), 0);
            let preview: FilePreviewPayload = state
                .get_file_preview()
                .get_untracked()
                .expect("opening 2000-line file must populate FilePreviewPayload");
            assert_eq!(preview.get_line_count(), 2000);
            assert!(ux_scene_contains_text(&app, "matrix_line_0001"));
            let live_code_nodes: usize = app.get_scene().with_read(
                |tree: &SceneTree| -> usize {
                    tree.get_nodes()
                        .iter()
                        .filter(|n: &&SceneNode| n.get_alive())
                        .count()
                },
                0,
            );
            assert!(
                live_code_nodes < 2_500,
                "{vp_tag}/{theme_tag}: 2000-line Explorer code viewer must stay virtualized (<2500 nodes), got {live_code_nodes}"
            );
            assert_zero_anomalies_and_zero_blur(
                &app,
                &format!("{vp_tag}/{theme_tag}/explorer-2000-lines"),
            );
            state.close_overlay(OverlayLayer::CodeViewer);
            if is_mobile {
                state.close_overlay(OverlayLayer::MobileFilesDrawer);
            } else {
                let _: bool = state.get_right_pane_open().set(false);
            }
            let _: FrameStats = settle_app_animations(&mut app);

            state.start_voice_call();
            let voice_stats: FrameStats = settle_app_animations(&mut app);
            assert_ne!(voice_stats.get_frame_hash(), 0);
            assert!(state.get_voice_call_open().get_untracked());
            for _ in 0..6_usize {
                let _: bool = state.tick_voice_call_audio_frame(1.0 / 60.0);
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            assert_zero_anomalies_and_zero_blur(&app, &format!("{vp_tag}/{theme_tag}/voice-call"));
            state.end_voice_call();
            let _: FrameStats = settle_app_animations(&mut app);

            assert!(
                !state
                    .get_active_pending_prompt_refresh()
                    .get_untracked()
                    .any(),
                "{vp_tag}/{theme_tag}: post-sweep must remain free of false-positive pending prompt refresh"
            );
            assert!(
                !ux_scene_contains_text(&app, pending_pill_text),
                "{vp_tag}/{theme_tag}: post-sweep must not show pending updates pill"
            );
        }
    }

    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn headless_e2e_mobile_chat_scroll_inertia_glides_smoothly_without_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-mobile-scroll-inertia-v080");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    ReactiveRuntime::reset();
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        360,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_initial_scale(3.0);
    let _: &mut AgentBootSpec = spec.set_safe_area(safe_insets);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    for idx in 0..24_usize {
        state.push_chat_turn(
            if idx % 2 == 0 {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            CHAT_AUTHOR_CLIENT,
            format!(
                "Turn #{idx}: Detailed scroll inertia verification message validating smooth touch flick deceleration across mobile viewport frames without jank or layout glitches."
            ),
            Vec::new(),
        );
    }
    let _: FrameStats = settle_app_animations(&mut app);
    for _ in 0..4_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    let (scroll_nid, scroll_rect, _, max_scroll_y): (NodeId, Rect, f32, f32) =
        read_chat_stream_scroll_state(&app).expect("mobile chat scroll container must exist");
    assert!(
        max_scroll_y > 400.0,
        "24 seeded turns must produce generous scrollable range, got {max_scroll_y}"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_nid, Point::new(0.0, 0.0));
        },
        (),
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let drag_x: f32 = scroll_rect.get_x() + scroll_rect.get_width() * 0.5;
    let start_y: f32 = scroll_rect.get_y() + scroll_rect.get_height() * 0.72;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, drag_x, start_y),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let mut last_y: f32 = start_y;
    for step in 1..=8_usize {
        last_y = start_y - (step as f32) * 20.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(1, drag_x, last_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, drag_x, last_y),
    ));
    let (_, _, y_at_release, _): (NodeId, Rect, f32, f32) =
        read_chat_stream_scroll_state(&app).expect("scroll state at release");
    assert!(
        y_at_release > 40.0,
        "touch drag must scroll chat stream before release, got {y_at_release}"
    );
    let mut prev_y: f32 = y_at_release;
    let mut first_step_delta: f32 = 0.0;
    let mut last_step_delta: f32 = 0.0;
    for frame in 0..40_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let (_, _, cur_y, cur_max): (NodeId, Rect, f32, f32) =
            read_chat_stream_scroll_state(&app).expect("scroll state during glide");
        assert!(
            cur_y.is_finite() && cur_y >= 0.0 && cur_y <= cur_max + 1.0,
            "inertial scroll offset must remain finite and clamped, got {cur_y} (max={cur_max})"
        );
        assert!(
            cur_y + 0.01 >= prev_y,
            "forward inertial glide must remain monotonic without reverse jitter: prev={prev_y}, cur={cur_y}"
        );
        let step_delta: f32 = cur_y - prev_y;
        if frame == 0 {
            first_step_delta = step_delta;
        }
        last_step_delta = step_delta;
        prev_y = cur_y;
    }
    assert!(
        prev_y > y_at_release + 5.0,
        "natural scroll inertia must continue gliding past pointer release: release={y_at_release}, final={prev_y}"
    );
    assert!(
        last_step_delta <= first_step_delta + 0.01,
        "inertial velocity must decay naturally over time: first={first_step_delta}, last={last_step_delta}"
    );
    assert_zero_anomalies_and_zero_blur(&app, "mobile-360x800/chat-scroll-inertia");
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn headless_e2e_narrow_mobile_and_iphone_duo_multilocale_wrapping_and_rail_divider() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-narrow-duo-multilocale-v081");
    seed_sample_workspace(&ws);
    assert!(
        t(AppLocale::ZhCn, I18N_KEY_CHAT_WELCOME).ends_with('？'),
        "zh-CN welcome headline must use full-width Chinese question mark"
    );

    let viewports: [(PlatformKind, u32, u32, f32, SafeAreaInsets, bool, &str); 3] = [
        (
            PlatformKind::Android,
            320,
            640,
            2.0,
            SafeAreaInsets::new(28.0, 0.0, 20.0, 0.0),
            false,
            "narrow-320x640",
        ),
        (
            PlatformKind::Android,
            360,
            800,
            3.0,
            SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0),
            false,
            "mobile-360x800",
        ),
        (
            PlatformKind::Ios,
            466,
            678,
            3.0,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
            true,
            "iphone-duo-466x678",
        ),
    ];
    let locales: [(AppLocale, &str); 3] = [
        (AppLocale::En, "en"),
        (AppLocale::ZhCn, "zh-CN"),
        (AppLocale::De, "de"),
    ];
    let pages: [(&str, &str); 7] = [
        (VIEW_ID_CORE_PLUGINS, "plugins"),
        (VIEW_ID_BUILTIN_SWARM, "swarm"),
        (VIEW_ID_MEMORY, "memory"),
        (VIEW_ID_ANALYTICS, "analytics"),
        (VIEW_ID_BUILTIN_SKILLS, "skills"),
        (VIEW_ID_BUILTIN_SCHEDULES, "schedules"),
        (VIEW_ID_BUILTIN_TERMINAL, "terminal"),
    ];

    for (platform, width, height, scale, safe_insets, is_duo, vp_tag) in viewports.into_iter() {
        ReactiveRuntime::reset();
        let home: PathBuf = ws.join(format!("home-{vp_tag}"));
        fs::create_dir_all(&home).unwrap();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let _: &mut AgentBootSpec = spec.set_initial_scale(scale);
        let _: &mut AgentBootSpec = spec.set_safe_area(safe_insets);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
        for (locale, loc_tag) in locales.into_iter() {
            state.set_ui_locale(locale);
            state.select_plugin_view(VIEW_ID_CORE_CHAT);
            let _: FrameStats = settle_app_animations(&mut app);
            assert_zero_anomalies_and_zero_blur(&app, &format!("{vp_tag}/{loc_tag}/chat"));

            let duo_div_opt: Option<(NodeId, Rect)> =
                find_node_id_and_bounds_by_a11y(&app, SHELL_DUO_RAIL_DIVIDER_A11Y);
            if is_duo {
                let (_, div_rect): (NodeId, Rect) =
                    duo_div_opt.expect("iPhone Duo must render 1px vertical hardware-strip border");
                let expected_x: f32 = (width as f32) - safe_insets.get_right();
                assert!(
                    (div_rect.get_x() - expected_x).abs() <= 1.5,
                    "{vp_tag}/{loc_tag}: Duo border x ({}) must sit at {expected_x}",
                    div_rect.get_x()
                );
                assert!(div_rect.get_height() >= (height as f32) - 2.0);
            } else {
                assert!(
                    duo_div_opt.is_none(),
                    "{vp_tag}/{loc_tag}: standard mobile viewport must hide Duo rail border"
                );
            }

            if let Some((_, ollama_rect)) =
                find_visible_exact_text_bounds(&app, CHAT_PRESET_LBL_OLLAMA)
            {
                assert!(
                    ollama_rect.get_width() < 160.0,
                    "{vp_tag}/{loc_tag}: Ollama quick-connect pill must stay compact (not stretched orphan row), got w={}",
                    ollama_rect.get_width()
                );
            }

            for (view_id, view_tag) in pages.into_iter() {
                state.select_plugin_view(view_id);
                let _: FrameStats = settle_app_animations(&mut app);
                assert_zero_anomalies_and_zero_blur(
                    &app,
                    &format!("{vp_tag}/{loc_tag}/{view_tag}"),
                );
            }

            state.select_plugin_view(VIEW_ID_CORE_CHAT);
            let _: FrameStats = settle_app_animations(&mut app);
            for tab_idx in 0..3_usize {
                state.open_settings_tab(tab_idx);
                let _: FrameStats = settle_app_animations(&mut app);
                assert_zero_anomalies_and_zero_blur(
                    &app,
                    &format!("{vp_tag}/{loc_tag}/settings-tab-{tab_idx}"),
                );
            }
            state.close_overlay(OverlayLayer::SettingsModal);
            let _: FrameStats = settle_app_animations(&mut app);
        }
    }

    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn recursive_subagent_tree_all_paths_expand_collapse_and_a11y() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-parity-recursive-subagent-tree");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1360,
        840,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let root_id: String = state.get_active_thread_id().get_untracked();
    let mut ev_l1: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "subagent-1-1".to_string(),
        "architect".to_string(),
        "Spawn Subagent".to_string(),
        "Design core subsystem".to_string(),
        1,
    );
    let _: &mut SubagentLifecycleEvent = ev_l1.set_parent_agent_id(None);
    state.handle_subagent_lifecycle_event(&root_id, false, &ev_l1);
    let mut ev_l2: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "subagent-1-1/s1-1".to_string(),
        "implementer".to_string(),
        "Fork Subagent".to_string(),
        "Write parser logic".to_string(),
        2,
    );
    let _: &mut SubagentLifecycleEvent =
        ev_l2.set_parent_agent_id(Some("subagent-1-1".to_string()));
    state.handle_subagent_lifecycle_event(&root_id, false, &ev_l2);
    let mut ev_l3: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "subagent-1-1/s1-1/s1-1".to_string(),
        "verifier".to_string(),
        "Spawn Subagent".to_string(),
        "Verify edge cases".to_string(),
        3,
    );
    let _: &mut SubagentLifecycleEvent =
        ev_l3.set_parent_agent_id(Some("subagent-1-1/s1-1".to_string()));
    state.handle_subagent_lifecycle_event(&root_id, false, &ev_l3);
    let mut ev_l3_done: SubagentLifecycleEvent = ev_l3.clone();
    let _: &mut SubagentLifecycleEvent = ev_l3_done
        .set_succeeded(true)
        .set_output_markdown("All leaf checks passed.".to_string())
        .set_elapsed_ms(2100);
    state.handle_subagent_lifecycle_event(&root_id, true, &ev_l3_done);
    let mut async_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "scanner".to_string(),
        "Auditor".to_string(),
        "Scan workspace dependencies".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let _: &mut SubAgentDispatchRequest = async_req
        .set_thread_id(root_id.clone())
        .set_parent_thread_id(Some(root_id.clone()));
    let async_rec: AsyncSubAgentTaskRecord = state.subagent_scheduler().spawn_async(
        async_req,
        |_job: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| {
            sleep(Duration::from_millis(80));
            Ok("Dependency scan clean.".to_string())
        },
    );
    assert!(
        state.poll_async_subagents(),
        "Running async subagent must materialize immediately in left sidebar tree"
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    let (_, arch_rect): (NodeId, Rect) = find_visible_text_bounds(&app, "@architect")
        .expect("Level-1 harness subagent must appear in left sidebar");
    let (_, impl_rect): (NodeId, Rect) = find_visible_text_bounds(&app, "@implementer")
        .expect("Level-2 recursive subagent must appear in left sidebar");
    let (_, ver_rect): (NodeId, Rect) = find_visible_text_bounds(&app, "@verifier")
        .expect("Level-3 recursive subagent must appear in left sidebar");
    let (_, scan_rect): (NodeId, Rect) = find_visible_text_bounds(&app, "@scanner")
        .expect("Running async subagent must appear immediately in left sidebar");
    assert!(
        arch_rect.get_x() < impl_rect.get_x() && impl_rect.get_x() < ver_rect.get_x(),
        "Recursive tree indentation must strictly increase by depth: l1={} l2={} l3={}",
        arch_rect.get_x(),
        impl_rect.get_x(),
        ver_rect.get_x()
    );
    assert!(
        (scan_rect.get_x() - arch_rect.get_x()).abs() <= 2.0,
        "Sibling level-1 subagents must share indentation"
    );
    assert!(find_visible_exact_text_bounds(&app, "+4").is_some());
    assert!(find_visible_exact_text_bounds(&app, "+2").is_some());
    assert!(find_visible_exact_text_bounds(&app, "+1").is_some());
    let collapse_l1_lbl: String = t_replace(
        AppLocale::En,
        I18N_KEY_HISTORY_COLLAPSE_SUBAGENTS,
        &[(I18N_PH_COUNT, "2")],
    );
    let (collapse_l1_id, collapse_l1_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, &collapse_l1_lbl)
            .expect("Level-1 parent must expose collapse toggle");
    let l1_expanded_before: Option<bool> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(collapse_l1_id)
                .and_then(SceneNode::a11y_props_ref)
                .and_then(A11yProps::expanded_state)
        },
        None,
    );
    assert_eq!(l1_expanded_before, Some(true));
    click_rect_center(&mut app, collapse_l1_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    assert!(find_visible_text_bounds(&app, "@architect").is_some());
    assert!(find_visible_text_bounds(&app, "@implementer").is_none());
    assert!(find_visible_text_bounds(&app, "@verifier").is_none());
    let expand_l1_lbl: String = t_replace(
        AppLocale::En,
        I18N_KEY_HISTORY_EXPAND_SUBAGENTS,
        &[(I18N_PH_COUNT, "2")],
    );
    let (expand_l1_id, _): (NodeId, Rect) = find_node_id_and_bounds_by_a11y(&app, &expand_l1_lbl)
        .expect("Collapsed level-1 parent must expose expand toggle");
    let l1_expanded_after: Option<bool> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(expand_l1_id)
                .and_then(SceneNode::a11y_props_ref)
                .and_then(A11yProps::expanded_state)
        },
        None,
    );
    assert_eq!(l1_expanded_after, Some(false));
    let collapse_root_lbl: String = t_replace(
        AppLocale::En,
        I18N_KEY_HISTORY_COLLAPSE_SUBAGENTS,
        &[(I18N_PH_COUNT, "4")],
    );
    let (_, collapse_root_rect): (NodeId, Rect) =
        find_node_id_and_bounds_by_a11y(&app, &collapse_root_lbl)
            .expect("Root thread must expose collapse toggle for all 4 descendants");
    click_rect_center(&mut app, collapse_root_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_text_bounds(&app, "@architect").is_none());
    assert!(find_visible_text_bounds(&app, "@scanner").is_none());
    let ver_tid: String = state
        .get_threads()
        .get_untracked()
        .iter()
        .find(|t: &&AgentConversationThread| {
            t.try_get_subagent_task_id().as_deref() == Some("subagent-1-1/s1-1/s1-1")
        })
        .map(|t: &AgentConversationThread| t.get_id().clone())
        .expect("Level-3 verifier thread must exist");
    state.select_thread(&ver_tid);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_visible_text_bounds(&app, "@verifier").is_some(),
        "Selecting a deeply nested subagent must auto-expand its entire ancestor chain"
    );
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("All leaf checks passed.")),
        "Finished harness subagent thread must contain its assistant output"
    );
    let _: AsyncSubAgentWaitResult = state.subagent_scheduler().wait_tasks(
        slice::from_ref(async_rec.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    let _: bool = state.poll_async_subagents();
    state.expand_thread_ancestors("");
    let empty_id_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "   ".to_string(),
        "noop".to_string(),
        "Worker".to_string(),
        "noop".to_string(),
        1,
    );
    state.handle_subagent_lifecycle_event(&root_id, false, &empty_id_ev);
    let mut failed_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "subagent-fail-1".to_string(),
        "failed_worker".to_string(),
        "Worker".to_string(),
        "Attempt failing task".to_string(),
        1,
    );
    let _: &mut SubagentLifecycleEvent = failed_ev
        .set_succeeded(false)
        .set_output_markdown("Upstream error".to_string())
        .set_elapsed_ms(1200);
    state.handle_subagent_lifecycle_event(&root_id, true, &failed_ev);
    let mut fallback_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "fallback_worker".to_string(),
        "Worker".to_string(),
        "Fallback parent resolution".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let _: &mut SubAgentDispatchRequest = fallback_req.set_thread_id(root_id.clone());
    let fallback_rec: AsyncSubAgentTaskRecord = state.subagent_scheduler().spawn_async(
        fallback_req,
        |_job: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| Ok("Fallback done.".to_string()),
    );
    let _: bool = state.poll_async_subagents();
    let _: AsyncSubAgentWaitResult = state.subagent_scheduler().wait_tasks(
        slice::from_ref(fallback_rec.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    let _: bool = state.poll_async_subagents();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_zero_anomalies_and_zero_blur(&app, "recursive-subagent-tree");
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
