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
        reset_reactive_runtime();
        let spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            create_agent_app_for_platform_with_home(spec, Some(iter_home)).unwrap();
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
                    if let Some(rect) = tree.node_screen_bounds(nid) {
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
    reset_reactive_runtime();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        create_agent_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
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
        (top_spacer_rect.get_height() - bottom_spacer_rect.get_height()).abs() <= 0.01,
        "top and bottom safe-scroll spacers must have equal symmetric height: top={} bottom={}",
        top_spacer_rect.get_height(),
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
    reset_reactive_runtime();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        create_agent_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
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
