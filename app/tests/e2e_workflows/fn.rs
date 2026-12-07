use super::*;

#[test]
fn end_to_end_pc_mobile_interop_progressive_yolo_clone_edit_and_swarm() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let pc_ws: PathBuf = make_app_temp_dir("e2e-pc");
    let mobile_ws: PathBuf = make_app_temp_dir("e2e-mobile");
    let bare_repo: PathBuf = make_app_temp_dir("e2e-git");
    seed_sample_workspace(&pc_ws);
    seed_sample_workspace(&mobile_ws);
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
    assert_eq!(
        pc_state
            .get_progressive_state()
            .get_untracked()
            .get_total_loaded_tokens(),
        0
    );
    let pc_url: String = pc_state
        .start_local_peer_host("127.0.0.1:0", "e2e-token".to_string())
        .unwrap();
    let mobile_url: String = mobile_state
        .start_local_peer_host("127.0.0.1:0", "e2e-token".to_string())
        .unwrap();
    let remote_pc_info: PeerDeviceInfo = mobile_state
        .connect_remote_peer(&pc_url, "e2e-token")
        .unwrap();
    assert_eq!(remote_pc_info.get_platform(), DevicePlatform::MacOs);
    mobile_state.submit_user_input("/yolo on");
    assert!(
        mobile_state
            .get_permission_policy()
            .get_untracked()
            .get_mode()
            .is_yolo()
    );
    mobile_state.submit_user_input("/skill load code-audit");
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
    mobile_state.clone_repository(
        &bare_repo.to_string_lossy(),
        Some("cloned-by-mobile".to_string()),
    );
    assert!(pc_ws.join("cloned-by-mobile/README.md").is_file());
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
    let remote_mobile_info: PeerDeviceInfo = pc_state
        .connect_remote_peer(&mobile_url, "e2e-token")
        .unwrap();
    assert_eq!(remote_mobile_info.get_platform(), DevicePlatform::Ios);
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
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() > 0);
    assert!(stats.get_draw_commands() > 0);
    let _: bool = state.poll_mobile_runtime();
    assert!(!state.has_pending_mobile_runtime_work());
    state.stop_local_peer_host();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
