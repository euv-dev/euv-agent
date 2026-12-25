use super::*;

fn find_button_bounds_by_label(app: &App, label: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label() == label
                });
                if !matched {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 2.0
                    && rect.get_height() > 2.0
                {
                    return Some((nid, rect));
                }
            }
            None
        },
        None,
    )
}

fn find_node_bounds_by_a11y(app: &App, label: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label);
                if !matched {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 2.0
                    && rect.get_height() > 2.0
                {
                    return Some((nid, rect));
                }
            }
            None
        },
        None,
    )
}

fn click_center(app: &mut App, rect: Rect) {
    let x: f32 = rect.get_x() + rect.get_width() * 0.5;
    let y: f32 = rect.get_y() + rect.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

fn focus_node_with_tab(app: &mut App, target: NodeId) -> bool {
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..128 {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Tab, Modifiers::default(), false),
        ));
        if app.get_scene().with_read(
            |tree: &SceneTree| tree.get_focus().focused_node() == Some(target),
            false,
        ) {
            return true;
        }
    }
    false
}

#[test]
fn voice_call_keyboard_tab_activates_end_and_mini_mute() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-call-keyboard-320");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        320,
        568,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(2.0)
        .set_safe_area(SafeAreaInsets::new(20.0, 0.0, 0.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let (end_id, _): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_END_CALL)
        .expect("320x568 voice call must mount End");
    assert!(
        focus_node_with_tab(&mut app, end_id),
        "Tab must reach the visible End Call control"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !state.get_voice_call_open().get_untracked(),
        "Enter on focused End Call must end the call"
    );
    let minimized_thread_id: String = state.get_active_thread_id().get_untracked();
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let (mini_mute_id, _): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_MINI_MUTE)
        .expect("minimized voice call must mount quick Mute");
    assert!(
        focus_node_with_tab(&mut app, mini_mute_id),
        "Tab must reach the visible minimized quick Mute control"
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_voice_call_snapshot().get_untracked().get_muted(),
        "Space on focused quick Mute must mute the call"
    );
    state.end_voice_call_for_thread(&minimized_thread_id);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !state.has_any_voice_call(),
        "every started session must end"
    );
    assert!(!state.get_voice_call_open().get_untracked());
    assert!(state.get_voice_call_sessions().get_untracked().is_empty());
    assert!(find_button_bounds_by_label(&app, VCALL_A11Y_MINI_MUTE).is_none());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_model_download_ignores_repeated_pointer_activation_while_busy() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-download-repeat");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        320,
        568,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let mut snapshot: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
    let _: &mut VoiceCallSnapshot = snapshot
        .set_models_ready(false)
        .set_status_hint(String::new());
    let _: bool = state.get_voice_call_snapshot().set(snapshot);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let locale: AppLocale = state.active_locale_untracked();
    let downloads: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let downloads_cb: Rc<Cell<usize>> = Rc::clone(&downloads);
    let download_generation: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let download_generation_cb: Rc<Cell<u64>> = Rc::clone(&download_generation);
    let overlay_state: AgentClientState = state.clone();
    let _: NodeId = app.mount(move || {
        mount_voice_call_overlay(
            overlay_state.get_voice_call_snapshot(),
            overlay_state.get_voice_call_speaker_enabled(),
            overlay_state.get_voice_call_elapsed_secs(),
            VCALL_TITLE.to_string(),
            (
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {
                    downloads_cb.set(downloads_cb.get() + 1);
                    download_generation_cb.set(voice_model_download_begin());
                },
            ),
            tokens,
            true,
        )
    });
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_BTN_DOWNLOAD_MODELS)
        .expect("missing voice model download control");
    click_center(&mut app, rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(downloads.get(), 1);
    assert!(find_text_font_size_containing(&app, t(locale, I18N_KEY_VOICE_DOWNLOADING)).is_some());
    click_center(&mut app, rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        downloads.get(),
        1,
        "repeated activation while Downloading must not start duplicate model downloads"
    );
    let first_generation: u64 = download_generation.get();
    voice_model_download_finish(first_generation);
    let mut failed: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
    let _: &mut VoiceCallSnapshot = failed.set_status_hint("Download cancelled".to_string());
    let _: bool = state.get_voice_call_snapshot().set(failed);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_text_font_size_containing(&app, t(locale, I18N_KEY_VOICE_DOWNLOAD)).is_some());
    click_center(&mut app, rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(downloads.get(), 2, "terminal cancellation must allow retry");
    let retry_generation: u64 = download_generation.get();
    assert_ne!(retry_generation, first_generation);
    voice_model_download_finish(first_generation);
    assert!(
        voice_model_download_status().1,
        "stale completion must not clear retry"
    );
    click_center(&mut app, rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(downloads.get(), 2, "retry must reject duplicate activation");
    voice_model_download_finish(retry_generation);
    assert!(!voice_model_download_status().1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn mount_voice_call_test_overlay(
    app: &mut App,
    state: &AgentClientState,
    downloads: Rc<Cell<usize>>,
    generation: Rc<Cell<u64>>,
) {
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let _: NodeId = app.mount(move || {
        mount_voice_call_overlay(
            state.get_voice_call_snapshot(),
            state.get_voice_call_speaker_enabled(),
            state.get_voice_call_elapsed_secs(),
            VCALL_TITLE.to_string(),
            (
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {
                    downloads.set(downloads.get() + 1);
                    generation.set(voice_model_download_begin());
                },
            ),
            tokens,
            true,
        )
    });
}

#[test]
fn voice_model_download_failure_allows_retry_and_success_hides_control() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-download-terminal");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let mut snapshot: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
    let _: &mut VoiceCallSnapshot = snapshot
        .set_models_ready(false)
        .set_status_hint(String::new());
    let _: bool = state.get_voice_call_snapshot().set(snapshot);
    let downloads: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let generation: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    mount_voice_call_test_overlay(
        &mut app,
        &state,
        Rc::clone(&downloads),
        Rc::clone(&generation),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let locale: AppLocale = state.active_locale_untracked();
    let (_, rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_BTN_DOWNLOAD_MODELS)
        .expect("missing voice model download control");
    click_center(&mut app, rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let failed_generation: u64 = generation.get();
    voice_model_download_finish(failed_generation);
    let mut failed: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
    let _: &mut VoiceCallSnapshot = failed.set_status_hint("Download failed".to_string());
    let _: bool = state.get_voice_call_snapshot().set(failed);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_text_font_size_containing(&app, t(locale, I18N_KEY_VOICE_DOWNLOAD)).is_some());
    click_center(&mut app, rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(downloads.get(), 2);
    let successful_generation: u64 = generation.get();
    voice_model_download_finish(successful_generation);
    let mut ready: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
    let _: &mut VoiceCallSnapshot = ready.set_models_ready(true).set_status_hint(String::new());
    let _: bool = state.get_voice_call_snapshot().set(ready);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_button_bounds_by_label(&app, VCALL_BTN_DOWNLOAD_MODELS).is_none());
    assert!(!voice_model_download_status().1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn dropped_voice_download_worker_releases_busy_and_preserves_other_workers() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert!(!voice_model_download_status().1);
    let first: VoiceDownloadWorker = VoiceDownloadWorker::new(voice_model_download_begin());
    let second: VoiceDownloadWorker = VoiceDownloadWorker::new(voice_model_download_begin());
    drop(first);
    assert!(voice_model_download_status().1);
    drop(second);
    assert!(!voice_model_download_status().1);
}

#[test]
fn voice_model_download_batch_waits_for_every_worker_and_ignores_stale_generation() {
    let first: u64 = voice_model_download_begin();
    let second: u64 = voice_model_download_begin();
    assert_eq!(first, second, "one user operation must share a generation");
    voice_model_download_finish(first);
    assert!(
        voice_model_download_status().1,
        "one finished model must not unlock the other model"
    );
    voice_model_download_finish(second);
    assert!(!voice_model_download_status().1);
    let retry: u64 = voice_model_download_begin();
    assert_ne!(retry, first);
    voice_model_download_finish(first);
    assert!(
        voice_model_download_status().1,
        "stale worker must not unlock retry"
    );
    voice_model_download_finish(retry);
    assert!(!voice_model_download_status().1);
}

#[test]
fn voice_call_logo_and_orb_follow_compact_normal_compact_resize() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-call-responsive-logo");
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
    let _: NodeId = app.mount(move || {
        mount_voice_call_overlay(
            state.get_voice_call_snapshot(),
            state.get_voice_call_speaker_enabled(),
            state.get_voice_call_elapsed_secs(),
            VCALL_TITLE.to_string(),
            (
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
                move |_: &Event| {},
            ),
            ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get()),
            true,
        )
    });
    let _: FrameStats = settle_app_animations(&mut app);
    let (minimize_id, _): (NodeId, Rect) =
        find_button_bounds_by_label(&app, VCALL_A11Y_MINIMIZE).unwrap();
    assert!(focus_node_with_tab(&mut app, minimize_id));
    let wid: WindowId = app.get_window_state().get_id();
    for (height, logo_edge, radius, orb_edge) in [
        (
            844.0_f32,
            VCALL_LOGO_CARD_PX,
            VCALL_LOGO_CARD_RADIUS_PX,
            VCALL_ORB_STAGE_PX,
        ),
        (
            640.0_f32,
            VCALL_LOGO_CARD_COMPACT_PX,
            VCALL_LOGO_CARD_COMPACT_RADIUS_PX,
            VCALL_ORB_STAGE_COMPACT_PX,
        ),
        (
            844.0_f32,
            VCALL_LOGO_CARD_PX,
            VCALL_LOGO_CARD_RADIUS_PX,
            VCALL_ORB_STAGE_PX,
        ),
        (
            640.0_f32,
            VCALL_LOGO_CARD_COMPACT_PX,
            VCALL_LOGO_CARD_COMPACT_RADIUS_PX,
            VCALL_ORB_STAGE_COMPACT_PX,
        ),
    ] {
        app.dispatch_window_event(WindowEvent::Resized(wid, 390, height as u32, 1.0));
        let _: FrameStats = settle_app_animations(&mut app);
        let (logo_id, logo_rect): (NodeId, Rect) =
            find_node_bounds_by_a11y(&app, VCALL_A11Y_APP_LOGO).unwrap();
        assert!(
            (logo_rect.get_width() - logo_edge).abs() < 0.5,
            "{logo_rect:?}"
        );
        assert!(
            (logo_rect.get_height() - logo_edge).abs() < 0.5,
            "{logo_rect:?}"
        );
        let actual_radius: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_nodes()[logo_id.get_index() as usize]
                    .paint_ref()
                    .get_radius()
                    .max_radius()
            },
            -1.0,
        );
        assert!(
            (actual_radius - radius).abs() < 0.01,
            "{actual_radius} != {radius}"
        );
        let (_, orb_rect): (NodeId, Rect) = find_node_bounds_by_a11y(&app, VCALL_A11Y_ORB).unwrap();
        assert!(
            (orb_rect.get_width() - orb_edge).abs() < 0.5,
            "{orb_rect:?}"
        );
        assert!(
            (orb_rect.get_height() - orb_edge).abs() < 0.5,
            "{orb_rect:?}"
        );
        let (_, overlay_rect): (NodeId, Rect) =
            find_node_bounds_by_a11y(&app, VCALL_OVERLAY_A11Y).unwrap();
        assert!((overlay_rect.get_width() - 390.0).abs() < 0.5);
        assert!((overlay_rect.get_height() - height).abs() < 0.5);
        assert!(app.get_scene().with_read(
            |tree: &SceneTree| tree.get_focus().focused_node() == Some(minimize_id),
            false,
        ));
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn narrow_voice_call_long_cjk_caption_and_controls_remain_clean_at_2x_and_3x() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    for scale in [2.0_f32, 3.0_f32] {
        let ws: PathBuf = make_app_temp_dir(&format!("voice-call-narrow-{scale}"));
        seed_sample_workspace(&ws);
        let home: PathBuf = ws.join("isolated-home");
        fs::create_dir_all(&home).unwrap();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::Ios,
            RenderMode::Software,
            320,
            568,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let _: &mut AgentBootSpec = spec
            .set_initial_scale(scale)
            .set_safe_area(SafeAreaInsets::new(20.0, 0.0, 0.0, 0.0));
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
        state.set_ui_locale(AppLocale::En);
        let _: FrameStats = settle_app_animations(&mut app);
        for expected_mode in [ThemeMode::Light, ThemeMode::Dark] {
            if state.get_theme().get_mode().get_untracked() != expected_mode {
                state.toggle_theme_mode();
            }
            state.start_voice_call();
            let mut snapshot: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
            let _: &mut VoiceCallSnapshot = snapshot
                .set_state(VoiceCallState::Speaking)
                .set_ai_transcript("中文语音字幕🚀".repeat(30));
            let _: bool = state.get_voice_call_snapshot().set(snapshot);
            let _: FrameStats = settle_app_animations(&mut app);
            let mut rects: Vec<Rect> = Vec::new();
            for label in [
                VCALL_A11Y_MINIMIZE,
                VCALL_A11Y_SPEAKER,
                VCALL_A11Y_END_CALL,
                VCALL_A11Y_MUTE,
            ] {
                let (_, rect): (NodeId, Rect) = find_button_bounds_by_label(&app, label)
                    .unwrap_or_else(|| {
                        panic!("missing {label} at 320x568 {scale}x {expected_mode:?}")
                    });
                assert!(rect.get_x() >= -0.5 && rect.get_y() >= -0.5);
                assert!(rect.get_x() + rect.get_width() <= 320.5);
                assert!(rect.get_y() + rect.get_height() <= 568.5);
                rects.push(rect);
            }
            let (_, download_rect): (NodeId, Rect) =
                find_button_bounds_by_label(&app, VCALL_BTN_DOWNLOAD_MODELS)
                    .expect("missing voice model download control");
            assert!(
                download_rect.get_y() + download_rect.get_height() <= rects[1].get_y() + 0.5,
                "download control must clear bottom voice actions at 320x568 {scale}x {expected_mode:?}: {download_rect:?} {:?}",
                rects[1]
            );
            for pair in rects[1..].windows(2) {
                assert!(
                    pair[0].get_x() + pair[0].get_width() <= pair[1].get_x() + 0.5,
                    "voice actions overlap at 320x568 {scale}x {expected_mode:?}: {pair:?}"
                );
            }
            let report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            let errors: Vec<&UiAnomalyFinding> = report
                .get_findings()
                .iter()
                .filter(|finding: &&UiAnomalyFinding| {
                    finding.get_severity() == UiAnomalySeverity::Error
                })
                .collect();
            assert!(
                errors.is_empty(),
                "320x568 {scale}x {expected_mode:?} voice anomalies: {errors:#?}"
            );
            state.end_voice_call();
            let _: FrameStats = settle_app_animations(&mut app);
        }
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
}

#[test]
fn staged_attachment_remove_controls_are_named_and_keyboard_operable() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("attachment-keyboard-320");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        320,
        568,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let first_name: String = "需求说明🚀.txt".to_string();
    let second_name: String = "notes.txt".to_string();
    let first_path: PathBuf = ws.join(&first_name);
    let second_path: PathBuf = ws.join(&second_name);
    fs::write(&first_path, "真实附件内容一").unwrap();
    fs::write(&second_path, "real attachment two").unwrap();
    state.submit_user_input(&format!("/attach {}", first_path.display()));
    state.submit_user_input(&format!("/attach {}", second_path.display()));
    let _: FrameStats = settle_app_animations(&mut app);
    let first_label: String = format!("{CHAT_ATTACH_A11Y_REMOVE}: {first_name}");
    let second_label: String = format!("{CHAT_ATTACH_A11Y_REMOVE}: {second_name}");
    let (_, _): (NodeId, Rect) = find_button_bounds_by_label(&app, &first_label)
        .unwrap_or_else(|| panic!("missing named attachment remove control {first_label}"));
    let (second_id, _): (NodeId, Rect) = find_button_bounds_by_label(&app, &second_label)
        .unwrap_or_else(|| panic!("missing named attachment remove control {second_label}"));
    assert!(
        focus_node_with_tab(&mut app, second_id),
        "Tab must reach the selected attachment remove control"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    let remaining: Vec<LlmMediaAttachment> = state.get_pending_attachments().get_untracked();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].get_filename(), &first_name);
    let (_, first_rect_after): (NodeId, Rect) = find_button_bounds_by_label(&app, &first_label)
        .unwrap_or_else(|| panic!("missing remaining attachment remove control {first_label}"));
    click_center(&mut app, first_rect_after);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_pending_attachments().get_untracked().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn composer_configure_model_first_click_opens_models_modal_and_cycles_when_multiple() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("composer-first-click-models");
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
        state
            .get_model_store()
            .get_untracked()
            .get_profiles()
            .is_empty()
    );
    assert!(!state.get_settings_modal_open().get_untracked());
    let (_, pill_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, MODEL_UNCONFIGURED_LABEL)
            .expect("composer Configure Model pill must be mounted and visible");
    click_center(&mut app, pill_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_settings_modal_open().get_untracked()
            && state.get_settings_active_tab().get_untracked() == 1,
        "first click on Configure Model with 0 profiles must immediately open Settings Models tab"
    );
    state.close_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_settings_modal_open().get_untracked());
    let mut profile_one: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = profile_one
        .set_id("p-one".to_string())
        .set_name("Alpha".to_string())
        .set_model_id("alpha-1".to_string())
        .set_base_url("https://example.invalid/v1".to_string());
    let mut store_one: ModelConfigStore = state.get_model_store().get_untracked();
    store_one.upsert_profile(profile_one, true).unwrap();
    let _: bool = state.get_model_store().set(store_one);
    let _: bool = state.select_model_profile("p-one");
    let _: FrameStats = settle_app_animations(&mut app);
    let one_label: String = state.composer_model_labels()[0].clone();
    let (_, single_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, &one_label)
        .expect("single-profile model pill must be mounted");
    click_center(&mut app, single_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !state.get_settings_modal_open().get_untracked(),
        "clicking model pill with 1 configured profile must open the floating model picker list"
    );
    let (_, add_footer_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, t(AppLocale::En, I18N_KEY_CHAT_BTN_CONFIG_MODEL))
            .expect("model picker footer Configure Model action must be visible");
    click_center(&mut app, add_footer_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_settings_modal_open().get_untracked()
            && state.get_settings_active_tab().get_untracked() == 1,
        "clicking model picker footer action must open Settings Models tab"
    );
    state.close_overlay(OverlayLayer::SettingsModal);
    let mut profile_two: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = profile_two
        .set_id("p-two".to_string())
        .set_name("Beta".to_string())
        .set_model_id("beta-2".to_string())
        .set_base_url("https://example.invalid/v1".to_string());
    let mut store_two: ModelConfigStore = state.get_model_store().get_untracked();
    store_two.upsert_profile(profile_two, false).unwrap();
    let _: bool = state.get_model_store().set(store_two);
    let _: bool = state.select_model_profile("p-one");
    let _: FrameStats = settle_app_animations(&mut app);
    let first_multi_label: String = state.composer_model_labels()[0].clone();
    let (_, multi_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, &first_multi_label)
        .expect("multi-profile model pill must be mounted");
    click_center(&mut app, multi_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !state.get_settings_modal_open().get_untracked(),
        "clicking model pill with >=2 profiles must open list instead of forcing modal open"
    );
    assert_eq!(
        state
            .get_model_store()
            .get_untracked()
            .get_active_profile_id(),
        "p-one",
        "clicking model pill must open picker list rather than silently cycling"
    );
    let (_, beta_row_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, "Beta · beta-2")
        .expect("Beta profile row must appear inside model picker list");
    click_center(&mut app, beta_row_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state
            .get_model_store()
            .get_untracked()
            .get_active_profile_id(),
        "p-two"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn iphone_duo_portrait_landscape_and_unfolded_safe_area_have_zero_clipping() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let postures: [(&str, u32, u32, f32, SafeAreaInsets); 3] = [
        (
            "iphone-duo-portrait",
            466,
            678,
            3.0,
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        ),
        (
            "iphone-duo-landscape",
            678,
            466,
            3.0,
            SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
        ),
        (
            "iphone-duo-unfolded",
            780,
            678,
            3.0,
            SafeAreaInsets::new(84.0, 0.0, 34.0, 0.0),
        ),
    ];
    for (tag, vw, vh, scale, safe) in postures.into_iter() {
        let ws: PathBuf = make_app_temp_dir(tag);
        seed_sample_workspace(&ws);
        let home: PathBuf = ws.join("isolated-home");
        fs::create_dir_all(&home).unwrap();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::Ios,
            RenderMode::Software,
            vw,
            vh,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let _: &mut AgentBootSpec = spec.set_initial_scale(scale).set_safe_area(safe);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
        state.set_ui_locale(AppLocale::En);
        let _: FrameStats = settle_app_animations(&mut app);
        let mut audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
        if safe.get_top() >= 72.0 {
            let _: &mut UiAnomalyAuditConfig = audit_cfg.set_check_safe_area_collision(false);
        }
        let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        let errors: Vec<String> = report
            .get_findings()
            .iter()
            .filter(|f: &&UiAnomalyFinding| f.get_severity() == UiAnomalySeverity::Error)
            .map(|f: &UiAnomalyFinding| format!("[{tag}] {f:?}"))
            .collect();
        assert!(errors.is_empty(), "layout anomalies in {tag}: {errors:#?}");
        let vw_f: f32 = vw as f32;
        let vh_f: f32 = vh as f32;
        let left_bound: f32 = safe.get_left();
        let right_bound: f32 = vw_f - safe.get_right();
        let bottom_bound: f32 = vh_f - safe.get_bottom();
        for btn_label in [
            SHELL_BTN_HISTORY,
            SHELL_BTN_HOME_CHAT,
            SHELL_BTN_NEW_CHAT,
            SHELL_BTN_MORE_ACTIONS,
        ]
        .into_iter()
        {
            let (_, rect): (NodeId, Rect) = find_button_bounds_by_label(&app, btn_label)
                .unwrap_or_else(|| panic!("[{tag}] missing header button {btn_label}"));
            assert!(
                rect.get_x() >= left_bound - 0.5,
                "[{tag}] header button {btn_label} left {} intrudes into left safe rail {}",
                rect.get_x(),
                left_bound
            );
            assert!(
                rect.get_x() + rect.get_width() <= right_bound + 0.5,
                "[{tag}] header button {btn_label} right {} intrudes into right safe rail {}",
                rect.get_x() + rect.get_width(),
                right_bound
            );
            if safe.get_top() < 72.0 {
                assert!(
                    rect.get_y() >= safe.get_top() - 0.5,
                    "[{tag}] header button {btn_label} top {} intrudes into top safe area {}",
                    rect.get_y(),
                    safe.get_top()
                );
            } else {
                assert!(
                    rect.get_y() + rect.get_height() <= safe.get_top() + 0.5,
                    "[{tag}] top-safe header button {btn_label} bottom {} exceeds tall top safe strip {}",
                    rect.get_y() + rect.get_height(),
                    safe.get_top()
                );
            }
        }
        let (_, comp_rect): (NodeId, Rect) =
            find_node_bounds_by_a11y(&app, "AI chat message composer")
                .unwrap_or_else(|| panic!("[{tag}] missing chat composer"));
        assert!(
            comp_rect.get_x() >= left_bound - 0.5,
            "[{tag}] composer left {} intrudes into left safe rail {}",
            comp_rect.get_x(),
            left_bound
        );
        assert!(
            comp_rect.get_x() + comp_rect.get_width() <= right_bound + 0.5,
            "[{tag}] composer right {} intrudes into right safe rail {}",
            comp_rect.get_x() + comp_rect.get_width(),
            right_bound
        );
        assert!(
            comp_rect.get_y() + comp_rect.get_height() <= bottom_bound + 0.5,
            "[{tag}] composer bottom {} intrudes into bottom safe area {}",
            comp_rect.get_y() + comp_rect.get_height(),
            bottom_bound
        );
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
    let (h_desk_safe, _, _, _): (f32, Edges, f32, f32) = compute_workspace_header_geometry(
        Size::new(1200.0, 800.0),
        SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
        WorkspaceViewportMode::Desktop,
        false,
    );
    assert!(h_desk_safe > SHELL_DESKTOP_HEADER_HEIGHT);
    let (h_desk_top, _, _, _): (f32, Edges, f32, f32) = compute_workspace_header_geometry(
        Size::new(1200.0, 800.0),
        SafeAreaInsets::new(84.0, 0.0, 34.0, 0.0),
        WorkspaceViewportMode::Desktop,
        false,
    );
    assert!((h_desk_top - 84.0).abs() <= 0.5);
    assert_eq!(
        compute_workspace_keyboard_bottom_padding(true, f32::NAN, f32::NAN),
        0.0
    );
}

#[test]
fn voice_call_redesign_controls_minimize_background_switch_restore_and_end_work_first_click() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-call-redesign");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        466,
        678,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_voice_call_open().get_untracked());
    assert!(!state.get_voice_call_minimized().get_untracked());
    assert!(state.get_voice_call_speaker_enabled().get_untracked());
    assert!(state.voice_call_controller().is_speaker_enabled());
    assert!(
        find_button_bounds_by_label(&app, "Send captured speech to model").is_none(),
        "removed paper-airplane button must not be mounted"
    );
    let (min_id, min_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_MINIMIZE)
        .expect("top-left minimize button must be mounted");
    let (_, logo_rect): (NodeId, Rect) = find_node_bounds_by_a11y(&app, VCALL_A11Y_APP_LOGO)
        .expect("top-center HD app logo must be mounted");
    let (_, timer_rect): (NodeId, Rect) = find_node_bounds_by_a11y(&app, VCALL_A11Y_TIMER)
        .expect("live MM:SS call timer must be mounted");
    let (spk_id, spk_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_SPEAKER)
        .expect("bottom-left Speaker button must be mounted");
    let (end_id, end_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_END_CALL)
        .expect("bottom-center End button must be mounted");
    let (mute_id, mute_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_MUTE)
        .expect("bottom-right Mute button must be mounted");
    assert!(min_rect.get_y() >= 59.0 - 0.5);
    assert!(min_rect.get_x() < logo_rect.get_x());
    assert!(timer_rect.get_y() > logo_rect.get_y());
    assert!(spk_rect.get_x() < end_rect.get_x() && end_rect.get_x() < mute_rect.get_x());
    assert!(end_rect.get_y() + end_rect.get_height() <= 678.0 - 34.0 + 0.5);
    let _: bool = state.get_voice_call_elapsed_secs().set(5);
    for tick in 1..=3_u8 {
        let mut s: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
        let _: &mut VoiceCallSnapshot = s
            .set_elapsed_secs(5)
            .set_energy_level(0.2 * f32::from(tick));
        let _: bool = state.get_voice_call_snapshot().set(s);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(
        find_button_bounds_by_label(&app, VCALL_A11Y_MINIMIZE)
            .unwrap()
            .0,
        min_id
    );
    assert_eq!(
        find_button_bounds_by_label(&app, VCALL_A11Y_SPEAKER)
            .unwrap()
            .0,
        spk_id
    );
    assert_eq!(
        find_button_bounds_by_label(&app, VCALL_A11Y_END_CALL)
            .unwrap()
            .0,
        end_id
    );
    assert_eq!(
        find_button_bounds_by_label(&app, VCALL_A11Y_MUTE)
            .unwrap()
            .0,
        mute_id
    );
    assert_eq!(format_voice_call_elapsed(5), "00:05");
    click_center(&mut app, spk_rect);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_voice_call_speaker_enabled().get_untracked());
    assert!(!state.voice_call_controller().is_speaker_enabled());
    click_center(&mut app, spk_rect);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_voice_call_speaker_enabled().get_untracked());
    click_center(&mut app, mute_rect);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_voice_call_snapshot().get_untracked().get_muted());
    click_center(&mut app, mute_rect);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_voice_call_snapshot().get_untracked().get_muted());
    click_center(&mut app, min_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_voice_call_open().get_untracked());
    assert!(state.get_voice_call_minimized().get_untracked());
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_voice_call_open().get_untracked());
    assert!(state.get_voice_call_minimized().get_untracked());
    assert!(state.pop_top_overlay());
    assert!(!state.get_settings_modal_open().get_untracked());
    assert!(state.get_voice_call_open().get_untracked());
    assert!(!state.pop_top_overlay());
    assert!(state.get_voice_call_open().get_untracked());
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let (_, mini_mute_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, VCALL_A11Y_MINI_MUTE)
            .expect("floating mini-pill mute button must be visible when minimized");
    click_center(&mut app, mini_mute_rect);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_voice_call_snapshot().get_untracked().get_muted());
    let (_, mini_pill_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, VCALL_A11Y_MINI_PILL)
            .expect("floating mini-pill restore button must be visible when minimized");
    click_center(&mut app, mini_pill_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_voice_call_open().get_untracked());
    assert!(!state.get_voice_call_minimized().get_untracked());
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let (_, end_rect_after): (NodeId, Rect) =
        find_button_bounds_by_label(&app, VCALL_A11Y_END_CALL)
            .expect("End button must be clickable after restore");
    click_center(&mut app, end_rect_after);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_voice_call_open().get_untracked());
    assert!(!state.get_voice_call_minimized().get_untracked());
    state.minimize_voice_call();
    state.restore_voice_call();
    assert!(!state.get_voice_call_open().get_untracked());
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, mini_end_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_MINI_END)
        .expect("floating mini-pill red End button must be visible");
    click_center(&mut app, mini_end_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_voice_call_open().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn count_visible_buttons_by_label(app: &App, label: &str) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut count: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label() == label
                });
                if !matched {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 2.0
                    && rect.get_height() > 2.0
                {
                    count += 1;
                }
            }
            count
        },
        0,
    )
}

fn find_text_font_size_containing(app: &App, needle: &str) -> Option<f32> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matches_txt: bool = match node.get_kind() {
                    NodeKind::Text(txt) => txt.contains(needle),
                    _ => false,
                };
                if !matches_txt {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 1.0
                    && rect.get_height() > 1.0
                {
                    return Some(node.style_ref().get_text().get_font_size());
                }
            }
            None
        },
        None,
    )
}

fn find_primary_chat_scroll_node(app: &App) -> Option<(NodeId, Rect, f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut best: Option<(NodeId, Rect, f32, f32)> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() || !matches!(node.get_kind(), NodeKind::ScrollView) {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let Some(rect) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if rect.get_width() < 200.0 || rect.get_height() < 150.0 {
                    continue;
                }
                let lb: LayoutBox = node.get_layout_box();
                let sy: f32 = lb.get_scroll_offset().get_y();
                let max_sy: f32 =
                    (lb.get_content_size().get_height() - lb.get_bounds().get_height()).max(0.0);
                if best
                    .as_ref()
                    .is_none_or(|b: &(NodeId, Rect, f32, f32)| max_sy > b.3)
                {
                    best = Some((nid, rect, sy, max_sy));
                }
            }
            best
        },
        None,
    )
}

#[test]
fn scroll_auto_hide_hides_top_toolbar_removes_reveal_btn_and_preserves_safe_areas() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("req4-scroll-auto-hide-safe");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let safe: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        466,
        678,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_initial_scale(3.0).set_safe_area(safe);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    for idx in 0..12 {
        state.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            format!("Safe area scroll message {idx} checking chrome auto hide."),
            Vec::new(),
        );
    }
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_button_bounds_by_label(&app, SHELL_BTN_HISTORY).is_some(),
        "header must be visible initially"
    );
    assert!(
        find_button_bounds_by_label(&app, CHAT_RUN_DETAILS_TOGGLE_A11Y).is_none(),
        "Run Details toggle must be removed from the chat surface"
    );
    state.handle_chat_scroll(0.0, 0.0, false, false);
    state.handle_chat_scroll(72.0, 72.0, false, false);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_chrome_hidden().get_untracked());
    assert!(
        find_button_bounds_by_label(&app, SHELL_BTN_HISTORY).is_none(),
        "shell header must hide when chrome_hidden is true"
    );
    assert!(
        find_node_bounds_by_a11y(&app, "AI chat message composer").is_none(),
        "composer dock must hide when chrome_hidden is true"
    );
    assert!(
        find_text_font_size_containing(&app, "Show Controls").is_none(),
        "floating bottom Show Controls reveal button must be completely removed"
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    let errors: Vec<String> = report
        .get_findings()
        .iter()
        .filter(|f: &&UiAnomalyFinding| f.get_severity() == UiAnomalySeverity::Error)
        .map(|f: &UiAnomalyFinding| format!("{f:?}"))
        .collect();
    assert!(
        errors.is_empty(),
        "hidden chrome with iOS safe areas must have zero SafeAreaCollision anomalies: {errors:#?}"
    );
    let (_, scroll_rect, _, _): (NodeId, Rect, f32, f32) =
        find_primary_chat_scroll_node(&app).expect("chat scroll view must remain mounted");
    assert!(
        scroll_rect.get_y() >= safe.get_top() - 0.5,
        "hidden chrome chat scroll top {} must stay clear of top safe area {}",
        scroll_rect.get_y(),
        safe.get_top()
    );
    assert!(
        scroll_rect.get_y() + scroll_rect.get_height() <= 678.0 - safe.get_bottom() + 0.5,
        "hidden chrome chat scroll bottom {} must stay clear of bottom safe area {}",
        scroll_rect.get_y() + scroll_rect.get_height(),
        678.0 - safe.get_bottom()
    );
    state.handle_chat_scroll(32.0, -40.0, false, false);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_chrome_hidden().get_untracked());
    let (_, hdr_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, SHELL_BTN_HISTORY).expect("revealed header");
    assert!(find_button_bounds_by_label(&app, CHAT_RUN_DETAILS_TOGGLE_A11Y).is_none());
    let (_, comp_rect): (NodeId, Rect) =
        find_node_bounds_by_a11y(&app, "AI chat message composer").expect("revealed composer");
    let (_, revealed_scroll_rect, _, _): (NodeId, Rect, f32, f32) =
        find_primary_chat_scroll_node(&app).expect("revealed chat scroll view");
    assert!(
        (revealed_scroll_rect.get_y() - scroll_rect.get_y()).abs() <= 0.1
            && (revealed_scroll_rect.get_height() - scroll_rect.get_height()).abs() <= 0.1,
        "floating chrome reveal must cause 0.0px scroll viewport jump: before={scroll_rect:?} after={revealed_scroll_rect:?}"
    );
    assert!(
        hdr_rect.get_y() >= safe.get_top() - 0.5
            && comp_rect.get_y() + comp_rect.get_height() <= 678.0 - safe.get_bottom() + 0.5,
        "revealed floating header ({hdr_rect:?}) and composer ({comp_rect:?}) must respect safe areas"
    );
    let revealed_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        revealed_report.get_error_count(),
        0,
        "re-revealed chrome must have zero occlusion or layout errors: {:?}",
        revealed_report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn approval_gate_command_renders_exactly_once_and_deduplicates_across_state() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("req5-approval-dedup");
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
    let gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "appr-dedup-001".to_string(),
        title: "Approval Required".to_string(),
        command_or_path: "rm -rf /tmp/unique-dedup-cmd".to_string(),
        risk_summary: "Destructive command".to_string(),
        allow_yolo_shortcut: true,
    };
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Awaiting approval.".to_string(),
        vec![gate.clone(), gate],
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let approve_lbl: &str = t(
        state.active_locale_untracked(),
        I18N_KEY_APPROVAL_ALLOW_ONCE,
    );
    let approve_btn_count: usize = count_visible_buttons_by_label(&app, approve_lbl);
    assert_eq!(
        approve_btn_count, 1,
        "pending approval gate must render exactly ONCE (not duplicated inline + dock)"
    );
    assert!(state.is_chrome_force_visible());
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Second emission with identical approval_id.".to_string(),
        vec![DynamicUiBlock::ApprovalGate {
            approval_id: "appr-dedup-001".to_string(),
            title: "Approval Required".to_string(),
            command_or_path: "rm -rf /tmp/unique-dedup-cmd".to_string(),
            risk_summary: "Destructive command".to_string(),
            allow_yolo_shortcut: true,
        }],
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(count_visible_buttons_by_label(&app, approve_lbl), 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_scroll_preserves_history_position_on_incoming_messages_and_streaming() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("req6-preserve-scroll");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        900,
        640,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    for idx in 0..24 {
        state.push_chat_turn(
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT,
            format!("History paragraph {idx}: line one\nline two\nline three for scroll range."),
            Vec::new(),
        );
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let (scroll_nid, scroll_rect, _, max_sy): (NodeId, Rect, f32, f32) =
        find_primary_chat_scroll_node(&app).expect("scrollable chat view");
    assert!(
        max_sy > 150.0,
        "chat timeline must overflow vertically (max_sy={max_sy})"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = scroll_rect.get_x() + scroll_rect.get_width() * 0.5;
    let cy: f32 = scroll_rect.get_y() + scroll_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -180.0)));
    let _: FrameStats = settle_app_animations(&mut app);
    let sy_after_up: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_nid)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        sy_after_up < max_sy - 60.0,
        "upward scroll must move away from bottom (sy={sy_after_up}, max={max_sy})"
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Brand new incoming assistant message while user reads history.".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let sy_after_msg: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_nid)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        (sy_after_msg - sy_after_up).abs() <= 4.0,
        "incoming message must NOT jump scroll to bottom while reading history (before={sy_after_up}, after={sy_after_msg})"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_auto_scroll_stickiness_tracks_viewport_and_scroll_delta() {
    assert!(update_chat_auto_scroll_stickiness(false, 0.0, 0.0, -10.0));
    assert!(!update_chat_auto_scroll_stickiness(
        true, 100.0, 500.0, -10.0
    ));
    assert!(update_chat_auto_scroll_stickiness(
        false, 480.0, 500.0, 12.0
    ));
    assert!(update_chat_auto_scroll_stickiness(true, 460.0, 500.0, 0.0));
    assert!(update_chat_auto_scroll_stickiness(true, 200.0, 500.0, 0.0));
    assert!(!update_chat_auto_scroll_stickiness(
        true, 480.0, 500.0, -1.0
    ));
}

#[test]
fn keyboard_dismiss_bottom_clearance_is_monotonic_without_upward_flash() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let safe_bottom: f32 = 34.0;
    let kb_steps: [(bool, f32, f32); 5] = [
        (true, 300.0, 300.0),
        (true, 120.0, 120.0),
        (true, 40.0, 40.0),
        (true, 20.0, 34.0),
        (false, 0.0, 34.0),
    ];
    let mut prev_total: f32 = f32::INFINITY;
    for (kb_vis, kb_h, expected_total) in kb_steps.into_iter() {
        let shell_pad: f32 = compute_workspace_keyboard_bottom_padding(kb_vis, kb_h, safe_bottom);
        let total_bottom: f32 = shell_pad + safe_bottom;
        assert!(
            (total_bottom - expected_total).abs() <= 0.01,
            "kb_vis={kb_vis} kb_h={kb_h}: expected total={expected_total}, got {total_bottom}"
        );
        assert!(
            total_bottom <= prev_total + 0.01,
            "keyboard dismiss must be strictly monotonic non-increasing (prev={prev_total}, cur={total_bottom})"
        );
        prev_total = total_bottom;
    }
    let ws: PathBuf = make_app_temp_dir("req8-kb-no-flash");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        466,
        678,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(59.0, 0.0, safe_bottom, 0.0));
    let (mut app, _state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, closed_comp): (NodeId, Rect) =
        find_node_bounds_by_a11y(&app, "AI chat message composer").unwrap();
    let closed_bottom: f32 = closed_comp.get_y() + closed_comp.get_height();
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 300.0,
    });
    let _: FrameStats = settle_app_animations(&mut app);
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 20.0,
    });
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, low_kb_comp): (NodeId, Rect) =
        find_node_bounds_by_a11y(&app, "AI chat message composer").unwrap();
    let low_kb_bottom: f32 = low_kb_comp.get_y() + low_kb_comp.get_height();
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, final_comp): (NodeId, Rect) =
        find_node_bounds_by_a11y(&app, "AI chat message composer").unwrap();
    let final_bottom: f32 = final_comp.get_y() + final_comp.get_height();
    assert!(
        (low_kb_bottom - closed_bottom).abs() <= 1.0,
        "at kb_h=20 < safe_bottom=34, composer bottom {low_kb_bottom} must NOT dip below closed safe bottom {closed_bottom}"
    );
    assert!(
        (final_bottom - low_kb_bottom).abs() <= 1.0,
        "flipping kb_vis true->false at kb_h<safe_bottom must NOT flash composer upward (low={low_kb_bottom}, final={final_bottom})"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_call_audio_route_hooks_reflect_bluetooth_and_headphones_without_false_speaker_label() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let active_hw: Arc<AtomicU8> = Arc::new(AtomicU8::new(3));
    let q_hw: Arc<AtomicU8> = Arc::clone(&active_hw);
    let s_hw: Arc<AtomicU8> = Arc::clone(&active_hw);
    VoiceEngineHandle::register_platform_audio_output_route_hooks(
        Some(Arc::new(move || {
            let route: AudioOutputRoute = match q_hw.load(Ordering::Acquire) {
                1 => AudioOutputRoute::Earpiece,
                2 => AudioOutputRoute::Headphones,
                3 => AudioOutputRoute::Bluetooth,
                _ => AudioOutputRoute::Speaker,
            };
            Some(route)
        })),
        Some(Arc::new(move |target: AudioOutputRoute| {
            let code: u8 = match target {
                AudioOutputRoute::Speaker => 0,
                AudioOutputRoute::Earpiece => 1,
                AudioOutputRoute::Headphones => 2,
                AudioOutputRoute::Bluetooth => 3,
            };
            s_hw.store(code, Ordering::Release);
            Some(target)
        })),
    );
    let ws: PathBuf = make_app_temp_dir("voice-audio-route-hooks");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        430,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_voice_call_audio_route().get_untracked(),
        AudioOutputRoute::Bluetooth
    );
    let active_loc: AppLocale = state.active_locale_untracked();
    let expected_bt_lbl: &str = t(active_loc, I18N_KEY_VOICE_BTN_BLUETOOTH);
    let expected_hp_lbl: &str = t(active_loc, I18N_KEY_VOICE_BTN_HEADPHONES);
    let (bt_icon, bt_lbl): (&'static str, &'static str) =
        resolve_audio_route_icon_and_label(AudioOutputRoute::Bluetooth, AppLocale::ZhCn);
    assert_eq!(bt_icon, ICON_KEY_BLUETOOTH);
    assert_ne!(bt_lbl, t(AppLocale::ZhCn, I18N_KEY_VOICE_BTN_SPEAKER));
    assert!(find_text_font_size_containing(&app, expected_bt_lbl).is_some());
    let _: AudioOutputRoute = state.set_voice_call_audio_route(AudioOutputRoute::Headphones);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_voice_call_audio_route().get_untracked(),
        AudioOutputRoute::Headphones
    );
    assert!(find_text_font_size_containing(&app, expected_hp_lbl).is_some());
    let _: AudioOutputRoute = state.cycle_voice_call_audio_route();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_voice_call_audio_route().get_untracked(),
        AudioOutputRoute::Speaker
    );
    assert!(state.get_voice_call_speaker_enabled().get_untracked());
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_call_overlay_zero_layout_jitter_on_speaker_and_mute_toggle() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker);
    let ws: PathBuf = make_app_temp_dir("voice-zero-jitter");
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
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let labels: [&str; 6] = [
        "Live voice energy orb",
        VCALL_A11Y_TIMER,
        VCALL_A11Y_MINIMIZE,
        VCALL_A11Y_SPEAKER,
        VCALL_A11Y_END_CALL,
        VCALL_A11Y_MUTE,
    ];
    let baseline: Vec<Rect> = labels
        .iter()
        .map(|lbl: &&str| find_node_bounds_by_a11y(&app, lbl).unwrap().1)
        .collect();
    state.toggle_voice_call_speaker();
    let _: FrameStats = app.step_frame().unwrap();
    for (idx, lbl) in labels.iter().enumerate() {
        let cur: Rect = find_node_bounds_by_a11y(&app, lbl).unwrap().1;
        let base: Rect = baseline[idx];
        assert!(
            (cur.get_x() - base.get_x()).abs() <= 0.01
                && (cur.get_y() - base.get_y()).abs() <= 0.01
                && (cur.get_width() - base.get_width()).abs() <= 0.01
                && (cur.get_height() - base.get_height()).abs() <= 0.01,
            "speaker toggle jittered {lbl}: base={base:?} cur={cur:?}"
        );
    }
    state.toggle_voice_call_mute();
    let _: FrameStats = app.step_frame().unwrap();
    for (idx, lbl) in labels.iter().enumerate() {
        let cur: Rect = find_node_bounds_by_a11y(&app, lbl).unwrap().1;
        let base: Rect = baseline[idx];
        assert!(
            (cur.get_x() - base.get_x()).abs() <= 0.01
                && (cur.get_y() - base.get_y()).abs() <= 0.01
                && (cur.get_width() - base.get_width()).abs() <= 0.01
                && (cur.get_height() - base.get_height()).abs() <= 0.01,
            "mute toggle jittered {lbl}: base={base:?} cur={cur:?}"
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_call_mini_pill_drag_clamps_to_safe_area_suppresses_restore_and_persists() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let clamped_nan: (f32, f32) = clamp_mini_pill_position(
        (f32::NAN, f32::INFINITY),
        Size::new(390.0, 844.0),
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        Size::new(180.0, 40.0),
    );
    assert!(clamped_nan.0.is_finite() && clamped_nan.1.is_finite());
    assert!(clamped_nan.0 >= 8.0 && clamped_nan.1 >= 67.0);
    let clamped_tiny: (f32, f32) = clamp_mini_pill_position(
        (-50.0, 9999.0),
        Size::new(120.0, 200.0),
        SafeAreaInsets::new(40.0, 10.0, 20.0, 10.0),
        Size::new(180.0, 40.0),
    );
    assert!(clamped_tiny.0.is_finite() && clamped_tiny.1.is_finite());
    let ws: PathBuf = make_app_temp_dir("voice-mini-pill-drag");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        430,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, init_rect): (NodeId, Rect) = find_button_bounds_by_label(&app, VCALL_A11Y_MINI_PILL)
        .expect("minimized voice call pill must be mounted");
    let sx: f32 = init_rect.get_x() + init_rect.get_width() * 0.5;
    let sy: f32 = init_rect.get_y() + init_rect.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(sx, sy)));
    for step in 1..=6_u8 {
        let nx: f32 = sx - f32::from(step) * 8.0;
        let ny: f32 = sy + f32::from(step) * 10.0;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(nx, ny)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let ex: f32 = sx - 48.0;
    let ey: f32 = sy + 60.0;
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(ex, ey)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        state.get_voice_call_minimized().get_untracked(),
        "dragging >= 6px must NOT trigger restore_voice_call()"
    );
    let saved_pos: (f32, f32) = state
        .get_voice_call_mini_pill_pos()
        .get_untracked()
        .expect("dragged mini-pill position must be persisted");
    assert!(saved_pos.1 > init_rect.get_y() + 20.0);
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_voice_call_mini_pill_pos().get_untracked(),
        Some(saved_pos)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn find_bounds_by_label_and_role(app: &App, label: &str, role: A11yRole) -> Vec<(NodeId, Rect)> {
    let mut found: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut matches: Vec<(NodeId, Rect)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == role && a.get_label() == label);
                if !matched {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 2.0
                    && rect.get_height() > 2.0
                {
                    matches.push((nid, rect));
                }
            }
            matches
        },
        Vec::new(),
    );
    found.sort_by(|a: &(NodeId, Rect), b: &(NodeId, Rect)| a.1.get_y().total_cmp(&b.1.get_y()));
    found
}

fn find_text_node_containing(app: &App, needle: &str) -> Option<NodeId> {
    find_text_node_containing_in_subtree(app, needle, None)
}

fn find_text_node_containing_in_subtree(
    app: &App,
    needle: &str,
    root: Option<NodeId>,
) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matches_txt: bool = match node.get_kind() {
                    NodeKind::Text(txt) => txt.contains(needle),
                    _ => false,
                };
                if !matches_txt {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let in_scope: bool = root.is_none_or(|scope: NodeId| {
                    let mut cursor: Option<NodeId> = Some(nid);
                    while let Some(current) = cursor {
                        let current_id: NodeId = current;
                        if current_id == scope {
                            return true;
                        }
                        cursor = tree.get_node(current_id).and_then(SceneNode::parent_id);
                    }
                    false
                });
                if in_scope && tree.node_screen_bounds(nid).is_some() {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn find_ancestor_with_background(app: &App, node: NodeId) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut cursor: Option<NodeId> = Some(node);
            while let Some(current) = cursor {
                let current_id: NodeId = current;
                let entry: &SceneNode = tree.get_node(current_id)?;
                if entry.paint_ref().background_color().is_some() {
                    return Some(current_id);
                }
                cursor = entry.parent_id();
            }
            None
        },
        None,
    )
}

fn node_background(app: &App, node: NodeId) -> Option<Color> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .and_then(|n: &SceneNode| n.paint_ref().background_color())
        },
        None,
    )
}

fn node_hover_background(app: &App, node: NodeId) -> Option<Color> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .and_then(SceneNode::hover_paint)
                .and_then(|paint: PaintStyle| paint.background_color())
        },
        None,
    )
}

fn node_text_color(app: &App, node: NodeId) -> Option<Color> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .map(|n: &SceneNode| n.style_ref().get_text().get_color())
        },
        None,
    )
}

fn node_hovered(app: &App, node: NodeId) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .is_some_and(|n: &SceneNode| n.get_interaction().get_hovered())
        },
        false,
    )
}

fn dispatch_pointer_move(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
}

fn dispatch_pointer_down(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(x, y)));
}

fn dispatch_pointer_up(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(x, y)));
}

fn clone_node_handler(app: &App, node: NodeId, kind: &EventKind) -> Option<EventHandler> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .and_then(|n: &SceneNode| n.get_handlers().handler_for(kind))
        },
        None,
    )
}

#[test]
fn concurrent_mini_pills_hover_isolate_actions_drag_and_follow_live_theme_and_title() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-concurrent-mini-pills");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        430,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let first_id: String = state.get_active_thread_id().get_untracked();
    assert!(state.rename_thread(&first_id, "First concurrent call"));
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let second_id: String = state.create_new_thread();
    assert!(state.rename_thread(&second_id, "Second concurrent call"));
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let sessions: Vec<VoiceCallSessionSummary> = state.get_voice_call_sessions().get_untracked();
    assert_eq!(sessions.len(), 2);
    assert!(
        sessions
            .iter()
            .all(|s: &VoiceCallSessionSummary| !s.get_is_expanded())
    );
    let restores: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Button);
    let mutes: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_MUTE, A11yRole::Button);
    let ends: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_END, A11yRole::Button);
    assert_eq!(restores.len(), 2);
    assert_eq!(mutes.len(), 2);
    assert_eq!(ends.len(), 2);
    assert!(restores[0].1.get_y() + restores[0].1.get_height() < restores[1].1.get_y());
    for (idx, (mute_id, mute_rect)) in mutes.iter().enumerate() {
        assert!(node_hover_background(&app, *mute_id).is_some());
        let cx: f32 = mute_rect.get_x() + mute_rect.get_width() * 0.5;
        let cy: f32 = mute_rect.get_y() + mute_rect.get_height() * 0.5;
        dispatch_pointer_move(&mut app, cx, cy);
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(node_hovered(&app, *mute_id), "mini mute {idx} must hover");
        assert!(node_hover_background(&app, ends[idx].0).is_some());
        dispatch_pointer_move(&mut app, 1.0, 1.0);
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(
            !node_hovered(&app, *mute_id),
            "mini mute {idx} must unhover"
        );
    }
    let first_restore: Rect = restores[0].1;
    let first_cx: f32 = first_restore.get_x() + first_restore.get_width() * 0.5;
    let first_cy: f32 = first_restore.get_y() + first_restore.get_height() * 0.5;
    dispatch_pointer_up(&mut app, first_cx, first_cy);
    dispatch_pointer_down(&mut app, first_cx, first_cy);
    dispatch_pointer_move(&mut app, first_cx + 2.0, first_cy + 1.0);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        state
            .get_voice_call_mini_pill_pos()
            .get_untracked()
            .is_none()
    );
    dispatch_pointer_move(&mut app, first_cx - 36.0, first_cy + 28.0);
    let _: FrameStats = app.step_frame().unwrap();
    dispatch_pointer_up(&mut app, first_cx - 36.0, first_cy + 28.0);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_voice_call_minimized().get_untracked());
    assert!(
        state
            .get_voice_call_mini_pill_pos()
            .get_untracked()
            .is_some()
    );
    let groups: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Group);
    assert_eq!(groups.len(), 1);
    let group_rect: Rect = groups[0].1;
    let current_restores: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Button);
    let gap_x: f32 = group_rect.get_x() + group_rect.get_width() * 0.5;
    let gap_y: f32 = (current_restores[0].1.get_y()
        + current_restores[0].1.get_height()
        + current_restores[1].1.get_y())
        * 0.5;
    dispatch_pointer_move(&mut app, gap_x, gap_y);
    dispatch_pointer_up(&mut app, gap_x, gap_y);
    dispatch_pointer_down(&mut app, gap_x, gap_y);
    dispatch_pointer_up(&mut app, gap_x, gap_y);
    let before_group_drag: (f32, f32) = state
        .get_voice_call_mini_pill_pos()
        .get_untracked()
        .expect("inner pill drag must persist a position");
    dispatch_pointer_down(&mut app, gap_x, gap_y);
    dispatch_pointer_move(&mut app, gap_x + 2.0, gap_y + 1.0);
    dispatch_pointer_move(&mut app, gap_x - 30.0, gap_y + 24.0);
    let _: FrameStats = app.step_frame().unwrap();
    dispatch_pointer_up(&mut app, gap_x - 30.0, gap_y + 24.0);
    let _: FrameStats = app.step_frame().unwrap();
    let after_group_drag: (f32, f32) = state
        .get_voice_call_mini_pill_pos()
        .get_untracked()
        .expect("outer pill drag must persist a position");
    assert_ne!(before_group_drag, after_group_drag);
    assert!(state.get_voice_call_minimized().get_untracked());
    let second_title_node: NodeId =
        find_text_node_containing_in_subtree(&app, "Second con", Some(groups[0].0))
            .expect("second session badge inside mini pill");
    let item_row: NodeId = find_ancestor_with_background(&app, current_restores[1].0)
        .expect("mini pill item row background");
    let badge_row: NodeId = find_ancestor_with_background(&app, second_title_node)
        .expect("mini pill session badge background");
    let item_bg_before: Option<Color> = node_background(&app, item_row);
    let badge_bg_before: Option<Color> = node_background(&app, badge_row);
    let title_color_before: Option<Color> = node_text_color(&app, second_title_node);
    let mute_hover_before: Option<Color> = node_hover_background(&app, mutes[1].0);
    let end_hover_before: Option<Color> = node_hover_background(&app, ends[1].0);
    assert!(item_bg_before.is_some() && badge_bg_before.is_some());
    assert!(
        title_color_before.is_some() && mute_hover_before.is_some() && end_hover_before.is_some()
    );
    state.toggle_theme_mode();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_ne!(item_bg_before, node_background(&app, item_row));
    assert_ne!(badge_bg_before, node_background(&app, badge_row));
    assert_ne!(title_color_before, node_text_color(&app, second_title_node));
    assert_ne!(mute_hover_before, node_hover_background(&app, mutes[1].0));
    assert_ne!(end_hover_before, node_hover_background(&app, ends[1].0));
    let mut renamed_sessions: Vec<VoiceCallSessionSummary> =
        state.get_voice_call_sessions().get_untracked();
    let second_summary: &mut VoiceCallSessionSummary = renamed_sessions
        .iter_mut()
        .find(|s: &&mut VoiceCallSessionSummary| s.get_thread_id() == &second_id)
        .expect("second session summary");
    let _: &mut VoiceCallSessionSummary =
        second_summary.set_thread_title("Renamed live call".to_string());
    let _: bool = state.get_voice_call_sessions().set(renamed_sessions);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_text_node_containing_in_subtree(&app, "Renamed live", Some(groups[0].0)).is_some()
    );
    let current_mutes: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_MUTE, A11yRole::Button);
    click_center(&mut app, current_mutes[1].1);
    let _: FrameStats = settle_app_animations(&mut app);
    let muted_sessions: Vec<VoiceCallSessionSummary> =
        state.get_voice_call_sessions().get_untracked();
    assert!(
        !muted_sessions
            .iter()
            .find(|s: &&VoiceCallSessionSummary| s.get_thread_id() == &first_id)
            .expect("first session")
            .get_muted()
    );
    assert!(
        muted_sessions
            .iter()
            .find(|s: &&VoiceCallSessionSummary| s.get_thread_id() == &second_id)
            .expect("second session")
            .get_muted()
    );
    let current_ends: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_END, A11yRole::Button);
    click_center(&mut app, current_ends[0].1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.has_voice_call_for_thread(&first_id));
    assert!(state.has_voice_call_for_thread(&second_id));
    assert_eq!(state.get_voice_call_sessions().get_untracked().len(), 1);
    let remaining_restore: Rect =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Button)[0].1;
    click_center(&mut app, remaining_restore);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_voice_call_minimized().get_untracked());
    assert_eq!(state.get_active_thread_id().get_untracked(), second_id);
    assert!(find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Group).is_empty());
    state.end_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mini_pill_remount_restores_saved_position_and_empty_badge_uses_fallback() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-mini-pill-remount");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        430,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let mut fallback_sessions: Vec<VoiceCallSessionSummary> =
        state.get_voice_call_sessions().get_untracked();
    let _: &mut VoiceCallSessionSummary =
        fallback_sessions[0].set_thread_title(" \t\n ".to_string());
    let _: bool = state.get_voice_call_sessions().set(fallback_sessions);
    let _: FrameStats = settle_app_animations(&mut app);
    let fallback_label: &str = t(
        state.active_locale_untracked(),
        I18N_KEY_VOICE_SESSION_FALLBACK,
    );
    assert!(find_text_node_containing(&app, fallback_label).is_some());
    let _: bool = state
        .get_voice_call_mini_pill_pos()
        .set(Some((250.0, 500.0)));
    let mount_state: AgentClientState = state.clone();
    let _: NodeId = app.mount(move || {
        view! {
            AgentWorkspaceRoot {
                state: mount_state.clone()
            }
        }
    });
    let _: FrameStats = settle_app_animations(&mut app);
    let groups: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Group);
    assert_eq!(groups.len(), 1);
    assert!(
        (groups[0].1.get_x() - 236.0).abs() <= 0.5,
        "remounted pill x={}",
        groups[0].1.get_x()
    );
    assert!((groups[0].1.get_y() - 500.0).abs() <= 0.5);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 320, 568, 3.0));
    let _: FrameStats = settle_app_animations(&mut app);
    let clamped_groups: Vec<(NodeId, Rect)> =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Group);
    assert_eq!(clamped_groups.len(), 1);
    assert!((clamped_groups[0].1.get_x() - 68.0).abs() <= 0.5);
    assert!(clamped_groups[0].1.get_y() + clamped_groups[0].1.get_height() <= 568.0 - 34.0 + 0.5);
    state.end_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn disposed_mini_pill_drag_callbacks_use_finite_safe_fallback_geometry() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-mini-pill-stale-drag");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        430,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let group: NodeId =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Group)[0].0;
    let restore: NodeId =
        find_bounds_by_label_and_role(&app, VCALL_A11Y_MINI_PILL, A11yRole::Button)[0].0;
    let down_handler: Option<EventHandler> =
        clone_node_handler(&app, restore, &EventKind::PointerDown(Point::default()));
    let move_handler: Option<EventHandler> =
        clone_node_handler(&app, restore, &EventKind::PointerMove(Point::default()));
    let up_handler: Option<EventHandler> =
        clone_node_handler(&app, restore, &EventKind::PointerUp(Point::default()));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.dispose_subtree(group);
        },
        (),
    );
    let down: EventHandler = down_handler.expect("restore pointer-down handler");
    let move_cb: EventHandler = move_handler.expect("restore pointer-move handler");
    let up: EventHandler = up_handler.expect("restore pointer-up handler");
    let down_event: Event = Event::new(restore, EventKind::PointerDown(Point::new(100.0, 100.0)));
    let move_event: Event = Event::new(restore, EventKind::PointerMove(Point::new(140.0, 160.0)));
    let up_event: Event = Event::new(restore, EventKind::PointerUp(Point::new(140.0, 160.0)));
    down.borrow_mut()(&down_event);
    move_cb.borrow_mut()(&move_event);
    up.borrow_mut()(&up_event);
    let saved: (f32, f32) = state
        .get_voice_call_mini_pill_pos()
        .get_untracked()
        .expect("stale drag must still persist fallback position");
    assert!(saved.0.is_finite() && saved.1.is_finite());
    assert!(saved.0 >= VCALL_MINI_EDGE_MARGIN_PX && saved.1 >= 67.0);
    assert!(saved.0 <= 430.0 - VCALL_MINI_FALLBACK_W_PX - VCALL_MINI_EDGE_MARGIN_PX);
    assert!(saved.1 <= 844.0 - 34.0 - VCALL_MINI_FALLBACK_H_PX - VCALL_MINI_EDGE_MARGIN_PX);
    state.end_voice_call();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mobile_web_bottom_only_safe_area_keeps_top_header_flush_at_zero() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let bottom_only_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 0.0, 34.0, 0.0);
    let (mob_h, mob_pad, mob_div_l, mob_div_r): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry(
            Size::new(390.0, 750.0),
            bottom_only_safe,
            WorkspaceViewportMode::Mobile,
            false,
        );
    assert!(
        mob_pad.get_top().abs() <= 0.01,
        "bottom-only mobile web safe area must have 0 top padding, got {:?}",
        mob_pad
    );
    assert!(
        mob_pad.get_bottom().abs() <= 0.01,
        "bottom-only mobile web safe area must have 0 bottom padding, got {:?}",
        mob_pad
    );
    assert!(
        (mob_pad.get_left() - SPACE_SM).abs() <= 0.01
            && (mob_pad.get_right() - SPACE_SM).abs() <= 0.01,
        "bottom-only mobile web safe area must keep SPACE_SM side padding, got {:?}",
        mob_pad
    );
    assert!(mob_div_l.abs() <= 0.01 && mob_div_r.abs() <= 0.01);
    let expected_mob_h: f32 = MOBILE_HEADER_HEIGHT.max(SHELL_MOBILE_TOUCH_TARGET_PX + 4.0);
    assert!(
        (mob_h - expected_mob_h).abs() <= 0.5,
        "bottom-only mobile web header height must stay compact without top gap, got {mob_h}"
    );
    let (desk_h, desk_pad, _, _): (f32, Edges, f32, f32) = compute_workspace_header_geometry(
        Size::new(1280.0, 800.0),
        bottom_only_safe,
        WorkspaceViewportMode::Desktop,
        false,
    );
    assert!(desk_pad.get_top().abs() <= 0.01);
    assert!((desk_h - SHELL_DESKTOP_HEADER_HEIGHT).abs() <= 0.5);
    let (notch_h, notch_pad, _, _): (f32, Edges, f32, f32) = compute_workspace_header_geometry(
        Size::new(390.0, 844.0),
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        WorkspaceViewportMode::Mobile,
        false,
    );
    assert!(
        notch_pad.get_top() >= 47.0 && notch_h >= 47.0 + SHELL_MOBILE_TOUCH_TARGET_PX,
        "real top notch safe area must remain protected: h={notch_h}, pad={notch_pad:?}"
    );
    let (_, land_pad, _, _): (f32, Edges, f32, f32) = compute_workspace_header_geometry(
        Size::new(844.0, 390.0),
        SafeAreaInsets::new(0.0, 44.0, 21.0, 44.0),
        WorkspaceViewportMode::Tablet,
        false,
    );
    assert!(
        land_pad.get_top() > 0.0 && land_pad.get_left() >= 44.0 && land_pad.get_right() >= 44.0,
        "real landscape side safe area must preserve corner and side clearance: {land_pad:?}"
    );
    let ws: PathBuf = make_app_temp_dir("mobile-web-flush-top-header");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Web,
        RenderMode::Software,
        390,
        750,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_initial_scale(3.0).set_safe_area(bottom_only_safe);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    let errors: Vec<String> = report
        .get_findings()
        .iter()
        .filter(|f: &&UiAnomalyFinding| f.get_severity() == UiAnomalySeverity::Error)
        .map(|f: &UiAnomalyFinding| format!("{f:?}"))
        .collect();
    assert!(
        errors.is_empty(),
        "mobile web layout anomalies: {errors:#?}"
    );
    for btn_label in [
        SHELL_BTN_HISTORY,
        SHELL_BTN_HOME_CHAT,
        SHELL_BTN_NEW_CHAT,
        SHELL_BTN_MORE_ACTIONS,
    ]
    .into_iter()
    {
        let (_, rect): (NodeId, Rect) = find_button_bounds_by_label(&app, btn_label)
            .unwrap_or_else(|| panic!("missing mobile web header button {btn_label}"));
        let max_centered_y: f32 = ((mob_h - rect.get_height()) * 0.5).max(0.0) + 1.0;
        assert!(
            rect.get_y() <= max_centered_y,
            "mobile web header button {btn_label} must sit flush near y=0 without blank top gap, got y={}",
            rect.get_y()
        );
        assert!(
            rect.get_y() + rect.get_height() <= mob_h + 0.5,
            "mobile web header button {btn_label} bottom {} exceeds header height {mob_h}",
            rect.get_y() + rect.get_height()
        );
    }
    let (_, hist_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, SHELL_BTN_HISTORY).expect("mobile web history button");
    assert!(
        hist_rect.get_x() <= SPACE_SM + 1.0,
        "mobile web history button must not receive curved-bezel side inset, got x={}",
        hist_rect.get_x()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn v0102_chat_selection_attachment_send_disabled_cursor_locales_and_nonblocking_remote() {
    fn collect_all_scene_nodes(tree: &SceneTree) -> Vec<NodeId> {
        let mut out: Vec<NodeId> = Vec::new();
        let mut stack: Vec<NodeId> = vec![tree.get_root()];
        while let Some(nid) = stack.pop() {
            out.push(nid);
            stack.extend(tree.children_vec(nid));
        }
        out
    }
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("v0102-ux-fixes");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let big_file: PathBuf = ws.join("large_log.txt");
    fs::write(&big_file, "A".repeat(200_000)).unwrap();
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let prefs: UserPreferences = state.get_user_preferences().get_untracked();
    assert_eq!(prefs.get_auto_compact_threshold_pct(), 90);
    assert_eq!(prefs.get_auto_compact_keep_ratio_pct(), 10);
    assert_eq!(prefs.get_max_subagents(), 8);
    assert_eq!(prefs.get_max_tool_calls(), 1_024_000);
    assert!(t(AppLocale::ZhCn, I18N_KEY_SHELL_PICKER_PAIR_NEW).contains("设备"));
    assert!(t(AppLocale::En, I18N_KEY_SHELL_PICKER_PAIR_NEW).contains("Device"));
    assert!(!t(AppLocale::En, I18N_KEY_SETTINGS_FIELD_MAX_TOOL_CALLS).is_empty());
    assert!(!t(AppLocale::ZhCn, I18N_KEY_SETTINGS_FIELD_MAX_TOOL_CALLS).is_empty());
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Selectable reply text\n<!-- SWARM_CANCELLED -->".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let has_selectable_leaf: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_all_scene_nodes(tree)
                .into_iter()
                .any(|nid: NodeId| {
                    tree.get_node(nid).is_some_and(|n: &SceneNode| {
                        matches!(n.get_kind(), NodeKind::Text(txt) if txt.contains("Selectable reply text"))
                            && n.style_ref().get_text().text_select_mode()
                                == Some(TextSelectMode::SelectAndCopy)
                    })
                })
        },
        false,
    );
    assert!(
        has_selectable_leaf,
        "assistant chat leaf text node must explicitly set TextSelectMode::SelectAndCopy"
    );
    let sentinel_leaked: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_all_scene_nodes(tree)
                .into_iter()
                .any(|nid: NodeId| {
                    tree.get_node(nid).is_some_and(|n: &SceneNode| {
                        matches!(n.get_kind(), NodeKind::Text(txt) if txt.contains("SWARM_CANCELLED"))
                    })
                })
        },
        false,
    );
    assert!(
        !sentinel_leaked,
        "SWARM_CANCELLED sentinel must never render in chat"
    );
    let (send_btn_id_idle, _): (NodeId, Rect) =
        find_button_bounds_by_label(&app, "Send").expect("idle Send button must mount");
    let idle_send_cursor: Option<CursorIcon> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(send_btn_id_idle)
                .map(|n: &SceneNode| n.style_ref().get_paint().get_cursor())
        },
        None,
    );
    assert_eq!(
        idle_send_cursor,
        Some(CursorIcon::NotAllowed),
        "disabled Send button must display CursorIcon::NotAllowed"
    );
    let attached_big: LlmMediaAttachment = state
        .attach_file_from_path(&big_file.to_string_lossy())
        .expect("large file should head-truncate cleanly instead of erroring");
    assert!(!attached_big.get_text_extract().is_empty());
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 1);
    let _: FrameStats = settle_app_animations(&mut app);
    let (send_btn_id, send_btn_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, "Send").expect("enabled Send button must mount");
    let active_send_cursor: Option<CursorIcon> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(send_btn_id)
                .map(|n: &SceneNode| n.style_ref().get_paint().get_cursor())
        },
        None,
    );
    assert_eq!(active_send_cursor, Some(CursorIcon::Pointer));
    let prev_msg_cnt: usize = state.get_chat_messages().get_untracked().len();
    click_center(&mut app, send_btn_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let msgs_after: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        msgs_after.len() > prev_msg_cnt,
        "clicking Send with empty draft and pending attachment must append a user message"
    );
    let user_att_msg: Option<&ChatMessageData> = msgs_after
        .iter()
        .rev()
        .find(|m: &&ChatMessageData| m.get_role() == ChatRole::User);
    assert!(
        user_att_msg.is_some_and(|m: &ChatMessageData| !m.get_attachments().is_empty()),
        "user message created from attachment-only send must retain attachment chips"
    );
    let mut att_only_msg: ChatMessageData = ChatMessageData::new(
        "att-hist-1".to_string(),
        ChatRole::User,
        CHAT_AUTHOR_USER.to_string(),
        "12:00:00".to_string(),
        String::new(),
    );
    let _: &mut ChatMessageData = att_only_msg.set_attachments(vec![ChatAttachment::new(
        "large_log.txt".to_string(),
        "text/plain".to_string(),
        "200 KB".to_string(),
    )]);
    let llm_hist: Vec<LlmChatMessage> = build_llm_history_from_messages(&[att_only_msg], "");
    assert_eq!(llm_hist.len(), 1);
    assert!(llm_hist[0].get_content().contains("large_log.txt"));
    let _: LlmMediaAttachment = state
        .attach_file_from_path(&big_file.to_string_lossy())
        .unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let input_nid_opt: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_all_scene_nodes(tree)
                .into_iter()
                .find(|nid: &NodeId| {
                    tree.get_node(*nid).is_some_and(|n: &SceneNode| {
                        n.a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::TextInput)
                    }) && tree
                        .node_screen_bounds(*nid)
                        .is_some_and(|r: Rect| r.get_y() > 500.0)
                })
        },
        None,
    );
    if let Some(input_nid) = input_nid_opt {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.update_focus(Some(input_nid));
            },
            (),
        );
        let wid: WindowId = app.get_window_state().get_id();
        let before_enter_cnt: usize = state.get_chat_messages().get_untracked().len();
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
        ));
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(state.get_chat_messages().get_untracked().len() > before_enter_cnt);
    }
    let _: bool = state
        .get_composer_draft()
        .set("Normal send click probe".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    click_center(&mut app, send_btn_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_msg_content()
        .set("Interrupted text\n<!-- SWARM_CANCELLED -->".to_string());
    let _: bool = state.get_streaming_timeline().set(vec![
        ChatTimelineSegment::Text {
            markdown: "Timeline part\n<!-- SWARM_CANCELLED -->".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "call-cancel-1".to_string(),
        },
    ]);
    state.cancel_active_llm_turn();
    let msgs_cancelled: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(msgs_cancelled.last().is_some_and(|m: &ChatMessageData| {
        m.get_content().contains("Interrupted text") && !m.get_content().contains("SWARM_CANCELLED")
    }));
    state.set_send_dispatch_mode(SendDispatchMode::Interrupt);
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_msg_content()
        .set("Interrupt mode text\n<!-- SWARM_CANCELLED -->".to_string());
    let _: bool = state.get_streaming_timeline().set(vec![
        ChatTimelineSegment::Text {
            markdown: "Interrupt timeline\n<!-- SWARM_CANCELLED -->".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "call-interrupt-1".to_string(),
        },
    ]);
    state.submit_user_input("Follow up after interrupt");
    let msgs_interrupted: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(msgs_interrupted.iter().any(|m: &ChatMessageData| {
        m.get_content().contains("Interrupt mode text")
            && !m.get_content().contains("SWARM_CANCELLED")
    }));
    let valid_preview: FilePreviewPayload = FilePreviewPayload::new(
        big_file.to_string_lossy().into_owned(),
        "text".to_string(),
        "preview body".to_string(),
        1,
        12,
        false,
    );
    let _: bool = state.get_file_preview().set(Some(valid_preview));
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Preview);
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    let attach_btn_label: &str = t(state.active_locale_untracked(), I18N_KEY_CHAT_BTN_ATTACH);
    if let Some((_, att_rect)) = find_button_bounds_by_label(&app, attach_btn_label) {
        click_center(&mut app, att_rect);
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(!state.get_pending_attachments().get_untracked().is_empty());
    }
    let bad_preview: FilePreviewPayload = FilePreviewPayload::new(
        ws.join("missing_v0102_probe.txt")
            .to_string_lossy()
            .into_owned(),
        "text".to_string(),
        "missing".to_string(),
        1,
        7,
        false,
    );
    let _: bool = state.get_file_preview().set(Some(bad_preview));
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    if let Some((_, att_rect)) = find_button_bounds_by_label(&app, attach_btn_label) {
        click_center(&mut app, att_rect);
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(!state.get_status_banner().get_untracked().is_empty());
    }
    state.close_overlay(OverlayLayer::CodeViewer);
    state.clear_pending_attachments();
    assert!(
        ClientControlAction::from_tool_call(
            "client_update_preferences",
            r#"{"auto_compact_keep_ratio_pct":"bad"}"#,
        )
        .is_err()
    );
    assert!(
        ClientControlAction::from_tool_call(
            "client_update_preferences",
            r#"{"max_tool_calls":4096,"max_subagents":8}"#,
        )
        .is_ok()
    );
    let fake_peer: PairedPcProfile = PairedPcProfile::new(
        "peer-unreachable".to_string(),
        "Offline Device".to_string(),
        "http://192.0.2.1:47890".to_string(),
        "tok-offline".to_string(),
        "ws".to_string(),
        "model".to_string(),
    );
    let mut pcs: Vec<PairedPcProfile> = state.get_paired_pcs().get_untracked();
    pcs.push(fake_peer);
    let _: bool = state.get_paired_pcs().set(pcs);
    let t0: Instant = Instant::now();
    let _: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: "peer-unreachable".to_string(),
        pc_name: "Offline Device".to_string(),
    });
    assert!(
        t0.elapsed() < Duration::from_secs(1),
        "selecting historical remote connection must not block UI thread"
    );
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_locked_not_allowed: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_all_scene_nodes(tree)
                .into_iter()
                .any(|nid: NodeId| {
                    tree.get_node(nid).is_some_and(|n: &SceneNode| {
                        n.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_disabled() && a.get_role() == A11yRole::Switch
                        }) && n.style_ref().get_paint().get_cursor() == CursorIcon::NotAllowed
                    })
                })
        },
        false,
    );
    assert!(
        has_locked_not_allowed,
        "locked core plugin switch must display CursorIcon::NotAllowed"
    );
    state.open_chart_fullscreen(AnalyticsFullscreenChartKind::TokenTrend);
    let _: FrameStats = settle_app_animations(&mut app);
    let scroll_ids_before: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_all_scene_nodes(tree)
                .into_iter()
                .filter(|nid: &NodeId| {
                    tree.get_node(*nid).is_some_and(|n: &SceneNode| {
                        n.style_ref().get_layout().get_overflow() == Overflow::Scroll
                    })
                })
                .collect()
        },
        Vec::new(),
    );
    let mut next_snap: AnalyticsDashboardSnapshot = state.get_analytics_snapshot().get_untracked();
    let _: &mut AnalyticsDashboardSnapshot = next_snap.set_total_tokens(999_123);
    let _: bool = state.get_analytics_snapshot().set(next_snap);
    let _: FrameStats = settle_app_animations(&mut app);
    let scroll_ids_after: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_all_scene_nodes(tree)
                .into_iter()
                .filter(|nid: &NodeId| {
                    tree.get_node(*nid).is_some_and(|n: &SceneNode| {
                        n.style_ref().get_layout().get_overflow() == Overflow::Scroll
                    })
                })
                .collect()
        },
        Vec::new(),
    );
    assert_eq!(
        scroll_ids_before, scroll_ids_after,
        "live analytics snapshot refresh must preserve fullscreen scroll NodeId without remount"
    );
    state.close_chart_fullscreen();
    let _: bool = state.voice_engine().prefers_native_live_stt();
    let _: bool = state.voice_engine().has_local_stt_capi_ready();
    assert!(
        !VoiceEngineHandle::should_prefer_native_live_stt_for_platform(
            false,
            true,
            "sherpa-sense-voice",
            false,
        )
    );
    assert!(
        !VoiceEngineHandle::should_prefer_native_live_stt_for_platform(
            true,
            false,
            "sherpa-sense-voice",
            false,
        )
    );
    assert!(
        !VoiceEngineHandle::should_prefer_native_live_stt_for_platform(
            true,
            true,
            VOICE_MODEL_ID_API_STT,
            false,
        )
    );
    assert!(
        !VoiceEngineHandle::should_prefer_native_live_stt_for_platform(
            true,
            true,
            "sherpa-sense-voice",
            true,
        )
    );
    assert!(
        VoiceEngineHandle::should_prefer_native_live_stt_for_platform(
            true,
            true,
            "sherpa-sense-voice",
            false,
        )
    );
    let stt_step: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let stt_step_cb: Arc<AtomicU64> = Arc::clone(&stt_step);
    let loop_stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let loop_stop_cb: Arc<AtomicBool> = Arc::clone(&loop_stop);
    let loop_ctrl: VoiceCallController = VoiceCallController::new(state.voice_engine());
    let _: VoiceCallSnapshot = loop_ctrl.start_call();
    let _: VoiceCallSnapshot = loop_ctrl.toggle_mute();
    VoiceEngineHandle::register_native_extended_hooks(
        None,
        Some(Arc::new(
            move |_: &Path, _: &str| -> Result<String, String> {
                let n: u64 = stt_step_cb.fetch_add(1, Ordering::AcqRel);
                if n == 0 {
                    Ok("   ".to_string())
                } else if n == 1 {
                    Err("transient recognizer busy".to_string())
                } else if n == 2 {
                    Ok("native live utterance".to_string())
                } else {
                    loop_stop_cb.store(true, Ordering::Release);
                    Ok("final drop".to_string())
                }
            },
        )),
    );
    let (utt_tx, utt_rx): VoiceCallUtteranceChannel = channel();
    let loop_eng: VoiceEngineHandle = state.voice_engine();
    let loop_ctrl_bg: VoiceCallController = loop_ctrl.clone();
    let loop_stop_bg: Arc<AtomicBool> = Arc::clone(&loop_stop);
    let loop_jh: JoinHandle<()> = spawn(move || {
        AgentClientState::run_native_live_stt_capture_loop(
            &loop_eng,
            &loop_ctrl_bg,
            &loop_stop_bg,
            &utt_tx,
            2,
        );
    });
    sleep(Duration::from_millis(12));
    let _: VoiceCallSnapshot = loop_ctrl.toggle_mute();
    let first_ev: Result<String, String> = utt_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("native stt loop must emit first error");
    assert!(first_ev.is_err());
    let second_ev: Result<String, String> = utt_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("native stt loop must emit recognized text");
    assert_eq!(second_ev.as_deref(), Ok("native live utterance"));
    drop(utt_rx);
    loop_stop.store(true, Ordering::Release);
    loop_jh.join().unwrap();
    VoiceEngineHandle::register_native_extended_hooks(None, None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
