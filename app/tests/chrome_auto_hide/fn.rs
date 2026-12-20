use super::*;

#[test]
fn chrome_scroll_auto_hide_tracker_hysteresis_and_guards() {
    let mut tracker: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(tracker.on_scroll(20.0, 12.0, false, true, false), None);
    assert_eq!(tracker.on_scroll(40.0, 20.0, false, true, false), None);
    assert_eq!(
        tracker.on_scroll(64.0, 24.0, false, true, false),
        Some(true)
    );
    assert_eq!(tracker.on_scroll(56.0, -8.0, true, true, false), None);
    assert_eq!(
        tracker.on_scroll(40.0, -16.0, true, true, false),
        Some(false)
    );
    assert_eq!(
        tracker.on_scroll(80.0, 40.0, false, true, false),
        Some(true)
    );
    assert_eq!(
        tracker.on_scroll(12.0, -68.0, true, true, false),
        Some(false)
    );
    assert_eq!(tracker.on_scroll(100.0, 50.0, false, false, false), None);
    assert_eq!(
        tracker.on_scroll(100.0, 50.0, true, false, false),
        Some(false)
    );
    assert_eq!(
        tracker.on_scroll(100.0, 50.0, true, true, true),
        Some(false)
    );
}

#[test]
fn scroll_to_hide_chrome_hides_topbar_and_composer_and_passes_audit_across_viewports() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("chrome-hide-home");
    let ws: PathBuf = make_app_temp_dir("chrome-hide-ws");
    seed_sample_workspace(&ws);
    let matrix: [(PlatformKind, u32, u32, bool); 6] = [
        (PlatformKind::Ios, 320, 640, false),
        (PlatformKind::Ios, 390, 844, true),
        (PlatformKind::IpadOs, 768, 1024, false),
        (PlatformKind::MacOs, 1280, 800, false),
        (PlatformKind::MacOs, 1280, 800, true),
        (PlatformKind::MacOs, 1920, 1080, false),
    ];
    for (idx_vp, (platform, width, height, dark_mode)) in matrix.into_iter().enumerate() {
        let iter_home: PathBuf = home.join(format!("vp-{idx_vp}"));
        ReactiveRuntime::reset();
        let spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(iter_home)).unwrap();
        if dark_mode != state.get_user_preferences().get_untracked().is_dark_mode() {
            state.toggle_theme_mode();
        }
        assert!(
            state
                .get_user_preferences()
                .get_untracked()
                .get_auto_hide_chrome_on_scroll()
        );
        for idx in 0..8 {
            state.push_chat_turn(
                ChatRole::User,
                CHAT_AUTHOR_USER,
                format!("Scroll test message {idx} with enough text to fill reading space."),
                Vec::new(),
            );
        }
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(!state.get_chrome_hidden().get_untracked());

        if state.active_device_platform().is_mobile() {
            state.handle_chat_scroll(0.0, 0.0, false, false);
            state.handle_chat_scroll(64.0, 64.0, false, false);
            assert!(
                state.get_chrome_hidden().get_untracked(),
                "chrome must hide on downward scroll past threshold on mobile at {width}x{height}"
            );
            let _: FrameStats = settle_app_animations(&mut app);
            let hidden_report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                hidden_report.get_error_count(),
                0,
                "hidden chrome audit failed at {width}x{height} dark={dark_mode}: {:?}",
                hidden_report.get_findings()
            );

            state.handle_chat_scroll(40.0, -24.0, false, false);
            assert!(
                !state.get_chrome_hidden().get_untracked(),
                "chrome must reveal on upward scroll"
            );
            let _: FrameStats = settle_app_animations(&mut app);
            let visible_report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                visible_report.get_error_count(),
                0,
                "visible chrome audit failed at {width}x{height} dark={dark_mode}: {:?}",
                visible_report.get_findings()
            );

            state.handle_chat_scroll(96.0, 56.0, false, false);
            assert!(state.get_chrome_hidden().get_untracked());
            state.handle_chat_scroll(96.0, 0.0, true, false);
            assert!(
                !state.get_chrome_hidden().get_untracked(),
                "keyboard open must immediately reveal chrome"
            );

            state.handle_chat_scroll(140.0, 44.0, false, false);
            assert!(state.get_chrome_hidden().get_untracked());
            let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
            let _: &mut UserPreferences = prefs.set_auto_hide_chrome_on_scroll(false);
            state.update_preferences(prefs);
            assert!(
                !state.get_chrome_hidden().get_untracked(),
                "disabling auto_hide_chrome_on_scroll must reveal chrome"
            );
            state.handle_chat_scroll(200.0, 60.0, false, false);
            assert!(
                !state.get_chrome_hidden().get_untracked(),
                "chrome must remain visible when preference is off"
            );
        } else {
            state.handle_chat_scroll(0.0, 0.0, false, false);
            state.handle_chat_scroll(64.0, 64.0, false, false);
            assert!(
                !state.get_chrome_hidden().get_untracked(),
                "non-mobile platforms must keep topbar and composer always visible at {width}x{height}"
            );
            let _: FrameStats = settle_app_animations(&mut app);
            let desktop_report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                desktop_report.get_error_count(),
                0,
                "desktop always-visible chrome audit failed at {width}x{height} dark={dark_mode}: {:?}",
                desktop_report.get_findings()
            );
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

fn find_rect_by_a11y_label(app: &App, label: &str) -> Option<(NodeId, Rect)> {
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
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(rect) = tree.node_screen_bounds(nid)
                        && rect.get_width() > 0.0
                        && rect.get_height() > 0.0
                    {
                        return Some((nid, rect));
                    }
                }
            }
            None
        },
        None,
    )
}

#[test]
fn chat_floating_chrome_zero_jump_symmetric_spacers_detached_popovers_and_jump_to_latest() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("chat-zero-jump-home");
    let ws: PathBuf = make_app_temp_dir("chat-zero-jump-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    for idx in 0..10 {
        state.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            format!("Long message {idx} verifying zero jump floating chrome and jump to latest."),
            Vec::new(),
        );
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let (scroll_nid, scroll_before): (NodeId, Rect) =
        find_rect_by_a11y_label(&app, "Chat conversation scroll viewport")
            .expect("stream_scroll_node must be mounted");
    let (_, top_spacer_rect): (NodeId, Rect) =
        find_rect_by_a11y_label(&app, "Chat top safe scroll zone")
            .expect("top safe scroll spacer must be mounted");
    let (_, bottom_spacer_rect): (NodeId, Rect) =
        find_rect_by_a11y_label(&app, "Chat bottom safe scroll zone")
            .expect("bottom safe scroll spacer must be mounted");
    assert!(
        top_spacer_rect.get_height() >= 44.0 && top_spacer_rect.get_height() <= 72.0,
        "top safe-scroll spacer must clear only the floating header without Run Details height: top={}",
        top_spacer_rect.get_height()
    );
    assert!(
        bottom_spacer_rect.get_height() >= CHAT_SYMMETRIC_CHROME_MIN_PAD_PX - 0.5,
        "bottom safe-scroll spacer must clear the floating composer dock: bottom={}",
        bottom_spacer_rect.get_height()
    );
    state.handle_chat_scroll(0.0, 0.0, false, false);
    state.handle_chat_scroll(64.0, 64.0, false, false);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_chrome_hidden().get_untracked());
    let (_, scroll_hidden): (NodeId, Rect) =
        find_rect_by_a11y_label(&app, "Chat conversation scroll viewport").unwrap();
    assert!(
        (scroll_hidden.get_y() - scroll_before.get_y()).abs() <= 0.01
            && (scroll_hidden.get_height() - scroll_before.get_height()).abs() <= 0.01,
        "stream_scroll_node must have 0.0px y & height delta on chrome_hidden toggle: before={scroll_before:?} hidden={scroll_hidden:?}"
    );
    state.reveal_chrome();
    let _: FrameStats = settle_app_animations(&mut app);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, scroll_popover): (NodeId, Rect) =
        find_rect_by_a11y_label(&app, "Chat conversation scroll viewport").unwrap();
    assert!(
        (scroll_popover.get_y() - scroll_before.get_y()).abs() <= 0.01
            && (scroll_popover.get_height() - scroll_before.get_height()).abs() <= 0.01,
        "opening detached top popover must NOT squeeze conversation stream: before={scroll_before:?} after={scroll_popover:?}"
    );
    let (_, pop_rect): (NodeId, Rect) =
        find_rect_by_a11y_label(&app, "Chat detached inspector popover")
            .expect("detached popover must be visible");
    assert!(pop_rect.get_height() > 20.0);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
    let _: FrameStats = settle_app_animations(&mut app);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_nid, Point::new(0.0, 0.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let sx: f32 = scroll_before.get_x() + scroll_before.get_width() * 0.5;
    let sy: f32 = scroll_before.get_y() + scroll_before.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(sx, sy)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -40.0)));
    let _: FrameStats = app.step_frame().unwrap();
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Newest unread message below viewport.".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let jump_a11y: &str = t(
        state.active_locale_untracked(),
        I18N_KEY_CHAT_JUMP_TO_LATEST_A11Y,
    );
    if let Some((pill_nid, pill_rect)) = find_rect_by_a11y_label(&app, jump_a11y) {
        let host_transparent_compact: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                let wrap_id: Option<NodeId> = tree
                    .get_node(pill_nid)
                    .and_then(|n: &SceneNode| n.parent_id());
                let host_id: Option<NodeId> = wrap_id
                    .and_then(|w: NodeId| tree.get_node(w))
                    .and_then(|n: &SceneNode| n.parent_id());
                host_id
                    .and_then(|h: NodeId| {
                        let n: &SceneNode = tree.get_node(h)?;
                        let b: Rect = tree.node_screen_bounds(h)?;
                        Some((n, b))
                    })
                    .is_some_and(|(n, b): (&SceneNode, Rect)| {
                        n.style_ref().get_paint().background_color() == Some(COLOR_TRANSPARENT)
                            && b.get_width() <= pill_rect.get_width() + 4.0
                    })
            },
            false,
        );
        assert!(
            host_transparent_compact,
            "Jump-to-Latest outer host must be transparent and compact FitContent without a full-width strip"
        );
        let px: f32 = pill_rect.get_x() + pill_rect.get_width() * 0.5;
        let py: f32 = pill_rect.get_y() + pill_rect.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(px, py)));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(px, py)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(px, py)));
        let _: FrameStats = settle_app_animations(&mut app);
        let (final_y, max_y): (f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_nid)
                    .map(|n: &SceneNode| {
                        let lb: LayoutBox = n.get_layout_box();
                        let my: f32 = (lb.get_content_size().get_height()
                            - lb.get_bounds().get_height())
                        .max(0.0);
                        (lb.get_scroll_offset().get_y(), my)
                    })
                    .unwrap_or((0.0, 0.0))
            },
            (0.0, 0.0),
        );
        assert!(
            (max_y - final_y).abs() <= 4.0,
            "Jump-to-Latest click must scroll directly to bottom: final_y={final_y} max_y={max_y}"
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn explorer_file_preview_guards_binary_files_and_multibyte_escape_boundaries() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("preview-utf8-home");
    let ws: PathBuf = make_app_temp_dir("preview-utf8-ws");
    seed_sample_workspace(&ws);
    fs::write(ws.join("tricky.txt"), "plain line\n\"unterminated\\Լ\n").unwrap();
    fs::write(
        ws.join("sample.bin"),
        [0x7F, b'E', b'L', b'F', 0x00, 0xD4, 0xBC],
    )
    .unwrap();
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
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);

    state.open_file_preview("tricky.txt");
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_selected_file_path().get_untracked().as_deref(),
        Some("tricky.txt")
    );

    state.open_file_preview("sample.bin");
    let _: FrameStats = settle_app_animations(&mut app);
    let bin_preview: FilePreviewPayload = state
        .get_file_preview()
        .get_untracked()
        .expect("binary file preview placeholder must be populated");
    assert!(bin_preview.get_content().contains("Binary file"));

    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

fn click_a11y_target(app: &mut App, label: &str) -> Rect {
    let (_, rect): (NodeId, Rect) =
        find_rect_by_a11y_label(app, label).unwrap_or_else(|| panic!("missing target {label}"));
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
    let _: FrameStats = settle_app_animations(app);
    rect
}

#[test]
fn web_keyboard_height_and_shell_overflow_modal_sheet_and_mobile_padding_branches() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    assert_eq!(resolve_web_keyboard_event_height(true, true, 334.0), 0.0);
    assert_eq!(resolve_web_keyboard_event_height(false, false, 334.0), 0.0);
    assert_eq!(
        resolve_web_keyboard_event_height(false, true, f32::NAN),
        0.0
    );
    assert_eq!(
        resolve_web_keyboard_event_height(false, true, f32::INFINITY),
        0.0
    );
    assert_eq!(resolve_web_keyboard_event_height(false, true, -24.0), 0.0);
    assert!((resolve_web_keyboard_event_height(false, true, 280.0) - 280.0).abs() <= 0.01);
    let home: PathBuf = make_app_temp_dir("shell-cov-home");
    let ws: PathBuf = make_app_temp_dir("shell-cov-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let desk_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut desk_app, desk_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(desk_spec, Some(home.join("desk")))
            .unwrap();
    desk_state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let _: bool = desk_state.get_left_pane_open().set_if_changed(false);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let _: Rect = click_a11y_target(&mut desk_app, SHELL_BTN_NEW_CHAT);
    desk_state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let desk_wid: WindowId = desk_app.get_window_state().get_id();
    desk_app.dispatch_window_event(WindowEvent::Resized(desk_wid, 420, 760, 1.0));
    let _: FrameStats = settle_app_animations(&mut desk_app);
    desk_app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        desk_wid,
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = settle_app_animations(&mut desk_app);
    desk_app.dispatch_window_event(WindowEvent::Resized(desk_wid, 1280, 800, 1.0));
    let _: FrameStats = settle_app_animations(&mut desk_app);
    desk_state.close_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let _: bool = desk_state.get_left_pane_open().set_if_changed(false);
    let _: bool = desk_state.get_right_pane_open().set_if_changed(true);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let _: bool = desk_state.get_left_pane_open().set_if_changed(true);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    ReactiveRuntime::reset();
    let tab_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::IpadOs,
        RenderMode::Software,
        820,
        1024,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut tab_app, tab_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(tab_spec, Some(home.join("tab")))
            .unwrap();
    tab_state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut tab_app);
    let _: Rect = click_a11y_target(&mut tab_app, SHELL_BTN_FILES);
    assert!(tab_state.get_mobile_files_drawer_open().get_untracked());
    tab_state.close_overlay(OverlayLayer::MobileFilesDrawer);
    let _: FrameStats = settle_app_animations(&mut tab_app);
    ReactiveRuntime::reset();
    let mut mob_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = mob_spec.set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut mob_app, mob_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(mob_spec, Some(home.join("mob")))
            .unwrap();
    mob_state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_MORE_ACTIONS);
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_FILES);
    assert!(mob_state.get_mobile_files_drawer_open().get_untracked());
    mob_state.close_overlay(OverlayLayer::MobileFilesDrawer);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_MORE_ACTIONS);
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_PALETTE);
    assert!(mob_state.get_command_palette_open().get_untracked());
    mob_state.close_overlay(OverlayLayer::CommandPalette);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let dark_before: bool = mob_state
        .get_user_preferences()
        .get_untracked()
        .is_dark_mode();
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_MORE_ACTIONS);
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_THEME);
    assert_ne!(
        mob_state
            .get_user_preferences()
            .get_untracked()
            .is_dark_mode(),
        dark_before
    );
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_MORE_ACTIONS);
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_THEME);
    assert_eq!(
        mob_state
            .get_user_preferences()
            .get_untracked()
            .is_dark_mode(),
        dark_before
    );
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_MORE_ACTIONS);
    let mob_wid: WindowId = mob_app.get_window_state().get_id();
    mob_app.dispatch_window_event(WindowEvent::PointerDown(
        mob_wid,
        PointerEvent::mouse(12.0, 420.0),
    ));
    mob_app.dispatch_window_event(WindowEvent::PointerUp(
        mob_wid,
        PointerEvent::mouse(12.0, 420.0),
    ));
    let _: FrameStats = settle_app_animations(&mut mob_app);
    assert!(find_rect_by_a11y_label(&mob_app, SHELL_BTN_EXPORT).is_none());
    let _: Rect = click_a11y_target(&mut mob_app, SHELL_BTN_MORE_ACTIONS);
    let (menu_nid, _): (NodeId, Rect) =
        find_rect_by_a11y_label(&mob_app, "Header Actions Menu").expect("overflow menu card");
    mob_app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(menu_nid));
        },
        (),
    );
    mob_app.dispatch_window_event(WindowEvent::KeyDown(
        mob_wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut mob_app);
    assert!(find_rect_by_a11y_label(&mob_app, SHELL_BTN_EXPORT).is_none());
    let _: bool = mob_state
        .get_mobile_pane()
        .set_if_changed(MobileWorkspacePane::History);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    mob_app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        mob_wid,
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let _: bool = mob_state
        .get_mobile_pane()
        .set_if_changed(MobileWorkspacePane::Tools);
    mob_state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    mob_app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        mob_wid,
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn chat_scroll_chrome_auto_hide_never_oscillates_content_height_or_short_viewport() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let mut tracker: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(
        tracker.on_scroll_with_bounds((64.0, 80.0, 32.0), (false, true, false, true)),
        None
    );
    assert_eq!(
        tracker.on_scroll_with_bounds((96.0, 420.0, 32.0), (false, true, false, true)),
        Some(true)
    );
    assert_eq!(
        tracker.on_scroll_with_bounds((80.0, 420.0, -24.0), (true, true, false, true)),
        None
    );
    assert_eq!(
        tracker.on_scroll_with_bounds((64.0, 420.0, -24.0), (true, true, false, true)),
        None
    );
    assert_eq!(
        tracker.on_scroll_with_bounds((44.0, 420.0, -24.0), (true, true, false, true)),
        Some(false)
    );
    assert_eq!(
        resolve_chat_unread_threshold_px(false),
        CHAT_UNREAD_PILL_SHOW_THRESHOLD_PX
    );
    assert_eq!(
        resolve_chat_unread_threshold_px(true),
        CHAT_UNREAD_PILL_HIDE_THRESHOLD_PX
    );
    assert!(chat_scroll_can_advance_down_with_threshold(
        100.0, 200.0, 64.0
    ));
    assert!(!chat_scroll_can_advance_down_with_threshold(
        150.0, 200.0, 64.0
    ));
    assert!(chat_scroll_can_advance_down_with_threshold(
        150.0, 200.0, 28.0
    ));

    let home: PathBuf = make_app_temp_dir("chrome-osc-home");
    let ws: PathBuf = make_app_temp_dir("chrome-osc-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    for idx in 0..24usize {
        state.push_chat_turn(
            if idx % 2 == 0 {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            CHAT_AUTHOR_CLIENT,
            format!(
                "Turn #{idx}: Detailed scroll layout stability paragraph verifying top and bottom safe spacers remain invariant when floating chrome auto-hides."
            ),
            Vec::new(),
        );
    }
    let _: FrameStats = settle_app_animations(&mut app);
    for _ in 0..4usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (scroll_nid, scroll_rect): (NodeId, Rect) =
        find_rect_by_a11y_label(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat stream scroll viewport must exist");
    let read_scroll_metrics: fn(&App, NodeId) -> (f32, f32, f32) =
        |app_ref: &App, nid: NodeId| -> (f32, f32, f32) {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| -> (f32, f32, f32) {
                    tree.get_node(nid)
                        .map(|n: &SceneNode| -> (f32, f32, f32) {
                            let lb: LayoutBox = n.get_layout_box();
                            (
                                lb.get_content_size().get_height(),
                                lb.get_bounds().get_height(),
                                lb.get_scroll_offset().get_y(),
                            )
                        })
                        .unwrap_or((0.0, 0.0, 0.0))
                },
                (0.0, 0.0, 0.0),
            )
        };
    let wid: WindowId = app.get_window_state().get_id();
    let sx: f32 = scroll_rect.get_x() + scroll_rect.get_width() * 0.5;
    let sy: f32 = scroll_rect.get_y() + scroll_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(sx, sy)));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_nid, Point::new(0.0, 120.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -24.0)));
    let _: FrameStats = settle_app_animations(&mut app);
    let (content_h_before, viewport_h_before, scroll_y_before): (f32, f32, f32) =
        read_scroll_metrics(&app, scroll_nid);
    assert!(
        scroll_y_before <= 120.0,
        "test thread must start near top before downward scroll: scroll_y={scroll_y_before}"
    );
    assert!(
        content_h_before - viewport_h_before > CHROME_AUTO_HIDE_MIN_SCROLLABLE_RANGE_PX,
        "test thread must be scrollable beyond min range"
    );
    let mut saw_hidden: bool = false;
    let mut toggle_count: usize = 0;
    let mut prev_hidden: bool = state.get_chrome_hidden().get_untracked();
    for _ in 0..10usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 45.0)));
        let _: FrameStats = settle_app_animations(&mut app);
        let (ch, _, _): (f32, f32, f32) = read_scroll_metrics(&app, scroll_nid);
        assert!(
            (ch - content_h_before).abs() <= 2.0,
            "stream content height must stay invariant during scroll hide: before={content_h_before} now={ch}"
        );
        let cur_hidden: bool = state.get_chrome_hidden().get_untracked();
        if cur_hidden != prev_hidden {
            toggle_count = toggle_count.saturating_add(1);
            prev_hidden = cur_hidden;
        }
        if cur_hidden {
            saw_hidden = true;
        }
    }
    assert!(
        saw_hidden,
        "downward scroll must hide mobile floating chrome"
    );
    assert!(
        toggle_count <= 2,
        "chrome_hidden must not oscillate during monotonic downward scroll: toggles={toggle_count}"
    );
    for _ in 0..10usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -45.0)));
        let _: FrameStats = settle_app_animations(&mut app);
        let (ch, _, _): (f32, f32, f32) = read_scroll_metrics(&app, scroll_nid);
        assert!(
            (ch - content_h_before).abs() <= 2.0,
            "stream content height must stay invariant during scroll reveal: before={content_h_before} now={ch}"
        );
    }
    assert!(
        !state.get_chrome_hidden().get_untracked(),
        "upward scroll must reveal mobile floating chrome"
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "mobile scroll chrome cycle must have 0 UI errors: {:?}",
        report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
