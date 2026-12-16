use super::*;

fn boot_overlay_app(
    platform: PlatformKind,
    width: u32,
    height: u32,
    home: &Path,
    ws: &Path,
) -> (App, AgentClientState) {
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        platform,
        RenderMode::Software,
        width,
        height,
        ws.to_path_buf(),
        PermissionMode::AutoSafe,
    );
    AgentClientState::create_app_for_platform_with_home(spec, Some(home.to_path_buf())).unwrap()
}

fn assert_drawer_beneath_code_viewer(state: &AgentClientState, drawer: OverlayLayer, ctx: &str) {
    assert!(
        state.overlay_signal(drawer).get_untracked(),
        "{ctx}: drawer {drawer:?} must stay open underneath the code viewer"
    );
    assert!(
        state.get_code_modal_open().get_untracked(),
        "{ctx}: code viewer must be open"
    );
    assert_eq!(
        state.get_overlay_stack().get_untracked().last().copied(),
        Some(OverlayLayer::CodeViewer),
        "{ctx}: code viewer must be the topmost overlay"
    );
    assert!(
        state.is_layer_visible(drawer),
        "{ctx}: drawer {drawer:?} must remain visible underneath the code viewer"
    );
    assert!(
        state.is_layer_visible(OverlayLayer::CodeViewer),
        "{ctx}: code viewer must be visible"
    );
    assert!(
        state.overlay_z_index(OverlayLayer::CodeViewer) > state.overlay_z_index(drawer),
        "{ctx}: code viewer z-index must be strictly above drawer {drawer:?}"
    );
}

#[test]
fn code_viewer_opens_above_files_drawer_without_closing_or_reopening_it() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("overlay-layer-home");
    let ws: PathBuf = make_app_temp_dir("overlay-layer-ws");
    seed_sample_workspace(&ws);
    let matrix: [(PlatformKind, u32, u32, OverlayLayer); 3] = [
        (PlatformKind::Ios, 390, 844, OverlayLayer::MobileFilesDrawer),
        (
            PlatformKind::IpadOs,
            820,
            1180,
            OverlayLayer::MobileFilesDrawer,
        ),
        (
            PlatformKind::IpadOs,
            820,
            1180,
            OverlayLayer::TabletHistoryDrawer,
        ),
    ];
    for (idx, (platform, width, height, drawer)) in matrix.into_iter().enumerate() {
        let iter_home: PathBuf = home.join(format!("vp-{idx}"));
        let (mut app, state): (App, AgentClientState) =
            boot_overlay_app(platform, width, height, &iter_home, &ws);
        let ctx: String = format!("{platform:?} {width}x{height} {drawer:?}");
        state.push_overlay(drawer);
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(state.is_layer_visible(drawer), "{ctx}: drawer must open");
        let drawer_closed_log: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
        let log_writer: Rc<RefCell<Vec<bool>>> = Rc::clone(&drawer_closed_log);
        let st_watch: AgentClientState = state.clone();
        let _watch: Effect = Effect::new(move || {
            let visible: bool =
                st_watch.overlay_signal(drawer).get() && st_watch.is_layer_visible(drawer);
            if let Ok(mut log) = log_writer.try_borrow_mut() {
                log.push(visible);
            }
        });
        state.open_file_preview("src/lib.rs");
        let _: FrameStats = settle_app_animations(&mut app);
        assert_drawer_beneath_code_viewer(&state, drawer, &format!("{ctx} after open"));
        state.close_overlay(OverlayLayer::CodeViewer);
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(
            !state.get_code_modal_open().get_untracked(),
            "{ctx}: code viewer must close"
        );
        assert!(
            state.overlay_signal(drawer).get_untracked(),
            "{ctx}: drawer must stay open"
        );
        assert_eq!(
            state.get_overlay_stack().get_untracked(),
            vec![drawer],
            "{ctx}: closing the code viewer must pop only its own layer"
        );
        state.open_file_preview("src/lib.rs");
        let _: FrameStats = settle_app_animations(&mut app);
        assert_drawer_beneath_code_viewer(&state, drawer, &format!("{ctx} after reopen"));
        assert!(
            state.handle_system_back_step(),
            "{ctx}: back must be consumed"
        );
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(
            !state.get_code_modal_open().get_untracked(),
            "{ctx}: system back must close only the code viewer"
        );
        assert!(
            state.overlay_signal(drawer).get_untracked() && state.is_layer_visible(drawer),
            "{ctx}: drawer must still be open and visible after system back"
        );
        let log: Vec<bool> = drawer_closed_log.borrow().clone();
        assert!(!log.is_empty(), "{ctx}: visibility watcher must run");
        assert!(
            log.iter().all(|visible: &bool| *visible),
            "{ctx}: drawer must stay open and visible continuously, observed {log:?}"
        );
        let report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            report.get_error_count(),
            0,
            "{ctx}: audit failed: {:?}",
            report.get_findings()
        );
        assert!(
            state.handle_system_back_step(),
            "{ctx}: second back closes drawer"
        );
        assert!(!state.overlay_signal(drawer).get_untracked());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn unified_sidebar_scroll_and_mobile_files_bottom_sheet_geometry_and_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("bottom-sheet-home");
    let ws: PathBuf = make_app_temp_dir("bottom-sheet-ws");
    seed_sample_workspace(&ws);
    let (mut desk_app, _desk_state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::MacOs, 1440, 900, &home.join("desk"), &ws);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let desk_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&desk_app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        desk_report.get_error_count(),
        0,
        "Desktop unified sidebar audit failed: {:?}",
        desk_report.get_findings()
    );
    let (mut mob_app, mob_state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::Ios, 390, 844, &home.join("mob"), &ws);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    mob_state.push_overlay(OverlayLayer::MobileFilesDrawer);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let (sheet_rect, sheet_radius, handle_rect): (Rect, CornerRadius, Rect) = mob_app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<(Rect, CornerRadius, Rect)> {
                let mut panel_info: Option<(Rect, CornerRadius)> = None;
                let mut handle_info: Option<Rect> = None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(a11y) = node.a11y_props_ref() {
                        if a11y.get_role() == A11yRole::Dialog
                            && a11y.get_label() == EXP_MOBILE_FILES_A11Y
                        {
                            if let Some(b) = tree.node_screen_bounds(nid) {
                                panel_info = Some((b, node.style_ref().get_paint().get_radius()));
                            }
                        } else if a11y.get_label() == SHELL_BOTTOM_SHEET_HANDLE_A11Y {
                            handle_info = tree.node_screen_bounds(nid);
                        }
                    }
                }
                let (sr, rad): (Rect, CornerRadius) = panel_info?;
                let hr: Rect = handle_info?;
                Some((sr, rad, hr))
            },
            None,
        )
        .expect("mobile bottom sheet and handle geometry");
    let expected_h: f32 = compute_bottom_sheet_height(844.0);
    assert!((sheet_rect.get_width() - 390.0).abs() <= 1.0);
    assert!((sheet_rect.get_height() - expected_h).abs() <= 1.5);
    assert!(sheet_rect.get_y() > 200.0);
    assert!((sheet_rect.bottom() - 844.0).abs() <= 1.5);
    assert!((sheet_radius.get_top_left() - SHELL_BOTTOM_SHEET_TOP_RADIUS_PX).abs() <= 0.1);
    assert!((sheet_radius.get_top_right() - SHELL_BOTTOM_SHEET_TOP_RADIUS_PX).abs() <= 0.1);
    assert!(sheet_radius.get_bottom_left().abs() <= 0.1);
    assert!(sheet_radius.get_bottom_right().abs() <= 0.1);
    assert!(handle_rect.get_height() >= SHELL_BOTTOM_SHEET_HANDLE_BAR_H_PX - 1.0);
    let mob_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&mob_app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        mob_report.get_error_count(),
        0,
        "Mobile bottom sheet audit failed: {:?}",
        mob_report.get_findings()
    );
    let wid: WindowId = mob_app.get_window_state().get_id();
    let hx: f32 = handle_rect.get_x() + handle_rect.get_width() * 0.5;
    let hy: f32 = handle_rect.get_y() + handle_rect.get_height() * 0.5;
    mob_app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(hx, hy)));
    mob_app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(hx, hy + 110.0),
    ));
    mob_app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(hx, hy + 110.0),
    ));
    let _: FrameStats = settle_app_animations(&mut mob_app);
    assert!(!mob_state.get_mobile_files_drawer_open().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn crash_proofing_extreme_viewports_safe_clamp_reentrant_toggles_and_utf8_safety() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert_eq!(AgentSafeSync::clamp_f32(f32::NAN, 10.0, 20.0), 10.0);
    assert_eq!(AgentSafeSync::clamp_f32(f32::INFINITY, 10.0, 20.0), 20.0);
    assert_eq!(
        AgentSafeSync::clamp_f32(f32::NEG_INFINITY, 10.0, 20.0),
        10.0
    );
    assert_eq!(AgentSafeSync::clamp_f32(15.0, 30.0, 10.0), 15.0);
    assert_eq!(AgentSafeSync::clamp_f32(5.0, 30.0, 10.0), 10.0);
    assert_eq!(AgentSafeSync::clamp_f32(50.0, 30.0, 10.0), 30.0);
    assert!(compute_bottom_sheet_height(0.0).is_finite());
    assert!(compute_bottom_sheet_height(-100.0).is_finite());
    assert!(compute_bottom_sheet_height(f32::NAN).is_finite());
    assert!(compute_heatmap_square_cell_size(0.0, 0.0, 30.0, 16.0, 2.0).is_finite());
    let home: PathBuf = make_app_temp_dir("crash-proof-home");
    let ws: PathBuf = make_app_temp_dir("crash-proof-ws");
    seed_sample_workspace(&ws);
    for (idx, (vw, vh)) in [(120u32, 200u32), (320u32, 480u32)].into_iter().enumerate() {
        let (mut app, state): (App, AgentClientState) = boot_overlay_app(
            PlatformKind::Android,
            vw,
            vh,
            &home.join(format!("ext-{idx}")),
            &ws,
        );
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Resized(wid, 0, 0, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
            visible: true,
            height: 240.0,
        });
        let _: FrameStats = app.step_frame().unwrap();
        state.push_overlay(OverlayLayer::MobileFilesDrawer);
        state.open_file_preview("src/lib.rs");
        state.open_topology_fullscreen();
        state.open_chart_fullscreen(AnalyticsFullscreenChartKind::ActivityHeatmap);
        state.set_ui_locale(AppLocale::ZhCn);
        state.toggle_theme_mode();
        state.set_ui_locale(AppLocale::Ja);
        state.set_ui_locale(AppLocale::Ar);
        state.start_voice_call();
        let _: AudioOutputRoute = state.cycle_voice_call_audio_route();
        state.minimize_voice_call();
        state.end_voice_call();
        let _: FrameStats = settle_app_animations(&mut app);
        while state.handle_system_back_step() {}
        state.set_ui_locale(AppLocale::En);
        app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
            visible: false,
            height: 0.0,
        });
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn audio_route_labels_mini_pill_clamp_and_responsive_drawer_drag_snapback_and_tablet_swipe() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    for loc in [AppLocale::En, AppLocale::ZhCn] {
        for route in [
            AudioOutputRoute::Speaker,
            AudioOutputRoute::Earpiece,
            AudioOutputRoute::Headphones,
            AudioOutputRoute::Bluetooth,
        ] {
            let (icon, label): (&'static str, &'static str) =
                resolve_audio_route_icon_and_label(route, loc);
            assert!(!icon.is_empty());
            assert!(!label.is_empty());
        }
    }
    let clamped_nan: (f32, f32) = clamp_mini_pill_position(
        (f32::NAN, f32::INFINITY),
        Size::new(f32::NAN, f32::INFINITY),
        SafeAreaInsets::new(10.0, 12.0, 20.0, 12.0),
        Size::new(0.0, 0.0),
    );
    assert!(clamped_nan.0.is_finite() && clamped_nan.1.is_finite());
    let clamped_ok: (f32, f32) = clamp_mini_pill_position(
        (500.0, 900.0),
        Size::new(390.0, 844.0),
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        Size::new(180.0, 44.0),
    );
    assert!(clamped_ok.0 <= 390.0 - 180.0);
    assert!(clamped_ok.1 <= 844.0 - 34.0 - 44.0);
    let home: PathBuf = make_app_temp_dir("drawer-drag-home");
    let ws: PathBuf = make_app_temp_dir("drawer-drag-ws");
    seed_sample_workspace(&ws);
    let (mut mob_app, mob_state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::Ios, 390, 844, &home.join("mob"), &ws);
    for route in [
        AudioOutputRoute::Bluetooth,
        AudioOutputRoute::Headphones,
        AudioOutputRoute::Earpiece,
        AudioOutputRoute::Speaker,
    ] {
        let applied: AudioOutputRoute = mob_state.set_voice_call_audio_route(route);
        assert_eq!(
            mob_state.get_voice_call_audio_route().get_untracked(),
            applied
        );
    }
    mob_state.push_overlay(OverlayLayer::MobileFilesDrawer);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let handle_rect: Rect = mob_app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<Rect> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_label() == SHELL_BOTTOM_SHEET_HANDLE_A11Y
                    {
                        return tree.node_screen_bounds(nid);
                    }
                }
                None
            },
            None,
        )
        .expect("mobile handle rect");
    let mob_wid: WindowId = mob_app.get_window_state().get_id();
    let hx: f32 = handle_rect.get_x() + handle_rect.get_width() * 0.5;
    let hy: f32 = handle_rect.get_y() + handle_rect.get_height() * 0.5;
    mob_app.dispatch_window_event(WindowEvent::PointerDown(
        mob_wid,
        PointerEvent::mouse(hx, hy),
    ));
    mob_app.dispatch_window_event(WindowEvent::PointerMove(
        mob_wid,
        PointerEvent::mouse(hx, hy + 28.0),
    ));
    mob_app.dispatch_window_event(WindowEvent::PointerUp(
        mob_wid,
        PointerEvent::mouse(hx, hy + 28.0),
    ));
    let _: FrameStats = settle_app_animations(&mut mob_app);
    assert!(mob_state.get_mobile_files_drawer_open().get_untracked());
    mob_app.dispatch_window_event(WindowEvent::PointerDown(
        mob_wid,
        PointerEvent::mouse(20.0, 20.0),
    ));
    mob_app.dispatch_window_event(WindowEvent::PointerUp(
        mob_wid,
        PointerEvent::mouse(20.0, 20.0),
    ));
    let _: FrameStats = settle_app_animations(&mut mob_app);
    assert!(!mob_state.get_mobile_files_drawer_open().get_untracked());
    let (mut tab_app, tab_state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::IpadOs, 820, 1180, &home.join("tab"), &ws);
    tab_state.push_overlay(OverlayLayer::MobileFilesDrawer);
    let _: FrameStats = settle_app_animations(&mut tab_app);
    let tab_panel: Rect = tab_app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<Rect> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_role() == A11yRole::Dialog
                        && a11y.get_label() == EXP_MOBILE_FILES_A11Y
                    {
                        return tree.node_screen_bounds(nid);
                    }
                }
                None
            },
            None,
        )
        .expect("tablet panel rect");
    let tab_wid: WindowId = tab_app.get_window_state().get_id();
    let gx: f32 = tab_panel.get_x() + 6.0;
    let gy: f32 = tab_panel.get_y() + 180.0;
    tab_app.dispatch_window_event(WindowEvent::PointerDown(
        tab_wid,
        PointerEvent::mouse(gx, gy),
    ));
    tab_app.dispatch_window_event(WindowEvent::PointerMove(
        tab_wid,
        PointerEvent::mouse(gx, gy + 36.0),
    ));
    tab_app.dispatch_window_event(WindowEvent::PointerUp(
        tab_wid,
        PointerEvent::mouse(gx, gy + 36.0),
    ));
    let _: FrameStats = settle_app_animations(&mut tab_app);
    assert!(tab_state.get_mobile_files_drawer_open().get_untracked());
    tab_app.dispatch_window_event(WindowEvent::PointerDown(
        tab_wid,
        PointerEvent::mouse(gx, gy),
    ));
    tab_app.dispatch_window_event(WindowEvent::PointerMove(
        tab_wid,
        PointerEvent::mouse(gx + 26.0, gy),
    ));
    tab_app.dispatch_window_event(WindowEvent::PointerUp(
        tab_wid,
        PointerEvent::mouse(gx + 26.0, gy),
    ));
    let _: FrameStats = settle_app_animations(&mut tab_app);
    assert!(tab_state.get_mobile_files_drawer_open().get_untracked());
    tab_app.dispatch_window_event(WindowEvent::PointerDown(
        tab_wid,
        PointerEvent::mouse(gx, gy),
    ));
    tab_app.dispatch_window_event(WindowEvent::PointerMove(
        tab_wid,
        PointerEvent::mouse(gx + 140.0, gy),
    ));
    tab_app.dispatch_window_event(WindowEvent::PointerUp(
        tab_wid,
        PointerEvent::mouse(gx + 140.0, gy),
    ));
    let _: FrameStats = settle_app_animations(&mut tab_app);
    assert!(!tab_state.get_mobile_files_drawer_open().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
