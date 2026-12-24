use super::*;

fn find_node_by_a11y_label(app: &App, label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    return Some(NodeId::new(idx as u32, node.get_generation()));
                }
            }
            None
        },
        None,
    )
}

fn find_visible_text_node_and_center(app: &App, needle: &str) -> Option<(NodeId, f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == needle
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((
                            nid,
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    )
}

fn scene_visible_text_contains(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt.contains(needle)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return true;
                    }
                }
            }
            false
        },
        false,
    )
}

fn click_at(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

fn read_node_display_and_translate_y(app: &App, node: NodeId) -> Option<(Display, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node).map(|n: &SceneNode| {
                let display: Display = n.style_ref().get_layout().get_display();
                let ty: f32 = n.style_ref().get_paint().get_transform().get_translate_y();
                (display, ty)
            })
        },
        None,
    )
}

fn read_parent_display(app: &App, child: NodeId) -> Option<Display> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let parent_id: NodeId = tree.get_node(child)?.parent_id()?;
            Some(
                tree.get_node(parent_id)?
                    .style_ref()
                    .get_layout()
                    .get_display(),
            )
        },
        None,
    )
}

fn count_close_buttons_in_subtree(app: &App, root: NodeId) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![root];
            let mut count: usize = 0;
            while let Some(nid) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if !node.get_alive() {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label().to_lowercase().contains("close")
                {
                    count = count.saturating_add(1);
                }
                for child in tree.children_iter(nid) {
                    stack.push(child);
                }
            }
            count
        },
        0,
    )
}

#[test]
fn wave9_voice_download_error_isolation_and_studio_click_stability() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-voice-isolation");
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
    let _: FrameStats = settle_app_animations(&mut app);
    state.select_plugin_view(VIEW_ID_VOICE);
    let _: FrameStats = settle_app_animations(&mut app);
    let dl_label: &str = t(state.active_locale_untracked(), I18N_KEY_COMMON_DOWNLOAD);
    let dl_before: Option<(NodeId, f32, f32)> = find_visible_text_node_and_center(&app, dl_label);
    assert!(dl_before.is_some());
    let (dl_nid_before, dl_x, dl_y): (NodeId, f32, f32) = dl_before.unwrap();
    let _: bool = state
        .get_voice_download_progress()
        .set("Downloading kokoro: 42%".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state
        .get_voice_download_progress()
        .set("Downloading kokoro: 77%".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let dl_after: Option<(NodeId, f32, f32)> = find_visible_text_node_and_center(&app, dl_label);
    assert!(dl_after.is_some());
    assert_eq!(dl_after.unwrap().0, dl_nid_before);
    let _: bool = state.get_voice_download_progress().set(String::new());
    let _: FrameStats = app.step_frame().unwrap();
    let error_marker: &str = "WAVE9_SYNTH_DL_ERR_ISOLATED";
    state.download_voice_model_async("nonexistent-wave9-model-id");
    for _ in 0..100 {
        let _: bool = state.poll_voice_events();
        if state
            .get_voice_downloading_model_id()
            .get_untracked()
            .is_none()
        {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    let _: bool = state
        .get_voice_studio_notice()
        .set(format!("Voice model download failed: {error_marker}"));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state
            .get_voice_studio_notice()
            .get_untracked()
            .contains(error_marker)
    );
    assert!(
        !state
            .get_voice_notice()
            .get_untracked()
            .contains(error_marker)
    );
    assert!(
        !state
            .get_status_banner()
            .get_untracked()
            .contains(error_marker)
    );
    assert!(scene_visible_text_contains(&app, error_marker));
    state.switch_center_view(WorkspaceCenterView::Chat);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!scene_visible_text_contains(&app, error_marker));
    assert!(
        !state
            .get_voice_notice()
            .get_untracked()
            .contains(error_marker)
    );
    assert!(
        !state
            .get_status_banner()
            .get_untracked()
            .contains(error_marker)
    );
    state.select_plugin_view(VIEW_ID_ANALYTICS);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!scene_visible_text_contains(&app, error_marker));
    state.switch_center_view(WorkspaceCenterView::Schedules);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!scene_visible_text_contains(&app, error_marker));
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!scene_visible_text_contains(&app, error_marker));
    let _: bool = state.pop_top_overlay();
    let _: FrameStats = settle_app_animations(&mut app);
    state.select_plugin_view(VIEW_ID_VOICE);
    let _: FrameStats = settle_app_animations(&mut app);
    click_at(&mut app, dl_x, dl_y);
    let _: FrameStats = app.step_frame().unwrap();
    let notice_after_click: String = state.get_voice_studio_notice().get_untracked();
    let prog_after_click: String = state.get_voice_download_progress().get_untracked();
    assert!(!notice_after_click.is_empty() || !prog_after_click.is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave9_voice_call_open_close_slide_animations_stable_60hz_clicks_and_unified_motion() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-voice-call-anim");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker);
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
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = app.step_frame().unwrap();
    let surface_nid: NodeId =
        find_node_by_a11y_label(&app, SHELL_MODAL_VOICE_CALL_TITLE).expect("voice call surface");
    let _: FrameStats = app.step_game_frame(0.08).unwrap();
    let (mid_open_disp, mid_open_ty): (Display, f32) =
        read_node_display_and_translate_y(&app, surface_nid).expect("surface mid-open");
    assert_eq!(mid_open_disp, Display::Flex);
    assert!(mid_open_ty > 0.5);
    assert_eq!(read_parent_display(&app, surface_nid), Some(Display::Flex));
    let _: FrameStats = app.step_game_frame(0.30).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let (settled_disp, settled_ty): (Display, f32) =
        read_node_display_and_translate_y(&app, surface_nid).expect("surface settled");
    assert_eq!(settled_disp, Display::Flex);
    assert!(settled_ty.abs() <= 0.1);
    let mut missing_snap: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
    let _: &mut VoiceCallSnapshot = missing_snap
        .set_models_ready(false)
        .set_state(VoiceCallState::Listening)
        .set_status_hint(String::new());
    let _: bool = state.get_voice_call_snapshot().set(missing_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let vcall_dl_lbl: &str = t(state.active_locale_untracked(), I18N_KEY_VOICE_DOWNLOAD);
    let (dl_btn_nid, dl_x, dl_y): (NodeId, f32, f32) =
        find_visible_text_node_and_center(&app, vcall_dl_lbl)
            .expect("voice call download models pill");
    let spk_btn_nid: NodeId =
        find_node_by_a11y_label(&app, VCALL_A11Y_SPEAKER).expect("voice call speaker button");
    for tick in 1..=5_u8 {
        let mut s: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
        let _: &mut VoiceCallSnapshot = s
            .set_elapsed_secs(u64::from(tick))
            .set_energy_level(0.15 * f32::from(tick));
        let _: bool = state.get_voice_call_snapshot().set(s);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let dl_after_60hz: (NodeId, f32, f32) = find_visible_text_node_and_center(&app, vcall_dl_lbl)
        .expect("download models pill after 60Hz ticks");
    let spk_after_60hz: NodeId =
        find_node_by_a11y_label(&app, VCALL_A11Y_SPEAKER).expect("speaker button after 60Hz ticks");
    assert_eq!(dl_after_60hz.0, dl_btn_nid);
    assert_eq!(spk_after_60hz, spk_btn_nid);
    let spk_center: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                tree.node_screen_bounds(spk_after_60hz).map(|b: Rect| {
                    (
                        b.get_x() + b.get_width() * 0.5,
                        b.get_y() + b.get_height() * 0.5,
                    )
                })
            },
            None,
        )
        .expect("speaker button bounds");
    assert!(state.get_voice_call_speaker_enabled().get_untracked());
    click_at(&mut app, spk_center.0, spk_center.1);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_voice_call_speaker_enabled().get_untracked());
    click_at(&mut app, dl_x, dl_y);
    let _: FrameStats = app.step_frame().unwrap();
    let hint_after_dl: String = state
        .get_voice_call_snapshot()
        .get_untracked()
        .get_status_hint()
        .to_lowercase();
    assert!(hint_after_dl.contains("download"));
    state.end_voice_call();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_game_frame(0.08).unwrap();
    let (mid_close_disp, mid_close_ty): (Display, f32) =
        read_node_display_and_translate_y(&app, surface_nid).expect("surface mid-close");
    assert_eq!(read_parent_display(&app, surface_nid), Some(Display::Flex));
    assert_eq!(mid_close_disp, Display::Flex);
    assert!(mid_close_ty > 0.5);
    let _: FrameStats = app.step_game_frame(0.30).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(read_parent_display(&app, surface_nid), Some(Display::None));
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = app.step_frame().unwrap();
    let settings_dialog: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Dialog
                            && a.get_label() == SHELL_MODAL_SETTINGS_TITLE
                    }) {
                        return Some(NodeId::new(idx as u32, node.get_generation()));
                    }
                }
                None
            },
            None,
        )
        .expect("settings dialog");
    let _: FrameStats = app.step_game_frame(0.06).unwrap();
    let (_, modal_open_ty): (Display, f32) =
        read_node_display_and_translate_y(&app, settings_dialog).expect("modal mid-open");
    assert!(modal_open_ty > 0.5);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.pop_top_overlay();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_game_frame(0.06).unwrap();
    assert_eq!(
        read_node_display_and_translate_y(&app, settings_dialog).map(|(d, _): (Display, f32)| d),
        Some(Display::Flex)
    );
    let _: FrameStats = app.step_game_frame(0.30).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        read_node_display_and_translate_y(&app, settings_dialog).map(|(d, _): (Display, f32)| d),
        Some(Display::None)
    );
    state.switch_center_view(WorkspaceCenterView::Schedules);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(app.has_active_animations());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!app.has_active_animations());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave9_pre_turn_and_three_message_overflow_compaction() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-preturn-compact");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let _: bool = state
        .get_model_form_id()
        .set("wave9-compact-model".to_string());
    let _: bool = state
        .get_model_form_name()
        .set("Wave9 Compact Model".to_string());
    let _: bool = state
        .get_model_form_base_url()
        .set("https://api.example.com/v1".to_string());
    let _: bool = state.get_model_form_api_key().set("sk-wave9".to_string());
    let _: bool = state
        .get_model_form_model_id()
        .set("wave9-compact".to_string());
    let _: bool = state
        .get_model_form_context_window()
        .set("4096".to_string());
    state.save_model_form_and_activate().unwrap();
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_auto_compact_enabled(true)
        .set_auto_compact_threshold_pct(70)
        .set_auto_compact_keep_recent_turns(6);
    state.update_preferences(prefs);
    let huge_body: String = "overflow diagnostics message body token load ".repeat(220);
    let three_msgs: Vec<ChatMessageData> = vec![
        ChatMessageData::new(
            "m1".to_string(),
            ChatRole::User,
            "User".to_string(),
            "12:00".to_string(),
            format!("First huge prompt: {huge_body}"),
        ),
        ChatMessageData::new(
            "m2".to_string(),
            ChatRole::Assistant,
            "Assistant".to_string(),
            "12:01".to_string(),
            format!("First huge reply: {huge_body}"),
        ),
        ChatMessageData::new(
            "m3".to_string(),
            ChatRole::User,
            "User".to_string(),
            "12:02".to_string(),
            format!("Second huge prompt: {huge_body}"),
        ),
    ];
    let _: bool = state.get_chat_messages().set(three_msgs);
    let occ_before: u8 = state.context_occupancy_pct();
    assert!(occ_before >= 95);
    let compacted: bool = state.compact_active_conversation(COMPACT_TRIGGER_AUTO);
    assert!(compacted);
    let msgs_after: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(!msgs_after.is_empty());
    let occ_after: u8 = state.context_occupancy_pct();
    assert!(occ_after < occ_before);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave9_threads_persistence_cold_restart_round_trip_and_stale_running_downgrade() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-threads-persist-ws");
    let fake_home: PathBuf = make_app_temp_dir("wave9-threads-persist-home");
    seed_sample_workspace(&ws);
    let threads_path: PathBuf = fake_home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(THREADS_FILE_NAME);
    let mut t1_reasonings: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = t1_reasonings.insert(
        "msg-2".to_string(),
        "Deep chain-of-thought reasoning block preserved across restart.".to_string(),
    );
    let mut t1_charter: TaskCharter = TaskCharter::default();
    let _: &mut TaskCharter = t1_charter
        .set_goal("Persist full conversation threads atomically".to_string())
        .set_current_focus("Verify cold restart restoration".to_string());
    let mut t1_metrics: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = t1_metrics
        .set_compaction_tokens_saved(1420)
        .set_tool_calls_succeeded(3);
    let t1_call: AgentCallRecord = AgentCallRecord::new(
        "call-wave9-1".to_string(),
        AgentCallCategory::ToolCall,
        TOOL_READ_FILE.to_string(),
        "src/lib.rs".to_string(),
        "12:00".to_string(),
        AgentCallStatus::Succeeded,
    );
    let mut thread_one: AgentConversationThread = AgentConversationThread::new(
        "thread-1".to_string(),
        "Alpha Architecture Thread".to_string(),
        "12:01".to_string(),
        vec![
            ChatMessageData::new(
                "msg-1".to_string(),
                ChatRole::User,
                "User".to_string(),
                "12:00".to_string(),
                "Audit persistence layer".to_string(),
            ),
            ChatMessageData::new(
                "msg-2".to_string(),
                ChatRole::Assistant,
                "Assistant".to_string(),
                "12:01".to_string(),
                "Persistence audit complete.".to_string(),
            ),
        ],
        Vec::new(),
    );
    let _: &mut AgentConversationThread = thread_one
        .set_message_reasonings(t1_reasonings)
        .set_call_records(vec![t1_call])
        .set_task_charter(t1_charter)
        .set_coordination_metrics(t1_metrics)
        .set_last_run_status(ThreadRunStatus::Completed)
        .set_last_run_duration_secs(7);
    let mut thread_two: AgentConversationThread = AgentConversationThread::new(
        "thread-2".to_string(),
        "Beta Interrupted Thread".to_string(),
        "12:05".to_string(),
        vec![ChatMessageData::new(
            "msg-3".to_string(),
            ChatRole::User,
            "User".to_string(),
            "12:05".to_string(),
            "Run background scan".to_string(),
        )],
        Vec::new(),
    );
    let _: &mut AgentConversationThread = thread_two
        .set_last_run_status(ThreadRunStatus::Running)
        .set_last_run_duration_secs(12);
    let bundle: PersistedThreadsBundle = PersistedThreadsBundle::new(
        THREADS_BUNDLE_VERSION,
        "thread-1".to_string(),
        vec![thread_one, thread_two],
    );
    save_threads_bundle(&threads_path, &bundle).expect("save threads bundle");
    assert!(threads_path.is_file());
    ReactiveRuntime::reset();
    let restored: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(fake_home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert_eq!(restored.get_active_thread_id().get_untracked(), "thread-1");
    let threads: Vec<AgentConversationThread> = restored.get_threads().get_untracked();
    assert_eq!(threads.len(), 2);
    let msgs: Vec<ChatMessageData> = restored.get_chat_messages().get_untracked();
    assert_eq!(msgs.len(), 2);
    assert_eq!(msgs[1].get_content(), "Persistence audit complete.");
    let reasonings: BTreeMap<String, String> = restored.get_message_reasonings().get_untracked();
    assert_eq!(
        reasonings.get("msg-2").map(String::as_str),
        Some("Deep chain-of-thought reasoning block preserved across restart.")
    );
    assert_eq!(restored.get_thread_call_records().get_untracked().len(), 1);
    assert_eq!(
        restored.get_task_charter().get_untracked().get_goal(),
        "Persist full conversation threads atomically"
    );
    assert_eq!(
        restored
            .get_coordination_metrics()
            .get_untracked()
            .get_compaction_tokens_saved(),
        1420
    );
    let run_states: BTreeMap<String, ThreadSidebarRuntime> =
        restored.get_thread_run_states().get_untracked();
    assert_eq!(
        run_states
            .get("thread-1")
            .map(ThreadSidebarRuntime::get_status),
        Some(ThreadRunStatus::Completed)
    );
    assert_ne!(
        run_states
            .get("thread-2")
            .map(ThreadSidebarRuntime::get_status),
        Some(ThreadRunStatus::Running)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&fake_home);
}

#[test]
fn wave9_background_continuity_and_foreground_resume_ui_sync() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-bg-resume");
    seed_sample_workspace(&ws);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf: [u8; 4096] = [0_u8; 4096];
            let _: io::Result<usize> = stream.read(&mut buf);
            sleep(Duration::from_millis(90));
            let body: &str = r#"{"choices":[{"message":{"role":"assistant","content":"WAVE9_BG_FOREGROUND_SYNC_OK"},"finish_reason":"stop"}],"usage":{"prompt_tokens":40,"completion_tokens":12}}"#;
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: io::Result<()> = stream.write_all(resp.as_bytes());
            let _: io::Result<()> = stream.flush();
        }
    });
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::Yolo,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let _: bool = state.get_model_form_id().set("wave9-bg-mock".to_string());
    let _: bool = state.get_model_form_name().set("Wave9 BG Mock".to_string());
    let _: bool = state
        .get_model_form_base_url()
        .set(format!("http://{addr}/v1"));
    let _: bool = state
        .get_model_form_api_key()
        .set("sk-wave9-bg".to_string());
    let _: bool = state.get_model_form_model_id().set("mock-bg".to_string());
    state.save_model_form_and_activate().unwrap();
    state.submit_user_input("Verify background execution while unfocused");
    assert!(state.has_active_background_work());
    state.download_voice_model_async("missing-bg-voice-id");
    srv.join().unwrap();
    let mut synced_msg: bool = false;
    for _ in 0..80 {
        let _: bool = state.on_foreground_resume();
        let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
        if msgs
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("WAVE9_BG_FOREGROUND_SYNC_OK"))
        {
            synced_msg = true;
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert!(synced_msg);
    let active_id: String = state.get_active_thread_id().get_untracked();
    assert_eq!(
        state
            .get_thread_run_states()
            .get_untracked()
            .get(&active_id)
            .map(ThreadSidebarRuntime::get_status),
        Some(ThreadRunStatus::Completed)
    );
    assert!(!state.get_voice_studio_notice().get_untracked().is_empty());
    assert!(!state.has_active_background_work());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave9_button_layout_parity_zero_drawer_close_builtin_icons_and_native_workspace_picker() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-ux-parity");
    let ws_alt: PathBuf = make_app_temp_dir("wave9-ux-parity-alt");
    seed_sample_workspace(&ws);
    seed_sample_workspace(&ws_alt);
    let viewports: [(PlatformKind, u32, u32); 4] = [
        (PlatformKind::Android, 360, 800),
        (PlatformKind::IpadOs, 768, 1024),
        (PlatformKind::IpadOs, 1024, 768),
        (PlatformKind::MacOs, 1280, 820),
    ];
    for (platform, vw, vh) in viewports.into_iter() {
        ReactiveRuntime::reset();
        let spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            vw,
            vh,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        state.set_ui_locale(AppLocale::En);
        let _: FrameStats = settle_app_animations(&mut app);
        for view in [
            WorkspaceCenterView::Schedules,
            WorkspaceCenterView::Skills,
            WorkspaceCenterView::Terminal,
        ] {
            state.switch_center_view(view);
            let _: FrameStats = settle_app_animations(&mut app);
            let rep: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                rep.get_error_count(),
                0,
                "Wave 9 view {:?} errors on {}x{}: {:?}",
                view,
                vw,
                vh,
                rep.get_findings()
            );
        }
        for plugin_view in [VIEW_ID_VOICE, VIEW_ID_CORE_PLUGINS] {
            state.select_plugin_view(plugin_view);
            let _: FrameStats = settle_app_animations(&mut app);
            let rep: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                rep.get_error_count(),
                0,
                "Wave 9 plugin view {} errors on {}x{}: {:?}",
                plugin_view,
                vw,
                vh,
                rep.get_findings()
            );
        }
        state.switch_center_view(WorkspaceCenterView::Chat);
        state.push_overlay(OverlayLayer::SettingsModal);
        let _: FrameStats = settle_app_animations(&mut app);
        let settings_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            settings_rep.get_error_count(),
            0,
            "Wave 9 Settings modal errors on {}x{}: {:?}",
            vw,
            vh,
            settings_rep.get_findings()
        );
        let _: bool = state.pop_top_overlay();
        let _: FrameStats = settle_app_animations(&mut app);
        state.open_models_settings();
        let _: FrameStats = settle_app_animations(&mut app);
        let models_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            models_rep.get_error_count(),
            0,
            "Wave 9 Models tab errors on {}x{}: {:?}",
            vw,
            vh,
            models_rep.get_findings()
        );
        let _: bool = state.pop_top_overlay();
        let _: FrameStats = settle_app_animations(&mut app);
        if vw < 1024 {
            state.push_overlay(OverlayLayer::TabletHistoryDrawer);
            let _: FrameStats = settle_app_animations(&mut app);
            let left_drawer: NodeId = find_node_by_a11y_label(&app, SHELL_DRAWER_HISTORY_TITLE)
                .expect("left sidebar drawer");
            assert_eq!(count_close_buttons_in_subtree(&app, left_drawer), 0);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
            ));
            let _: FrameStats = settle_app_animations(&mut app);
            assert!(!state.get_tablet_history_drawer_open().get_untracked());
            state.push_overlay(OverlayLayer::MobileFilesDrawer);
            let _: FrameStats = settle_app_animations(&mut app);
            let right_drawer: NodeId = find_node_by_a11y_label(
                &app,
                t(
                    state.active_locale_untracked(),
                    I18N_KEY_EXPLORER_A11Y_MOBILE_FILES,
                ),
            )
            .expect("right files drawer");
            assert_eq!(count_close_buttons_in_subtree(&app, right_drawer), 0);
            click_at(&mut app, 8.0, 200.0);
            let _: FrameStats = settle_app_animations(&mut app);
            assert!(!state.get_mobile_files_drawer_open().get_untracked());
        } else if vw >= 1280 {
            let files_btn: NodeId = find_node_by_a11y_label(&app, SHELL_BTN_FILES)
                .expect("Explorer Files toggle button");
            let files_center: (f32, f32) = app
                .get_scene()
                .with_read(
                    |tree: &SceneTree| {
                        tree.node_screen_bounds(files_btn).map(|b: Rect| {
                            (
                                b.get_x() + b.get_width() * 0.5,
                                b.get_y() + b.get_height() * 0.5,
                            )
                        })
                    },
                    None,
                )
                .expect("Files toggle bounds");
            click_at(&mut app, files_center.0, files_center.1);
            let _: FrameStats = settle_app_animations(&mut app);
            let picker_invoked: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let picker_flag: Arc<AtomicBool> = Arc::clone(&picker_invoked);
            state.register_android_folder_picker_callback(move || {
                picker_flag.store(true, Ordering::SeqCst);
            });
            let switch_btn: NodeId = find_node_by_a11y_label(
                &app,
                t(
                    state.active_locale_untracked(),
                    I18N_KEY_EXPLORER_A11Y_SWITCH_WS,
                ),
            )
            .expect("Explorer Switch workspace button");
            let switch_center: (f32, f32) = app
                .get_scene()
                .with_read(
                    |tree: &SceneTree| {
                        tree.node_screen_bounds(switch_btn).map(|b: Rect| {
                            (
                                b.get_x() + b.get_width() * 0.5,
                                b.get_y() + b.get_height() * 0.5,
                            )
                        })
                    },
                    None,
                )
                .expect("Switch button bounds");
            click_at(&mut app, switch_center.0, switch_center.1);
            let _: FrameStats = app.step_frame().unwrap();
            assert!(picker_invoked.load(Ordering::SeqCst));
            let picked: Option<String> = state
                .on_android_folder_picked(Some(ws_alt.to_string_lossy().as_ref()))
                .expect("apply picked directory");
            assert!(picked.is_some());
            let canonical_alt: PathBuf =
                fs::canonicalize(&ws_alt).unwrap_or_else(|_: io::Error| ws_alt.clone());
            assert_eq!(
                state.get_workspace_path().get_untracked(),
                canonical_alt.to_string_lossy().as_ref()
            );
        }
    }
    let icon_sources: [&str; 5] = [
        include_str!("../../src/pages/explorer/fn.rs"),
        include_str!("../../src/pages/history/fn.rs"),
        include_str!("../../src/pages/progressive/fn.rs"),
        include_str!("../../src/pages/schedules/fn.rs"),
        include_str!("../../src/pages/shell/fn.rs"),
    ];
    for src in icon_sources.into_iter() {
        assert!(!src.contains("active_vscode_icon_theme"));
        for banned_glyph in ['📁', '📄', '▸', '▾', '✓', '✕'] {
            assert!(!src.contains(banned_glyph));
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_alt);
}

fn collect_strict_ui_consistency_violations(app: &App, context_label: &str) -> Vec<String> {
    let mut violations: Vec<String> = Vec::new();
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    for finding in report.get_findings().iter() {
        if finding.get_severity() == UiAnomalySeverity::Error {
            let detail: String = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let n_desc: String = finding
                        .node_index()
                        .and_then(|i: u32| tree.get_nodes().get(i as usize))
                        .map(|n: &SceneNode| {
                            format!("{:?} a11y={:?}", n.get_kind(), n.a11y_props_ref())
                        })
                        .unwrap_or_default();
                    let r_desc: String = finding
                        .related_node_index()
                        .and_then(|i: u32| tree.get_nodes().get(i as usize))
                        .map(|n: &SceneNode| {
                            format!(
                                "{:?} a11y={:?} bounds={:?}",
                                n.get_kind(),
                                n.a11y_props_ref(),
                                n.get_layout_box().get_bounds()
                            )
                        })
                        .unwrap_or_default();
                    format!("node=({n_desc}) related=({r_desc})")
                },
                String::new(),
            );
            violations.push(format!("[{context_label}] UiAnomaly: {finding:?} {detail}"));
        }
    }
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let Some(bounds) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    continue;
                }
                if let Some(hover) = node.hover_paint() {
                    let base_r: CornerRadius = node.paint_ref().get_radius();
                    let hover_r: CornerRadius = hover.get_radius();
                    let effective_hover_r: CornerRadius = if hover_r.max_radius() <= 0.0 {
                        base_r
                    } else {
                        hover_r
                    };
                    if base_r != effective_hover_r {
                        let a11y: &str = node
                            .a11y_props_ref()
                            .map(|a: &A11yProps| a.get_label().as_str())
                            .unwrap_or("");
                        violations.push(format!(
                            "[{context_label}] HoverRadiusMismatch node #{idx} ({a11y}): base={base_r:?} hover={hover_r:?}"
                        ));
                    }
                }
                let layout: LayoutStyle = node.style_ref().get_layout();
                if layout.get_flex_direction() == FlexDirection::Row {
                    let mut btn_children: Vec<(usize, String, Rect)> = Vec::new();
                    for child_id in tree.children_iter(nid) {
                        let Some(cnode) = tree.get_node(child_id) else {
                            continue;
                        };
                        if !cnode.get_alive() {
                            continue;
                        }
                        let is_btn: bool = cnode
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Button);
                        if !is_btn {
                            continue;
                        }
                        if let Some(cb) = tree.node_screen_bounds(child_id)
                            && cb.get_width() > 0.0
                            && cb.get_height() > 0.0
                        {
                            let clabel: String = cnode
                                .a11y_props_ref()
                                .map(|a: &A11yProps| a.get_label().clone())
                                .unwrap_or_default();
                            btn_children.push((child_id.get_index() as usize, clabel, cb));
                        }
                    }
                    if btn_children.len() >= 2 {
                        let pad: Edges = layout.get_padding();
                        let inner_w: f32 =
                            (bounds.get_width() - pad.get_left() - pad.get_right()).max(0.0);
                        let gap: f32 = layout.get_column_gap().max(0.0);
                        let sum_w: f32 = btn_children
                            .iter()
                            .map(|(_, _, r): &(usize, String, Rect)| r.get_width())
                            .sum::<f32>()
                            + gap * ((btn_children.len().saturating_sub(1)) as f32);
                        let mut distinct_rows: bool = false;
                        let first_y: f32 = btn_children[0].2.get_y();
                        for (cidx, clabel, cb) in btn_children.iter().skip(1) {
                            if (cb.get_y() - first_y).abs() > 1.0 {
                                distinct_rows = true;
                            } else if (cb.get_height() - btn_children[0].2.get_height()).abs() > 0.5
                            {
                                violations.push(format!(
                                    "[{context_label}] SiblingButtonHeightMismatch row #{idx}: #{} ({:?} h={:.1}) vs #{} ({:?} h={:.1})",
                                    btn_children[0].0,
                                    btn_children[0].1,
                                    btn_children[0].2.get_height(),
                                    cidx,
                                    clabel,
                                    cb.get_height()
                                ));
                            }
                        }
                        if distinct_rows && sum_w <= inner_w - 1.0 {
                            violations.push(format!(
                                "[{context_label}] UnnecessaryButtonWrap row #{idx}: sum_w={sum_w:.1} <= inner_w={inner_w:.1} buttons={btn_children:?}"
                            ));
                        }
                    }
                }
            }
        },
        (),
    );
    violations
}

#[test]
fn wave9_all_viewports_all_screens_light_dark_ui_consistency_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-full-matrix-audit");
    seed_sample_workspace(&ws);
    let viewports: [(PlatformKind, u32, u32, SafeAreaInsets); 8] = [
        (PlatformKind::Android, 320, 640, SafeAreaInsets::default()),
        (PlatformKind::Android, 360, 800, SafeAreaInsets::default()),
        (
            PlatformKind::Ios,
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        ),
        (
            PlatformKind::Android,
            412,
            915,
            SafeAreaInsets::new(28.0, 0.0, 24.0, 0.0),
        ),
        (
            PlatformKind::IpadOs,
            768,
            1024,
            SafeAreaInsets::new(24.0, 0.0, 20.0, 0.0),
        ),
        (
            PlatformKind::IpadOs,
            1024,
            768,
            SafeAreaInsets::new(20.0, 0.0, 16.0, 0.0),
        ),
        (PlatformKind::MacOs, 1280, 800, SafeAreaInsets::default()),
        (PlatformKind::MacOs, 1920, 1080, SafeAreaInsets::default()),
    ];
    let mut all_violations: Vec<String> = Vec::new();
    for (platform, vw, vh, safe_area) in viewports.into_iter() {
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            vw,
            vh,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_safe_area(safe_area);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        let _: ScheduledAgentTask = state
            .add_scheduled_task("Audit Check", "/status", 300)
            .expect("seed schedule");
        let _: A2aPeerProfile = state
            .add_or_update_a2a_peer("audit-peer", "http://127.0.0.1:9499", "")
            .expect("seed a2a peer");
        let _: FrameStats = settle_app_animations(&mut app);
        for theme_pass in ["light", "dark"] {
            if theme_pass == "dark" {
                state.toggle_theme_mode();
                let _: FrameStats = settle_app_animations(&mut app);
            }
            let tag: String = format!("{vw}x{vh}-{theme_pass}");
            state.switch_center_view(WorkspaceCenterView::Chat);
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_strict_ui_consistency_violations(
                &app,
                &format!("{tag}-chat-welcome"),
            ));
            let mut rich_reasonings: BTreeMap<String, String> = BTreeMap::new();
            let _: Option<String> = rich_reasonings.insert(
                "audit-a1".to_string(),
                "Checking workspace layout parity and token contrast.".to_string(),
            );
            let _: bool = state.get_message_reasonings().set(rich_reasonings);
            let _: bool = state.get_chat_messages().set(vec![
                ChatMessageData::new(
                    "audit-u1".to_string(),
                    ChatRole::User,
                    "User".to_string(),
                    "12:00".to_string(),
                    "Audit the workspace layout.".to_string(),
                ),
                ChatMessageData::new(
                    "audit-a1".to_string(),
                    ChatRole::Assistant,
                    "Assistant".to_string(),
                    "12:01".to_string(),
                    "Here is a sample:\n```rust\nfn ok() -> bool { true }\n```\nDone.".to_string(),
                ),
            ]);
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_strict_ui_consistency_violations(
                &app,
                &format!("{tag}-chat-active"),
            ));
            for view in [
                WorkspaceCenterView::Schedules,
                WorkspaceCenterView::Skills,
                WorkspaceCenterView::Terminal,
            ] {
                state.switch_center_view(view);
                let _: FrameStats = settle_app_animations(&mut app);
                all_violations.extend(collect_strict_ui_consistency_violations(
                    &app,
                    &format!("{tag}-view-{view:?}"),
                ));
            }
            for pview in [
                VIEW_ID_ANALYTICS,
                VIEW_ID_VOICE,
                VIEW_ID_DEEPSEARCH,
                VIEW_ID_MEMORY,
                VIEW_ID_REPLAY,
                VIEW_ID_CORE_PLUGINS,
            ] {
                state.select_plugin_view(pview);
                let _: FrameStats = settle_app_animations(&mut app);
                all_violations.extend(collect_strict_ui_consistency_violations(
                    &app,
                    &format!("{tag}-plugin-{pview}"),
                ));
            }
            state.switch_center_view(WorkspaceCenterView::Chat);
            let _: FrameStats = settle_app_animations(&mut app);
            state.push_overlay(OverlayLayer::SettingsModal);
            let _: FrameStats = settle_app_animations(&mut app);
            let set_loc: AppLocale = state.active_locale_untracked();
            for tab_lbl in [
                t(set_loc, I18N_KEY_SET_TAB_THEME),
                t(set_loc, I18N_KEY_SET_TAB_CONTEXT),
                t(set_loc, I18N_KEY_SET_TAB_PEER),
            ] {
                if let Some((_, tx, ty)) = find_visible_text_node_and_center(&app, tab_lbl) {
                    click_at(&mut app, tx, ty);
                    let _: FrameStats = settle_app_animations(&mut app);
                }
                all_violations.extend(collect_strict_ui_consistency_violations(
                    &app,
                    &format!("{tag}-settings-{tab_lbl}"),
                ));
            }
            let _: bool = state.pop_top_overlay();
            let _: FrameStats = settle_app_animations(&mut app);
            state.open_models_settings();
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_strict_ui_consistency_violations(
                &app,
                &format!("{tag}-models-modal"),
            ));
            let _: bool = state.pop_top_overlay();
            let _: FrameStats = settle_app_animations(&mut app);
            state.push_overlay(OverlayLayer::CommandPalette);
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_strict_ui_consistency_violations(
                &app,
                &format!("{tag}-command-palette"),
            ));
            let _: bool = state.pop_top_overlay();
            let _: FrameStats = settle_app_animations(&mut app);
            state.start_voice_call();
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_strict_ui_consistency_violations(
                &app,
                &format!("{tag}-voice-call"),
            ));
            state.end_voice_call();
            let _: FrameStats = settle_app_animations(&mut app);
            if vw < 1024 {
                state.push_overlay(OverlayLayer::TabletHistoryDrawer);
                let _: FrameStats = settle_app_animations(&mut app);
                all_violations.extend(collect_strict_ui_consistency_violations(
                    &app,
                    &format!("{tag}-left-drawer"),
                ));
                let _: bool = state.pop_top_overlay();
                let _: FrameStats = settle_app_animations(&mut app);
                state.push_overlay(OverlayLayer::MobileFilesDrawer);
                let _: FrameStats = settle_app_animations(&mut app);
                all_violations.extend(collect_strict_ui_consistency_violations(
                    &app,
                    &format!("{tag}-right-drawer"),
                ));
                let _: bool = state.pop_top_overlay();
                let _: FrameStats = settle_app_animations(&mut app);
            }
        }
    }
    assert!(
        all_violations.is_empty(),
        "Wave 9 8-viewport x all-screens x light/dark UI consistency audit found {} violation(s):\n{}",
        all_violations.len(),
        all_violations.join("\n")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn wave9_node_visible_in_tree(tree: &SceneTree, node_id: NodeId) -> bool {
    let mut current: Option<NodeId> = Some(node_id);
    while let Some(nid) = current {
        let node: &SceneNode = match tree.get_node(nid) {
            Some(node) => node,
            None => return false,
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        current = node.parent_id();
    }
    true
}

fn wave9_find_visible_a11y_node(app: &App, label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive()
                    || !node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !wave9_node_visible_in_tree(tree, nid) {
                    continue;
                }
                if let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn wave9_node_bounds(app: &App, node_id: NodeId) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            if !wave9_node_visible_in_tree(tree, node_id) {
                return None;
            }
            tree.node_screen_bounds(node_id)
        },
        None,
    )
}

fn wave9_click_or_tap_node(app: &mut App, label: &str, touch: bool) -> NodeId {
    let node_id: NodeId = wave9_find_visible_a11y_node(app, label)
        .unwrap_or_else(|| panic!("[wave9-interaction] missing visible control `{label}`"));
    let bounds: Rect = wave9_node_bounds(app, node_id)
        .unwrap_or_else(|| panic!("[wave9-interaction] missing bounds for `{label}`"));
    let x: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let y: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = if touch {
        PointerEvent::touch(1, x, y)
    } else {
        PointerEvent::mouse(x, y)
    };
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(app);
    node_id
}

fn wave9_press_key(app: &mut App, code: KeyCode, modifiers: Modifiers) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(code, modifiers, false),
    ));
    let _: FrameStats = settle_app_animations(app);
}

fn wave9_resize(app: &mut App, width: u32, height: u32, safe: SafeAreaInsets) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
    app.dispatch_window_event(WindowEvent::Resized(wid, width, height, 1.0));
    let stats: FrameStats = settle_app_animations(app);
    assert_ne!(
        stats.get_frame_hash(),
        0,
        "[wave9-interaction] blank resized frame"
    );
    let viewport: Size = app.get_context().get_viewport_size().get_untracked();
    assert_eq!(
        (viewport.get_width(), viewport.get_height()),
        (width as f32, height as f32),
        "[wave9-interaction] resize event did not update reactive viewport"
    );
}

fn wave9_find_visible_dialog_node(app: &App, title: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Dialog && a.get_label() == title
                });
                if !matched {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !wave9_node_visible_in_tree(tree, nid) {
                    continue;
                }
                if let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn wave9_assert_modal_bounds(app: &App, label: &str, title: &str, safe: SafeAreaInsets) {
    let dialog: NodeId = wave9_find_visible_dialog_node(app, title)
        .unwrap_or_else(|| panic!("[wave9-interaction] {label}: missing dialog `{title}`"));
    let bounds: Rect = wave9_node_bounds(app, dialog)
        .unwrap_or_else(|| panic!("[wave9-interaction] {label}: missing dialog bounds"));
    let vp_w: f32 = app.get_window_state().get_logical_width();
    let pad_edge: f32 = if vp_w < SHELL_MOBILE_SHEET_BREAKPOINT_PX {
        SPACE_XS
    } else {
        SPACE_MD
    };
    assert!(
        bounds.get_x() >= safe.get_left().max(0.0) + pad_edge - 0.5
            && bounds.get_y() >= safe.get_top().max(0.0) + pad_edge - 0.5
            && bounds.get_x() + bounds.get_width()
                <= vp_w - safe.get_right().max(0.0) - pad_edge + 0.5
            && bounds.get_y() + bounds.get_height()
                <= app.get_window_state().get_logical_height()
                    - safe.get_bottom().max(0.0)
                    - pad_edge
                    + 0.5,
        "[wave9-interaction] {label}: dialog {bounds:?} escapes safe-area padded viewport {safe:?}"
    );
}

fn wave9_assert_audit(app: &App, label: &str) {
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "[wave9-interaction] {label}: {:?}",
        report.get_findings()
    );
}

fn wave9_frame_pixel(app: &App, x: u32, y: u32) -> [u8; 4] {
    let fb: &Framebuffer = app
        .get_renderer()
        .framebuffer()
        .expect("[wave9-interaction] software framebuffer");
    let color: Color = fb
        .get_pixel(x, y)
        .expect("[wave9-interaction] framebuffer probe inside bounds");
    [
        color.get_red(),
        color.get_green(),
        color.get_blue(),
        color.get_alpha(),
    ]
}

fn wave9_scroll_to_node(app: &mut App, node_id: NodeId) {
    let scroll_ancestors: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<NodeId> {
            let mut out: Vec<NodeId> = Vec::new();
            let mut current: Option<NodeId> = Some(node_id);
            while let Some(nid) = current {
                let Some(node) = tree.get_node(nid) else {
                    break;
                };
                if matches!(node.get_kind(), NodeKind::ScrollView) {
                    out.push(nid);
                }
                current = node.parent_id();
            }
            out.reverse();
            out
        },
        Vec::new(),
    );
    assert!(
        !scroll_ancestors.is_empty(),
        "[wave9-interaction] node has no scrollable ancestor"
    );
    let wid: WindowId = app.get_window_state().get_id();
    for scroll_id in scroll_ancestors.into_iter() {
        let bounds: Rect =
            wave9_node_bounds(app, scroll_id).expect("[wave9-interaction] scroll bounds");
        let x: f32 = bounds.get_x() + bounds.get_width() * 0.5;
        let y: f32 = bounds.get_y() + bounds.get_height() * 0.5;
        let target: Rect =
            wave9_node_bounds(app, node_id).expect("[wave9-interaction] scroll target bounds");
        let delta_y: f32 = target.get_y() + target.get_height() * 0.5 - y;
        if delta_y.abs() > 4.0 {
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, delta_y)));
            let _: FrameStats = settle_app_animations(app);
        }
        let target_after_y: Rect =
            wave9_node_bounds(app, node_id).expect("[wave9-interaction] scroll target bounds");
        let delta_x: f32 = target_after_y.get_x() + target_after_y.get_width() * 0.5 - x;
        if delta_x.abs() > 4.0 {
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(delta_x, 0.0)));
            let _: FrameStats = settle_app_animations(app);
        }
    }
}

fn wave9_open_settings_via_history(app: &mut App, state: &AgentClientState, touch: bool) {
    let loc: AppLocale = state.active_locale_untracked();
    let history_label: &str = t(loc, I18N_KEY_SHELL_BTN_HISTORY);
    let settings_label: &str = t(loc, I18N_KEY_NAV_SETTINGS);
    wave9_click_or_tap_node(app, history_label, touch);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    let settings_button: NodeId = wave9_find_visible_a11y_node(app, settings_label)
        .expect("[wave9-interaction] settings history action");
    let settings_bounds: Rect =
        wave9_node_bounds(app, settings_button).expect("[wave9-interaction] settings bounds");
    assert!(settings_bounds.get_y() >= 0.0);
    assert!(
        settings_bounds.get_y() + settings_bounds.get_height()
            <= app.get_window_state().get_logical_height() + 1.0
    );
    wave9_click_or_tap_node(app, settings_label, touch);
    assert!(state.get_settings_modal_open().get_untracked());
}

#[test]
fn wave9_navigation_settings_models_real_interaction_smoke() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-real-interaction");
    seed_sample_workspace(&ws);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        320,
        640,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let mobile_safe: SafeAreaInsets = SafeAreaInsets::new(24.0, 0.0, 16.0, 0.0);
    spec.set_safe_area(mobile_safe);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let light_pixel: [u8; 4] = wave9_frame_pixel(&app, 4, 320);
    wave9_click_or_tap_node(&mut app, SHELL_BTN_MORE_ACTIONS, true);
    wave9_click_or_tap_node(&mut app, SHELL_BTN_THEME, true);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let dark_pixel: [u8; 4] = wave9_frame_pixel(&app, 4, 320);
    assert_ne!(
        light_pixel, dark_pixel,
        "[wave9-interaction] theme tap did not repaint"
    );
    wave9_assert_audit(&app, "mobile-320x640-dark-theme-tap");
    wave9_click_or_tap_node(&mut app, SHELL_BTN_HISTORY, true);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    assert!(wave9_find_visible_a11y_node(&app, "Scheduled Tasks").is_none());
    let plugins_nav_label: &str = t(AppLocale::En, I18N_KEY_NAV_PLUGINS);
    wave9_click_or_tap_node(&mut app, plugins_nav_label, true);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_PLUGINS
    );
    assert!(!state.get_tablet_history_drawer_open().get_untracked());
    wave9_assert_audit(&app, "mobile-history-tap-navigation");
    wave9_open_settings_via_history(&mut app, &state, true);
    wave9_assert_modal_bounds(
        &app,
        "mobile-settings",
        SHELL_MODAL_SETTINGS_TITLE,
        mobile_safe,
    );
    let light_mode_button: NodeId = wave9_find_visible_a11y_node(&app, SET_MODE_LIGHT_A11Y)
        .expect("[wave9-interaction] light mode button");
    wave9_scroll_to_node(&mut app, light_mode_button);
    wave9_click_or_tap_node(&mut app, SET_MODE_LIGHT_A11Y, true);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    let _: NodeId =
        wave9_find_visible_a11y_node(&app, t(AppLocale::En, I18N_KEY_SETTINGS_TAB_AGENT))
            .expect("[wave9-interaction] agent settings tab");
    wave9_click_or_tap_node(
        &mut app,
        t(AppLocale::En, I18N_KEY_SETTINGS_TAB_AGENT),
        true,
    );
    assert!(scene_visible_text_contains(&app, SET_FIELD_PERSONA_LABEL));
    let threshold_input: NodeId =
        wave9_find_visible_a11y_node(&app, SET_FIELD_COMPACT_THRESHOLD_PLACEHOLDER)
            .expect("[wave9-interaction] compact threshold numeric input");
    wave9_scroll_to_node(&mut app, threshold_input);
    let thresh_bounds: Rect =
        wave9_node_bounds(&app, threshold_input).expect("[wave9-interaction] threshold bounds");
    let tx: f32 = thresh_bounds.get_x() + thresh_bounds.get_width() * 0.5;
    let ty: f32 = thresh_bounds.get_y() + thresh_bounds.get_height() * 0.5;
    let wid_mob: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid_mob,
        PointerEvent::mouse(tx, ty),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid_mob, PointerEvent::mouse(tx, ty)));
    let _: FrameStats = app.step_frame().unwrap();
    wave9_press_key(
        &mut app,
        KeyCode::Character('a'),
        Modifiers::new(false, true, false, false),
    );
    app.dispatch_window_event(WindowEvent::TextInput(wid_mob, "50".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_auto_compact_threshold_pct(),
        50
    );
    let tablet_safe: SafeAreaInsets = SafeAreaInsets::new(20.0, 0.0, 16.0, 0.0);
    wave9_resize(&mut app, 1023, 768, tablet_safe);
    assert!(state.get_settings_modal_open().get_untracked());
    wave9_assert_modal_bounds(
        &app,
        "tablet-1023-resized-settings",
        SHELL_MODAL_SETTINGS_TITLE,
        tablet_safe,
    );
    wave9_assert_audit(&app, "tablet-1023-resized-settings-context");
    wave9_press_key(&mut app, KeyCode::Escape, Modifiers::default());
    assert!(!state.get_settings_modal_open().get_untracked());
    wave9_resize(&mut app, 1024, 768, tablet_safe);
    assert_eq!(
        AgentClientState::classify_viewport(1024.0),
        WorkspaceViewportMode::Desktop
    );
    wave9_click_or_tap_node(&mut app, SHELL_BTN_HISTORY, false);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    wave9_press_key(&mut app, KeyCode::Escape, Modifiers::default());
    wave9_resize(&mut app, 1279, 768, tablet_safe);
    wave9_click_or_tap_node(&mut app, SHELL_BTN_HISTORY, false);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    wave9_press_key(&mut app, KeyCode::Escape, Modifiers::default());
    wave9_resize(&mut app, 1280, 820, SafeAreaInsets::default());
    let left_before: bool = state.get_left_pane_open().get_untracked();
    wave9_click_or_tap_node(&mut app, SHELL_BTN_HISTORY, false);
    assert_eq!(state.get_left_pane_open().get_untracked(), !left_before);
    assert!(!state.get_tablet_history_drawer_open().get_untracked());
    wave9_click_or_tap_node(&mut app, SHELL_BTN_HISTORY, false);
    assert_eq!(state.get_left_pane_open().get_untracked(), left_before);
    let _: bool = state
        .get_model_form_id()
        .set("wave9-smoke-model".to_string());
    let _: bool = state
        .get_model_form_name()
        .set("Wave9 Smoke Model".to_string());
    let _: bool = state
        .get_model_form_base_url()
        .set("https://api.example.com/v1".to_string());
    let _: bool = state
        .get_model_form_api_key()
        .set("sk-wave9-smoke".to_string());
    let _: bool = state
        .get_model_form_model_id()
        .set("wave9-smoke".to_string());
    state.save_model_form_and_activate().unwrap();
    state.open_models_settings();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_settings_modal_open().get_untracked()
            && state.get_settings_active_tab().get_untracked() == 1
    );
    wave9_click_or_tap_node(&mut app, MOD_BTN_ADD, false);
    assert!(state.get_model_form_open().get_untracked());
    assert!(state.get_model_form_base_url().get_untracked().is_empty());
    assert!(state.get_model_form_model_id().get_untracked().is_empty());
    assert!(!scene_visible_text_contains(
        &app,
        WIRE_LABEL_GEMINI_GENERATE
    ));
    assert!(scene_visible_text_contains(&app, MOD_FIELD_CTX_WIN_LABEL));
    wave9_click_or_tap_node(&mut app, MOD_BTN_EDIT, false);
    let name_input: NodeId = wave9_find_visible_a11y_node(&app, MOD_FIELD_NAME_PLACEHOLDER)
        .expect("[wave9-interaction] model name input");
    let name_bounds: Rect =
        wave9_node_bounds(&app, name_input).expect("[wave9-interaction] model name bounds");
    let name_x: f32 = name_bounds.get_x() + name_bounds.get_width() * 0.5;
    let name_y: f32 = name_bounds.get_y() + name_bounds.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(name_x, name_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(name_x, name_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(name_input)
    );
    wave9_press_key(
        &mut app,
        KeyCode::Character('a'),
        Modifiers::new(false, true, false, false),
    );
    app.dispatch_window_event(WindowEvent::TextInput(wid, "Wave9 Renamed".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(state.get_model_form_name().get_untracked(), "Wave9 Renamed");
    wave9_click_or_tap_node(&mut app, MOD_BTN_SAVE, false);
    assert!(
        state
            .get_model_store()
            .get_untracked()
            .get_profiles()
            .iter()
            .any(|p: &ModelProviderProfile| p.get_name() == "Wave9 Renamed")
    );
    wave9_assert_audit(&app, "desktop-models-edit-save");
    wave9_press_key(&mut app, KeyCode::Escape, Modifiers::default());
    assert!(!state.get_settings_modal_open().get_untracked());
    state.open_models_settings();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_settings_modal_open().get_untracked());
    assert!(scene_visible_text_contains(&app, "Wave9 Renamed"));
    let dialog: NodeId = wave9_find_visible_a11y_node(&app, SHELL_MODAL_SETTINGS_TITLE)
        .expect("[wave9-interaction] settings dialog");
    let dialog_bounds: Rect =
        wave9_node_bounds(&app, dialog).expect("[wave9-interaction] settings dialog bounds");
    click_at(&mut app, (dialog_bounds.get_x() - 8.0).max(2.0), 410.0);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !state.get_settings_modal_open().get_untracked(),
        "[wave9-interaction] backdrop click did not dismiss settings"
    );
    wave9_click_or_tap_node(&mut app, HIST_BTN_SETTINGS, false);
    wave9_resize(&mut app, 320, 640, mobile_safe);
    wave9_assert_modal_bounds(
        &app,
        "mobile-resized-settings",
        SHELL_MODAL_SETTINGS_TITLE,
        mobile_safe,
    );
    let _: NodeId = wave9_find_visible_a11y_node(&app, SET_TAB_GENERAL)
        .expect("[wave9-interaction] general settings tab");
    wave9_click_or_tap_node(&mut app, SET_TAB_GENERAL, true);
    let dark_mode_button: NodeId = wave9_find_visible_a11y_node(&app, SET_MODE_DARK_A11Y)
        .expect("[wave9-interaction] dark mode button");
    wave9_scroll_to_node(&mut app, dark_mode_button);
    wave9_click_or_tap_node(&mut app, SET_MODE_DARK_A11Y, true);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    wave9_press_key(&mut app, KeyCode::Escape, Modifiers::default());
    wave9_open_settings_via_history(&mut app, &state, true);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    wave9_click_or_tap_node(&mut app, EXP_BTN_CLOSE_MODAL, true);
    assert!(!state.get_settings_modal_open().get_untracked());
    wave9_assert_audit(&app, "mobile-settings-reopen-dark-close");
    let landscape_safe: SafeAreaInsets = SafeAreaInsets::default();
    wave9_resize(&mut app, 568, 320, landscape_safe);
    wave9_open_settings_via_history(&mut app, &state, true);
    wave9_assert_modal_bounds(
        &app,
        "small-landscape-568x320-settings",
        SHELL_MODAL_SETTINGS_TITLE,
        landscape_safe,
    );
    wave9_assert_audit(&app, "small-landscape-568x320-settings");
    wave9_press_key(&mut app, KeyCode::Escape, Modifiers::default());
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    println!(
        "[wave9-interaction] navigation/settings/models smoke passed: tap, click, keyboard, reopen, theme, 320x640/568x320/1023/1024/1279/1280, safe areas, overlay hit targets"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave9_round10_plugin_ui_voice_replay_and_external_blank_title_cov() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave9-r10-pui-cov");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        960,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let mut manifest_val: Value = from_str(&ExternalDynamicPlugin::generate_sample_manifest(
        SamplePluginKind::Command,
    ))
    .unwrap();
    if let Some(obj) = manifest_val.as_object_mut() {
        let _: Option<Value> = obj.insert("id".to_string(), json!("ext.r10-blank-title"));
        let _: Option<Value> = obj.insert("capabilities".to_string(), json!(["sidebar_view"]));
        let _: Option<Value> = obj.insert("commands".to_string(), json!([]));
        let _: Option<Value> = obj.insert("tools".to_string(), json!([]));
        let _: Option<Value> = obj.insert(
            "views".to_string(),
            json!([{
                "id": "ext.r10-blank-title.view",
                "title": "",
                "icon": "sparkles",
                "slot": "center_view",
                "order": 71,
                "show_in_sidebar": true,
                "default_blocks": []
            }]),
        );
    }
    let custom_json: String = to_string(&manifest_val).unwrap();
    assert!(state.import_plugin_from_json(&custom_json, false).is_ok());
    state.select_plugin_view("ext.r10-blank-title.view");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(scene_visible_text_contains(
        &app,
        t(AppLocale::En, I18N_KEY_WORKBENCH_FALLBACK_TITLE)
    ));
    state.select_plugin_view(VIEW_ID_REPLAY);
    let _: FrameStats = settle_app_animations(&mut app);
    let rec_lbl: &str = t(AppLocale::En, I18N_KEY_WORKBENCH_REPLAY_BTN_RECORD);
    let rec_nid: NodeId = wave9_find_visible_a11y_node(&app, rec_lbl).expect("replay record btn");
    if let Some(b) = wave9_node_bounds(&app, rec_nid)
        && (b.get_y() < 56.0 || b.get_y() + b.get_height() > 900.0)
    {
        wave9_scroll_to_node(&mut app, rec_nid);
    }
    let _: NodeId = wave9_click_or_tap_node(&mut app, rec_lbl, false);
    assert!(scene_visible_text_contains(
        &app,
        t(AppLocale::En, I18N_KEY_EXPLORER_CLOSE)
    ));
    state.select_plugin_view(VIEW_ID_VOICE);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_voice_download_progress().set(String::new());
    let _: bool = state
        .get_voice_downloading_model_id()
        .set(Some(VOICE_MODEL_ID_KOKORO_V1.to_string()));
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state
        .get_voice_downloading_model_id()
        .set(Some(VOICE_RUNTIME_DOWNLOAD_KEY.to_string()));
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_voice_downloading_model_id().set(None);
    let _: bool = state.get_voice_is_recording().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(scene_visible_text_contains(
        &app,
        t(AppLocale::En, I18N_KEY_VOICE_BTN_STOP_MIC)
    ));
    let _: bool = state.get_voice_is_recording().set(false);
    let _: bool = state.get_voice_studio_notice().set(String::new());
    state.update_voice_notice("rt info".to_string(), false);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_voice_studio_notice().set("st info".to_string());
    state.update_voice_notice("rt err".to_string(), true);
    let _: FrameStats = settle_app_animations(&mut app);
    let tr_lbl: &str = t(AppLocale::En, I18N_KEY_VOICE_BTN_TRANSCRIBE);
    let tr_nid: NodeId = wave9_find_visible_a11y_node(&app, tr_lbl).expect("transcribe btn");
    if let Some(b) = wave9_node_bounds(&app, tr_nid)
        && (b.get_y() < 56.0 || b.get_y() + b.get_height() > 900.0)
    {
        wave9_scroll_to_node(&mut app, tr_nid);
    }
    let _: NodeId = wave9_click_or_tap_node(&mut app, tr_lbl, false);
    assert_eq!(
        state.get_voice_studio_notice().get_untracked(),
        t(AppLocale::En, I18N_KEY_VOICE_STT_EMPTY_HINT)
    );
    let dis_lbl: &str = t(AppLocale::En, I18N_KEY_VOICE_A11Y_DISMISS);
    let dis_nid: NodeId = wave9_find_visible_a11y_node(&app, dis_lbl).expect("dismiss notice btn");
    if let Some(b) = wave9_node_bounds(&app, dis_nid)
        && (b.get_y() < 56.0 || b.get_y() + b.get_height() > 900.0)
    {
        wave9_scroll_to_node(&mut app, dis_nid);
    }
    let _: NodeId = wave9_click_or_tap_node(&mut app, dis_lbl, false);
    assert!(state.get_voice_studio_notice().get_untracked().is_empty());
    assert!(!state.get_voice_notice_is_error().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
