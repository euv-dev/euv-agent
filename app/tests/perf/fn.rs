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
        reset_reactive_runtime();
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
            create_agent_app_for_platform(spec).unwrap();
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
        assert!(
            avg_active_ms < 100.0,
            "Frame latency too slow on {:?}: avg={avg_active_ms:.2}ms",
            platform
        );
    }
    reset_reactive_runtime();
    let placeholder_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        create_agent_app_for_platform(placeholder_spec).unwrap();
    let placeholder_root: NodeId = app.mount(move || {
        let tok: ThemeTokens = untracked(|| state.get_theme().get_tokens().get());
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
        "```euv-ui\n",
        "{\"component\":\"metric_grid\",\"title\":\"Perf\",\"items\":[{\"label\":\"FPS\",\"value\":\"120\",\"delta\":\"native\",\"tone\":\"success\"}]}\n",
        "```\n",
        "```euv-ui\n",
        "{\"component\":\"callout\",\"title\":\"Zero Built-ins\",\"description\":\"Progressive loading active\",\"tone\":\"primary\"}\n",
        "```\n"
    );
    let parse_start: Instant = Instant::now();
    let mut parsed_blocks: usize = 0;
    for _ in 0..100 {
        let doc: ParsedAiResponse = parse_ai_response_segments(sample_md);
        parsed_blocks += doc.get_ui_block_count();
    }
    let parse_us_per_doc: f64 = parse_start.elapsed().as_secs_f64() * 1_000_000.0 / 100.0;
    println!("PERF dynamic_ui_parse_us={parse_us_per_doc:.2}");
    assert_eq!(parsed_blocks, 200);
    assert!(parse_us_per_doc < 5000.0);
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
    assert!(scan_ms < 500.0);
    assert!(avg_rtt_ms < 5.0);
    pc.stop_local_peer_host();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_composer_telemetry_borrows_history_and_stream() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_state_topology_matches_borrowed_base_without_input_copies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_idle_stream_poll_avoids_snapshot_and_sidebar_copies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn concurrent_voice_badges_do_not_clone_the_session_list_per_badge() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("perf-voice-badges");
    let (mut app, state): (App, AgentClientState) = create_agent_app_with_viewport(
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
    reset_reactive_runtime();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn benchmark_mounted_chat_long_session_topology_and_call_index() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    reset_reactive_runtime();
    let ws: PathBuf = make_app_temp_dir("perf-mounted-chat");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_agent_app_with_viewport(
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
    let tokens: ThemeTokens = untracked(|| state.get_theme().get_tokens().get());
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
    reset_reactive_runtime();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn streaming_call_events_publish_one_batched_snapshot_per_poll() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
