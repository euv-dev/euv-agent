use super::*;

#[test]
fn end_to_end_pc_mobile_interop_progressive_yolo_clone_edit_and_swarm() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let pc_ws: PathBuf = make_app_temp_dir("e2e-pc");
    let mobile_ws: PathBuf = make_app_temp_dir("e2e-mobile");
    let bare_repo: PathBuf = make_app_temp_dir("e2e-git");
    seed_sample_workspace(&pc_ws);
    seed_sample_workspace(&mobile_ws);
    let metadata: ProgressiveContextState = ProgressiveLoader::scan_tier0_metadata(&pc_ws, None);
    assert_eq!(metadata.get_total_loaded_tokens(), 0);
    assert!(metadata.get_active_skills().is_empty());
    assert_eq!(
        metadata.disclosure_tier_of("code-audit"),
        Some(DisclosureTier::Tier0Metadata)
    );
    init_test_git_repo(&bare_repo);
    let pc_state: AgentClientState = AgentClientState::initialize(
        pc_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mobile_state: AgentClientState = AgentClientState::initialize(
        mobile_ws.clone(),
        None,
        DevicePlatform::Ios,
        PermissionMode::AutoSafe,
    );
    assert!(
        pc_state
            .get_progressive_state()
            .get_untracked()
            .has_zero_builtins()
    );
    assert!(
        mobile_state
            .get_progressive_state()
            .get_untracked()
            .has_zero_builtins()
    );
    let project_tokens: usize = "# Project Rules\nKeep modules clean and tested.\n"
        .chars()
        .count()
        .div_ceil(4);
    let audit_tokens: usize = "# Code Audit\nCheck types and tests.\n"
        .chars()
        .count()
        .div_ceil(4);
    for client in [&pc_state, &mobile_state] {
        let initial: ProgressiveContextState = client.get_progressive_state().get_untracked();
        assert_eq!(initial.get_active_skills().len(), 2);
        assert_eq!(
            initial.disclosure_tier_of("code-audit"),
            Some(DisclosureTier::Tier1Body)
        );
        assert_eq!(
            initial.get_total_loaded_tokens(),
            project_tokens + audit_tokens
        );
        let instructions: String = initial.compose_active_instructions();
        assert!(instructions.contains("Keep modules clean and tested."));
        assert!(instructions.contains("Check types and tests."));
        assert!(!instructions.contains("All tests green"));
        assert!(
            initial
                .get_active_skills()
                .values()
                .all(|skill: &LoadedSkill| skill.get_loaded_resources().is_empty())
        );
    }
    let pc_url: String = pc_state
        .start_local_peer_host("127.0.0.1:0", "e2e-token".to_string())
        .unwrap();
    let mobile_url: String = mobile_state
        .start_local_peer_host("127.0.0.1:0", "e2e-token".to_string())
        .unwrap();
    mobile_state.connect_remote_peer_async(&pc_url, "e2e-token", false);
    for _ in 0..100 {
        let _: bool = mobile_state.poll_remote_async_rpcs();
        if mobile_state
            .get_peer_connection()
            .get_untracked()
            .get_connected()
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(
        mobile_state
            .get_peer_connection()
            .get_untracked()
            .get_connected()
    );
    assert_eq!(
        mobile_state
            .get_peer_connection()
            .get_untracked()
            .remote_device_ref()
            .unwrap()
            .get_platform(),
        DevicePlatform::MacOs
    );
    mobile_state.submit_user_input("/yolo on");
    assert!(
        mobile_state
            .get_permission_policy()
            .get_untracked()
            .get_mode()
            .is_yolo()
    );
    mobile_state.unload_progressive_skill("code-audit");
    let unloaded: ProgressiveContextState = mobile_state.get_progressive_state().get_untracked();
    assert_eq!(
        unloaded.disclosure_tier_of("code-audit"),
        Some(DisclosureTier::Tier0Metadata)
    );
    assert_eq!(unloaded.get_total_loaded_tokens(), project_tokens);
    mobile_state.submit_user_input("/skill load code-audit");
    let reloaded: ProgressiveContextState = mobile_state.get_progressive_state().get_untracked();
    assert_eq!(
        reloaded.disclosure_tier_of("code-audit"),
        Some(DisclosureTier::Tier1Body)
    );
    assert_eq!(
        reloaded.get_total_loaded_tokens(),
        project_tokens + audit_tokens
    );
    assert!(
        mobile_state
            .get_progressive_state()
            .get_untracked()
            .get_active_skills()
            .contains_key("code-audit")
    );
    mobile_state.load_progressive_resource("code-audit", "references/checklist.md");
    assert_eq!(
        mobile_state
            .get_progressive_state()
            .get_untracked()
            .disclosure_tier_of("code-audit"),
        Some(DisclosureTier::Tier2Resource)
    );
    let bare_repo_str: String = bare_repo.to_string_lossy().into_owned();
    let _: String = pc_state.add_sandbox_read_path(&bare_repo_str).unwrap();
    mobile_state.clone_repository(&bare_repo_str, Some("cloned-by-mobile".to_string()));
    assert!(pc_ws.join("cloned-by-mobile/README.md").is_file());
    assert!(pc_state.remove_sandbox_read_path(&bare_repo_str));
    mobile_state.open_file_preview("src/lib.rs");
    assert!(mobile_state.get_code_modal_open().get_untracked());
    assert!(!mobile_state.get_mobile_files_drawer_open().get_untracked());
    assert_eq!(
        mobile_state.get_center_view().get_untracked(),
        WorkspaceCenterView::Chat
    );
    assert_eq!(
        mobile_state.get_code_stage_mode().get_untracked(),
        CodeStageMode::Preview
    );
    assert_eq!(
        mobile_state
            .get_file_preview()
            .get_untracked()
            .unwrap()
            .get_language(),
        "rust"
    );
    let first_thread_id: String = pc_state.get_active_thread_id().get_untracked();
    pc_state.submit_user_input("/status");
    let first_count: usize = pc_state.get_chat_messages().get_untracked().len();
    assert!(first_count >= 2);
    let second_thread_id: String = pc_state.create_new_thread();
    assert_ne!(second_thread_id, first_thread_id);
    assert!(pc_state.get_chat_messages().get_untracked().is_empty());
    assert_eq!(pc_state.get_threads().get_untracked().len(), 2);
    pc_state.select_thread(&first_thread_id);
    assert_eq!(
        pc_state.get_chat_messages().get_untracked().len(),
        first_count
    );
    mobile_state.write_file_content(
        "src/lib.rs",
        "pub fn edited_from_mobile() -> u32 { 7 }\n".to_string(),
    );
    assert!(
        fs::read_to_string(pc_ws.join("src/lib.rs"))
            .unwrap()
            .contains("edited_from_mobile")
    );
    mobile_state.submit_user_input("/swarm title Mobile Coordinated");
    mobile_state.submit_user_input("/swarm add agent --workspace share --brief Audit code");
    assert_eq!(
        mobile_state
            .get_swarm_session()
            .get_untracked()
            .get_members()
            .len(),
        1
    );
    mobile_state.submit_user_input("/swarm kill agent");
    assert_eq!(
        mobile_state
            .get_swarm_session()
            .get_untracked()
            .get_members()[0]
            .get_state(),
        SwarmMemberState::Killed
    );
    pc_state.connect_remote_peer_async(&mobile_url, "e2e-token", false);
    for _ in 0..100 {
        let _: bool = pc_state.poll_remote_async_rpcs();
        if pc_state
            .get_peer_connection()
            .get_untracked()
            .get_connected()
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(
        pc_state
            .get_peer_connection()
            .get_untracked()
            .get_connected()
    );
    assert_eq!(
        pc_state
            .get_peer_connection()
            .get_untracked()
            .remote_device_ref()
            .unwrap()
            .get_platform(),
        DevicePlatform::Ios
    );
    pc_state.submit_user_input("/yolo on");
    pc_state.run_command("echo from-pc-to-mobile");
    assert!(
        pc_state
            .get_log_entries()
            .get_untracked()
            .iter()
            .any(|row: &LogEntry| row.get_message().contains("from-pc-to-mobile"))
    );
    pc_state.stop_local_peer_host();
    mobile_state.stop_local_peer_host();
    let _: Result<(), io::Error> = fs::remove_dir_all(&pc_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&mobile_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&bare_repo);
}

#[test]
fn android_mobile_host_boots_renders_and_polls_runtime_cleanly() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("android-host");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        412,
        915,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() > 0);
    assert!(stats.get_draw_commands() > 0);
    let _: bool = state.poll_mobile_runtime();
    assert!(!state.has_pending_mobile_runtime_work());
    state.stop_local_peer_host();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn settle_e2e_frames(app: &mut App, max_steps: usize) {
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..max_steps {
        if !app.has_active_animations() {
            break;
        }
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn live_workspace_switch_a2a_skills_and_multi_viewport_light_dark_zero_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws_a: PathBuf = make_app_temp_dir("e2e-live-ws-a");
    let ws_b: PathBuf = make_app_temp_dir("e2e-live-ws-b");
    seed_sample_workspace(&ws_a);
    seed_sample_workspace(&ws_b);
    let skill_b: PathBuf = ws_b.join(".agents/skills/ws-b-special");
    fs::create_dir_all(&skill_b).unwrap();
    fs::write(
        skill_b.join("SKILL.md"),
        "---\nname: ws-b-special\ndescription: Special workspace B skill\n---\n# Workspace B\n",
    )
    .unwrap();
    let viewports: [(u32, u32, PlatformKind); 5] = [
        (360, 800, PlatformKind::Android),
        (412, 915, PlatformKind::Android),
        (768, 1024, PlatformKind::Ios),
        (1280, 800, PlatformKind::MacOs),
        (1920, 1080, PlatformKind::MacOs),
    ];
    for (vw, vh, platform) in viewports.into_iter() {
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            vw,
            vh,
            ws_a.clone(),
            PermissionMode::Yolo,
        );
        if vw <= 420 {
            spec.set_safe_area(SafeAreaInsets::new(28.0, 0.0, 24.0, 0.0));
        }
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).expect("boot app");
        let switched: String = state
            .switch_workspace_root(&ws_b.to_string_lossy())
            .expect("switch to workspace B");
        assert!(switched.contains("e2e-live-ws-b"));
        assert!(
            state
                .get_recent_workspaces()
                .get_untracked()
                .iter()
                .any(|p: &String| p.contains("e2e-live-ws-b"))
        );
        assert!(
            state
                .get_progressive_state()
                .get_untracked()
                .get_discovered()
                .iter()
                .any(|s: &SkillMetadata| s.get_name() == "ws-b-special")
        );
        state.submit_user_input("/a2a start 0");
        assert!(state.get_a2a_server_running().get_untracked());
        settle_e2e_frames(&mut app, 25);
        let light_chat: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            light_chat.get_error_count(),
            0,
            "Light Chat errors at {vw}x{vh}: {:?}",
            light_chat.get_findings()
        );
        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        settle_e2e_frames(&mut app, 25);
        let skills_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            skills_rep.get_error_count(),
            0,
            "Skills inspector errors at {vw}x{vh}: {:?}",
            skills_rep.get_findings()
        );
        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        settle_e2e_frames(&mut app, 25);
        state.push_overlay(OverlayLayer::SettingsModal);
        settle_e2e_frames(&mut app, 25);
        let settings_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            settings_rep.get_error_count(),
            0,
            "Settings errors at {vw}x{vh}: {:?}",
            settings_rep.get_findings()
        );
        state.pop_top_overlay();
        settle_e2e_frames(&mut app, 25);
        state.toggle_theme_mode();
        state.push_overlay(OverlayLayer::VoiceCallOverlay);
        settle_e2e_frames(&mut app, 25);
        let voice_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            voice_rep.get_error_count(),
            0,
            "Dark Voice Call errors at {vw}x{vh}: {:?}",
            voice_rep.get_findings()
        );
        state.pop_top_overlay();
        settle_e2e_frames(&mut app, 25);
        state.select_plugin_view(VIEW_ID_ANALYTICS);
        settle_e2e_frames(&mut app, 25);
        let analytics_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            analytics_rep.get_error_count(),
            0,
            "Dark Analytics errors at {vw}x{vh}: {:?}",
            analytics_rep.get_findings()
        );
        state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
        settle_e2e_frames(&mut app, 25);
        let sched_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            sched_rep.get_error_count(),
            0,
            "Dark Schedules errors at {vw}x{vh}: {:?}",
            sched_rep.get_findings()
        );
        state.stop_local_a2a_server();
        state.stop_local_peer_host();
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_a);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_b);
}

fn read_e2e_http_req_body(stream: &mut TcpStream) -> String {
    let mut raw: Vec<u8> = Vec::new();
    let mut chunk: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;
    loop {
        let n: usize = match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        raw.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            let end_idx: usize = pos + 4;
            header_end = Some(end_idx);
            let header_str: String = String::from_utf8_lossy(&raw[..end_idx]).to_string();
            for line in header_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end_idx) = header_end
            && raw.len() >= end_idx.saturating_add(content_len)
        {
            break;
        }
    }
    if let Some(end_idx) = header_end {
        String::from_utf8_lossy(&raw[end_idx..]).to_string()
    } else {
        String::from_utf8_lossy(&raw).to_string()
    }
}

fn wait_flag_with_timeout(flag: &AtomicBool, max_ms: u64) {
    let deadline: Instant = Instant::now() + Duration::from_millis(max_ms);
    while !flag.load(Ordering::Acquire) && Instant::now() < deadline {
        sleep(Duration::from_millis(10));
    }
}

#[test]
fn wave8_true_concurrent_multi_session_non_cancellation_and_sidebar_approval_lifecycle() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave8-concurrent-sessions");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let srv_addr: SocketAddr = listener.local_addr().unwrap();
    let mock_url: String = format!("http://{srv_addr}");
    let stop_srv: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let alpha_in_flight: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let beta_in_flight: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release_alpha: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release_beta: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release_approval_step1: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_bg: Arc<AtomicBool> = Arc::clone(&stop_srv);
    let alpha_seen_bg: Arc<AtomicBool> = Arc::clone(&alpha_in_flight);
    let beta_seen_bg: Arc<AtomicBool> = Arc::clone(&beta_in_flight);
    let alpha_bg: Arc<AtomicBool> = Arc::clone(&release_alpha);
    let beta_bg: Arc<AtomicBool> = Arc::clone(&release_beta);
    let appr_bg: Arc<AtomicBool> = Arc::clone(&release_approval_step1);
    let srv_handle: JoinHandle<()> = spawn(move || {
        let mut workers: Vec<JoinHandle<()>> = Vec::new();
        while !stop_bg.load(Ordering::Acquire) {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            if stop_bg.load(Ordering::Acquire) {
                break;
            }
            let a_seen: Arc<AtomicBool> = Arc::clone(&alpha_seen_bg);
            let b_seen: Arc<AtomicBool> = Arc::clone(&beta_seen_bg);
            let a_flag: Arc<AtomicBool> = Arc::clone(&alpha_bg);
            let b_flag: Arc<AtomicBool> = Arc::clone(&beta_bg);
            let p_flag: Arc<AtomicBool> = Arc::clone(&appr_bg);
            workers.push(spawn(move || {
                let req_body: String = read_e2e_http_req_body(&mut stream);
                let sse_body: &str = if req_body.contains("TASK_APPROVAL_BG") {
                    if !req_body.contains("verdict") {
                        wait_flag_with_timeout(&p_flag, 8_000);
                        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_w8_appr\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"wave8_approved.txt\\\",\\\"content\\\":\\\"approved_bg_content\\\"}\"}}]}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":70,\"completion_tokens\":20}}\n\ndata: [DONE]\n\n"
                    } else {
                        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"Write succeeded cleanly.\",\"content\":\"Background approval completed: wave8_approved.txt written.\"}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":110,\"completion_tokens\":26}}\n\ndata: [DONE]\n\n"
                    }
                } else if req_body.contains("TASK_ALPHA_CONCURRENT") {
                    if !req_body.contains("\"role\":\"tool\"") {
                        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"Alpha deep thinking...\",\"tool_calls\":[{\"index\":0,\"id\":\"call_alpha_read\",\"type\":\"function\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"src/lib.rs\\\"}\"}}]}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":50,\"completion_tokens\":16}}\n\ndata: [DONE]\n\n"
                    } else {
                        a_seen.store(true, Ordering::Release);
                        wait_flag_with_timeout(&a_flag, 8_000);
                        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\" Alpha step 2 reasoning.\",\"content\":\"Alpha partial + Alpha final answer!\"}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":90,\"completion_tokens\":22}}\n\ndata: [DONE]\n\n"
                    }
                } else if req_body.contains("TASK_BETA_CONCURRENT") {
                    b_seen.store(true, Ordering::Release);
                    wait_flag_with_timeout(&b_flag, 8_000);
                    "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"Beta parallel thinking...\",\"content\":\"Beta partial + Beta final answer!\"}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":64,\"completion_tokens\":24}}\n\ndata: [DONE]\n\n"
                } else {
                    "data: {\"choices\":[{\"delta\":{\"content\":\"Fallback ok\"}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":20,\"completion_tokens\":4}}\n\ndata: [DONE]\n\n"
                };
                let resp: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse_body}",
                    sse_body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            }));
        }
        for worker in workers.into_iter() {
            let _: Result<(), Box<dyn Any + Send>> = worker.join();
        }
    });
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).expect("boot wave8 app");
    let mut store: ModelConfigStore = ModelConfigStore::default();
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "w8-concurrent".to_string(),
        "Wave8 Concurrent".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-w8".to_string(),
        "step-5".to_string(),
    );
    store.upsert_profile(profile, true).unwrap();
    let _: bool = state.get_model_store().set(store);
    assert_eq!(AgentClientState::format_elapsed_compact(0), "0s");
    assert_eq!(AgentClientState::format_elapsed_compact(65), "1m 05s");
    let t1: String = state.get_active_thread_id().get_untracked();
    state.submit_user_input("TASK_ALPHA_CONCURRENT");
    let deadline_a: Instant = Instant::now() + Duration::from_secs(6);
    while Instant::now() < deadline_a {
        let _: bool = state.poll_pending_llm_turn();
        if alpha_in_flight.load(Ordering::Acquire)
            && state
                .get_streaming_reasoning_content()
                .get_untracked()
                .contains("Alpha deep thinking")
        {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(
        alpha_in_flight.load(Ordering::Acquire),
        "thread-1 must be mid-flight on step 2"
    );
    assert!(
        state.is_thread_running(&t1),
        "thread-1 must be actively running before switch"
    );
    assert_eq!(
        state.thread_runtime_state(&t1).get_status(),
        ThreadRunStatus::Running
    );
    let t2: String = state.create_new_thread();
    assert_ne!(t1, t2);
    assert!(
        state.is_thread_running(&t1),
        "switching to thread-2 MUST NOT cancel running thread-1"
    );
    state.submit_user_input("TASK_BETA_CONCURRENT");
    let deadline_b: Instant = Instant::now() + Duration::from_secs(6);
    while Instant::now() < deadline_b {
        let _: bool = state.poll_pending_llm_turn();
        if beta_in_flight.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(
        beta_in_flight.load(Ordering::Acquire),
        "thread-2 must be mid-flight concurrently with thread-1"
    );
    assert!(
        state.is_thread_running(&t1) && state.is_thread_running(&t2),
        "BOTH thread-1 and thread-2 must run concurrently"
    );
    assert!(state.has_any_running_thread());
    settle_e2e_frames(&mut app, 15);
    let running_lbl: &str = t(
        state.active_locale_untracked(),
        I18N_KEY_SIDEBAR_STATUS_RUNNING,
    );
    let running_rows_seen: usize = app.get_scene().with_read(
        |tree: &SceneTree| -> usize {
            tree.get_nodes()
                .iter()
                .filter(|n: &&SceneNode| {
                    n.get_alive()
                        && n.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Button && a.get_label().contains(running_lbl)
                        })
                })
                .count()
        },
        0,
    );
    assert!(
        running_rows_seen >= 2,
        "sidebar must show Running indicator on both concurrent threads, found {running_rows_seen}"
    );
    sleep(Duration::from_millis(1_050));
    let ticked: bool = state.refresh_thread_run_timers();
    assert!(
        ticked,
        "refresh_thread_run_timers must advance elapsed seconds after 1s"
    );
    assert!(state.thread_runtime_state(&t1).get_elapsed_secs() >= 1);
    assert!(state.thread_runtime_state(&t2).get_elapsed_secs() >= 1);
    settle_e2e_frames(&mut app, 10);
    let ticked_label_seen: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes().iter().any(|n: &SceneNode| {
                n.get_alive()
                    && n.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Button
                            && a.get_label().contains(running_lbl)
                            && a.get_label().contains("1s")
                    })
            })
        },
        false,
    );
    assert!(
        ticked_label_seen,
        "sidebar running badge must update live to show >= 1s elapsed"
    );
    release_alpha.store(true, Ordering::Release);
    let deadline_a_done: Instant = Instant::now() + Duration::from_secs(6);
    while state.is_thread_running(&t1) && Instant::now() < deadline_a_done {
        let _: bool = state.poll_pending_llm_turn();
        sleep(Duration::from_millis(10));
    }
    assert!(!state.is_thread_running(&t1));
    assert_eq!(
        state.thread_runtime_state(&t1).get_status(),
        ThreadRunStatus::Completed
    );
    assert!(
        state.is_thread_running(&t2),
        "background completion of thread-1 must not stop foreground thread-2"
    );
    release_beta.store(true, Ordering::Release);
    let deadline_b_done: Instant = Instant::now() + Duration::from_secs(6);
    while state.has_any_running_thread() && Instant::now() < deadline_b_done {
        let _: bool = state.poll_pending_llm_turn();
        sleep(Duration::from_millis(10));
    }
    assert!(!state.has_any_running_thread());
    assert_eq!(
        state.thread_runtime_state(&t2).get_status(),
        ThreadRunStatus::Completed
    );
    let t2_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let t2_last: &ChatMessageData = t2_msgs.last().unwrap();
    assert!(t2_last.get_content().contains("Beta final answer!"));
    assert!(
        state
            .message_reasoning_for(t2_last.get_id())
            .contains("Beta parallel thinking")
    );
    state.select_thread(&t1);
    let t1_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let t1_last: &ChatMessageData = t1_msgs.last().unwrap();
    assert!(t1_last.get_content().contains("Alpha final answer!"));
    assert!(
        state
            .message_reasoning_for(t1_last.get_id())
            .contains("Alpha deep thinking")
    );
    state.submit_user_input("TASK_APPROVAL_BG");
    assert!(state.is_thread_running(&t1));
    state.select_thread(&t2);
    assert_eq!(state.get_active_thread_id().get_untracked(), t2);
    assert!(state.is_thread_running(&t1));
    release_approval_step1.store(true, Ordering::Release);
    let deadline_appr: Instant = Instant::now() + Duration::from_secs(6);
    while state.thread_runtime_state(&t1).get_status() != ThreadRunStatus::AwaitingApproval
        && Instant::now() < deadline_appr
    {
        let _: bool = state.poll_pending_llm_turn();
        sleep(Duration::from_millis(10));
    }
    assert_eq!(
        state.thread_runtime_state(&t1).get_status(),
        ThreadRunStatus::AwaitingApproval
    );
    assert_eq!(
        state.thread_runtime_state(&t1).get_pending_approval_count(),
        1
    );
    assert_eq!(state.get_active_thread_id().get_untracked(), t2);
    settle_e2e_frames(&mut app, 15);
    let expected_warn: Color = state
        .get_theme()
        .get_tokens()
        .get()
        .get_palette()
        .get_warning();
    let approval_lbl: &str = t(
        state.active_locale_untracked(),
        I18N_KEY_SIDEBAR_STATUS_APPROVAL,
    );
    let (approval_row_warn_highlighted, done_row_found): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| -> (bool, bool) {
            let mut warn_ok: bool = false;
            let mut done_ok: bool = false;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref() {
                    if a11y.get_role() == A11yRole::Button
                        && a11y.get_label().contains(approval_lbl)
                    {
                        let border: Border = node.get_style().get_paint().get_border();
                        let bg: Option<Color> = node.get_style().get_paint().background_color();
                        if border.get_width() >= 1.0
                            && border.get_color() == expected_warn
                            && bg.is_some_and(|c: Color| c.get_alpha() > 0)
                        {
                            warn_ok = true;
                        }
                    }
                    let done_lbl: &str =
                        I18nLabels::thread_run_status(AppLocale::En, ThreadRunStatus::Completed);
                    if a11y.get_role() == A11yRole::Button
                        && (a11y.get_label().contains(done_lbl)
                            || a11y.get_label().contains(HIST_GLYPH_DONE))
                    {
                        done_ok = true;
                    }
                }
            }
            (warn_ok, done_ok)
        },
        (false, false),
    );
    assert!(
        approval_row_warn_highlighted,
        "sidebar thread awaiting approval must highlight with amber warning border & fill"
    );
    assert!(
        done_row_found,
        "completed thread in sidebar must render green checkmark badge"
    );
    state.select_thread(&t1);
    let approval_id: String = state
        .pending_tool_resume_snapshot()
        .expect("owning thread-1 must have pending approval snapshot")
        .get_pending()[0]
        .get_approval_id()
        .clone();
    state.select_thread(&t2);
    state.resolve_approval(&approval_id, true, false);
    let deadline_resume: Instant = Instant::now() + Duration::from_secs(6);
    while state.thread_runtime_state(&t1).get_status() != ThreadRunStatus::Completed
        && Instant::now() < deadline_resume
    {
        let _: bool = state.poll_pending_llm_turn();
        sleep(Duration::from_millis(10));
    }
    assert_eq!(
        state.thread_runtime_state(&t1).get_status(),
        ThreadRunStatus::Completed
    );
    assert_eq!(
        fs::read_to_string(ws.join("wave8_approved.txt")).unwrap(),
        "approved_bg_content"
    );
    state.select_thread(&t1);
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .last()
            .unwrap()
            .get_content()
            .contains("Background approval completed")
    );
    assert!(
        !state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::ApprovalGate { .. }))
    );
    stop_srv.store(true, Ordering::Release);
    let _: Result<TcpStream, io::Error> = TcpStream::connect(srv_addr);
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
