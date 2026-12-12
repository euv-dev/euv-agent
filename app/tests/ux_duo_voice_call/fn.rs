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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state
            .get_model_store()
            .get_untracked()
            .get_profiles()
            .is_empty()
    );
    assert!(!state.get_models_modal_open().get_untracked());
    let (_, pill_rect): (NodeId, Rect) =
        find_button_bounds_by_label(&app, MODEL_UNCONFIGURED_LABEL)
            .expect("composer Configure Model pill must be mounted and visible");
    click_center(&mut app, pill_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_models_modal_open().get_untracked(),
        "first click on Configure Model with 0 profiles must immediately open Models modal"
    );
    state.close_overlay(OverlayLayer::ModelsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_models_modal_open().get_untracked());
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
        state.get_models_modal_open().get_untracked(),
        "clicking model pill with only 1 configured profile must open Models modal"
    );
    state.close_overlay(OverlayLayer::ModelsModal);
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
        !state.get_models_modal_open().get_untracked(),
        "clicking model pill with >=2 profiles must cycle instead of forcing modal open"
    );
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
        let (mut app, _state): (App, AgentClientState) =
            create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
            SHELL_BTN_EXPORT,
            SHELL_BTN_THEME,
            SHELL_BTN_NEW_CHAT,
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
        find_text_font_size_containing(&app, CHAT_RUN_DETAILS_SKILLS).is_some(),
        "top chat inspector toolbar must be visible initially"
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
        find_text_font_size_containing(&app, CHAT_RUN_DETAILS_SKILLS).is_none(),
        "top chat inspector toolbar must hide when chrome_hidden is true"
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
    assert!(find_text_font_size_containing(&app, CHAT_RUN_DETAILS_SKILLS).is_some());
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
    let approve_btn_count: usize = count_visible_buttons_by_label(&app, BTN_APPROVE_ONCE);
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
    assert_eq!(count_visible_buttons_by_label(&app, BTN_APPROVE_ONCE), 1);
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
    register_platform_audio_output_route_hooks(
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
    register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = set_audio_output_route(AudioOutputRoute::Speaker);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_call_overlay_zero_layout_jitter_on_speaker_and_mute_toggle() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = set_audio_output_route(AudioOutputRoute::Speaker);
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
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
