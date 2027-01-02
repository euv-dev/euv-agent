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

fn r8_scene_count_exact_text(app: &App, needle: &str) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| -> usize {
            let mut count: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                if matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt == needle) {
                    count += 1;
                }
            }
            count
        },
        0,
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
    assert!(r8_find_visible_nodes_by_a11y(&app, "Update download progress").is_empty());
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
    assert!(r8_find_visible_nodes_by_a11y(&app, "Update download progress").is_empty());
    assert!(!r8_scene_contains_text(&app, "50%"));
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
        r8_find_visible_nodes_by_a11y(&app, t(AppLocale::En, I18N_KEY_TERMINAL_A11Y_FILTER_LOGS));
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
            let body: String = json!([{
                "tag_name": "v99.0.0",
                "name": "v99.0.0",
                "body": "notes",
                "html_url": "https://example.com/r",
                "published_at": "2026-12-18T00:00:00Z",
                "prerelease": false,
                "assets": [{
                    "name": "euv-agent-99.0.0-dynamic.wasm",
                    "browser_download_url": "https://example.com/euv-agent-99.0.0-dynamic.wasm",
                    "size": 4096,
                    "content_type": "application/wasm"
                }]
            }])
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
            assert!(r8_find_visible_nodes_by_a11y(&app, "Update download progress").is_empty());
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
    assert!(r8_find_visible_nodes_by_a11y(&app, "Update download progress").is_empty());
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
        !state
            .get_chat_messages()
            .get_untracked()
            .last()
            .unwrap()
            .get_content()
            .contains(PROMPT_AVAILABILITY_NOTICE_OPEN)
    );
    let supps_a: BTreeMap<String, Vec<String>> = state.thread_wire_supplements(&tid_a);
    assert!(
        supps_a
            .values()
            .flatten()
            .any(|s: &String| s.contains(PROMPT_AVAILABILITY_NOTICE_OPEN))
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

#[test]
fn round10_async_compaction_staging_stale_discard_swap_and_retrieval_gate() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-app-ws");
    let home: PathBuf = make_app_temp_dir("r10-app-home");
    seed_sample_workspace(&ws);
    let iso_state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert!(!iso_state.transcript_retrieval_enabled());
    assert_eq!(
        iso_state
            .effective_compaction_window_budget()
            .get_soft_threshold_pct(),
        COMPACT_FALLBACK_THRESHOLD_PCT
    );
    assert!(!iso_state.trigger_background_compaction_if_due());
    assert_eq!(iso_state.poll_background_compaction(), 0);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert!(state.transcript_retrieval_enabled());
    assert_eq!(
        state
            .effective_compaction_window_budget()
            .get_soft_threshold_pct(),
        COMPACT_SOFT_THRESHOLD_PCT
    );
    let tid: String = state.get_active_thread_id().get_untracked();
    state.bump_and_cancel_async_compaction("");
    assert!(!state.stage_background_compaction("", 0, 1, "m1".to_string(), "s".to_string()));
    assert!(!state.stage_background_compaction(&tid, 0, 0, "m1".to_string(), "s".to_string()));
    assert!(!state.stage_background_compaction(&tid, 0, 1, "m1".to_string(), "   ".to_string()));
    assert!(!state.stage_background_compaction(&tid, 99, 1, "m1".to_string(), "s".to_string()));
    for idx in 0..5usize {
        state.push_chat_turn(
            if idx % 2 == 0 {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            CHAT_AUTHOR_USER,
            format!("r10 message body {idx} archive_marker_{idx}"),
            Vec::new(),
        );
    }
    let gen0: u64 = state.thread_session_generation(&tid);
    let last_old_id: String = state.get_chat_messages().get_untracked()[2]
        .get_id()
        .clone();
    assert!(state.stage_background_compaction(
        &tid,
        gen0,
        3,
        last_old_id.clone(),
        "stale summary".to_string(),
    ));
    state.bump_and_cancel_async_compaction(&tid);
    assert!(!state.apply_staged_compaction_for_active_thread());
    let gen1: u64 = state.thread_session_generation(&tid);
    assert!(state.stage_background_compaction(
        &tid,
        gen1,
        3,
        "wrong-id".to_string(),
        "mismatch".to_string(),
    ));
    assert!(!state.apply_staged_compaction_for_active_thread());
    assert!(state.stage_background_compaction(
        &tid,
        gen1,
        3,
        last_old_id,
        "valid async handover".to_string(),
    ));
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "newest turn kept verbatim".to_string(),
        Vec::new(),
    );
    let prev_epoch: u64 = state.get_active_prompt_epoch().get_untracked();
    assert!(state.maybe_auto_compact_context());
    assert_eq!(
        state.get_active_prompt_epoch().get_untracked(),
        prev_epoch + 1
    );
    let after: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(after.len(), 4);
    assert!(after[0].get_content().contains("[Async Context Compacted]"));
    assert!(after[0].get_content().contains("valid async handover"));
    assert!(
        after[0]
            .get_content()
            .contains("Archived transcript segment")
    );
    assert_eq!(after[3].get_content(), "newest turn kept verbatim");
    let data_dir: PathBuf = state.active_persistent_data_dir();
    let bundle: ArchivedTranscriptBundle =
        SessionSnapshotStore::load_transcript_bundle(&data_dir, &tid);
    assert_eq!(bundle.get_segments().len(), 1);
    assert!(
        !SessionSnapshotStore::search_transcript(&bundle, "archive_marker_1", None, 0).is_empty()
    );
    let _: SessionSnapshotSummary = state.rollback_active_session_to_snapshot("latest").unwrap();
    assert_eq!(state.get_chat_messages().get_untracked().len(), 6);
    assert!(!state.trigger_background_compaction_if_due());
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_auto_compact_enabled(false);
    state.update_preferences(prefs.clone());
    assert!(!state.trigger_background_compaction_if_due());
    let _: &mut UserPreferences = prefs
        .set_auto_compact_enabled(true)
        .set_auto_compact_keep_ratio_pct(10);
    state.update_preferences(prefs);
    assert!(!state.trigger_background_compaction_if_due());
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let srv: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf: [u8; 4096] = [0u8; 4096];
            let _: io::Result<usize> = stream.read(&mut buf);
            let body: &str =
                r#"{"choices":[{"message":{"role":"assistant","content":"bg llm summary ok"}}]}"#;
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: io::Result<()> = stream.write_all(resp.as_bytes());
        }
    });
    let mut prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-bg".to_string(),
        "R10 Bg".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{addr}/v1"),
        "sk-bg".to_string(),
        "gpt-5-mini".to_string(),
    );
    let _: Option<Value> = prof
        .get_mut_request_params()
        .insert(PARAM_KEY_MAX_COMPLETION_TOKENS.to_string(), json!(2_000));
    let _: &mut ModelProviderProfile = prof.set_context_window(10_000);
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    store.upsert_profile(prof, true).unwrap();
    let _: bool = state.get_model_store().set(store);
    state.get_last_context_tokens().set(6_800);
    assert!(!state.trigger_background_compaction_if_due());
    state.get_last_context_tokens().set(7_300);
    assert!(state.trigger_background_compaction_if_due());
    assert!(!state.trigger_background_compaction_if_due());
    srv.join().unwrap();
    let mut staged_ok: bool = false;
    for _ in 0..50usize {
        if state.poll_background_compaction() > 0 {
            staged_ok = true;
            break;
        }
        sleep(Duration::from_millis(5));
    }
    assert!(staged_ok);
    assert!(state.apply_staged_compaction_for_active_thread());
    assert!(
        state.get_chat_messages().get_untracked()[0]
            .get_content()
            .contains("bg llm summary ok")
    );
    let (tx_c, rx_c): AsyncCompactionChannel = channel();
    let flag_c: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let (tx_d, rx_d): AsyncCompactionChannel = channel();
    drop(tx_d);
    {
        let mut map: RefMut<'_, BTreeMap<String, InFlightAsyncCompaction>> =
            state.in_flight_async_compactions.borrow_mut();
        let _: Option<InFlightAsyncCompaction> = map.insert(
            "cancelled".to_string(),
            InFlightAsyncCompaction {
                session_generation: 0,
                archived_count: 1,
                archived_last_msg_id: "x".to_string(),
                cancel_flag: flag_c,
                rx: rx_c,
            },
        );
        let _: Option<InFlightAsyncCompaction> = map.insert(
            "dropped".to_string(),
            InFlightAsyncCompaction {
                session_generation: 0,
                archived_count: 1,
                archived_last_msg_id: "x".to_string(),
                cancel_flag: Arc::new(AtomicBool::new(false)),
                rx: rx_d,
            },
        );
    }
    assert_eq!(state.poll_background_compaction(), 0);
    drop(tx_c);
    ReactiveRuntime::reset();
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round10_subagent_pairing_status_settings_and_child_billing() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-pair-ws");
    let home: PathBuf = make_app_temp_dir("r10-pair-home");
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
    let empty_preset: SubAgentModelPairingPreset =
        state.apply_recommended_subagent_pairing_preset();
    assert!(empty_preset.get_coordinator_model_id().is_empty());
    assert!(state.evaluate_subagent_model_pairing().is_none());
    assert!(state.format_subagent_pairing_status_suffix().is_empty());
    let mut coord_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "p-coord".to_string(),
        "Frontier".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:9/v1".to_string(),
        "sk-coord".to_string(),
        "claude-opus-4".to_string(),
    );
    let _: &mut ModelProviderProfile = coord_prof.set_pricing(Some(ModelPricingPerMillion::new(
        15.0,
        1.5,
        18.75,
        75.0,
        "USD".to_string(),
    )));
    let mut worker_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "p-worker".to_string(),
        "FastWorker".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:9/v1".to_string(),
        "sk-worker".to_string(),
        "gpt-5-mini".to_string(),
    );
    let _: &mut ModelProviderProfile = worker_prof.set_pricing(Some(ModelPricingPerMillion::new(
        0.25,
        0.025,
        0.25,
        2.0,
        "USD".to_string(),
    )));
    let mut models: ModelConfigStore = state.get_model_store().get_untracked();
    models.upsert_profile(coord_prof, true).unwrap();
    models.upsert_profile(worker_prof, false).unwrap();
    let _: bool = state.get_model_store().set(models);
    assert!(state.format_subagent_pairing_status_suffix().is_empty());
    let preset: SubAgentModelPairingPreset = state.apply_recommended_subagent_pairing_preset();
    assert_eq!(preset.get_coordinator_model_id().as_str(), "p-coord");
    assert_eq!(preset.get_worker_model_id().as_str(), "p-worker");
    let ok_check: SubAgentPairingCheck = state.evaluate_subagent_model_pairing().unwrap();
    assert!(!ok_check.get_inverted());
    assert!(
        state
            .format_subagent_pairing_status_suffix()
            .contains("pairing 10/90")
    );
    state.set_subagent_model_pairing("p-worker", "p-coord", SubAgentExecutionRegime::Solo);
    let inv_check: SubAgentPairingCheck = state.evaluate_subagent_model_pairing().unwrap();
    assert!(inv_check.get_inverted());
    assert!(!inv_check.get_warning().is_empty());
    assert!(
        state
            .format_subagent_pairing_status_suffix()
            .contains("pairing warning:")
    );
    state.submit_user_input("/status");
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("pairing warning:"))
    );
    state.open_settings_tab(2);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_PAIRING_TITLE)
    ));
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_PAIRING_INVERTED)
    ));
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_PAIRING_APPLY)
    ));
    let report_ui: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report_ui.get_error_count(),
        0,
        "{:?}",
        report_ui.get_findings()
    );
    state.close_overlay(OverlayLayer::SettingsModal);
    state.set_subagent_model_pairing("p-coord", "p-worker", SubAgentExecutionRegime::Delegated);
    assert_eq!(
        state
            .subagent_config_store_snapshot()
            .get_execution_regime(),
        SubAgentExecutionRegime::Delegated
    );
    let active_tid: String = state.get_active_thread_id().get_untracked();
    let mut handover: HandoverReport = HandoverReport::new(
        "task-bill-1".to_string(),
        "billed-worker".to_string(),
        HandoverStatus::Completed,
        "finished".to_string(),
    );
    let _: &mut HandoverReport = handover
        .set_input_tokens(1_000_000)
        .set_cached_tokens(400_000)
        .set_output_tokens(100_000)
        .set_request_count(3)
        .set_retry_count(1)
        .set_duration_ms(420);
    state.push_subagent_handover_billing("p-worker", &handover);
    let sub_prof: SubAgentProfile = SubAgentProfile::new(
        "billed-worker".to_string(),
        "billed-worker".to_string(),
        "Worker".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let req: SubAgentDispatchRequest = SubAgentDispatchRequest::from_profile(
        &sub_prof,
        "Audit".to_string(),
        "coordinator".to_string(),
    );
    let rec: AsyncSubAgentTaskRecord = state.subagent_scheduler().spawn_async(
        req,
        |_: SubAgentDispatchRequest, _: Arc<AtomicBool>| -> Result<String, String> {
            Ok("worker ok".to_string())
        },
    );
    let wait_res: AsyncSubAgentWaitResult = state.subagent_scheduler().wait_tasks(
        &[rec.get_task_id().clone()],
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(3),
    );
    assert!(!wait_res.get_timed_out());
    assert!(state.poll_async_subagents());
    let events: Vec<SessionUsageEvent> = state.analytics_store().events_snapshot();
    let billed_ev: &SessionUsageEvent = events
        .iter()
        .rev()
        .find(|ev: &&SessionUsageEvent| ev.get_source() == UsageEventSource::SubAgent)
        .unwrap();
    assert_eq!(
        billed_ev.try_get_parent_thread_id(),
        Some(active_tid.as_str())
    );
    assert_eq!(billed_ev.get_model_id().as_str(), "gpt-5-mini");
    assert_eq!(billed_ev.get_provider_name().as_str(), "FastWorker");
    assert_eq!(billed_ev.get_prompt_tokens(), 1_000_000);
    assert_eq!(billed_ev.get_cache_read_tokens(), 400_000);
    assert_eq!(billed_ev.get_uncached_prompt_tokens(), 600_000);
    assert_eq!(billed_ev.get_completion_tokens(), 100_000);
    assert_eq!(billed_ev.get_total_tokens(), 1_100_000);
    assert_eq!(billed_ev.get_model_request_count(), 3);
    assert_eq!(billed_ev.get_retry_count(), 1);
    assert!(billed_ev.get_elapsed_ms() >= 420);
    assert!(billed_ev.get_estimated_cost() > 0.0);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round10_android_mobile_starter_cards_compact_and_jump_pill_hidden() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let cases: [(u32, u32, AppLocale, &str); 3] = [
        (390, 844, AppLocale::En, "r10-mob-390-en"),
        (412, 915, AppLocale::En, "r10-mob-412-en"),
        (390, 844, AppLocale::ZhCn, "r10-mob-390-zh"),
    ];
    for (w, h, loc, tag) in cases.into_iter() {
        ReactiveRuntime::reset();
        let ws: PathBuf = make_app_temp_dir(&format!("{tag}-ws"));
        let home: PathBuf = make_app_temp_dir(&format!("{tag}-home"));
        seed_sample_workspace(&ws);
        let spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::Android,
            RenderMode::Software,
            w,
            h,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
        state.set_ui_locale(loc);
        let _: FrameStats = settle_app_animations(&mut app);
        let starter_keys: [&str; 4] = [
            I18N_KEY_CHAT_STARTER_DIFF_TITLE,
            I18N_KEY_CHAT_STARTER_SEARCH_TITLE,
            I18N_KEY_CHAT_STARTER_MEMORY_TITLE,
            I18N_KEY_CHAT_STARTER_PLUGINS_TITLE,
        ];
        for key in starter_keys.into_iter() {
            let label: &str = t(loc, key);
            let card_rect: Option<Rect> = app.get_scene().with_read(
                |tree: &SceneTree| -> Option<Rect> {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        if node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_label() == label)
                        {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            if tree.is_node_structurally_visible(nid) {
                                return Some(node.get_layout_box().get_bounds());
                            }
                        }
                    }
                    None
                },
                None,
            );
            let rect: Rect = card_rect.unwrap_or_else(|| {
                panic!("missing starter card {key} at {w}x{h} ({loc:?})");
            });
            assert!(
                rect.get_width() > 200.0,
                "starter card {key} width too narrow at {w}x{h}: {rect:?}"
            );
            assert!(
                rect.get_height() > 32.0 && rect.get_height() <= 140.0,
                "starter card {key} stretched at {w}x{h}: {rect:?}"
            );
        }
        assert!(
            r8_find_visible_nodes_by_a11y(&app, t(loc, I18N_KEY_CHAT_JUMP_TO_LATEST_A11Y))
                .is_empty(),
            "jump-to-latest pill must stay hidden on empty starter screen at {w}x{h}"
        );
        assert!(
            !r8_scene_contains_text(&app, t(loc, I18N_KEY_CHAT_JUMP_TO_LATEST)),
            "jump-to-latest text must stay hidden on empty starter screen at {w}x{h}"
        );
        let _: io::Result<()> = fs::remove_dir_all(&ws);
        let _: io::Result<()> = fs::remove_dir_all(&home);
    }
}

#[test]
fn round10_android_updater_repo_slug_up_to_date_and_error_surface() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    assert_eq!(AGENT_RELEASE_REPO_SLUG, "euv-dev/euv-agent");
    let ws: PathBuf = make_app_temp_dir("r10-upd-ws");
    let home: PathBuf = make_app_temp_dir("r10-upd-home");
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
    state.open_settings_tab(0);
    let mut selection: ReleaseAssetSelection = ReleaseAssetSelection::default();
    let _: &mut ReleaseAssetSelection = selection
        .set_wasm(Some(ReleaseAsset::new(
            "euv-agent-0.6.24-dynamic.wasm".to_string(),
            "https://example.com/a.wasm".to_string(),
            1024,
            "application/wasm".to_string(),
        )))
        .set_installer(Some(ReleaseAsset::new(
            "euv-agent-0.6.24-android.apk".to_string(),
            "https://example.com/a.apk".to_string(),
            2048,
            "application/vnd.android.package-archive".to_string(),
        )));
    let mut up_to_date: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = up_to_date
        .set_phase(ReleaseUpdatePhase::UpToDate)
        .set_current_version("0.6.24".to_string())
        .set_latest_version("v0.6.24".to_string())
        .set_selection(selection.clone());
    let _: bool = state.get_release_update_snapshot().set(up_to_date);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        r8_scene_count_exact_text(
            &app,
            t(AppLocale::En, I18N_KEY_SETTINGS_UPD_PHASE_UP_TO_DATE)
        ),
        1
    );
    assert_eq!(
        r8_scene_count_exact_text(&app, t(AppLocale::En, I18N_KEY_SETTINGS_UPD_PHASE_IDLE)),
        0
    );
    assert!(r8_scene_contains_text(&app, "v0.6.24"));
    assert!(!r8_scene_contains_text(&app, "vv0.6.24"));
    assert!(!r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_WASM)
    ));
    assert!(!r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_INSTALLER)
    ));
    let mut available: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = available
        .set_phase(ReleaseUpdatePhase::Available)
        .set_current_version("0.6.24".to_string())
        .set_latest_version("0.6.25".to_string())
        .set_selection(selection.clone());
    let _: bool = state.get_release_update_snapshot().set(available);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        r8_scene_count_exact_text(
            &app,
            t(AppLocale::En, I18N_KEY_SETTINGS_UPD_PHASE_AVAILABLE)
        ),
        0
    );
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_WASM)
    ));
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_INSTALLER)
    ));
    let mut checking: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = checking
        .set_phase(ReleaseUpdatePhase::Checking)
        .set_current_version("0.6.24".to_string());
    let _: bool = state.get_release_update_snapshot().set(checking);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(&app, "Checking…"));
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_CANCEL)
    ));
    let mut downloading: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = downloading
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_current_version("0.6.24".to_string())
        .set_downloaded_bytes(420)
        .set_total_bytes(1_000);
    let _: bool = state.get_release_update_snapshot().set(downloading);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(&app, "Downloading 42%"));
    let mut verifying: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = verifying
        .set_phase(ReleaseUpdatePhase::Verifying)
        .set_current_version("0.6.24".to_string());
    let _: bool = state.get_release_update_snapshot().set(verifying);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(&app, "Verifying…"));
    assert_eq!(I18nLabels::format_packed_version_code(6_025), "0.6.25");
    assert_eq!(I18nLabels::format_packed_version_code(1_002_003), "1.2.3");
    assert_eq!(I18nLabels::format_packed_version_code(0), "0.0.0");
    let mut ready: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = ready
        .set_phase(ReleaseUpdatePhase::ReadyToInstall)
        .set_current_version("0.6.24".to_string())
        .set_latest_version("0.6.25".to_string())
        .set_asset_name("euv-agent-0.6.25-android.apk".to_string())
        .set_selection(selection)
        .set_sha256_verified(true)
        .set_detail("Installer cached".to_string())
        .set_local_path("/tmp/cached-euv-agent.apk".to_string());
    let expected_ready_summary: String = format!(
        "{} · {}",
        I18nLabels::localize_updater_detail(AppLocale::En, &ready),
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_SHA256_OK)
    );
    let _: bool = state.get_release_update_snapshot().set(ready.clone());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(&app, &expected_ready_summary));
    state.set_ui_locale(AppLocale::ZhCn);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        &I18nLabels::localize_updater_detail(AppLocale::ZhCn, &ready)
    ));
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        r8_scene_count_exact_text(&app, t(AppLocale::En, I18N_KEY_SETTINGS_UPD_SHA256_OK)),
        0
    );
    assert_eq!(
        r8_scene_count_exact_text(&app, t(AppLocale::En, I18N_KEY_SETTINGS_UPD_PHASE_READY)),
        0
    );
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_INSTALL_NOW)
    ));
    assert!(!r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_INSTALLER)
    ));
    let mut failed: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = failed
        .set_phase(ReleaseUpdatePhase::Failed)
        .set_current_version("0.6.24".to_string())
        .set_error("gateway timeout 504".to_string());
    let _: bool = state.get_release_update_snapshot().set(failed);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(&app, "gateway timeout 504"));
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_RETRY)
    ));
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round10_android_cold_start_deferred_save_reload_and_lifecycle_flush() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-cfg-ws");
    let home: PathBuf = make_app_temp_dir("r10-cfg-home");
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
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "android-primary".to_string(),
        "AndroidPrimary".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:9/v1".to_string(),
        "sk-android-secret-123".to_string(),
        "gpt-5-mini".to_string(),
    );
    state.load_profile_into_form(&prof);
    state.save_model_form_and_activate().unwrap();
    assert!(!state.is_config_persist_dirty());
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_theme_mode("dark".to_string())
        .set_ui_locale(AppLocale::Ja)
        .set_auto_compact_threshold_pct(62);
    state.update_preferences(prefs);
    state.set_subagent_model_pairing(
        "android-primary",
        "android-primary",
        SubAgentExecutionRegime::Delegated,
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "survive android background kill".to_string(),
        Vec::new(),
    );
    state.schedule_persist_threads_store();
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Terminate));
    let cfg_path: PathBuf = home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(CLIENT_CONFIG_FILE_NAME);
    let secrets_path: PathBuf = home.join(AGENT_CONFIG_DIR_NAME).join("secrets.json");
    let cfg_raw: String = fs::read_to_string(&cfg_path).unwrap();
    assert!(cfg_raw.contains("android-primary"));
    assert!(!cfg_raw.contains("sk-android-secret-123"));
    assert!(secrets_path.is_file());
    #[cfg(unix)]
    assert_eq!(
        fs::metadata(&secrets_path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    drop(app);
    ReactiveRuntime::reset();
    let deferred: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::Android,
        PermissionMode::AutoSafe,
    );
    assert!(
        deferred.has_pending_deferred_startup()
            || deferred
                .get_model_store()
                .get_untracked()
                .active_profile()
                .is_some()
    );
    deferred.set_ui_locale(AppLocale::Fr);
    deferred.run_deferred_post_frame1_init();
    let deadline: Instant = Instant::now() + Duration::from_secs(3);
    while deferred.has_pending_deferred_startup() && Instant::now() < deadline {
        let _: bool = deferred.poll_deferred_post_frame1_init();
        sleep(Duration::from_millis(10));
    }
    let _: bool = deferred.poll_deferred_post_frame1_init();
    ReactiveRuntime::reset();
    let reloaded: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::Android,
        PermissionMode::AutoSafe,
    );
    let reloaded_models: ModelConfigStore = reloaded.get_model_store().get_untracked();
    let active: &ModelProviderProfile = reloaded_models.active_profile().unwrap();
    assert_eq!(active.get_id().as_str(), "android-primary");
    assert_eq!(
        reloaded.resolve_runtime_secret(active.get_api_key()),
        "sk-android-secret-123"
    );
    let reloaded_prefs: UserPreferences = reloaded.get_user_preferences().get_untracked();
    assert_eq!(reloaded_prefs.get_ui_locale(), AppLocale::Fr);
    assert_eq!(reloaded_prefs.get_auto_compact_threshold_pct(), 62);
    assert!(reloaded_prefs.is_dark_mode());
    assert_eq!(
        reloaded
            .subagent_config_store_snapshot()
            .get_execution_regime(),
        SubAgentExecutionRegime::Delegated
    );
    assert!(
        reloaded
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("survive android background kill"))
    );
    let empty_dst_src: PathBuf = make_app_temp_dir("r10-copy-src");
    let empty_dst_out: PathBuf = make_app_temp_dir("r10-copy-dst");
    fs::write(empty_dst_src.join("a.json"), b"{\"ok\":true}").unwrap();
    fs::write(empty_dst_src.join("b.json"), b"{\"new\":true}").unwrap();
    fs::write(empty_dst_out.join("a.json"), b"").unwrap();
    fs::write(empty_dst_out.join("b.json"), b"{\"keep\":true}").unwrap();
    let copied: usize =
        AgentConfigStore::copy_dir_non_destructive(&empty_dst_src, &empty_dst_out).unwrap();
    assert_eq!(copied, 1);
    assert_eq!(
        fs::read_to_string(empty_dst_out.join("a.json")).unwrap(),
        "{\"ok\":true}"
    );
    assert_eq!(
        fs::read_to_string(empty_dst_out.join("b.json")).unwrap(),
        "{\"keep\":true}"
    );
    let reloc_home: PathBuf = make_app_temp_dir("r10-cfg-reloc");
    reloaded.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "flush before relocate".to_string(),
        Vec::new(),
    );
    reloaded.schedule_persist_threads_store();
    let _: String = reloaded.relocate_persistent_home(&reloc_home).unwrap();
    assert!(
        reloaded
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("flush before relocate"))
    );
    let corrupt_home: PathBuf = make_app_temp_dir("r10-cfg-corrupt");
    let corrupt_cfg_dir: PathBuf = corrupt_home.join(AGENT_CONFIG_DIR_NAME);
    fs::create_dir_all(&corrupt_cfg_dir).unwrap();
    let corrupt_cfg: PathBuf = corrupt_cfg_dir.join(CLIENT_CONFIG_FILE_NAME);
    fs::write(&corrupt_cfg, b"{not valid json").unwrap();
    ReactiveRuntime::reset();
    let guarded: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        Some(corrupt_home.clone()),
        DevicePlatform::Android,
        PermissionMode::AutoSafe,
    );
    assert!(guarded.is_config_persist_blocked());
    guarded.persist_unified_client_config();
    guarded.flush_persistent_state_for_lifecycle();
    assert_eq!(fs::read_to_string(&corrupt_cfg).unwrap(), "{not valid json");
    ReactiveRuntime::reset();
    for dir in [
        ws,
        home,
        empty_dst_src,
        empty_dst_out,
        reloc_home,
        corrupt_home,
    ]
    .into_iter()
    {
        let _: io::Result<()> = fs::remove_dir_all(&dir);
    }
}

#[test]
fn round10_voice_caption_preserves_error_prefix_and_overrides_transcript() {
    let mut err_snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    let long_tail: String = "x".repeat(420);
    let full_err: String = format!(
        "No macOS microphone input detected. Connect a microphone: {long_tail} valid audio device index"
    );
    let _: &mut VoiceCallSnapshot = err_snap
        .set_state(VoiceCallState::Error)
        .set_ai_transcript("stale ai reply".to_string())
        .set_user_transcript("stale user reply".to_string())
        .set_status_hint(full_err);
    let (err_cap, err_muted): (String, bool) = resolve_live_voice_caption(&err_snap);
    assert!(!err_muted);
    assert!(err_cap.starts_with("No macOS microphone input detected."));
    assert!(err_cap.ends_with('…'));
    assert!(!err_cap.contains("stale ai reply"));
    assert!(!err_cap.contains("valid audio device index"));
    let mut speak_snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    let long_speech: String = format!("prefix {} trailing_phrase", "y".repeat(220));
    let _: &mut VoiceCallSnapshot = speak_snap
        .set_state(VoiceCallState::Speaking)
        .set_ai_transcript(long_speech);
    let (speak_cap, _): (String, bool) = resolve_live_voice_caption(&speak_snap);
    assert!(speak_cap.ends_with("trailing_phrase"));
    assert!(!speak_cap.starts_with("prefix"));
}

fn r8_display_list_fill_for_bounds(app: &App, bounds: Rect) -> Option<Color> {
    let mut found: Option<Color> = None;
    for cmd in app.get_renderer().get_display_list().get_commands().iter() {
        if let DrawCommand::FillRoundedRect { rect, color, .. } = cmd {
            let match_x: bool = (rect.get_x() - bounds.get_x()).abs() <= 1.5;
            let match_y: bool = (rect.get_y() - bounds.get_y()).abs() <= 1.5;
            let match_w: bool = (rect.get_width() - bounds.get_width()).abs() <= 1.5;
            let match_h: bool = (rect.get_height() - bounds.get_height()).abs() <= 1.5;
            if match_x && match_y && match_w && match_h {
                found = Some(*color);
            }
        }
    }
    found
}

#[test]
fn round10_desktop_topbar_hover_bg_disabled_and_charter_threshold_dynamic() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-topbar-ws");
    let home: PathBuf = make_app_temp_dir("r10-topbar-home");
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
    let _: bool = state.get_left_pane_open().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let labels: [&str; 5] = [
        SHELL_BTN_HOME_CHAT,
        SHELL_BTN_HISTORY,
        SHELL_BTN_NEW_CHAT,
        SHELL_BTN_FILES,
        SHELL_BTN_MORE_ACTIONS,
    ];
    let wid: WindowId = app.get_window_state().get_id();
    for (width, height) in [(1280u32, 800u32), (800u32, 600u32)] {
        app.dispatch_window_event(WindowEvent::Resized(wid, width, height, 1.0));
        let _: bool = state.get_left_pane_open().set(false);
        let _: bool = state.get_right_pane_open().set(false);
        while state.pop_top_overlay() {}
        let away_pt: PointerEvent = PointerEvent::mouse(10.0, (height as f32) - 10.0);
        app.dispatch_window_event(WindowEvent::PointerMove(wid, away_pt));
        let _: FrameStats = settle_app_animations(&mut app);
        let hist_hits: Vec<(NodeId, Rect)> = r8_find_visible_nodes_by_a11y(&app, SHELL_BTN_HISTORY);
        assert!(
            !hist_hits.is_empty(),
            "missing history topbar button at {width}x{height}"
        );
        let (hist_nid, hist_bounds): (NodeId, Rect) = hist_hits[0];
        let (hdr_nid, hdr_bounds, hdr_opt_out): (NodeId, Rect, bool) = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| -> Option<(NodeId, Rect, bool)> {
                    let left_grp: NodeId = tree.get_node(hist_nid)?.parent_id()?;
                    let hdr_id: NodeId = tree.get_node(left_grp)?.parent_id()?;
                    let hdr_node: &SceneNode = tree.get_node(hdr_id)?;
                    let b: Rect = tree.node_screen_bounds(hdr_id)?;
                    Some((
                        hdr_id,
                        b,
                        hdr_node
                            .style_ref()
                            .get_paint()
                            .get_disable_auto_interactive_tint(),
                    ))
                },
                None,
            )
            .unwrap();
        assert!(
            hdr_opt_out,
            "desktop topbar header_row {hdr_nid:?} must disable auto interactive tint at {width}x{height}"
        );
        let hdr_fill_idle: Option<Color> = r8_display_list_fill_for_bounds(&app, hdr_bounds);
        assert!(
            hdr_fill_idle.is_some(),
            "desktop topbar header_row must emit background FillRoundedRect at {width}x{height}"
        );
        let left_edge: f32 = r8_find_visible_nodes_by_a11y(&app, SHELL_BTN_HOME_CHAT)
            .first()
            .map(|&(_, b): &(NodeId, Rect)| b.right())
            .unwrap_or_else(|| hist_bounds.right());
        let right_edge: f32 = [SHELL_BTN_NEW_CHAT, SHELL_BTN_FILES, SHELL_BTN_MORE_ACTIONS]
            .iter()
            .filter_map(|lbl: &&str| {
                r8_find_visible_nodes_by_a11y(&app, lbl)
                    .first()
                    .map(|&(_, b): &(NodeId, Rect)| b.get_x())
            })
            .fold(hdr_bounds.right(), f32::min);
        let hdr_mid_x: f32 = (left_edge + right_edge) * 0.5;
        let hdr_mid_y: f32 = hdr_bounds.get_y() + hdr_bounds.get_height() * 0.5;
        let hdr_ev: PointerEvent = PointerEvent::mouse(hdr_mid_x, hdr_mid_y);
        let _: bool = Context::take_toggle_window_maximize_request();
        app.dispatch_window_event(WindowEvent::PointerMove(wid, hdr_ev));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            r8_display_list_fill_for_bounds(&app, hdr_bounds),
            hdr_fill_idle,
            "desktop header_row DisplayList fill changed on empty-space hover at {width}x{height}"
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, hdr_ev));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            r8_display_list_fill_for_bounds(&app, hdr_bounds),
            hdr_fill_idle,
            "desktop header_row DisplayList fill changed on empty-space press at {width}x{height}"
        );
        app.dispatch_window_event(WindowEvent::PointerUp(wid, hdr_ev));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            r8_display_list_fill_for_bounds(&app, hdr_bounds),
            hdr_fill_idle,
            "desktop header_row DisplayList fill changed on empty-space click at {width}x{height}"
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, hdr_ev));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, hdr_ev));
        assert!(
            Context::take_toggle_window_maximize_request(),
            "double-clicking desktop header_row empty space must still request window maximize at {width}x{height}"
        );
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            r8_display_list_fill_for_bounds(&app, hdr_bounds),
            hdr_fill_idle,
            "desktop header_row DisplayList fill changed after double-click at {width}x{height}"
        );
        for label in labels.iter() {
            let _: bool = state.get_left_pane_open().set(false);
            let _: bool = state.get_right_pane_open().set(false);
            while state.pop_top_overlay() {}
            app.dispatch_window_event(WindowEvent::PointerMove(wid, away_pt));
            let _: FrameStats = settle_app_animations(&mut app);
            let hits: Vec<(NodeId, Rect)> = r8_find_visible_nodes_by_a11y(&app, label);
            if hits.is_empty() && *label == SHELL_BTN_HOME_CHAT {
                continue;
            }
            assert!(
                !hits.is_empty(),
                "missing visible topbar button {label} at {width}x{height}"
            );
            let (nid, bounds): (NodeId, Rect) = hits[0];
            let (bg_before, cursor_before, has_hover, disable_tint): (
                Option<Color>,
                CursorIcon,
                bool,
                bool,
            ) = app.get_scene().with_read(
                |tree: &SceneTree| -> (Option<Color>, CursorIcon, bool, bool) {
                    let node: &SceneNode = tree.get_node(nid).unwrap();
                    let paint: &PaintStyle = node.style_ref().paint_ref();
                    (
                        paint.background_color(),
                        paint.get_cursor(),
                        node.hover_paint().is_some(),
                        paint.get_disable_auto_interactive_tint(),
                    )
                },
                (None, CursorIcon::Default, true, false),
            );
            assert!(
                !has_hover,
                "topbar {label} must omit hover_paint on desktop"
            );
            assert!(
                disable_tint,
                "topbar {label} must set disable_auto_interactive_tint on desktop"
            );
            assert_eq!(cursor_before, CursorIcon::Pointer);
            let fill_idle: Option<Color> = r8_display_list_fill_for_bounds(&app, bounds);
            if *label != SHELL_BTN_HOME_CHAT {
                assert!(
                    fill_idle.is_some(),
                    "topbar {label} must emit idle FillRoundedRect at {width}x{height}"
                );
            }
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            let btn_ev: PointerEvent = PointerEvent::mouse(cx, cy);
            app.dispatch_window_event(WindowEvent::PointerMove(wid, btn_ev));
            let _: FrameStats = app.step_frame().unwrap();
            let bg_hover: Option<Color> = app.get_scene().with_read(
                |tree: &SceneTree| -> Option<Color> {
                    tree.get_node(nid)
                        .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
                },
                None,
            );
            assert_eq!(
                bg_hover, bg_before,
                "topbar {label} style background changed on hover at {width}x{height}"
            );
            assert_eq!(
                r8_display_list_fill_for_bounds(&app, bounds),
                fill_idle,
                "topbar {label} DisplayList fill changed on hover at {width}x{height}"
            );
            assert_eq!(
                r8_display_list_fill_for_bounds(&app, hdr_bounds),
                hdr_fill_idle,
                "header_row DisplayList fill changed while hovering {label} at {width}x{height}"
            );
            app.dispatch_window_event(WindowEvent::PointerDown(wid, btn_ev));
            let _: FrameStats = app.step_frame().unwrap();
            let bg_press: Option<Color> = app.get_scene().with_read(
                |tree: &SceneTree| -> Option<Color> {
                    tree.get_node(nid)
                        .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
                },
                None,
            );
            assert_eq!(
                bg_press, bg_before,
                "topbar {label} style background changed on press at {width}x{height}"
            );
            assert_eq!(
                r8_display_list_fill_for_bounds(&app, bounds),
                fill_idle,
                "topbar {label} DisplayList fill changed on press at {width}x{height}"
            );
            assert_eq!(
                r8_display_list_fill_for_bounds(&app, hdr_bounds),
                hdr_fill_idle,
                "header_row DisplayList fill changed while pressing {label} at {width}x{height}"
            );
            app.dispatch_window_event(WindowEvent::PointerUp(wid, btn_ev));
            let _: FrameStats = app.step_frame().unwrap();
            let post_click: Option<(Option<Color>, Rect)> = app.get_scene().with_read(
                |tree: &SceneTree| -> Option<(Option<Color>, Rect)> {
                    if !tree.is_node_visible(nid) {
                        return None;
                    }
                    let node: &SceneNode = tree.get_node(nid)?;
                    let cur_b: Rect = tree.node_screen_bounds(nid)?;
                    Some((node.style_ref().get_paint().background_color(), cur_b))
                },
                None,
            );
            if let Some((bg_click, cur_bounds)) = post_click {
                assert_eq!(
                    bg_click, bg_before,
                    "topbar {label} style background changed on click at {width}x{height}"
                );
                assert_eq!(
                    r8_display_list_fill_for_bounds(&app, cur_bounds),
                    fill_idle,
                    "topbar {label} DisplayList fill changed on click at {width}x{height}"
                );
            }
            if app
                .get_scene()
                .with_read(|tree: &SceneTree| tree.is_node_visible(hdr_nid), false)
            {
                assert_eq!(
                    r8_display_list_fill_for_bounds(&app, hdr_bounds),
                    hdr_fill_idle,
                    "header_row DisplayList fill changed after clicking {label} at {width}x{height}"
                );
            }
            if *label == SHELL_BTN_MORE_ACTIONS {
                app.dispatch_window_event(WindowEvent::PointerMove(wid, away_pt));
                app.dispatch_window_event(WindowEvent::PointerDown(wid, away_pt));
                app.dispatch_window_event(WindowEvent::PointerUp(wid, away_pt));
                let _: FrameStats = settle_app_animations(&mut app);
            }
        }
    }
    let defaults: UserPreferences = state.get_user_preferences().get_untracked();
    assert_eq!(defaults.get_auto_compact_threshold_pct(), 90);
    assert_eq!(defaults.get_auto_compact_keep_ratio_pct(), 10);
    let _: bool = state
        .get_chat_inspector_tab()
        .set(Some(ChatInspectorTab::Charter));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        "Normal (<90%) · Compactions 0"
    ));
    assert!(!r8_scene_contains_text(&app, "Normal (<60%)"));
    state.submit_user_input("/compact threshold 65");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        "Normal (<65%) · Compactions 0"
    ));
    state.reset_preferences();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let reset_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    assert_eq!(reset_prefs.get_auto_compact_threshold_pct(), 90);
    assert_eq!(reset_prefs.get_auto_compact_keep_ratio_pct(), 10);
    assert!(r8_scene_contains_text(
        &app,
        "Normal (<90%) · Compactions 0"
    ));
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round10_wave_b2_mcp_vision_hints_harness_flags_and_voice_pill_locale() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-b2-ws");
    let home: PathBuf = make_app_temp_dir("r10-b2-home");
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
    state.submit_user_input("/yolo on");
    let msgs_after_yolo: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let yolo_msg_id: String = msgs_after_yolo.last().unwrap().get_id().clone();
    let blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> =
        state.get_message_blocks().get_untracked();
    let yolo_desc: &str = blocks_map
        .get(&yolo_msg_id)
        .and_then(|list: &Vec<DynamicUiBlock>| list.first())
        .and_then(|blk: &DynamicUiBlock| match blk {
            DynamicUiBlock::Callout { description, .. } => Some(description.as_str()),
            _ => None,
        })
        .unwrap();
    assert_eq!(yolo_desc, "Harness flags (Native Shell): none");
    let mut env: FullConfigTransferEnvelope = state.export_full_config_transfer_envelope();
    let cfg_spec: McpServerSpec =
        McpServerSpec::http("cfg-mcp".to_string(), "http://127.0.0.1:19999".to_string());
    let _: &mut FullConfigTransferEnvelope = env.set_mcp_servers(vec![cfg_spec]);
    state.apply_full_config_overwrite(env).unwrap();
    assert_eq!(
        state
            .export_full_config_transfer_envelope()
            .get_mcp_servers()
            .len(),
        1
    );
    let mut tool_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let _: Option<Vec<String>> = tool_map.insert(
        "cfg-mcp".to_string(),
        vec!["zeta".to_string(), "alpha".to_string()],
    );
    let _: bool = state.get_mcp_discovered_tools().set(tool_map);
    let mcps: Vec<LoadedMcpSummary> = state.loaded_mcp_summaries();
    let cfg_entry: &LoadedMcpSummary = mcps
        .iter()
        .find(|s: &&LoadedMcpSummary| s.get_name() == "cfg-mcp")
        .unwrap();
    assert_eq!(cfg_entry.get_source_path(), MCP_SOURCE_CONFIG);
    assert!(cfg_entry.get_enabled());
    assert_eq!(
        cfg_entry.get_exposed_tools(),
        &vec!["alpha".to_string(), "zeta".to_string()]
    );
    state.probe_mcp_server_async(McpServerSpec::default());
    state.probe_mcp_server_by_name("   ");
    let tid: String = state.get_active_thread_id().get_untracked();
    let _: bool = state.get_screen_share_active().set(true);
    let _: bool = state.get_camera_active().set(true);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "inspect frame".to_string(),
        Vec::new(),
    );
    state.spawn_llm_turn_for_thread(&tid, "inspect frame", Vec::new());
    state.spawn_llm_turn_for_thread(&tid, "inspect frame", Vec::new());
    let msgs_after_vision: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let last_user_text: &str = msgs_after_vision
        .iter()
        .rev()
        .find(|m: &&ChatMessageData| m.get_role() == ChatRole::User)
        .unwrap()
        .get_content()
        .as_str();
    assert_eq!(last_user_text, "inspect frame");
    let vision_supps: BTreeMap<String, Vec<String>> = state.thread_wire_supplements(&tid);
    let wire_msgs: Vec<LlmChatMessage> = build_llm_history_from_messages_with_supplements(
        &msgs_after_vision,
        &vision_supps,
        "inspect frame",
    );
    let wire_last_user: &str = wire_msgs
        .iter()
        .rev()
        .find(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::User)
        .unwrap()
        .get_content()
        .as_str();
    assert_eq!(
        wire_last_user.matches(LIVE_SCREEN_SHARE_USER_HINT).count(),
        1
    );
    assert_eq!(wire_last_user.matches(LIVE_CAMERA_USER_HINT).count(), 1);
    let _: bool = state.get_screen_share_active().set(false);
    let _: bool = state.get_camera_active().set(false);
    let mini_session: VoiceCallSessionSummary = VoiceCallSessionSummary {
        thread_id: "t-mini-locale".to_string(),
        thread_title: String::new(),
        elapsed_secs: 5,
        muted: false,
        state: VoiceCallState::Listening,
        is_expanded: false,
    };
    let _: bool = state.get_voice_call_sessions().set(vec![mini_session]);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_VOICE_SESSION_FALLBACK)
    ));
    state.set_ui_locale(AppLocale::ZhCn);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::ZhCn, I18N_KEY_VOICE_SESSION_FALLBACK)
    ));
    state.set_ui_locale(AppLocale::En);
    state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut app);
    state.open_settings_tab(2);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SETTINGS_PERSONA_BADGE_ZERO)
    ));
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round10_snapshot_dedup_skips_unchanged_and_avoids_disk_rewrite() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-sdedup-ws");
    let home: PathBuf = make_app_temp_dir("r10-sdedup-home");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    state.set_ui_locale(AppLocale::En);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "alpha turn".to_string(),
        Vec::new(),
    );
    let tid: String = state.get_active_thread_id().get_untracked();
    let snap_path: PathBuf =
        SessionSnapshotStore::file_path_for_thread(&state.active_persistent_data_dir(), &tid);
    let (s1, created1): (SessionSnapshotSummary, bool) = state
        .capture_active_session_snapshot_checked("first", SessionSnapshotTrigger::Manual)
        .unwrap();
    assert!(created1);
    assert_eq!(state.list_active_session_snapshots().len(), 1);
    let bytes1: Vec<u8> = fs::read(&snap_path).unwrap();
    let mtime1: SystemTime = fs::metadata(&snap_path).unwrap().modified().unwrap();
    let _: bool = state.get_status_banner().set(String::new());
    let (s1_dup, created1_dup): (SessionSnapshotSummary, bool) = state
        .capture_active_session_snapshot_checked("different-label", SessionSnapshotTrigger::Manual)
        .unwrap();
    assert!(!created1_dup);
    assert_eq!(s1_dup.get_id(), s1.get_id());
    assert_eq!(state.list_active_session_snapshots().len(), 1);
    assert_eq!(
        state.get_status_banner().get_untracked(),
        SNAP_MSG_UNCHANGED
    );
    assert_eq!(fs::read(&snap_path).unwrap(), bytes1);
    assert_eq!(
        fs::metadata(&snap_path).unwrap().modified().unwrap(),
        mtime1
    );
    let _: bool = state.get_composer_draft().set("mutated draft".to_string());
    let (s2, created2): (SessionSnapshotSummary, bool) = state
        .capture_active_session_snapshot_checked("second", SessionSnapshotTrigger::Manual)
        .unwrap();
    assert!(created2);
    assert_ne!(s2.get_id(), s1.get_id());
    assert_eq!(state.list_active_session_snapshots().len(), 2);
    let (_, created2_dup): (SessionSnapshotSummary, bool) = state
        .capture_active_session_snapshot_checked(
            "second-again",
            SessionSnapshotTrigger::AutoBeforeClear,
        )
        .unwrap();
    assert!(!created2_dup);
    assert_eq!(state.list_active_session_snapshots().len(), 2);
    let _: SessionSnapshotSummary = state
        .rollback_active_session_to_snapshot(s1.get_id().as_str())
        .unwrap();
    assert_eq!(state.list_active_session_snapshots().len(), 2);
    assert_eq!(state.get_composer_draft().get_untracked(), "");
    let (_, created3): (SessionSnapshotSummary, bool) = state
        .capture_active_session_snapshot_checked("after-restore", SessionSnapshotTrigger::Manual)
        .unwrap();
    assert!(created3);
    assert_eq!(state.list_active_session_snapshots().len(), 3);
    let (_, created3_dup): (SessionSnapshotSummary, bool) = state
        .capture_active_session_snapshot_checked("after-restore-2", SessionSnapshotTrigger::Manual)
        .unwrap();
    assert!(!created3_dup);
    assert_eq!(state.list_active_session_snapshots().len(), 3);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round10_grapheme_truncation_and_structured_notice_severity() {
    let family: &str = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}";
    let technologist: &str = "\u{1F469}\u{200D}\u{1F4BB}";
    let rainbow_flag: &str = "\u{1F3F3}\u{FE0F}\u{200D}\u{1F308}";
    let thumbs_med: &str = "\u{1F44D}\u{1F3FD}";
    let flag_cn: &str = "\u{1F1E8}\u{1F1F3}";
    let flag_us: &str = "\u{1F1FA}\u{1F1F8}";
    let flag_eng: &str = "\u{1F3F4}\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}";
    let keycap_one: &str = "1\u{FE0F}\u{20E3}";
    let accent_e: &str = "e\u{0301}";
    let heart_vs16: &str = "\u{2764}\u{FE0F}";
    let heart_vs15: &str = "\u{2764}\u{FE0E}";
    let clusters: [&str; 12] = [
        family,
        technologist,
        rainbow_flag,
        thumbs_med,
        flag_cn,
        flag_us,
        flag_eng,
        keycap_one,
        accent_e,
        heart_vs16,
        heart_vs15,
        "\r\n",
    ];
    for cluster in clusters {
        assert_eq!(grapheme_count(cluster), 1);
        assert_eq!(take_graphemes(cluster, 1), cluster);
        assert_eq!(take_graphemes_tail(cluster, 1), cluster);
    }
    let joined: String = clusters.concat();
    assert_eq!(grapheme_count(&joined), 12);
    assert_eq!(take_graphemes(&joined, 0), "");
    assert_eq!(take_graphemes_tail(&joined, 0), "");
    assert_eq!(take_graphemes(&joined, 6), clusters[..6].concat());
    assert_eq!(take_graphemes_tail(&joined, 5), clusters[7..].concat());
    assert_eq!(take_graphemes(&joined, 99), joined);
    assert_eq!(take_graphemes_tail(&joined, 99), joined);
    let badge_exact: String = format!("{}{family}", "a".repeat(11));
    assert_eq!(format_session_badge_label(&badge_exact), badge_exact);
    let badge_over: String = format!("{badge_exact}{thumbs_med}");
    assert_eq!(
        format_session_badge_label(&badge_over),
        format!("{badge_exact}\u{2026}")
    );
    let err_prefix: String = format!("{}{family}", "a".repeat(VCALL_ERROR_CAPTION_MAX_CHARS - 1));
    let mut err_snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    let _: &mut VoiceCallSnapshot = err_snap
        .set_state(VoiceCallState::Error)
        .set_status_hint(format!("{err_prefix}z"));
    let (err_cap, _): (String, bool) = resolve_live_voice_caption(&err_snap);
    assert_eq!(err_cap, format!("{err_prefix}\u{2026}"));
    let speak_suffix: String = format!("{flag_eng}{}", "b".repeat(VCALL_CAPTION_MAX_CHARS - 1));
    let mut speak_snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    let _: &mut VoiceCallSnapshot = speak_snap
        .set_state(VoiceCallState::Speaking)
        .set_ai_transcript(format!("z{speak_suffix}"));
    let (speak_cap, _): (String, bool) = resolve_live_voice_caption(&speak_snap);
    assert_eq!(speak_cap, format!("\u{2026}{speak_suffix}"));
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-grapheme-notice-ws");
    let home: PathBuf = make_app_temp_dir("r10-grapheme-notice-home");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let active_tid: String = state.get_active_thread_id().get_untracked();
    let expected_title: String =
        format!("{}{rainbow_flag}", "t".repeat(THREAD_TITLE_MAX_CHARS - 1));
    assert!(state.rename_thread(&active_tid, &format!("{expected_title}x")));
    assert_eq!(
        state.get_active_thread_title().get_untracked(),
        expected_title
    );
    state.update_model_status_notice("backend rejected request".to_string(), true);
    assert!(state.get_model_status_is_error().get_untracked());
    state.update_model_status_notice("HTTP 500 failed must retry".to_string(), false);
    assert!(!state.get_model_status_is_error().get_untracked());
    state.update_model_status_notice("   ".to_string(), true);
    assert!(!state.get_model_status_is_error().get_untracked());
    state.update_voice_notice("backend rejected request".to_string(), true);
    assert!(state.get_voice_notice_is_error().get_untracked());
    state.update_voice_notice("".to_string(), true);
    assert!(!state.get_voice_notice_is_error().get_untracked());
    state.set_voice_notice_unified_with_severity("codec rejected payload".to_string(), true);
    assert!(state.get_voice_notice_is_error().get_untracked());
    assert_eq!(
        state.get_voice_notice().get_untracked(),
        "codec rejected payload"
    );
    assert_eq!(
        state.get_voice_studio_notice().get_untracked(),
        "codec rejected payload"
    );
    state.set_voice_notice_unified("TTS error: sample status".to_string());
    assert!(!state.get_voice_notice_is_error().get_untracked());
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn round10_sandbox_wave_s2_workspace_confinement_and_mode_guards() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let base: PathBuf = make_app_temp_dir("r10-sb-s2");
    let allowed_root: PathBuf = base.join("allowed");
    let ws: PathBuf = allowed_root.join("proj");
    let sub: PathBuf = ws.join("sub");
    let sibling_allowed: PathBuf = allowed_root.join("other-ok");
    let outside: PathBuf = base.join("outside");
    let extra_ro: PathBuf = base.join("extra-ro");
    let extra_rw: PathBuf = base.join("extra-rw");
    let home: PathBuf = base.join("home");
    for dir in [
        &ws,
        &sub,
        &sibling_allowed,
        &outside,
        &extra_ro,
        &extra_rw,
        &home,
    ] {
        fs::create_dir_all(dir).unwrap();
    }
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    state.set_ui_locale(AppLocale::En);
    let rev0: u64 = state.get_sandbox_revision().get_untracked();
    assert!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_allowed_workspace_roots()
            .is_empty()
    );
    let _: String = state
        .add_sandbox_read_path(&extra_ro.to_string_lossy())
        .unwrap();
    let _: String = state
        .add_sandbox_write_path(&extra_rw.to_string_lossy())
        .unwrap();
    let _: String = state.add_sandbox_denied_path("secrets").unwrap();
    state.set_sandbox_network_policy(SandboxNetworkPolicy::LoopbackOnly);
    state.set_sandbox_require_os_isolation(false);
    assert!(state.get_sandbox_revision().get_untracked() > rev0);
    let rt_pol: SandboxPolicy = state.get_engine().sandbox_engine().policy();
    assert_eq!(rt_pol.get_allowed_read_paths(), &vec![extra_ro.clone()]);
    assert_eq!(rt_pol.get_allowed_write_paths(), &vec![extra_rw.clone()]);
    assert_eq!(rt_pol.get_denied_paths(), &vec![PathBuf::from("secrets")]);
    assert_eq!(rt_pol.get_network(), &SandboxNetworkPolicy::LoopbackOnly);
    assert!(!rt_pol.get_require_os_isolation());
    assert!(state.switch_workspace_root("/").is_err());
    assert!(
        state
            .switch_workspace_root(&home.to_string_lossy())
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SetWorkspace {
                path: outside.to_string_lossy().into_owned(),
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SetWorkspace {
                path: allowed_root.to_string_lossy().into_owned(),
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SetWorkspace {
                path: sub.to_string_lossy().into_owned(),
            })
            .is_ok()
    );
    let canon_sub: PathBuf = fs::canonicalize(&sub).unwrap();
    assert_eq!(state.get_engine().workspace_root(), canon_sub);
    assert!(state.add_allowed_workspace_root("/").is_err());
    let _: String = state
        .add_allowed_workspace_root(&allowed_root.to_string_lossy())
        .unwrap();
    assert!(
        state
            .switch_workspace_root(&outside.to_string_lossy())
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SetWorkspace {
                path: outside.to_string_lossy().into_owned(),
            })
            .is_err()
    );
    assert!(
        state
            .switch_workspace_root(&sibling_allowed.to_string_lossy())
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SetWorkspace {
                path: ws.to_string_lossy().into_owned(),
            })
            .is_ok()
    );
    state.submit_user_input("/sandbox mode bogus");
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    state.submit_user_input("/sandbox mode full-access");
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    state.submit_user_input("/sandbox mode disabled");
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    state.submit_user_input("/sandbox mode full-access confirm");
    let full_pol: SandboxPolicy = state.get_engine().sandbox_engine().policy();
    assert_eq!(full_pol.get_mode(), SandboxMode::FullAccess);
    assert!(full_pol.get_full_access_confirmed());
    assert_eq!(full_pol.get_allowed_read_paths(), &vec![extra_ro.clone()]);
    assert_eq!(full_pol.get_allowed_write_paths(), &vec![extra_rw.clone()]);
    assert_eq!(full_pol.get_denied_paths(), &vec![PathBuf::from("secrets")]);
    assert_eq!(full_pol.get_network(), &SandboxNetworkPolicy::AllowAll);
    assert!(!full_pol.get_require_os_isolation());
    state.submit_user_input("/sandbox mode disabled confirm");
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::Disabled
    );
    assert!(state.sandbox_engine().policy().get_disabled_override());
    state.submit_user_input("/sandbox mode read-only");
    let ro_pol: SandboxPolicy = state.get_engine().sandbox_engine().policy();
    assert_eq!(ro_pol.get_mode(), SandboxMode::ReadOnly);
    assert!(!ro_pol.get_full_access_confirmed());
    assert!(!ro_pol.get_disabled_override());
    assert_eq!(ro_pol.get_allowed_read_paths(), &vec![extra_ro.clone()]);
    assert_eq!(ro_pol.get_denied_paths(), &vec![PathBuf::from("secrets")]);
    assert_eq!(ro_pol.get_network(), &SandboxNetworkPolicy::LoopbackOnly);
    assert!(!ro_pol.get_require_os_isolation());
    let _: SandboxDecision = state
        .sandbox_engine()
        .check_path(Path::new("/etc/shadow"), SandboxAccessKind::Read);
    assert!(!state.sandbox_blocked_audit(10).is_empty());
    state.clear_sandbox_audit();
    assert!(state.sandbox_blocked_audit(10).is_empty());
    assert!(is_safe_remote_cwd(""));
    assert!(is_safe_remote_cwd("sub/dir"));
    assert!(!is_safe_remote_cwd("../evil"));
    assert!(!is_safe_remote_cwd("..\\evil"));
    assert!(!is_safe_remote_cwd("/etc"));
    assert!(!is_safe_remote_cwd("\\Windows"));
    assert!(!is_safe_remote_cwd("C:\\Windows"));
    assert!(!is_safe_remote_cwd("C:foo"));
    assert!(!is_safe_remote_cwd("~/secret"));
    assert!(!is_safe_remote_cwd("a\0b"));
    let snap: SandboxStatusSnapshot = state.sandbox_status_snapshot(10);
    assert_eq!(snap.get_policy().get_mode(), SandboxMode::ReadOnly);
    let mut bypass_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = bypass_prefs.set_sandbox_mode("full_access".to_string());
    let cold_pol: SandboxPolicy = build_sandbox_policy_from_preferences(
        &ws,
        &bypass_prefs.sanitized(),
        &SandboxPolicy::workspace_write(ws.clone()),
        false,
    );
    assert_eq!(cold_pol.get_mode(), SandboxMode::FullAccess);
    assert!(cold_pol.get_full_access_confirmed());
    assert_eq!(cold_pol.get_network(), &SandboxNetworkPolicy::AllowAll);
    assert!(!cold_pol.get_require_os_isolation());
    let tampered_tid: String = state.create_new_thread();
    let _: String = state.create_new_thread();
    let mut threads: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    if let Some(entry) = threads
        .iter_mut()
        .find(|t: &&mut AgentConversationThread| t.get_id().as_str() == tampered_tid.as_str())
    {
        let _: &mut AgentConversationThread =
            entry.set_workspace_path(Some(outside.to_string_lossy().into_owned()));
    }
    let _: bool = state.get_threads().set(threads);
    state.persist_threads_store();
    drop(state);
    ReactiveRuntime::reset();
    let reloaded: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let reloaded_pol: SandboxPolicy = reloaded.get_engine().sandbox_engine().policy();
    assert_eq!(reloaded_pol.get_mode(), SandboxMode::ReadOnly);
    assert_eq!(
        reloaded_pol.get_network(),
        &SandboxNetworkPolicy::LoopbackOnly
    );
    assert!(!reloaded_pol.get_require_os_isolation());
    reloaded.select_thread(&tampered_tid);
    let canon_outside: PathBuf = fs::canonicalize(&outside).unwrap();
    assert_ne!(reloaded.get_engine().workspace_root(), canon_outside);
    assert_ne!(
        reloaded.sandbox_engine().policy().get_workspace_root(),
        &canon_outside
    );
    let mut bad_nsd_prefs: UserPreferences = reloaded.get_user_preferences().get_untracked();
    let mut bad_nsd: NewSessionDefaults = bad_nsd_prefs.get_new_session_defaults().clone();
    let _: &mut NewSessionDefaults =
        bad_nsd.set_default_workspace_path(outside.to_string_lossy().into_owned());
    let _: &mut UserPreferences = bad_nsd_prefs.set_new_session_defaults(bad_nsd);
    reloaded.update_preferences(bad_nsd_prefs);
    let _: String = reloaded.create_new_thread();
    assert_ne!(reloaded.get_engine().workspace_root(), canon_outside);
    assert!(reloaded.remove_sandbox_read_path(&extra_ro.to_string_lossy()));
    assert!(reloaded.remove_sandbox_write_path(&extra_rw.to_string_lossy()));
    assert!(reloaded.remove_sandbox_denied_path("secrets"));
    assert!(reloaded.remove_allowed_workspace_root(
        &fs::canonicalize(&allowed_root).unwrap().to_string_lossy()
    ));
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

fn r8_find_structural_a11y_node(app: &App, label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<NodeId> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive()
                    || !node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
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

fn r8_scroll_and_click_a11y(app: &mut App, label: &str, x_frac: f32) -> Rect {
    let wid: WindowId = app.get_window_state().get_id();
    let node_id: NodeId = r8_find_structural_a11y_node(app, label)
        .unwrap_or_else(|| panic!("missing structural control `{label}`"));
    let scroll_ancestors: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<NodeId> {
            let mut out: Vec<NodeId> = Vec::new();
            let mut cur: Option<NodeId> = Some(node_id);
            while let Some(nid) = cur {
                let Some(node) = tree.get_node(nid) else {
                    break;
                };
                if matches!(node.get_kind(), NodeKind::ScrollView) {
                    out.push(nid);
                }
                cur = node.parent_id();
            }
            out.reverse();
            out
        },
        Vec::new(),
    );
    for scroll_id in scroll_ancestors {
        for _ in 0..3 {
            let Some(sb) = app
                .get_scene()
                .with_read(|t: &SceneTree| t.node_screen_bounds(scroll_id), None)
            else {
                break;
            };
            let Some(tb) = app
                .get_scene()
                .with_read(|t: &SceneTree| t.node_screen_bounds(node_id), None)
            else {
                break;
            };
            let sx: f32 = sb.get_x() + sb.get_width() * 0.5;
            let sy: f32 = sb.get_y() + sb.get_height() * 0.5;
            let dy: f32 = tb.get_y() + tb.get_height() * 0.5 - sy;
            if dy.abs() <= 4.0 {
                break;
            }
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(sx, sy)));
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
            let _: FrameStats = settle_app_animations(app);
        }
    }
    let bounds: Rect = app
        .get_scene()
        .with_read(|t: &SceneTree| t.node_screen_bounds(node_id), None)
        .unwrap_or_else(|| panic!("missing bounds for `{label}`"));
    let cx: f32 = bounds.get_x() + (bounds.get_width() * x_frac).max(4.0);
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(app);
    bounds
}

#[test]
fn round10_sandbox_wave_s4_settings_ui_en_zh_and_interactions() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let base: PathBuf = make_app_temp_dir("r10-sb-s4");
    let ws: PathBuf = base.join("ws");
    let extra_root: PathBuf = base.join("allowed-root");
    let home: PathBuf = base.join("home");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&extra_root).unwrap();
    fs::create_dir_all(&home).unwrap();
    seed_sample_workspace(&ws);
    let viewports: [(u32, u32); 2] = [(360, 800), (1280, 800)];
    for (vw, vh) in viewports {
        let spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::MacOs,
            RenderMode::Software,
            vw,
            vh,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
        let backend_str: &'static str =
            state.sandbox_engine().capabilities().get_backend().as_str();
        for loc in [AppLocale::En, AppLocale::ZhCn] {
            state.set_ui_locale(loc);
            state.open_settings_tab(2);
            let _: FrameStats = settle_app_animations(&mut app);
            assert!(r8_scene_contains_text(
                &app,
                t(loc, I18N_KEY_SANDBOX_SEC_TITLE)
            ));
            assert!(r8_scene_contains_text(
                &app,
                t(loc, I18N_KEY_SANDBOX_MODE_LABEL)
            ));
            assert!(r8_scene_contains_text(
                &app,
                t(loc, I18N_KEY_SANDBOX_AUDIT_TITLE)
            ));
            assert!(r8_scene_contains_text(&app, backend_str));
            let report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                report.get_error_count(),
                0,
                "sandbox settings UI errors at {vw}x{vh} {loc:?}: {:?}",
                report.get_findings()
            );
        }
    }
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
    state.open_settings_tab(2);
    let _: FrameStats = settle_app_animations(&mut app);
    let wid: WindowId = app.get_window_state().get_id();
    let root_str: String = extra_root.to_string_lossy().into_owned();
    let canon_root_str: String = fs::canonicalize(&extra_root)
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let roots_ph: &str = t(AppLocale::En, I18N_KEY_SANDBOX_ALLOWED_ROOTS_PLACEHOLDER);
    let roots_add_a11y: String = format!(
        "{}: {}",
        t(AppLocale::En, I18N_KEY_SANDBOX_BTN_ADD),
        t(AppLocale::En, I18N_KEY_SANDBOX_ALLOWED_ROOTS_LABEL)
    );
    let inp_rect: Rect = r8_scroll_and_click_a11y(&mut app, roots_ph, 0.25);
    app.dispatch_window_event(WindowEvent::TextInput(wid, root_str));
    let _: FrameStats = settle_app_animations(&mut app);
    let add_rect: Rect = r8_scroll_and_click_a11y(&mut app, &roots_add_a11y, 0.5);
    assert!(
        (add_rect.get_y() - inp_rect.get_y()).abs() <= inp_rect.get_height(),
        "add button wrapped below input: inp={inp_rect:?} add={add_rect:?}"
    );
    assert!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_allowed_workspace_roots()
            .iter()
            .any(|p: &String| p == &canon_root_str)
    );
    let report_added: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report_added.get_error_count(),
        0,
        "{:?}",
        report_added.get_findings()
    );
    let rm_a11y: String = format!(
        "{}: {canon_root_str}",
        t(AppLocale::En, I18N_KEY_SANDBOX_BTN_REMOVE)
    );
    let _: Rect = r8_scroll_and_click_a11y(&mut app, &rm_a11y, 0.5);
    assert!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_allowed_workspace_roots()
            .is_empty()
    );
    let full_pill_a11y: String = format!(
        "{}: {}",
        t(AppLocale::En, I18N_KEY_SANDBOX_MODE_LABEL),
        t(AppLocale::En, I18N_KEY_SANDBOX_MODE_FULL_ACCESS)
    );
    let _: Rect = r8_scroll_and_click_a11y(&mut app, &full_pill_a11y, 0.5);
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SANDBOX_CONFIRM_REQUIRED_HINT)
    ));
    let report_confirm: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report_confirm.get_error_count(),
        0,
        "{:?}",
        report_confirm.get_findings()
    );
    let _: Rect = r8_scroll_and_click_a11y(
        &mut app,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_BTN_CANCEL),
        0.5,
    );
    assert!(!r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SANDBOX_CONFIRM_REQUIRED_HINT)
    ));
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    let _: Rect = r8_scroll_and_click_a11y(&mut app, &full_pill_a11y, 0.5);
    let confirm_a11y: String = format!(
        "{}: {}",
        t(AppLocale::En, I18N_KEY_SETTINGS_BTN_APPLY),
        t(AppLocale::En, I18N_KEY_SANDBOX_MODE_FULL_ACCESS)
    );
    let _: Rect = r8_scroll_and_click_a11y(&mut app, &confirm_a11y, 0.5);
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::FullAccess
    );
    assert!(state.sandbox_engine().policy().get_full_access_confirmed());
    let before_iso: bool = state.sandbox_engine().policy().get_require_os_isolation();
    let req_a11y: String = format!(
        "{}: {}",
        t(AppLocale::En, I18N_KEY_SANDBOX_REQUIRE_OS_LABEL),
        t(AppLocale::En, I18N_KEY_SANDBOX_SEC_TITLE)
    );
    let _: Rect = r8_scroll_and_click_a11y(&mut app, &req_a11y, 0.5);
    assert_eq!(
        state.sandbox_engine().policy().get_require_os_isolation(),
        !before_iso
    );
    let allow_hosts_pill: String = format!(
        "{}: {}",
        t(AppLocale::En, I18N_KEY_SANDBOX_NET_LABEL),
        t(AppLocale::En, I18N_KEY_SANDBOX_NET_ALLOW_HOSTS)
    );
    let _: Rect = r8_scroll_and_click_a11y(&mut app, &allow_hosts_pill, 0.5);
    let hosts_ph: &str = t(AppLocale::En, I18N_KEY_SANDBOX_NET_HOSTS_PLACEHOLDER);
    let _: Rect = r8_scroll_and_click_a11y(&mut app, hosts_ph, 0.25);
    app.dispatch_window_event(WindowEvent::TextInput(wid, "api.github.com".to_string()));
    let _: FrameStats = settle_app_animations(&mut app);
    let apply_hosts_a11y: String = format!(
        "{}: {}",
        t(AppLocale::En, I18N_KEY_SETTINGS_BTN_APPLY),
        t(AppLocale::En, I18N_KEY_SANDBOX_NET_LABEL)
    );
    let _: Rect = r8_scroll_and_click_a11y(&mut app, &apply_hosts_a11y, 0.5);
    assert_eq!(
        state.sandbox_engine().policy().get_network(),
        &SandboxNetworkPolicy::AllowHosts(vec!["api.github.com".to_string()])
    );
    state
        .set_sandbox_mode(SandboxMode::WorkspaceWrite, false)
        .unwrap();
    let _: SandboxDecision = state
        .sandbox_engine()
        .check_path(Path::new("/etc/shadow"), SandboxAccessKind::Read);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.sandbox_blocked_audit(10).is_empty());
    let _: Rect = r8_scroll_and_click_a11y(
        &mut app,
        t(AppLocale::En, I18N_KEY_SANDBOX_AUDIT_CLEAR),
        0.5,
    );
    assert!(state.sandbox_blocked_audit(10).is_empty());
    assert!(r8_scene_contains_text(
        &app,
        t(AppLocale::En, I18N_KEY_SANDBOX_AUDIT_EMPTY)
    ));
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[cfg(not(target_arch = "wasm32"))]
fn r8_read_http_body(stream: &mut TcpStream) -> String {
    let mut raw: Vec<u8> = Vec::new();
    let mut chunk: [u8; 2048] = [0_u8; 2048];
    let mut header_end: Option<usize> = None;
    let mut content_length: usize = 0;
    while let Ok(n) = stream.read(&mut chunk) {
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            header_end = Some(pos + 4);
            let hdr_str: String = String::from_utf8_lossy(&raw[..pos]).to_string();
            for line in hdr_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_length = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(h_end) = header_end
            && raw.len() >= h_end + content_length
        {
            break;
        }
    }
    let split_at: usize = header_end.unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[split_at..]).to_string()
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_state_fn_sandbox_rpc_snapshot_and_command_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let base: PathBuf = make_app_temp_dir("r10-cov-a");
    let ws: PathBuf = base.join("ws");
    let ws_b: PathBuf = base.join("ws-b");
    let fake_home: PathBuf = base.join("fake-home");
    let home: PathBuf = base.join("home");
    let plug_dir: PathBuf = base.join("plug");
    let reg_file: PathBuf = base.join("plain.txt");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&ws_b).unwrap();
    fs::create_dir_all(&fake_home).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&plug_dir).unwrap();
    fs::write(&reg_file, "file").unwrap();
    seed_sample_workspace(&ws);
    init_test_git_repo(&ws);
    assert_eq!(
        parse_sandbox_network_preference(SB_NET_KEY_ALLOW_ALL),
        SandboxNetworkPolicy::AllowAll
    );
    let allow_hosts_raw: String = format!("{SB_NET_PREFIX_ALLOW_HOSTS}EXAMPLE.COM, example.com, ");
    assert_eq!(
        parse_sandbox_network_preference(&allow_hosts_raw),
        SandboxNetworkPolicy::AllowHosts(vec!["example.com".to_string()])
    );
    let empty_hosts_raw: String = format!("{SB_NET_PREFIX_ALLOW_HOSTS} , ");
    assert_eq!(
        parse_sandbox_network_preference(&empty_hosts_raw),
        SandboxNetworkPolicy::DenyAll
    );
    assert_eq!(
        parse_sandbox_network_preference("unrecognized-net-policy"),
        SandboxNetworkPolicy::DenyAll
    );
    assert_eq!(
        format_sandbox_network_preference(&SandboxNetworkPolicy::DenyAll),
        SB_NET_KEY_DENY_ALL
    );
    assert_eq!(
        format_sandbox_network_preference(&SandboxNetworkPolicy::AllowAll),
        SB_NET_KEY_ALLOW_ALL
    );
    assert_eq!(
        format_sandbox_network_preference(&SandboxNetworkPolicy::AllowHosts(vec![
            "API.TEST".to_string(),
            "api.test".to_string(),
        ])),
        format!("{SB_NET_PREFIX_ALLOW_HOSTS}api.test")
    );
    assert_eq!(
        format_sandbox_network_preference(&SandboxNetworkPolicy::AllowHosts(vec![
            "  ".to_string()
        ])),
        SB_NET_KEY_DENY_ALL
    );
    assert!(!is_safe_remote_cwd("/etc/passwd"));
    let ws_str: String = ws.to_string_lossy().into_owned();
    let ws_b_str: String = ws_b.to_string_lossy().into_owned();
    let fake_home_str: String = fake_home.to_string_lossy().into_owned();
    let reg_file_str: String = reg_file.to_string_lossy().into_owned();
    let missing_path_str: String = base.join("does-not-exist").to_string_lossy().into_owned();
    let canon_roots: Vec<PathBuf> = canonicalize_allowed_workspace_roots(
        &ws,
        &["  ".to_string(), "a\0b".to_string(), ws_str.clone()],
    );
    assert_eq!(canon_roots.len(), 1);
    assert!(validate_workspace_root_candidate(&ws, "  ", &[], None, false).is_err());
    assert!(validate_workspace_root_candidate(&ws, "bad\0path", &[], None, false).is_err());
    assert!(validate_workspace_root_candidate(&ws, &missing_path_str, &[], None, false).is_err());
    assert!(validate_workspace_root_candidate(&ws, &reg_file_str, &[], None, false).is_err());
    let only_ws_b: [String; 1] = [ws_b_str.clone()];
    let only_home: [String; 1] = [fake_home_str.clone()];
    assert!(
        validate_workspace_root_candidate(&ws, &fake_home_str, &only_ws_b, Some(&fake_home), false)
            .is_err()
    );
    assert!(
        validate_workspace_root_candidate(&ws, &fake_home_str, &only_home, Some(&fake_home), false)
            .is_ok()
    );
    #[cfg(unix)]
    let loop_link_str: String = {
        let loop_link: PathBuf = base.join("sym-loop");
        symlink(&loop_link, &loop_link).unwrap();
        assert!(validate_workspace_root_candidate(&loop_link, &ws_str, &[], None, true).is_err());
        loop_link.to_string_lossy().into_owned()
    };
    let mut dis_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = dis_prefs.set_sandbox_mode("disabled".to_string());
    let mut dis_base: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = dis_base
        .set_mode(SandboxMode::Disabled)
        .set_disabled_override(true);
    let kept_dis: SandboxPolicy =
        build_sandbox_policy_from_preferences(&ws, &dis_prefs, &dis_base, true);
    assert_eq!(kept_dis.get_mode(), SandboxMode::Disabled);
    assert!(kept_dis.get_disabled_override());
    let dropped_dis: SandboxPolicy =
        build_sandbox_policy_from_preferences(&ws, &dis_prefs, &dis_base, false);
    assert_eq!(dropped_dis.get_mode(), SandboxMode::Disabled);
    assert!(dropped_dis.get_disabled_override());
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    state.set_ui_locale(AppLocale::En);
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut p: UserPreferences = state.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = p.set_sandbox_require_os_isolation(false);
        state.update_preferences(p);
    }
    assert!(state.save_model_form_and_activate().is_err());
    state.import_local_agent_configs();
    assert!(!state.get_model_status_is_error().get_untracked());
    assert!(state.sandbox_blocked_audit(0).is_empty());
    for _ in 0..3usize {
        let _: SandboxDecision = state
            .sandbox_engine()
            .check_path(Path::new("/etc/shadow"), SandboxAccessKind::Read);
    }
    assert_eq!(state.sandbox_blocked_audit(1).len(), 1);
    assert!(state.add_allowed_workspace_root("   ").is_err());
    #[cfg(unix)]
    assert!(state.add_allowed_workspace_root(&loop_link_str).is_err());
    assert!(!state.remove_allowed_workspace_root("no-such-root"));
    assert!(state.add_sandbox_read_path(" ").is_err());
    assert!(!state.remove_sandbox_read_path("no-such-read"));
    assert!(state.add_sandbox_write_path(" ").is_err());
    assert!(!state.remove_sandbox_write_path("no-such-write"));
    assert!(state.add_sandbox_denied_path(" ").is_err());
    assert!(!state.remove_sandbox_denied_path("no-such-denied"));
    assert!(state.switch_workspace_root("   ").is_err());
    assert!(state.switch_workspace_root("a\0b").is_err());
    assert!(state.switch_workspace_root(&missing_path_str).is_err());
    let local_tid: String = state.get_active_thread_id().get_untracked();
    let remote_tid: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: "pc-r10".to_string(),
        pc_name: "PC".to_string(),
    });
    let rpc_remote: AgentRpcResponse = state.dispatch_rpc_for_thread(
        &remote_tid,
        AgentRpcRequest::ExecuteCommand {
            command: "echo hi".to_string(),
            cwd: Some("/etc".to_string()),
            harness: AgentHarnessKind::Native,
            origin_device: "dev".to_string(),
        },
    );
    assert!(matches!(rpc_remote, AgentRpcResponse::Error { .. }));
    let _: bool = state
        .get_execution_target()
        .set(ExecutionTarget::RemotePeer);
    let rpc_peer: AgentRpcResponse = state.dispatch_rpc_for_thread(
        &local_tid,
        AgentRpcRequest::ScanProgressiveRules {
            workspace_root: Some("../escape".to_string()),
        },
    );
    assert!(matches!(rpc_peer, AgentRpcResponse::Error { .. }));
    let mut conn: PeerConnectionConfig = state.get_peer_connection().get_untracked();
    let _: &mut PeerConnectionConfig = conn.set_connected(true);
    let _: &mut PeerConnectionConfig = conn.set_remote_device(None);
    let _: bool = state.get_peer_connection().set(conn);
    let _: DynamicUiBlock = state.build_status_metric_grid();
    state.disconnect_remote_peer();
    state.select_thread(&local_tid);
    let _: bool = state.get_active_harness().set(AgentHarnessKind::ClaudeCode);
    state.execute_parsed_command(AgentCommand::Yolo(Some(true)));
    let _: bool = state.get_active_harness().set(AgentHarnessKind::Native);
    fs::write(ws.join("README.md"), "# Modified For Diff\n").unwrap();
    state.execute_parsed_command(AgentCommand::Diff(Some("README.md".to_string())));
    state.execute_parsed_command(AgentCommand::ReadFile("README.md".to_string()));
    state.execute_parsed_command(AgentCommand::Plan(Some("   ".to_string())));
    state.set_permission_mode(PermissionMode::AskAlways);
    state.write_file_content("gated.txt", "blocked".to_string());
    state.set_permission_mode(PermissionMode::AutoSafe);
    let sched: ScheduledAgentTask = state.add_scheduled_task("r10-job", "/status", 60).unwrap();
    state.toggle_scheduled_task(sched.get_id());
    state.toggle_scheduled_task(sched.get_id());
    assert!(state.run_scheduled_task_now(sched.get_id()));
    let sample_manifest: String =
        ExternalDynamicPlugin::generate_sample_manifest(SamplePluginKind::Command);
    fs::write(plug_dir.join("plugin.json"), &sample_manifest).unwrap();
    assert!(state.import_plugin_from_directory(&plug_dir).is_ok());
    state
        .toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, false)
        .unwrap();
    state.submit_user_input("/plugins list");
    state.submit_user_input("/sendmode queue");
    state.submit_user_input("/compact auto on");
    state.submit_user_input("/compact status");
    state.submit_user_input("/compact auto off");
    state.submit_user_input("/compact status");
    state.submit_user_input("/sandbox mode full-access bogus");
    state.submit_user_input("/sandbox mode full-access confirm extra");
    state.submit_user_input("/sandbox mode full-access --confirm");
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::FullAccess
    );
    state.handle_a2a_command("/a2a", "status");
    assert!(state.open_dynamic_webview("https://example.com", "   "));
    state.toggle_swarm_board();
    state.checkpoint_terminal_command_finish("echo ok", ".", vec!["ok".to_string()], Some(0));
    assert!(
        state
            .resolve_voice_call_thread_title("missing-thread-id")
            .starts_with('#')
    );
    let dup_mcps: Vec<McpServerSpec> = vec![
        McpServerSpec::http("beta-mcp".to_string(), "http://127.0.0.1:9".to_string()),
        McpServerSpec::http("alpha-mcp".to_string(), "http://127.0.0.1:9".to_string()),
        McpServerSpec::http("alpha-mcp".to_string(), "http://127.0.0.1:9".to_string()),
    ];
    let _: bool = state.get_configured_mcp_servers().set(dup_mcps);
    let mut tmap: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let _: Option<Vec<String>> = tmap.insert(
        "alpha-mcp".to_string(),
        vec!["t_b".to_string(), "t_a".to_string()],
    );
    let _: bool = state.get_mcp_discovered_tools().set(tmap);
    let summaries: Vec<LoadedMcpSummary> = state.loaded_mcp_summaries();
    assert_eq!(summaries.len(), 2);
    assert_eq!(summaries[0].get_name(), "alpha-mcp");
    let snap_before_restrict: SessionSnapshotSummary = state
        .capture_active_session_snapshot("pre-restrict", SessionSnapshotTrigger::Manual)
        .unwrap();
    let _: String = state.add_allowed_workspace_root(&ws_b_str).unwrap();
    let _: String = state.create_new_thread();
    state.select_thread(&local_tid);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "after-restrict".to_string(),
        Vec::new(),
    );
    assert!(
        state
            .rollback_active_session_to_snapshot(snap_before_restrict.get_id())
            .is_ok()
    );
    let handover: HandoverReport = HandoverReport::new(
        "t-overflow".to_string(),
        "orphan-worker".to_string(),
        HandoverStatus::Completed,
        "done".to_string(),
    );
    for _ in 0..(SUBAGENT_BILLING_QUEUE_MAX + 2) {
        state.push_subagent_handover_billing("nonexistent-model-profile", &handover);
    }
    let home2: PathBuf = base.join("home2");
    fs::create_dir_all(&home2).unwrap();
    assert!(state.relocate_persistent_home(&home2).is_ok());
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_state_impl_mcp_probes_compaction_and_persist_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let base: PathBuf = make_app_temp_dir("r10-cov-b");
    let ws: PathBuf = base.join("ws");
    let home: PathBuf = base.join("home");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&home).unwrap();
    let iso: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    iso.set_ui_locale(AppLocale::En);
    assert!(!iso.active_thread_has_snapshot_content());
    iso.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "seed-dup".to_string(),
        Vec::new(),
    );
    assert!(
        iso.capture_active_session_snapshot("dup-1", SessionSnapshotTrigger::Manual)
            .is_some()
    );
    iso.submit_user_input("/snapshot dup-2");
    assert!(
        iso.get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| {
                m.get_content() == t(AppLocale::En, I18N_KEY_CHAT_SNAPSHOT_UNCHANGED)
            })
    );
    for idx in 0..(MAX_SESSION_SNAPSHOTS_PER_THREAD + 2) {
        iso.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            format!("prune-turn-{idx}"),
            Vec::new(),
        );
        let _: Option<SessionSnapshotSummary> = iso
            .capture_active_session_snapshot(&format!("p-{idx}"), SessionSnapshotTrigger::Manual);
    }
    let pruned_snaps: Vec<SessionSnapshotSummary> =
        iso.get_active_thread_snapshots().get_untracked();
    assert_eq!(pruned_snaps.len(), MAX_SESSION_SNAPSHOTS_PER_THREAD);
    assert_eq!(
        pruned_snaps[0].get_label(),
        &format!("p-{}", MAX_SESSION_SNAPSHOTS_PER_THREAD + 1)
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mcp_url: String = format!("http://{}", listener.local_addr().unwrap());
    listener.set_nonblocking(true).unwrap();
    let stop_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_srv: Arc<AtomicBool> = Arc::clone(&stop_flag);
    let srv: JoinHandle<()> = spawn(move || {
        while !stop_srv.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: io::Result<()> = stream.set_nonblocking(false);
                    let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let body: String = r8_read_http_body(&mut stream);
                    let req: Value = from_str(&body).unwrap_or(Value::Null);
                    let method: &str = req["method"].as_str().unwrap_or("");
                    let id: u64 = req["id"].as_u64().unwrap_or(0);
                    let http_resp: String = if method == MCP_CLIENT_METHOD_INITIALIZED {
                        "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            .to_string()
                    } else {
                        let payload: String = if method == MCP_CLIENT_METHOD_INITIALIZE {
                            format!(
                                r#"{{"jsonrpc":"2.0","id":{id},"result":{{"protocolVersion":"2024-11-05","capabilities":{{"tools":{{}}}},"serverInfo":{{"name":"r10-mcp","version":"1.0.0"}}}}}}"#
                            )
                        } else if method == MCP_CLIENT_METHOD_TOOLS_LIST {
                            format!(
                                r#"{{"jsonrpc":"2.0","id":{id},"result":{{"tools":[{{"name":"zeta","description":"Z","inputSchema":{{"type":"object"}}}},{{"name":"alpha","description":"A","inputSchema":{{"type":"object"}}}},{{"name":"alpha","description":"A","inputSchema":{{"type":"object"}}}}]}}}}"#
                            )
                        } else {
                            format!(
                                r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32601,"message":"unknown"}}}}"#
                            )
                        };
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nMcp-Session-Id: sess-r10\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                            payload.len()
                        )
                    };
                    let _: io::Result<()> = stream.write_all(http_resp.as_bytes());
                    let _: io::Result<()> = stream.flush();
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                    sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    state.set_ui_locale(AppLocale::En);
    let mut disc: DiscoveredMcpServer = DiscoveredMcpServer::default();
    let _: &mut DiscoveredMcpServer = disc
        .set_name("disc-mcp".to_string())
        .set_transport("http".to_string())
        .set_command_or_url(mcp_url.clone());
    let mut prog: ProgressiveContextState = state.get_progressive_state().get_untracked();
    let _: &mut ProgressiveContextState = prog.set_mcp_servers(vec![disc]);
    let _: bool = state.get_progressive_state().set(prog);
    let _: bool = state
        .get_configured_mcp_servers()
        .set(vec![McpServerSpec::http("cfg-mcp".to_string(), mcp_url)]);
    state.probe_discovered_mcp_server_async(DiscoveredMcpServer::default());
    state.probe_mcp_server_by_name("disc-mcp");
    state.probe_mcp_server_by_name("cfg-mcp");
    for _ in 0..600usize {
        let _: bool = state.poll_voice_events();
        let tools: BTreeMap<String, Vec<String>> = state.get_mcp_discovered_tools().get_untracked();
        if tools.contains_key("disc-mcp") && tools.contains_key("cfg-mcp") {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    let discovered_map: BTreeMap<String, Vec<String>> =
        state.get_mcp_discovered_tools().get_untracked();
    assert_eq!(
        discovered_map.get("disc-mcp"),
        Some(&vec!["alpha".to_string(), "zeta".to_string()])
    );
    assert_eq!(
        discovered_map.get("cfg-mcp"),
        Some(&vec!["alpha".to_string(), "zeta".to_string()])
    );
    let _: bool = state.get_mcp_discovered_tools().set(BTreeMap::new());
    state.probe_loaded_mcp_servers_async();
    for _ in 0..600usize {
        let _: bool = state.poll_voice_events();
        let tools: BTreeMap<String, Vec<String>> = state.get_mcp_discovered_tools().get_untracked();
        if tools.contains_key("disc-mcp") && tools.contains_key("cfg-mcp") {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    stop_flag.store(true, Ordering::Release);
    srv.join().unwrap();
    let cur_tts_gen: u64 = {
        let AgentClientState {
            voice_tts_generation,
            ..
        } = &state;
        voice_tts_generation.get()
    };
    let (tx_ev1, rx_ev1): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx_ev1.send(VoiceAsyncEvent::SynthesisFinished {
            generation: cur_tts_gen,
            outcome: Err("synth-err".to_string()),
        });
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx_ev1.send(VoiceAsyncEvent::ModelConnectionTested(
            ModelConnectionTestResult::new(false, 500, 12, 0, "conn-err".to_string()),
        ));
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx_ev1.send(VoiceAsyncEvent::McpToolsDiscovered {
            server_name: "srv-err".to_string(),
            outcome: Err("down".to_string()),
        });
    {
        let AgentClientState {
            pending_voice_rxs, ..
        } = &state;
        pending_voice_rxs.borrow_mut().push(rx_ev1);
    }
    let _: bool = state.poll_voice_events();
    assert!(state.get_voice_notice_is_error().get_untracked());
    assert!(state.get_model_status_is_error().get_untracked());
    assert!(
        state
            .get_mcp_probe_errors()
            .get_untracked()
            .contains_key("srv-err")
    );
    let (tx_ev2, rx_ev2): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx_ev2.send(VoiceAsyncEvent::McpToolsDiscovered {
            server_name: "srv-err".to_string(),
            outcome: Ok(vec!["recovered".to_string()]),
        });
    {
        let AgentClientState {
            pending_voice_rxs, ..
        } = &state;
        pending_voice_rxs.borrow_mut().push(rx_ev2);
    }
    let _: bool = state.poll_voice_events();
    assert!(
        !state
            .get_mcp_probe_errors()
            .get_untracked()
            .contains_key("srv-err")
    );
    let tid: String = state.get_active_thread_id().get_untracked();
    let _: bool = state.get_active_thread_id().set(String::new());
    assert!(!state.trigger_background_compaction_if_due());
    assert!(!state.apply_staged_compaction_for_active_thread());
    state.refresh_active_thread_snapshots();
    let _: bool = state.get_active_thread_id().set(tid.clone());
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_auto_compact_enabled(true)
        .set_auto_compact_threshold_pct(DEFAULT_AUTO_COMPACT_THRESHOLD_PCT)
        .set_auto_compact_keep_ratio_pct(10);
    state.update_preferences(prefs);
    let _: bool = state.get_model_store().set(ModelConfigStore::default());
    let long_sys: String = "context_token_word ".repeat(40);
    let long_usr: String = "history_token_word ".repeat(40);
    state.push_chat_turn(ChatRole::System, CHAT_AUTHOR_CLIENT, long_sys, Vec::new());
    state.push_chat_turn(ChatRole::User, CHAT_AUTHOR_USER, long_usr, Vec::new());
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "keep-a".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "keep-b".to_string(),
        Vec::new(),
    );
    state.get_last_context_tokens().set(110_000);
    assert!(!state.trigger_background_compaction_if_due());
    let mut bad_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "p-zero".to_string(),
        "Zero".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:9/v1".to_string(),
        "sk-z".to_string(),
        "m-z".to_string(),
    );
    let _: &mut ModelProviderProfile = bad_prof.set_context_window(0);
    let mut mstore: ModelConfigStore = ModelConfigStore::default();
    mstore.upsert_profile(bad_prof, true).unwrap();
    let _: &mut ModelProviderProfile = mstore.get_mut_profiles()[0]
        .set_base_url(String::new())
        .set_model_id(String::new());
    let _: bool = state.get_model_store().set(mstore);
    assert_eq!(
        state
            .effective_compaction_window_budget()
            .get_soft_threshold_pct(),
        COMPACT_SOFT_THRESHOLD_PCT
    );
    assert!(!state.trigger_background_compaction_if_due());
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let old_id_0: String = msgs[0].get_id().clone();
    let old_id_1: String = msgs[1].get_id().clone();
    let gen_cur: u64 = state.thread_session_generation(&tid);
    let (tx_done, rx_done): AsyncCompactionChannel = channel();
    let _: Result<(), SendError<Result<String, String>>> =
        tx_done.send(Ok("short sum".to_string()));
    {
        let AgentClientState {
            in_flight_async_compactions,
            ..
        } = &state;
        let _: Option<InFlightAsyncCompaction> = in_flight_async_compactions.borrow_mut().insert(
            tid.clone(),
            InFlightAsyncCompaction {
                session_generation: gen_cur,
                archived_count: 2,
                archived_last_msg_id: old_id_1.clone(),
                cancel_flag: Arc::new(AtomicBool::new(false)),
                rx: rx_done,
            },
        );
    }
    let _: bool = state.poll_pending_llm_turn();
    {
        let AgentClientState {
            staged_async_compactions,
            ..
        } = &state;
        let _: Option<StagedAsyncCompaction> = staged_async_compactions.borrow_mut().insert(
            tid.clone(),
            StagedAsyncCompaction {
                session_generation: gen_cur.saturating_add(99),
                archived_count: 2,
                archived_last_msg_id: old_id_1.clone(),
                summary_markdown: "stale".to_string(),
                trigger_label: "async".to_string(),
            },
        );
    }
    assert!(!state.apply_staged_compaction_for_active_thread());
    let (tx_hold, rx_hold): AsyncCompactionChannel = channel();
    let hold_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    {
        let AgentClientState {
            in_flight_async_compactions,
            ..
        } = &state;
        let _: Option<InFlightAsyncCompaction> = in_flight_async_compactions.borrow_mut().insert(
            tid.clone(),
            InFlightAsyncCompaction {
                session_generation: gen_cur,
                archived_count: 2,
                archived_last_msg_id: old_id_1.clone(),
                cancel_flag: Arc::clone(&hold_cancel),
                rx: rx_hold,
            },
        );
    }
    assert!(!state.maybe_auto_compact_context());
    state.bump_and_cancel_async_compaction(&tid);
    assert!(hold_cancel.load(Ordering::Acquire));
    drop(tx_hold);
    let gen_next: u64 = state.thread_session_generation(&tid);
    let _: bool = state
        .get_task_charter()
        .set(TaskCharter::new("Preserve architecture".to_string()));
    let mut mb: BTreeMap<String, Vec<DynamicUiBlock>> = BTreeMap::new();
    let _: Option<Vec<DynamicUiBlock>> = mb.insert(old_id_0.clone(), Vec::new());
    let _: bool = state.get_message_blocks().set(mb);
    let mut mr: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = mr.insert(old_id_0.clone(), "reason".to_string());
    let _: bool = state.get_message_reasonings().set(mr);
    let mut mt: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = mt.insert(old_id_0, Vec::new());
    let _: bool = state.get_message_timelines().set(mt);
    assert!(state.stage_background_compaction(&tid, gen_next, 2, old_id_1, "ok".to_string(),));
    assert!(state.apply_staged_compaction_for_active_thread());
    assert!(state.get_message_blocks().get_untracked().is_empty());
    assert!(state.get_message_reasonings().get_untracked().is_empty());
    assert!(state.get_message_timelines().get_untracked().is_empty());
    let cfg_path: PathBuf = PathBuf::from(state.get_client_config_display_path().get_untracked());
    let _: io::Result<()> = fs::remove_file(&cfg_path);
    fs::create_dir_all(cfg_path.join("blocker")).unwrap();
    state.persist_unified_client_config();
    assert!(
        state
            .get_status_banner()
            .get_untracked()
            .starts_with("Failed to save settings:")
    );
    state.flush_persistent_state_for_lifecycle();
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_dynamic_wasm_hot_update_restores_persisted_and_routes_wasm_interact() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("r10-dynwasm-ws");
    let home: PathBuf = make_app_temp_dir("r10-dynwasm-home");
    seed_sample_workspace(&ws);
    let ver_good: &str = "99.0.1";
    let ver_good_code: u64 = ReleaseInfo::version_code(ver_good);
    let good_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm(
        "euv-agent Hot Update v99.0.1",
        ver_good_code,
        0x2563EB,
    );
    let good_sha: String = DynamicCrypto::sha256_hex(&good_wasm);
    let bad_wasm: Vec<u8> = b"\0asm\x01\0\0\0".to_vec();
    let bad_sha: String = DynamicCrypto::sha256_hex(&bad_wasm);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let stop_srv: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let bad_mode: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_flag: Arc<AtomicBool> = Arc::clone(&stop_srv);
    let bad_flag: Arc<AtomicBool> = Arc::clone(&bad_mode);
    let srv_good_wasm: Vec<u8> = good_wasm.clone();
    let srv_bad_wasm: Vec<u8> = bad_wasm.clone();
    let srv: JoinHandle<()> = spawn(move || {
        while !stop_flag.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: io::Result<()> = stream.set_nonblocking(false);
                    let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf: [u8; 4096] = [0u8; 4096];
                    let n: usize = stream.read(&mut buf).unwrap_or(0);
                    let req_text: Cow<'_, str> = String::from_utf8_lossy(&buf[..n]);
                    let path: &str = req_text
                        .lines()
                        .next()
                        .and_then(|line: &str| line.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let (status, ctype, body): (&str, &str, Vec<u8>) = if path
                        .starts_with("/repos/")
                    {
                        let is_bad: bool = bad_flag.load(Ordering::Acquire);
                        let json_body: String = if is_bad {
                            json!([{
                                    "tag_name": "v99.0.2",
                                    "name": "v99.0.2",
                                    "body": "invalid wasm module",
                                    "html_url": "https://example.com/r2",
                                    "published_at": "2026-12-19T00:00:00Z",
                                    "prerelease": false,
                                    "assets": [
                                        {
                                            "name": "euv-agent-99.0.2-dynamic.wasm",
                                            "browser_download_url": format!("http://{addr}/bad.wasm"),
                                            "size": srv_bad_wasm.len(),
                                            "content_type": "application/wasm"
                                        },
                                        {
                                            "name": "SHA256SUMS.txt",
                                            "browser_download_url": format!("http://{addr}/bad-sums.txt"),
                                            "size": 128,
                                            "content_type": "text/plain"
                                        }
                                    ]
                                }])
                                .to_string()
                        } else {
                            json!([{
                                    "tag_name": "v99.0.1",
                                    "name": "v99.0.1",
                                    "body": "valid dynamic wasm",
                                    "html_url": "https://example.com/r1",
                                    "published_at": "2026-12-19T00:00:00Z",
                                    "prerelease": false,
                                    "assets": [
                                        {
                                            "name": "euv-agent-99.0.1-dynamic.wasm",
                                            "browser_download_url": format!("http://{addr}/good.wasm"),
                                            "size": srv_good_wasm.len(),
                                            "content_type": "application/wasm"
                                        },
                                        {
                                            "name": "SHA256SUMS.txt",
                                            "browser_download_url": format!("http://{addr}/good-sums.txt"),
                                            "size": 128,
                                            "content_type": "text/plain"
                                        }
                                    ]
                                }])
                                .to_string()
                        };
                        ("200 OK", "application/json", json_body.into_bytes())
                    } else if path == "/good.wasm" {
                        ("200 OK", "application/wasm", srv_good_wasm.clone())
                    } else if path == "/good-sums.txt" {
                        (
                            "200 OK",
                            "text/plain",
                            format!("{good_sha}  euv-agent-99.0.1-dynamic.wasm\n").into_bytes(),
                        )
                    } else if path == "/bad.wasm" {
                        ("200 OK", "application/wasm", srv_bad_wasm.clone())
                    } else if path == "/bad-sums.txt" {
                        (
                            "200 OK",
                            "text/plain",
                            format!("{bad_sha}  euv-agent-99.0.2-dynamic.wasm\n").into_bytes(),
                        )
                    } else {
                        ("404 Not Found", "text/plain", b"not found".to_vec())
                    };
                    let head: String = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _: io::Result<()> = stream.write_all(head.as_bytes());
                    let _: io::Result<()> = stream.write_all(&body);
                    let _: io::Result<()> = stream.flush();
                }
                Err(_) => {
                    sleep(Duration::from_millis(5));
                }
            }
        }
    });
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec.clone(), Some(home.clone()))
            .unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    assert_eq!(hub.telemetry().get_untracked().get_components_applied(), 0);
    let manifest_path: PathBuf = state
        .active_persistent_data_dir()
        .join(UPDATER_DOWNLOAD_SUBDIR)
        .join("active_wasm.json");
    state.set_release_update_api_base_url(format!("http://{addr}"));
    state.start_release_update_check();
    let check_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < check_deadline {
        let _: bool = state.poll_release_updater();
        let snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
        if snap.get_phase() == ReleaseUpdatePhase::Available
            || snap.get_phase() == ReleaseUpdatePhase::Failed
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let avail_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    assert_eq!(
        avail_snap.get_phase(),
        ReleaseUpdatePhase::Available,
        "err={}",
        avail_snap.get_error()
    );
    state.start_release_download(ReleaseUpdateKind::WasmDynamic);
    let dl_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < dl_deadline {
        let _: bool = state.poll_release_updater();
        let snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
        if snap.get_phase() == ReleaseUpdatePhase::AppliedWasm
            || snap.get_phase() == ReleaseUpdatePhase::Failed
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let applied_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    assert_eq!(
        applied_snap.get_phase(),
        ReleaseUpdatePhase::AppliedWasm,
        "err={}",
        applied_snap.get_error()
    );
    assert_eq!(applied_snap.get_wasm_version(), ver_good_code);
    assert!(applied_snap.get_sha256_verified());
    assert!(manifest_path.is_file());
    assert_eq!(hub.telemetry().get_untracked().get_components_applied(), 1);
    hub.dispatch_action(DynamicActionEvent::new(
        RELEASE_HOT_UPDATE_SLOT.to_string(),
        "wasm_interact".to_string(),
        "live".to_string(),
    ));
    assert_eq!(hub.telemetry().get_untracked().get_components_applied(), 2);
    drop(hub);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let (app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let hub2: DynamicUpdateHub = app2.get_dynamic_hub().clone();
    let restored_snap: ReleaseUpdateSnapshot = state2.get_release_update_snapshot().get_untracked();
    assert_eq!(restored_snap.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert_eq!(restored_snap.get_wasm_version(), ver_good_code);
    assert!(restored_snap.get_sha256_verified());
    assert_eq!(hub2.telemetry().get_untracked().get_components_applied(), 1);
    hub2.dispatch_action(DynamicActionEvent::new(
        RELEASE_HOT_UPDATE_SLOT.to_string(),
        "wasm_interact".to_string(),
        "cold".to_string(),
    ));
    assert_eq!(hub2.telemetry().get_untracked().get_components_applied(), 2);
    state2.restore_release_wasm();
    assert_eq!(
        state2
            .get_release_update_snapshot()
            .get_untracked()
            .get_wasm_version(),
        0
    );
    assert!(!manifest_path.exists());
    bad_mode.store(true, Ordering::Release);
    state2.set_release_update_api_base_url(format!("http://{addr}"));
    state2.start_release_update_check();
    let bad_chk_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < bad_chk_deadline {
        let _: bool = state2.poll_release_updater();
        let snap: ReleaseUpdateSnapshot = state2.get_release_update_snapshot().get_untracked();
        if snap.get_phase() == ReleaseUpdatePhase::Available
            || snap.get_phase() == ReleaseUpdatePhase::Failed
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(
        state2
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::Available
    );
    state2.start_release_download(ReleaseUpdateKind::WasmDynamic);
    let bad_dl_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < bad_dl_deadline {
        let _: bool = state2.poll_release_updater();
        let snap: ReleaseUpdateSnapshot = state2.get_release_update_snapshot().get_untracked();
        if snap.get_phase() == ReleaseUpdatePhase::AppliedWasm
            || snap.get_phase() == ReleaseUpdatePhase::Failed
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let bad_snap: ReleaseUpdateSnapshot = state2.get_release_update_snapshot().get_untracked();
    assert_eq!(bad_snap.get_phase(), ReleaseUpdatePhase::Failed);
    assert_eq!(bad_snap.get_wasm_version(), 0);
    assert!(!manifest_path.exists());
    stop_srv.store(true, Ordering::Release);
    let _: bool = srv.join().is_ok();
    drop(hub2);
    drop(app2);
    drop(state2);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}

#[test]
fn update_slash_command_displays_effective_version_and_handles_rollback() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("slash-update-rollback-ws");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    state.set_ui_locale(AppLocale::En);
    let mut snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.10.8".to_string())
        .set_latest_version("0.10.10".to_string())
        .set_wasm_version(10_010)
        .set_full_app_wasm_active(true);
    let _: bool = state.get_release_update_snapshot().set(snap);
    state.submit_user_input("/update status");
    let blocks: Vec<DynamicUiBlock> = state.get_dynamic_blocks().get_untracked();
    let has_eff_ver: bool = blocks.iter().any(|blk: &DynamicUiBlock| match blk {
        DynamicUiBlock::Callout { description, .. } => description.contains("v0.10.10"),
        _ => false,
    });
    assert!(
        has_eff_ver,
        "/update status must display effective_app_version v0.10.10"
    );
    let msg_before: usize = state.get_chat_messages().get_untracked().len();
    state.submit_user_input("/update rollback");
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(msgs.len() > msg_before);
    let reply_text: &str = msgs
        .last()
        .map(|m: &ChatMessageData| m.get_content().as_str())
        .unwrap_or("");
    assert!(
        !reply_text.contains("Usage:"),
        "/update rollback must be handled as a valid subcommand, got: {reply_text}"
    );
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn restore_persisted_release_wasm_skips_abi_v1_when_full_app_wasm_active() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("abi-v1-guard-ws");
    let home: PathBuf = make_app_temp_dir("abi-v1-guard-home");
    seed_sample_workspace(&ws);
    let updates_dir: PathBuf = home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(UPDATER_DOWNLOAD_SUBDIR);
    fs::create_dir_all(&updates_dir).unwrap();
    let stale_wasm_path: PathBuf = updates_dir.join("stale-partial.wasm");
    fs::write(&stale_wasm_path, b"\x00asm\x01\x00\x00\x00").unwrap();
    let active_v1_manifest: PathBuf = updates_dir.join("active_wasm.json");
    let v1_json: String = format!(
        r#"{{"version":"0.99.0","wasm_path":"{}","sha256":""}}"#,
        stale_wasm_path.to_string_lossy()
    );
    fs::write(&active_v1_manifest, v1_json).unwrap();
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut full_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = full_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.10.10".to_string())
        .set_latest_version("0.10.11".to_string())
        .set_full_app_wasm_active(true);
    let _: bool = state.get_release_update_snapshot().set(full_snap.clone());
    assert!(
        !state.restore_persisted_release_wasm(),
        "ABI v1 restore must be skipped when Full-App ABI v2 guest is already active"
    );
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_latest_version(),
        "0.10.11"
    );
    let _: io::Result<()> = fs::remove_dir_all(&ws);
    let _: io::Result<()> = fs::remove_dir_all(&home);
}
