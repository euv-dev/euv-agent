use super::*;

fn r8_find_visible_nodes_by_a11y(app: &App, label: &str) -> Vec<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<(NodeId, Rect)> {
            let mut hits: Vec<(NodeId, Rect)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label);
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid)
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                    {
                        hits.push((nid, bounds));
                    }
                }
            }
            hits
        },
        Vec::new(),
    )
}

fn r8_scene_contains_text(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                if matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt.contains(needle)) {
                    return true;
                }
            }
            false
        },
        false,
    )
}

#[test]
fn session_snapshot_rollback_is_atomic_persistent_and_reversible() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("r8-snap-ws");
    let home: PathBuf = make_app_temp_dir("r8-snap-home");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "initial alpha prompt".to_string(),
        Vec::new(),
    );
    let mut dyn_state: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = dyn_state.insert("counter".to_string(), json!(7));
    state.sync_dynamic_app_state("counter-app", "Counter", dyn_state);
    state.submit_user_input("/plan inspect -> build");
    let _: bool = state.get_composer_draft().set("saved draft".to_string());
    state.set_permission_mode(PermissionMode::PlanReadOnly);
    let msg_count_before: usize = state.get_chat_messages().get_untracked().len();
    let snap_v1: SessionSnapshotSummary = state
        .capture_active_session_snapshot("baseline-v1", SessionSnapshotTrigger::Manual)
        .expect("manual snapshot must succeed");
    assert_eq!(snap_v1.get_label(), "baseline-v1");
    assert!(snap_v1.get_has_orchestrator_checkpoint());
    let mut dyn_mut: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = dyn_mut.insert("counter".to_string(), json!(99));
    state.sync_dynamic_app_state("counter-app", "Counter", dyn_mut);
    state.set_permission_mode(PermissionMode::Yolo);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "ephemeral turn to drop".to_string(),
        Vec::new(),
    );
    let _: bool = state.get_composer_streaming().set(true);
    let restored: SessionSnapshotSummary = state
        .rollback_active_session_to_snapshot(snap_v1.get_id().as_str())
        .expect("rollback must succeed");
    assert_eq!(restored.get_id(), snap_v1.get_id());
    assert!(!state.get_composer_streaming().get_untracked());
    assert_eq!(
        state.get_chat_messages().get_untracked().len(),
        msg_count_before
    );
    assert_eq!(state.get_composer_draft().get_untracked(), "saved draft");
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::PlanReadOnly
    );
    let dyn_restored: DynamicAppRuntimeSnapshot = state
        .get_engine()
        .get_dynamic_app_snapshot("counter-app")
        .expect("dynamic app snapshot");
    assert_eq!(dyn_restored.get_state().get("counter"), Some(&json!(7)));
    assert!(state.active_workflow_snapshot().is_some());
    let snaps_after_rb: Vec<SessionSnapshotSummary> = state.list_active_session_snapshots();
    assert!(
        snaps_after_rb
            .iter()
            .any(|s: &SessionSnapshotSummary| s.get_trigger()
                == SessionSnapshotTrigger::AutoBeforeRollback)
    );
    let _: SessionSnapshotSummary = state
        .rollback_active_session_to_snapshot(SNAPSHOT_SELECTOR_LATEST)
        .expect("reversible rollback");
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("ephemeral turn to drop"))
    );
    state.submit_user_input("/clear");
    assert!(state.get_chat_messages().get_untracked().is_empty());
    assert!(
        state
            .list_active_session_snapshots()
            .iter()
            .any(|s: &SessionSnapshotSummary| s.get_trigger()
                == SessionSnapshotTrigger::AutoBeforeClear)
    );
    let saved_count: usize = state.list_active_session_snapshots().len();
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let spec2: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec2, Some(home.clone())).unwrap();
    assert_eq!(state2.list_active_session_snapshots().len(), saved_count);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn multi_command_session_batching_escaping_busy_and_recovery() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("r8-cmds-ws");
    let home: PathBuf = make_app_temp_dir("r8-cmds-home");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.submit_user_input("/theme dark\n/lang ja\n/lang en");
    assert_eq!(state.active_locale_untracked(), AppLocale::En);
    assert!(state.get_user_preferences().get_untracked().is_dark_mode());
    state.submit_user_input("/theme light && /sandbox mode read-only && /sandbox status");
    assert!(state.get_user_preferences().get_untracked().is_light_mode());
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::ReadOnly
    );
    state.submit_user_input("/sandbox check echo_safe");
    state.submit_user_input("/plugins list");
    state.submit_user_input("/skills");
    state.submit_user_input("/update status");
    state.submit_user_input("/plan alpha -> beta");
    state.submit_user_input("/run workflow");
    let wf: WorkflowSnapshot = state
        .active_workflow_snapshot()
        .expect("workflow must remain after run");
    assert_eq!(wf.get_succeeded_nodes(), 2);
    state.submit_user_input("/cancel");
    state.submit_user_input("/statu");
    let has_suggestion: bool = state
        .get_chat_messages()
        .get_untracked()
        .iter()
        .any(|m: &ChatMessageData| m.get_content().contains("/status"));
    assert!(has_suggestion);
    state.submit_user_input("//literal-slash");
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content() == "/literal-slash")
    );
    state.submit_user_input("\\!literal-bang");
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content() == "!literal-bang")
    );
    let _: bool = state.get_composer_streaming().set(true);
    let before_busy: usize = state.get_chat_messages().get_untracked().len();
    state.submit_user_input("/status");
    assert!(state.get_chat_messages().get_untracked().len() > before_busy);
    let _: bool = state.get_composer_streaming().set(false);
    let first_thread: String = state.get_active_thread_id().get_untracked();
    state.submit_user_input("/new");
    let second_thread: String = state.get_active_thread_id().get_untracked();
    assert_ne!(first_thread, second_thread);
    assert!(
        state
            .get_threads()
            .get_untracked()
            .iter()
            .any(|t: &AgentConversationThread| t.get_id().as_str() == first_thread.as_str())
    );
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn single_entry_point_gutter_error_boundary_and_updater_ui() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("r8-ui-ws");
    let home: PathBuf = make_app_temp_dir("r8-ui-home");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_find_visible_nodes_by_a11y(&app, SHELL_BTN_NEW_CHAT).is_empty());
    let has_shell_eb: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.error_boundary_snapshots().iter().any(
                |entry: &(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)| {
                    entry.1 == "workspace-shell"
                },
            )
        },
        false,
    );
    assert!(has_shell_eb);
    let slider_gutter_ok: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes().iter().any(|n: &SceneNode| {
                n.get_alive()
                    && n.a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Slider)
                    && n.style_ref().get_paint().get_cursor() == CursorIcon::ColResize
            })
        },
        false,
    );
    assert!(slider_gutter_ok);
    let _: bool = state.get_left_pane_open().set_if_changed(false);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        r8_find_visible_nodes_by_a11y(&app, SHELL_BTN_NEW_CHAT).len(),
        1
    );
    assert!(r8_find_visible_nodes_by_a11y(&app, SHELL_BTN_UPDATE_PROGRESS_A11Y).is_empty());
    let mut dl_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = dl_snap
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_current_version("0.6.22".to_string())
        .set_latest_version("0.6.23".to_string())
        .set_asset_name("euv-agent-0.6.23-macos-arm64.dmg".to_string())
        .set_downloaded_bytes(50)
        .set_total_bytes(100);
    let _: bool = state.get_release_update_snapshot().set(dl_snap);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        r8_find_visible_nodes_by_a11y(&app, SHELL_BTN_UPDATE_PROGRESS_A11Y).len(),
        1
    );
    assert!(r8_scene_contains_text(&app, "50%"));
    assert!(state.has_active_background_work());
    assert!(state.is_download_frame_pump_due());
    assert!(!state.is_download_frame_pump_due());
    let _: bool = state
        .get_release_update_snapshot()
        .set(ReleaseUpdateSnapshot::default());
    assert!(!state.is_download_frame_pump_due());
    state.select_plugin_view(VIEW_ID_VOICE);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!r8_scene_contains_text(&app, "Test Speech"));
    assert_eq!(
        r8_find_visible_nodes_by_a11y(&app, PUI_VOICE_BTN_SPEAK).len(),
        1
    );
    state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_SEC_UPDATES)
    ));
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_CHECK)
    ));
    state.close_overlay(OverlayLayer::SettingsModal);
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Snapshots);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_CHAT_SNAPSHOTS_TITLE)
    ));
    state.toggle_chat_inspector_tab(ChatInspectorTab::Snapshots);
    let _: FrameStats = settle_app_animations(&mut app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn inline_input_terminal_and_updater_local_http_check() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("r8-term-upd");
    let home: PathBuf = make_app_temp_dir("r8-term-upd-home");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.switch_center_view(WorkspaceCenterView::Terminal);
    let _: FrameStats = settle_app_animations(&mut app);
    let search_hits: Vec<(NodeId, Rect)> =
        r8_find_visible_nodes_by_a11y(&app, TERM_SEARCH_PLACEHOLDER);
    let clear_hits: Vec<(NodeId, Rect)> = r8_find_visible_nodes_by_a11y(&app, TERM_BTN_CLEAR_LOGS);
    if let (Some((_, sr)), Some((_, cr))) = (search_hits.first(), clear_hits.first()) {
        assert!(
            (cr.get_y() - sr.get_y()).abs() <= sr.get_height(),
            "Clear button wrapped below search input: search={sr:?} clear={cr:?}"
        );
    }
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf: [u8; 2048] = [0u8; 2048];
            let _: io::Result<usize> = stream.read(&mut buf);
            let body: String = json!({
                "tag_name": "v99.0.0",
                "name": "v99.0.0",
                "body": "notes",
                "html_url": "https://example.com/r",
                "published_at": "2026-12-18T00:00:00Z",
                "prerelease": false,
                "assets": []
            })
            .to_string();
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: io::Result<()> = stream.write_all(resp.as_bytes());
            let _: io::Result<()> = stream.flush();
        }
    });
    state.set_release_update_api_base_url(format!("http://{addr}"));
    state.start_release_update_check();
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let _: bool = state.poll_release_updater();
        let snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
        if snap.get_phase() == ReleaseUpdatePhase::Available
            || snap.get_phase() == ReleaseUpdatePhase::Failed
        {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    let final_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    assert_eq!(
        final_snap.get_phase(),
        ReleaseUpdatePhase::Available,
        "err={}",
        final_snap.get_error()
    );
    assert_eq!(final_snap.get_latest_version(), "99.0.0");
    let _: bool = srv.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

fn r8_click_first_a11y(app: &mut App, label: &str) {
    let hit_opt: Option<(NodeId, Rect)> =
        r8_find_visible_nodes_by_a11y(app, label).into_iter().next();
    if let Some((_, rect)) = hit_opt {
        let wid: WindowId = app.get_window_state().get_id();
        let ev: PointerEvent = PointerEvent::mouse(
            rect.get_x() + rect.get_width() * 0.5,
            rect.get_y() + rect.get_height() * 0.5,
        );
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
        let _: FrameStats = settle_app_animations(app);
    }
}

#[test]
fn round8_commands_updater_and_snapshot_drawer_full_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("r8-cov-ws");
    let ws2: PathBuf = make_app_temp_dir("r8-cov-ws2");
    let home: PathBuf = make_app_temp_dir("r8-cov-home");
    let dl_dir: PathBuf = make_app_temp_dir("r8-cov-dl");
    seed_sample_workspace(&ws);
    seed_sample_workspace(&ws2);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.should_pump_mobile_frame();
    let _: bool = state.get_camera_active().set(true);
    assert!(state.should_pump_mobile_frame());
    let _: bool = state.get_camera_active().set(false);
    let _: bool = state.get_voice_call_open().set(true);
    assert!(state.should_pump_mobile_frame());
    let _: bool = state.get_voice_call_open().set(false);
    let _: bool = state
        .get_voice_downloading_model_id()
        .set(Some("voice-m".to_string()));
    let _: bool = state.should_pump_mobile_frame();
    let _: bool = state.get_voice_downloading_model_id().set(None);
    for cmd in [
        "/sandbox",
        "/sandbox status",
        "/sandbox mode",
        "/sandbox mode bogus",
        "/sandbox mode read-only",
        "/sandbox mode workspace-write",
        "/sandbox mode restricted",
        "/sandbox mode full-access",
        "/sandbox mode disabled",
        "/sandbox mode workspace-write",
        "/sandbox audit",
        "/sandbox check",
        "/sandbox check echo ok",
        "/sandbox check rm -rf /",
        "/sandbox audit",
        "/sandbox clear",
        "/sandbox unknown_sub",
    ] {
        state.submit_user_input(cmd);
    }
    state.submit_user_input("/snapshots");
    state.submit_user_input("/snapshot list");
    state.submit_user_input("/rollback nonexistent");
    state.submit_user_input("/rollback");
    state.submit_user_input("/snapshot delete");
    state.submit_user_input("/snapshot delete nope");
    state.submit_user_input("/snapshot rm nope");
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "coverage turn".to_string(),
        Vec::new(),
    );
    state.submit_user_input("/snapshot save before-ws");
    state.submit_user_input("/snapshot second-label");
    state.submit_user_input("/snapshot");
    state.submit_user_input("/snapshots");
    state.submit_user_input("/snapshot list");
    state.submit_user_input("/snapshot delete 1");
    state.get_engine().set_workspace_root(ws2.clone());
    assert!(state.rollback_active_session_to_snapshot("latest").is_ok());
    state.submit_user_input("/rollback 1");
    let prev_tid: String = state.get_active_thread_id().get_untracked();
    let _: bool = state.get_active_thread_id().set(String::new());
    assert!(
        state
            .capture_active_session_snapshot("x", SessionSnapshotTrigger::Manual)
            .is_none()
    );
    assert!(state.delete_active_session_snapshot("1").is_err());
    assert!(state.rollback_active_session_to_snapshot("1").is_err());
    state.submit_user_input("/snapshot no-thread");
    let _: bool = state.get_active_thread_id().set(prev_tid);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Snapshots);
    let _: FrameStats = settle_app_animations(&mut app);
    r8_click_first_a11y(&mut app, t(AppLocale::En, I18N_KEY_CHAT_SNAPSHOTS_SAVE));
    r8_click_first_a11y(&mut app, t(AppLocale::En, I18N_KEY_CHAT_SNAPSHOTS_RESTORE));
    r8_click_first_a11y(&mut app, t(AppLocale::En, I18N_KEY_CHAT_SNAPSHOTS_DELETE));
    state.toggle_chat_inspector_tab(ChatInspectorTab::Snapshots);
    let _: FrameStats = settle_app_animations(&mut app);
    state.submit_user_input("/lang");
    state.submit_user_input("/lang auto");
    state.submit_user_input("/lang invalid-locale-xyz");
    state.submit_user_input("/lang en");
    state.execute_parsed_command(AgentCommand::Plugins(None));
    state.execute_parsed_command(AgentCommand::Plugins(Some("list".to_string())));
    state.execute_parsed_command(AgentCommand::Plugins(Some("enable".to_string())));
    state.execute_parsed_command(AgentCommand::Plugins(Some(
        "disable nonexistent-plugin-id".to_string(),
    )));
    state.execute_parsed_command(AgentCommand::Plugins(Some(format!(
        "disable {PLUGIN_ID_BUILTIN_MEMORY}"
    ))));
    state.execute_parsed_command(AgentCommand::Memory(None));
    state.execute_parsed_command(AgentCommand::Memory(Some("list".to_string())));
    state.execute_parsed_command(AgentCommand::Plugins(Some(format!(
        "enable {PLUGIN_ID_BUILTIN_MEMORY}"
    ))));
    state.execute_parsed_command(AgentCommand::Plugins(Some("bogus".to_string())));
    state.execute_parsed_command(AgentCommand::Plan(None));
    state.execute_parsed_command(AgentCommand::Plan(Some("status".to_string())));
    state.execute_parsed_command(AgentCommand::Plan(Some("single-goal".to_string())));
    state.execute_parsed_command(AgentCommand::Snapshot(Some("via-exec".to_string())));
    state.execute_parsed_command(AgentCommand::Snapshots);
    state.execute_parsed_command(AgentCommand::Rollback(Some("latest".to_string())));
    state.execute_parsed_command(AgentCommand::Workspace(None));
    state.execute_parsed_command(AgentCommand::Export(None));
    state.close_overlay(OverlayLayer::ExportModal);
    state.execute_parsed_command(AgentCommand::Retry(None));
    for cmd in [
        "/plan reset",
        "/plan status",
        "/run status",
        "/plan step1; step2",
        "/plan status",
        "/run status",
        "/run pause",
        "/run resume",
        "/cancel n1",
        "/cancel nonexistent-node",
        "/plan cmd:echo ok -> cmd:false",
        "/run workflow",
        "/sandbox mode read-only",
        "/plan cmd:rm -rf /",
        "/run workflow",
        "/sandbox mode workspace-write",
        "/plan reset",
        "/cancel",
        "   ",
        "!",
        "/compact threshold 80",
    ] {
        state.submit_user_input(cmd);
    }
    state.set_permission_mode(PermissionMode::Yolo);
    state.submit_user_input("!echo bang_ok");
    let dead: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let dead_addr: SocketAddr = dead.local_addr().unwrap();
    drop(dead);
    state.set_release_update_api_base_url(format!("http://{dead_addr}"));
    state.set_release_update_download_dir(dl_dir.clone());
    state.set_release_update_auto_install(false);
    for cmd in [
        "/update status",
        "/update bogus",
        "/update wasm",
        "/update installer",
        "/update install",
        "/update cancel",
        "/update restore",
        "/update check",
        "/update cancel",
        "/update",
        "/update cancel",
    ] {
        state.submit_user_input(cmd);
    }
    let mut asset_w: ReleaseAsset = ReleaseAsset::default();
    let _: &mut ReleaseAsset = asset_w.set_name("app.wasm".to_string());
    let mut asset_i: ReleaseAsset = ReleaseAsset::default();
    let _: &mut ReleaseAsset = asset_i.set_name("app.dmg".to_string());
    let mut sel: ReleaseAssetSelection = ReleaseAssetSelection::default();
    let _: &mut ReleaseAssetSelection = sel.set_wasm(Some(asset_w)).set_installer(Some(asset_i));
    let mut rel: ReleaseInfo = ReleaseInfo::default();
    let _: &mut ReleaseInfo = rel.set_html_url("https://example.com/rel".to_string());
    state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut app);
    let phases: [ReleaseUpdatePhase; 10] = [
        ReleaseUpdatePhase::Idle,
        ReleaseUpdatePhase::Checking,
        ReleaseUpdatePhase::UpToDate,
        ReleaseUpdatePhase::Available,
        ReleaseUpdatePhase::Downloading,
        ReleaseUpdatePhase::Verifying,
        ReleaseUpdatePhase::ReadyToInstall,
        ReleaseUpdatePhase::AppliedWasm,
        ReleaseUpdatePhase::Installing,
        ReleaseUpdatePhase::Failed,
    ];
    for phase in phases {
        let mut snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
        let _: &mut ReleaseUpdateSnapshot = snap
            .set_phase(phase)
            .set_current_version("0.6.22".to_string())
            .set_latest_version(if phase == ReleaseUpdatePhase::Idle {
                String::new()
            } else {
                "0.6.23".to_string()
            })
            .set_asset_name("euv-agent.dmg".to_string())
            .set_downloaded_bytes(50)
            .set_total_bytes(if phase == ReleaseUpdatePhase::Downloading {
                0
            } else {
                100
            })
            .set_sha256_verified(phase == ReleaseUpdatePhase::ReadyToInstall)
            .set_wasm_version(if phase == ReleaseUpdatePhase::AppliedWasm {
                2
            } else {
                0
            })
            .set_local_path(
                if phase == ReleaseUpdatePhase::ReadyToInstall
                    || phase == ReleaseUpdatePhase::Installing
                {
                    dl_dir.join("pkg.dmg").to_string_lossy().to_string()
                } else {
                    String::new()
                },
            )
            .set_detail(if phase == ReleaseUpdatePhase::Available {
                "Ready to download".to_string()
            } else {
                String::new()
            })
            .set_error(if phase == ReleaseUpdatePhase::Failed {
                "network error".to_string()
            } else {
                String::new()
            })
            .set_selection(if phase == ReleaseUpdatePhase::Available {
                sel.clone()
            } else {
                ReleaseAssetSelection::default()
            })
            .set_release(if phase == ReleaseUpdatePhase::Available {
                Some(rel.clone())
            } else {
                None
            });
        let _: bool = state.get_release_update_snapshot().set(snap);
        let _: FrameStats = settle_app_animations(&mut app);
        if phase == ReleaseUpdatePhase::Verifying {
            assert!(r8_scene_contains_text(
                &app,
                t(AppLocale::En, I18N_KEY_SHELL_UPD_VERIFYING)
            ));
        }
    }
    let mut dl_prog: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = dl_prog
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_asset_name("euv-agent.dmg".to_string())
        .set_downloaded_bytes(50)
        .set_total_bytes(100);
    let _: bool = state.get_release_update_snapshot().set(dl_prog);
    let _: FrameStats = settle_app_animations(&mut app);
    state.close_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    r8_click_first_a11y(&mut app, SHELL_BTN_UPDATE_PROGRESS_A11Y);
    state.close_overlay(OverlayLayer::SettingsModal);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&ws2);
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&dl_dir);
}

#[test]
fn round9_deferred_prompt_refresh_compact_rollback_notice_status_and_pill() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("r9-app-ws");
    let home: PathBuf = make_app_temp_dir("r9-app-home");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let tid_a: String = state.get_active_thread_id().get_untracked();
    assert!(state.active_prompt_snapshot().is_none());
    state.rescan_progressive_rules();
    let _: u64 = state.flush_active_thread_prompt_epoch(COMPACT_TRIGGER_REFRESH);
    let mut snap_e1: FrozenPromptSnapshot = state.active_prompt_snapshot().unwrap();
    let _: &mut FrozenPromptSnapshot = snap_e1.set_is_pending_freeze(false);
    state.commit_thread_prompt_snapshot(&tid_a, Some(snap_e1), true);
    state.recompute_pending_prompt_refresh_for_all_threads();
    assert_eq!(state.get_active_prompt_epoch().get_untracked(), 1);
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    let skill_dir: PathBuf = ws.join(".agents/skills/r9-hot-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: r9-hot-skill\ndescription: Hot added skill\n---\nHot body",
    )
    .unwrap();
    assert!(state.poll_live_config_hot_reload());
    assert!(
        state
            .get_progressive_state()
            .get_untracked()
            .get_discovered()
            .iter()
            .any(|m: &SkillMetadata| m.get_id() == "r9-hot-skill")
    );
    assert_eq!(
        state.active_prompt_snapshot().unwrap().get_prompt_epoch(),
        1
    );
    assert!(
        !state
            .active_prompt_snapshot()
            .unwrap()
            .get_frozen_skill_ids()
            .contains("r9-hot-skill")
    );
    let pending: PendingPromptRefresh = state.get_active_pending_prompt_refresh().get_untracked();
    assert!(pending.any());
    assert!(pending.get_skills_changed());
    assert!(
        pending
            .get_added_skills()
            .contains(&"r9-hot-skill".to_string())
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_CHAT_PROMPT_REFRESH_PILL)
    ));
    state.submit_user_input("/status");
    let status_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let status_text: &str = status_msgs.last().unwrap().get_content().as_str();
    assert!(status_text.contains("prompt epoch #1"));
    assert!(status_text.contains("pending"));
    let grid: DynamicUiBlock = state.build_status_metric_grid();
    let has_epoch_card: bool = match grid {
        DynamicUiBlock::MetricGrid { items, .. } => items
            .iter()
            .any(|item: &DynamicMetricItem| item.get_label() == METRIC_LABEL_PROMPT_EPOCH),
        _ => false,
    };
    assert!(has_epoch_card);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "first msg".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "second msg".to_string(),
        Vec::new(),
    );
    let mut history: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::User, "first msg".to_string()),
        LlmChatMessage::new(LlmMessageRole::User, "second msg".to_string()),
    ];
    state.append_pending_availability_notice_if_due(&tid_a, &mut history);
    assert!(
        !history[0]
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    assert!(
        history[1]
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .last()
            .unwrap()
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    let mut history_again: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "third msg".to_string(),
    )];
    state.append_pending_availability_notice_if_due(&tid_a, &mut history_again);
    assert!(
        !history_again[0]
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    let tid_b: String = state.create_new_thread();
    assert_eq!(state.get_active_prompt_epoch().get_untracked(), 0);
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    assert_ne!(tid_a, tid_b);
    state.select_thread(&tid_a);
    assert_eq!(state.get_active_prompt_epoch().get_untracked(), 1);
    assert!(
        state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    state.submit_user_input("/compact refresh");
    assert_eq!(state.get_active_prompt_epoch().get_untracked(), 2);
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    assert!(
        state
            .active_prompt_snapshot()
            .unwrap()
            .get_frozen_skill_ids()
            .contains("r9-hot-skill")
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_CHAT_PROMPT_REFRESH_PILL)
    ));
    let rolled: SessionSnapshotSummary = state
        .rollback_active_session_to_snapshot("latest")
        .expect("rollback restores pre-compact epoch");
    assert_eq!(rolled.get_prompt_epoch(), 1);
    assert_eq!(state.get_active_prompt_epoch().get_untracked(), 1);
    assert!(
        state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    let threads_json: String =
        fs::read_to_string(home.join(AGENT_CONFIG_DIR_NAME).join("threads.json"))
            .unwrap_or_default();
    assert!(threads_json.contains("prompt_snapshot"));
    state.submit_user_input("/clear");
    assert!(state.active_prompt_snapshot().is_none());
    assert_eq!(state.get_active_prompt_epoch().get_untracked(), 0);
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    assert!(state.compact_active_conversation(COMPACT_TRIGGER_REFRESH));
    assert_eq!(state.get_active_prompt_epoch().get_untracked(), 1);
    let mut snap_frozen_again: FrozenPromptSnapshot = state.active_prompt_snapshot().unwrap();
    let _: &mut FrozenPromptSnapshot = snap_frozen_again.set_is_pending_freeze(false);
    state.commit_thread_prompt_snapshot(&tid_a, Some(snap_frozen_again), true);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_custom_system_persona("New persona".to_string());
    state.update_preferences(prefs);
    assert!(
        state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .get_persona_changed()
    );
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round9_app_prompt_refresh_background_cancel_pricing_and_edges() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r9-app-edge-ws");
    let home: PathBuf = make_app_temp_dir("r9-app-edge-home");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.commit_thread_prompt_snapshot("", None, false);
    assert!(state.thread_prompt_snapshot("missing-thread-id").is_none());
    let unfrozen_grid: DynamicUiBlock = state.build_status_metric_grid();
    let has_unfrozen: bool = match unfrozen_grid {
        DynamicUiBlock::MetricGrid { items, .. } => items
            .iter()
            .any(|item: &DynamicMetricItem| item.get_label() == METRIC_LABEL_PROMPT_EPOCH),
        _ => false,
    };
    assert!(has_unfrozen);
    state.submit_user_input("/status");
    let tid_a: String = state.get_active_thread_id().get_untracked();
    let _: u64 = state.flush_active_thread_prompt_epoch(COMPACT_TRIGGER_REFRESH);
    let mut snap_e1: FrozenPromptSnapshot = state.active_prompt_snapshot().unwrap();
    let _: &mut FrozenPromptSnapshot = snap_e1.set_is_pending_freeze(false);
    state.commit_thread_prompt_snapshot(&tid_a, Some(snap_e1.clone()), true);
    state.push_chat_turn(ChatRole::User, CHAT_AUTHOR_USER, String::new(), Vec::new());
    let mut empty_hist: Vec<LlmChatMessage> = Vec::new();
    state.append_pending_availability_notice_if_due(&tid_a, &mut empty_hist);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_custom_system_persona("Persona A".to_string());
    state.update_preferences(prefs.clone());
    state.append_pending_availability_notice_if_due(&tid_a, &mut empty_hist);
    let mut fg_empty: Vec<LlmChatMessage> =
        vec![LlmChatMessage::new(LlmMessageRole::User, String::new())];
    state.append_pending_availability_notice_if_due(&tid_a, &mut fg_empty);
    assert!(
        fg_empty[0]
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "bg hello".to_string(),
        Vec::new(),
    );
    let tid_b: String = state.create_new_thread();
    assert_ne!(tid_a, tid_b);
    let _: &mut UserPreferences = prefs.set_custom_system_persona("Persona B".to_string());
    state.update_preferences(prefs.clone());
    let mut bg_nonempty: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "bg hello".to_string(),
    )];
    state.append_pending_availability_notice_if_due(&tid_a, &mut bg_nonempty);
    assert!(
        bg_nonempty[0]
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    state.select_thread(&tid_a);
    state.push_chat_turn(ChatRole::User, CHAT_AUTHOR_USER, String::new(), Vec::new());
    state.select_thread(&tid_b);
    let _: &mut UserPreferences = prefs.set_custom_system_persona("Persona C".to_string());
    state.update_preferences(prefs);
    let mut bg_empty: Vec<LlmChatMessage> =
        vec![LlmChatMessage::new(LlmMessageRole::User, String::new())];
    state.append_pending_availability_notice_if_due(&tid_a, &mut bg_empty);
    assert!(
        bg_empty[0]
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    state.select_thread(&tid_a);
    assert!(state.compact_active_conversation(COMPACT_TRIGGER_AUTO));
    assert!(!state.compact_active_conversation(COMPACT_TRIGGER_AUTO));
    let mut priced: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r9-priced".to_string(),
        "Priced Model".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:1/v1".to_string(),
        "sk-priced".to_string(),
        "priced-m1".to_string(),
    );
    let _: &mut ModelProviderProfile = priced.set_pricing(Some(ModelPricingPerMillion::new(
        2.0,
        0.5,
        2.5,
        8.0,
        "USD".to_string(),
    )));
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    store.upsert_profile(priced, true).unwrap();
    let _: bool = state.get_model_store().set(store);
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let gen_1: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((gen_1, rx));
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::ReasoningDelta("r1".to_string()));
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::ReasoningDelta("r2".to_string()));
    let _: bool = state.poll_pending_llm_turn();
    let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::Delta("d1".to_string()));
    let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::Delta("d2".to_string()));
    let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::PromptEpochRefreshed(
        Box::new(snap_e1.clone()),
    ));
    assert!(state.poll_pending_llm_turn());
    let _: bool = state.poll_pending_llm_turn();
    let mut turn: LlmAgentTurnResult = LlmAgentTurnResult::default();
    let _: &mut LlmAgentTurnResult = turn
        .set_model_id("priced-m1".to_string())
        .set_assistant_markdown("ok reply".to_string())
        .set_prompt_tokens(1_000)
        .set_cache_read_tokens(400)
        .set_completion_tokens(200)
        .set_model_request_count(2)
        .set_retry_count(1)
        .set_prompt_epoch(0);
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::Completed(Box::new(Ok(turn))));
    assert!(state.poll_pending_llm_turn());
    let events: Vec<SessionUsageEvent> = state.analytics_store().events_snapshot();
    assert!(events.iter().any(|ev: &SessionUsageEvent| {
        ev.get_model_id() == "priced-m1" && ev.get_estimated_cost() > 0.0
    }));
    let (tx2, rx2): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let gen_2: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((gen_2, rx2));
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx2.send(LlmStreamEvent::PromptEpochRefreshed(Box::new(snap_e1)));
    state.cancel_active_llm_turn();
    drop(tx2);
    drop(app);
    ReactiveRuntime::reset();
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}
