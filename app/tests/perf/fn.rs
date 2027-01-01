use super::*;

#[test]
fn benchmark_desktop_and_mobile_frame_latency_and_streaming_placeholder() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("perf-ui");
    seed_sample_workspace(&ws);
    for (platform, w, h, scale) in [
        (PlatformKind::MacOs, 1280_u32, 820_u32, 2.0_f32),
        (PlatformKind::IpadOs, 820_u32, 1024_u32, 2.0_f32),
        (PlatformKind::Ios, 390_u32, 844_u32, 3.0_f32),
    ] {
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            w,
            h,
            ws.clone(),
            PermissionMode::Yolo,
        );
        spec.set_initial_scale(scale);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        let mut active_total_ms: f64 = 0.0;
        let mut idle_total_ms: f64 = 0.0;
        let mut frames: usize = 0;
        let views: [WorkspaceCenterView; 4] = [
            WorkspaceCenterView::Chat,
            WorkspaceCenterView::Terminal,
            WorkspaceCenterView::Swarm,
            WorkspaceCenterView::Skills,
        ];
        for view_kind in views.iter() {
            state.switch_center_view(*view_kind);
            let t_active: Instant = Instant::now();
            let first_stats: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            let active_ms: f64 = t_active.elapsed().as_secs_f64() * 1000.0;
            assert!(first_stats.get_layout_nodes() > 0 || first_stats.get_draw_commands() > 0);
            for _ in 0..30 {
                if !app.has_active_animations() {
                    break;
                }
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            assert!(!app.has_active_animations());
            let t_idle: Instant = Instant::now();
            let idle_stats: FrameStats = app.step_frame().unwrap();
            let idle_ms: f64 = t_idle.elapsed().as_secs_f64() * 1000.0;
            assert!(
                idle_stats.get_layout_nodes() <= first_stats.get_layout_nodes() + 64,
                "Steady frame should stay bounded"
            );
            active_total_ms += active_ms;
            idle_total_ms += idle_ms;
            frames += 1;
        }
        let avg_active_ms: f64 = active_total_ms / (frames as f64);
        let avg_idle_ms: f64 = idle_total_ms / (frames as f64);
        println!(
            "PERF {:?} {}x{} avg_view_frame_ms={avg_active_ms:.3} avg_static_idle_ms={avg_idle_ms:.3}",
            platform, w, h
        );
        let max_avg_active_ms: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
            400.0
        } else {
            100.0
        };
        assert!(
            avg_active_ms < max_avg_active_ms,
            "Frame latency too slow on {:?}: avg={avg_active_ms:.2}ms (limit={max_avg_active_ms:.1}ms)",
            platform
        );
    }
    ReactiveRuntime::reset();
    let placeholder_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(placeholder_spec).unwrap();
    let placeholder_root: NodeId = app.mount(move || {
        let tok: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
        mount_streaming_ui_placeholder("euv-ui", 128, tok)
    });
    let _: NodeId = placeholder_root;
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_draw_commands() > 0);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_dynamic_ui_parser_progressive_economy_and_peer_rpc_rtt() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let sample_md: &str = concat!(
        "### Status Report\n",
        "```openui\n",
        "root = Metric(\"FPS\", \"120\", \"success\")\n",
        "```\n",
        "```openui\n",
        "root = Alert(\"Zero Built-ins\", \"Progressive loading active\", \"primary\")\n",
        "```\n"
    );
    let parse_start: Instant = Instant::now();
    let mut parsed_blocks: usize = 0;
    for _ in 0..100 {
        let doc: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(sample_md);
        parsed_blocks += doc.get_ui_block_count();
    }
    let parse_us_per_doc: f64 = parse_start.elapsed().as_secs_f64() * 1_000_000.0 / 100.0;
    println!("PERF dynamic_ui_parse_us={parse_us_per_doc:.2}");
    assert_eq!(parsed_blocks, 200);
    let parse_limit_us: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        25_000.0
    } else {
        5_000.0
    };
    assert!(parse_us_per_doc < parse_limit_us);
    let ws: PathBuf = make_app_temp_dir("perf-rpc");
    seed_sample_workspace(&ws);
    let scan_start: Instant = Instant::now();
    let pc: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let scan_ms: f64 = scan_start.elapsed().as_secs_f64() * 1000.0;
    let prog_t0: ProgressiveContextState = pc.get_progressive_state().get_untracked();
    assert!(prog_t0.get_builtin_skills().is_empty());
    assert!(prog_t0.get_builtin_prompts().is_empty());
    assert_eq!(
        prog_t0.get_active_skills().len(),
        prog_t0.get_discovered().len()
    );
    let skill_id: String = prog_t0
        .get_discovered()
        .iter()
        .find(|m: &&SkillMetadata| m.get_name() == "code-audit")
        .unwrap()
        .get_id()
        .clone();
    let tier0_tokens: usize = prog_t0.get_total_tier0_tokens();
    pc.load_progressive_skill(&skill_id);
    let prog_t1: ProgressiveContextState = pc.get_progressive_state().get_untracked();
    assert!(prog_t1.get_total_loaded_tokens() > 0);
    assert!(tier0_tokens > 0);
    let host_url: String = pc
        .start_local_peer_host("127.0.0.1:0", "perf-token".to_string())
        .unwrap();
    let client: PeerBridgeClient = PeerBridgeClient::new(host_url, "perf-token".to_string());
    let rpc_start: Instant = Instant::now();
    for _ in 0..20 {
        let resp: AgentRpcResponse = client.call(&AgentRpcRequest::Ping).unwrap();
        assert!(matches!(resp, AgentRpcResponse::Pong { .. }));
    }
    let avg_rtt_ms: f64 = rpc_start.elapsed().as_secs_f64() * 1000.0 / 20.0;
    println!(
        "PERF tier0_scan_ms={scan_ms:.3} tier0_tok={tier0_tokens} tier1_tok={} peer_rpc_rtt_ms={avg_rtt_ms:.3}",
        prog_t1.get_total_loaded_tokens()
    );
    let scan_limit_ms: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        2_500.0
    } else {
        500.0
    };
    let rtt_limit_ms: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        25.0
    } else {
        5.0
    };
    assert!(scan_ms < scan_limit_ms);
    assert!(avg_rtt_ms < rtt_limit_ms);
    pc.stop_local_peer_host();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_composer_telemetry_borrows_history_and_stream() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-telemetry");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    for index in 0..256 {
        state.push_chat_turn(
            ChatRole::User,
            "Perf",
            format!("message {index} {}", "x".repeat(512)),
            Vec::new(),
        );
    }
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state.get_streaming_msg_content().set("y".repeat(16_384));
    let started: Instant = Instant::now();
    begin_test_allocations();
    for _ in 0..100 {
        state.refresh_composer_telemetry();
    }
    let allocations: usize = end_test_allocations();
    let elapsed_ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    println!("PERF telemetry_100_calls_allocations={allocations} elapsed_ms={elapsed_ms:.3}");
    assert!(
        allocations <= 1_000,
        "telemetry refresh still clones history or stream buffers: {allocations}"
    );
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_state_topology_matches_borrowed_base_without_input_copies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-topology");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let mut records: Vec<AgentCallRecord> = Vec::with_capacity(512);
    for index in 0..512 {
        records.push(AgentCallRecord::new(
            format!("call-{index}"),
            AgentCallCategory::ToolCall,
            "builtin".to_string(),
            format!("tool_{index}"),
            "{}".to_string(),
            AgentCallStatus::Succeeded,
        ));
    }
    state.set_ui_locale(AppLocale::En);
    let _: bool = state.get_thread_call_records().set(records.clone());
    let swarm: SwarmBoardSnapshot = SwarmBoardSnapshot::default();
    let base_started: Instant = Instant::now();
    begin_test_allocations();
    let base: AgentCallTopologyGraph = build_session_call_topology("", &records, &[], &swarm, &[]);
    let base_allocations: usize = end_test_allocations();
    let base_elapsed_ms: f64 = base_started.elapsed().as_secs_f64() * 1000.0;
    let state_started: Instant = Instant::now();
    begin_test_allocations();
    let from_state: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    let state_allocations: usize = end_test_allocations();
    let state_elapsed_ms: f64 = state_started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "PERF topology_base_allocations={base_allocations} topology_state_allocations={state_allocations} base_ms={base_elapsed_ms:.3} state_ms={state_elapsed_ms:.3}"
    );
    for node_id in ["coordinator", "domain:tools"] {
        let base_node: &AgentTopologyNode = base
            .get_nodes()
            .iter()
            .find(|node: &&AgentTopologyNode| node.get_id() == node_id)
            .unwrap();
        let state_node: &AgentTopologyNode = from_state
            .get_nodes()
            .iter()
            .find(|node: &&AgentTopologyNode| node.get_id() == node_id)
            .unwrap();
        assert_eq!(state_node, base_node);
    }
    assert!(from_state.get_nodes().len() >= base.get_nodes().len());
    assert!(
        state_allocations <= base_allocations + 256,
        "state topology clones inputs or intermediate graphs: base={base_allocations} state={state_allocations}"
    );
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_idle_stream_poll_avoids_snapshot_and_sidebar_copies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-idle-stream");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state.get_streaming_msg_content().set("x".repeat(16_384));
    let _: bool = state
        .get_streaming_reasoning_content()
        .set("y".repeat(16_384));
    let _: bool = state.get_streaming_timeline().set(vec![
        ChatTimelineSegment::Reasoning {
            text: "y".repeat(16_384),
        },
        ChatTimelineSegment::Text {
            markdown: "x".repeat(16_384),
        },
    ]);
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let generation: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((generation, rx));
    let _: bool = state.poll_pending_llm_turn();
    let started: Instant = Instant::now();
    begin_test_allocations();
    for _ in 0..100 {
        let _: bool = state.poll_pending_llm_turn();
    }
    let allocations: usize = end_test_allocations();
    let elapsed_ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    println!("PERF idle_stream_100_polls_allocations={allocations} elapsed_ms={elapsed_ms:.3}");
    assert!(
        allocations <= 800,
        "idle stream polls still clone snapshots or sidebar maps: {allocations}"
    );
    drop(tx);
    let _: bool = state.poll_pending_llm_turn();
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn concurrent_voice_badges_do_not_clone_the_session_list_per_badge() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("perf-voice-badges");
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        820,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let sessions: Signal<Vec<VoiceCallSessionSummary>> = state.get_voice_call_sessions();
    let mut items: Vec<VoiceCallSessionSummary> = (0..24_usize)
        .map(|i: usize| VoiceCallSessionSummary {
            thread_id: format!("voice-{i}"),
            thread_title: format!("Call {i}"),
            elapsed_secs: 10,
            muted: false,
            state: VoiceCallState::Listening,
            is_expanded: false,
        })
        .collect();
    let _: bool = sessions.set(items.clone());
    let _: FrameStats = settle_app_animations(&mut app);
    items[0].elapsed_secs = 11;
    begin_test_allocations();
    let _: bool = sessions.set(items);
    let count: usize = end_test_allocations();
    println!("PERF voice_badges_24_one_update_allocations={count}");
    assert!(count < 24 * 24, "quadratic badge updates: {count}");
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(sessions.get_untracked()[0].get_elapsed_secs(), 11);
    let advanced: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    node.get_alive()
                        && matches!(node.get_kind(), NodeKind::Text(txt) if txt == "00:11")
                })
                .count()
        },
        0,
    );
    assert_eq!(advanced, 1);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_mounted_chat_long_session_topology_and_call_index() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-mounted-chat");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        1800,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
    let mut messages: Vec<ChatMessageData> = Vec::with_capacity(96);
    let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    for index in 0..96 {
        let message_id: String = format!("perf-message-{index}");
        messages.push(ChatMessageData::new(
            message_id.clone(),
            ChatRole::Assistant,
            "Perf".to_string(),
            format!("Persisted message {index}"),
            "12:00:00".to_string(),
        ));
        let _: Option<Vec<ChatTimelineSegment>> = timelines.insert(
            message_id,
            vec![ChatTimelineSegment::Text {
                markdown: format!("Persisted message {index}"),
            }],
        );
    }
    let mut calls: Vec<AgentCallRecord> = Vec::with_capacity(384);
    for index in 0..384 {
        let mut record: AgentCallRecord = AgentCallRecord::new(
            format!("perf-call-{index}"),
            AgentCallCategory::ToolCall,
            "builtin".to_string(),
            format!("tool_{index}"),
            "{}".to_string(),
            AgentCallStatus::Succeeded,
        );
        let _: &mut AgentCallRecord = record.set_message_id("perf-message-0".to_string());
        calls.push(record);
    }
    let _: bool = state.get_chat_messages().set(messages);
    let _: bool = state.get_message_timelines().set(timelines);
    let _: bool = state.get_thread_call_records().set(calls);
    let _: FrameStats = settle_app_animations(&mut app);
    let mount_state: AgentClientState = state.clone();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let started: Instant = Instant::now();
    begin_test_allocations();
    let root: NodeId = app.mount(move || mount_chat_panel(&mount_state, tokens, false, 820.0));
    let stats: FrameStats = app.step_frame().unwrap();
    let allocations: usize = end_test_allocations();
    let elapsed_ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "PERF mounted_chat_allocations={allocations} elapsed_ms={elapsed_ms:.3} layout_nodes={} draw_commands={}",
        stats.get_layout_nodes(),
        stats.get_draw_commands()
    );
    assert_ne!(root, NodeId::default());
    assert!(stats.get_layout_nodes() > 0 || stats.get_draw_commands() > 0);
    assert!(
        allocations <= 60_000,
        "mounted long-session chat still repeats call indexes or topology builds: {allocations}"
    );
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_mounted_terminal_filtered_log_render_allocations() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let mut measurements: Vec<(usize, usize, Vec<String>, Vec<String>)> = Vec::new();
    for history_len in [4_usize, 2_000] {
        ReactiveRuntime::reset();
        let ws: PathBuf = make_app_temp_dir("perf-mounted-terminal-logs");
        seed_sample_workspace(&ws);
        let spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::MacOs,
            RenderMode::Software,
            1280,
            900,
            ws.clone(),
            PermissionMode::Yolo,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        let mut entries: Vec<LogEntry> = Vec::with_capacity(history_len);
        for index in 0..history_len.saturating_sub(4) {
            entries.push(LogEntry::new(
                (index + 4) as u64,
                "12:00:00".to_string(),
                LogLevel::Info,
                "perf".to_string(),
                format!("older-info-{index}"),
            ));
        }
        for offset in 0..4 {
            entries.push(LogEntry::new(
                offset as u64,
                "12:00:01".to_string(),
                LogLevel::Warn,
                "perf".to_string(),
                format!("visible-warning-{offset}"),
            ));
        }
        let _: bool = state.get_log_entries().set(entries);
        let mount_state: AgentClientState = state.clone();
        let tokens: ThemeTokens =
            ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
        let root: NodeId = app.mount(move || mount_terminal_panel(&mount_state, tokens));
        let _: FrameStats = settle_app_animations(&mut app);
        assert_ne!(root, NodeId::default());
        let warn: (NodeId, Rect) =
            find_terminal_a11y_bounds(&app, "Warn").expect("terminal Warn filter must be visible");
        click_terminal_rect(&mut app, warn.1);
        let _: FrameStats = settle_app_animations(&mut app);
        let first_row: (NodeId, Rect) = find_terminal_a11y_prefix_bounds(&app, "Expand log entry")
            .expect("filtered terminal warning row must be visible");
        begin_test_allocations();
        click_terminal_rect(&mut app, first_row.1);
        let _: FrameStats = settle_app_animations(&mut app);
        let allocations: usize = end_test_allocations();
        let mut labels: Vec<String> = Vec::new();
        let mut texts: Vec<String> = Vec::new();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![tree.get_root()];
                while let Some(nid) = stack.pop() {
                    let Some(node) = tree.get_node(nid) else {
                        continue;
                    };
                    if !node.get_alive() || !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_label().starts_with("Collapse log entry")
                    {
                        labels.push(a11y.get_label().to_string());
                    }
                    if let NodeKind::Text(text) = node.get_kind()
                        && text.starts_with("visible-warning-")
                    {
                        texts.push(text.clone());
                    }
                    let children: Vec<NodeId> = tree.children_iter(nid).collect();
                    for child in children.into_iter().rev() {
                        stack.push(child);
                    }
                }
            },
            (),
        );
        measurements.push((history_len, allocations, labels, texts));
        ReactiveRuntime::reset();
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
    let small: &(usize, usize, Vec<String>, Vec<String>) = &measurements[0];
    let large: &(usize, usize, Vec<String>, Vec<String>) = &measurements[1];
    println!(
        "PERF terminal_filtered_log_render_allocations small_rows={} small_allocations={} large_rows={} large_allocations={} delta={}",
        small.0,
        small.1,
        large.0,
        large.1,
        large.1.saturating_sub(small.1)
    );
    assert_eq!(
        small.2, large.2,
        "filtered row accessibility output changed"
    );
    assert_eq!(small.3, large.3, "filtered visible log output changed");
    assert_eq!(
        small.3.len(),
        5,
        "four previews plus one expanded body must render"
    );
    assert!(
        large.1.saturating_sub(small.1) <= 512,
        "full-history clones still scale with hidden log rows: small={} large={}",
        small.1,
        large.1
    );
}

fn find_terminal_a11y_bounds(app: &App, label: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    return tree
                        .node_screen_bounds(nid)
                        .map(|bounds: Rect| (nid, bounds));
                }
            }
            None
        },
        None,
    )
}

fn find_terminal_a11y_prefix_bounds(app: &App, prefix: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if !node.get_alive() || !tree.is_node_visible(nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().starts_with(prefix))
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                {
                    return Some((nid, bounds));
                }
                let children: Vec<NodeId> = tree.children_iter(nid).collect();
                for child in children.into_iter().rev() {
                    stack.push(child);
                }
            }
            None
        },
        None,
    )
}

fn click_terminal_rect(app: &mut App, rect: Rect) {
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    let ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

#[test]
fn streaming_call_events_publish_one_batched_snapshot_per_poll() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-call-batch");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    for index in 0..128 {
        state.push_chat_turn(
            ChatRole::User,
            "Perf",
            format!("history {index} {}", "h".repeat(256)),
            Vec::new(),
        );
    }
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state.get_streaming_msg_content().set("s".repeat(8_192));
    let active_id: String = state.get_active_thread_id().get_untracked();
    let mut run_states: BTreeMap<String, ThreadSidebarRuntime> =
        state.get_thread_run_states().get_untracked();
    let _: Option<ThreadSidebarRuntime> = run_states.insert(
        active_id,
        ThreadSidebarRuntime::new(
            ThreadRunStatus::Running,
            0,
            0,
            THREAD_RUN_HINT_STARTING.to_string(),
        ),
    );
    let _: bool = state.get_thread_run_states().set(run_states);
    let publishes: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let records_sig: Signal<Vec<AgentCallRecord>> = state.get_thread_call_records();
    let records_counter: Rc<Cell<usize>> = Rc::clone(&publishes);
    let _records_effect: Effect = Effect::new(move || {
        let _: Vec<AgentCallRecord> = records_sig.get();
        records_counter.set(records_counter.get().saturating_add(1));
    });
    publishes.set(0);
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let generation: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((generation, rx));
    for index in 0..2 {
        let record: AgentCallRecord = AgentCallRecord::new(
            format!("batch-call-{index}"),
            AgentCallCategory::ToolCall,
            "builtin".to_string(),
            format!("batch_tool_{index}"),
            "{}".to_string(),
            AgentCallStatus::Running,
        );
        let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::CallStarted(record));
    }
    let started: Instant = Instant::now();
    begin_test_allocations();
    let changed: bool = state.poll_pending_llm_turn();
    let allocations: usize = end_test_allocations();
    let elapsed_ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "PERF call_batch_allocations={allocations} elapsed_ms={elapsed_ms:.3} record_publishes={}",
        publishes.get()
    );
    assert!(changed);
    assert_eq!(state.get_thread_call_records().get_untracked().len(), 2);
    assert_eq!(
        publishes.get(),
        1,
        "one poll published call records more than once"
    );
    assert!(
        allocations <= 2_000,
        "batched call polling still clones unchanged stream snapshots: {allocations}"
    );
    drop(tx);
    let _: bool = state.poll_pending_llm_turn();
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_chat_message_fingerprint_zero_alloc_across_200_rich_messages() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let theme_key: ThemeKey = ThemeTokens::default().key();
    let mut messages: Vec<ChatMessageData> = Vec::with_capacity(200);
    let mut blocks_map: Vec<Vec<DynamicUiBlock>> = Vec::with_capacity(200);
    let mut reasonings: Vec<String> = Vec::with_capacity(200);
    let mut timelines: Vec<Vec<ChatTimelineSegment>> = Vec::with_capacity(200);
    let mut calls: Vec<AgentCallRecord> = Vec::with_capacity(400);
    for idx in 0..200usize {
        let msg_id: String = format!("fp-msg-{idx}");
        messages.push(ChatMessageData::new(
            msg_id.clone(),
            ChatRole::Assistant,
            "Agent".to_string(),
            format!("Rendered message body #{idx} with markdown payload."),
            "12:00:00".to_string(),
        ));
        blocks_map.push(vec![DynamicUiBlock::Callout {
            title: format!("Notice {idx}"),
            description: "Structured dynamic block payload".to_string(),
            tone: DynamicTone::Primary,
        }]);
        reasonings.push(format!("Step-by-step reasoning trace for turn {idx}"));
        timelines.push(vec![
            ChatTimelineSegment::Reasoning {
                text: format!("Reasoning step {idx}"),
            },
            ChatTimelineSegment::Call {
                call_id: format!("fp-call-{idx}-0"),
            },
            ChatTimelineSegment::DynamicBlock { block_index: 0 },
            ChatTimelineSegment::Text {
                markdown: format!("Final prose answer #{idx}"),
            },
        ]);
        for c in 0..2usize {
            let mut rec: AgentCallRecord = AgentCallRecord::new(
                format!("fp-call-{idx}-{c}"),
                AgentCallCategory::ToolCall,
                "builtin".to_string(),
                "read_file".to_string(),
                "{}".to_string(),
                AgentCallStatus::Succeeded,
            );
            let _: &mut AgentCallRecord = rec.set_message_id(msg_id.clone());
            calls.push(rec);
        }
    }
    let mut grouped: Vec<Vec<&AgentCallRecord>> = Vec::with_capacity(200);
    for idx in 0..200usize {
        grouped.push(vec![&calls[idx * 2], &calls[idx * 2 + 1]]);
    }
    let started: Instant = Instant::now();
    let mut xor_fp: u64 = 0;
    begin_test_allocations();
    for idx in 0..200usize {
        let fp: u64 = compute_chat_message_render_fingerprint(
            &messages[idx],
            Some(&blocks_map[idx]),
            Some(&reasonings[idx]),
            Some(&timelines[idx]),
            &grouped[idx],
            (true, true, true, false),
            theme_key,
        );
        xor_fp ^= fp;
    }
    let allocations: usize = end_test_allocations();
    let elapsed_ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "PERF fingerprint_200_rich_allocations={allocations} elapsed_ms={elapsed_ms:.3} xor_fp={xor_fp:#x}"
    );
    assert_ne!(xor_fp, 0);
    assert_eq!(
        allocations, 0,
        "message fingerprinting must allocate zero heap buffers across 200 rich messages: {allocations}"
    );
}

#[test]
fn benchmark_sse_streaming_500_deltas_incremental_allocations() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-sse-500-deltas");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        900,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let generation: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((generation, rx));
    let _: bool = state.get_composer_streaming().set(true);
    let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::ReasoningDelta(
        "Completed multi-paragraph reasoning trace ".repeat(24),
    ));
    let _: bool = state.poll_pending_llm_turn();
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::Delta("Initial prose prefix ".repeat(12)));
    let _: bool = state.poll_pending_llm_turn();
    let _: FrameStats = app.step_frame().unwrap();

    let started: Instant = Instant::now();
    begin_test_allocations();
    for step in 0..500usize {
        let chunk: String = format!("tok{step:03} ");
        let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::Delta(chunk));
        let changed: bool = state.poll_pending_llm_turn();
        assert!(changed);
    }
    let allocations: usize = end_test_allocations();
    let elapsed_ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    let final_len: usize = state.get_streaming_msg_content().get_untracked().len();
    let timeline_len: usize = state.get_streaming_timeline().get_untracked().len();
    println!(
        "PERF sse_500_deltas_allocations={allocations} elapsed_ms={elapsed_ms:.3} final_len={final_len} timeline_len={timeline_len}"
    );
    assert!(final_len > 3_500);
    assert_eq!(timeline_len, 2);
    assert!(
        allocations <= 35_000,
        "500 incremental SSE deltas exceeded linear allocation budget: {allocations}"
    );
    drop(tx);
    let _: bool = state.poll_pending_llm_turn();
    drop(app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn cold_start_deferred_init_skips_directory_walk_and_web_shell_streams_wasm() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-cold-start-deferred");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert!(
        state
            .get_workspace_tree()
            .get_untracked()
            .get_children()
            .is_empty(),
        "deferred cold start must skip synchronous directory walk before Frame 1"
    );
    state.run_deferred_post_frame1_init();
    assert!(
        !state
            .get_workspace_tree()
            .get_untracked()
            .get_children()
            .is_empty(),
        "post-Frame-1 init must hydrate workspace file tree"
    );
    let html_path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("web")
        .join("index.html");
    let html: String = fs::read_to_string(&html_path).unwrap();
    assert!(html.contains("WebAssembly.compileStreaming"));
    assert!(html.contains("rel=\"modulepreload\""));
    assert!(html.contains("name=\"color-scheme\""));
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn streaming_openui_incremental_cache_and_threads_json_round_trip_and_bounded_keep_alive() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let mut cache: StreamingOpenUiParseCache = StreamingOpenUiParseCache::default();
    let mut acc: String = String::new();
    for idx in 0..8usize {
        acc.push_str(&format!("Line {idx} plain prose chunk.\n"));
        let (prose, blocks): (String, Vec<DynamicUiBlock>) =
            split_streaming_markdown_and_openui_cached(&acc, &mut cache);
        assert!(blocks.is_empty());
        assert!(prose.contains(&format!("Line {idx}")));
    }
    acc.push_str("```openui\nroot = Badge(\"Ready\", \"success\")\n```\n");
    let (prose_closed, blocks_closed): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui_cached(&acc, &mut cache);
    assert_eq!(blocks_closed.len(), 1);
    assert!(prose_closed.contains("Line 0"));
    acc.push_str("Post-fence trailing summary line 1.\n");
    let (prose_tail1, blocks_tail1): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui_cached(&acc, &mut cache);
    assert_eq!(blocks_tail1.len(), 1);
    assert!(prose_tail1.contains("Post-fence trailing summary line 1."));
    acc.push_str("Post-fence trailing summary line 2.\n");
    let (prose_tail2, blocks_tail2): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui_cached(&acc, &mut cache);
    assert_eq!(blocks_tail2.len(), 1);
    assert!(prose_tail2.contains("Post-fence trailing summary line 2."));
    let reset_input: &str = "Completely replaced non-monotonic prose without fences";
    let (prose_reset, blocks_reset): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui_cached(reset_input, &mut cache);
    assert!(blocks_reset.is_empty());
    assert_eq!(prose_reset, reset_input);

    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("perf-json-keepalive");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        820,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.push_chat_turn(
        ChatRole::User,
        "You",
        "Check JSON \"escaping\" & 中文 round-trip\nline 2".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Verified round-trip reply.".to_string(),
        Vec::new(),
    );
    let active_id: String = state.get_active_thread_id().get_untracked();
    let threads_snap: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    let bundle: PersistedThreadsBundle =
        PersistedThreadsBundle::new(THREADS_BUNDLE_VERSION, active_id.clone(), threads_snap);
    let serialized: String = serialize_threads_bundle_json(&bundle).unwrap();
    let reloaded: PersistedThreadsBundle = deserialize_threads_bundle_json(&serialized).unwrap();
    assert_eq!(reloaded.get_active_thread_id(), &active_id);
    assert_eq!(reloaded.get_threads().len(), bundle.get_threads().len());
    assert_eq!(
        reloaded.get_threads()[0].get_messages().len(),
        bundle.get_threads()[0].get_messages().len()
    );
    assert_eq!(
        reloaded.get_threads()[0].get_messages()[0].get_content(),
        bundle.get_threads()[0].get_messages()[0].get_content()
    );

    let views: [WorkspaceCenterView; 5] = [
        WorkspaceCenterView::Chat,
        WorkspaceCenterView::Terminal,
        WorkspaceCenterView::Swarm,
        WorkspaceCenterView::Skills,
        WorkspaceCenterView::Chat,
    ];
    for view_kind in views.iter() {
        state.switch_center_view(*view_kind);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let alive_nodes: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|n: &&SceneNode| n.get_alive())
                .count()
        },
        0,
    );
    assert!(alive_nodes < 2_500);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
