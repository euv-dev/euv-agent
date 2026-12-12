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
