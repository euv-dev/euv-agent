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
    let mob_files_a11y: &str = t(
        mob_state.active_locale_untracked(),
        I18N_KEY_EXPLORER_A11Y_MOBILE_FILES,
    );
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
                        if a11y.get_role() == A11yRole::Dialog && a11y.get_label() == mob_files_a11y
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
    let tab_files_a11y: &str = t(
        tab_state.active_locale_untracked(),
        I18N_KEY_EXPLORER_A11Y_MOBILE_FILES,
    );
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
                        && a11y.get_label() == tab_files_a11y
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

fn overlay_find_visible_a11y_node(app: &App, label: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    return tree.node_screen_bounds(nid).map(|r: Rect| (nid, r));
                }
            }
            None
        },
        None,
    )
}

fn overlay_find_visible_text_rect(app: &App, needle: &str) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                if matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt == needle) {
                    return tree.node_screen_bounds(nid);
                }
            }
            None
        },
        None,
    )
}

fn overlay_scroll_metrics(app: &App, nid: NodeId) -> (f32, f32, Option<NodeId>, bool) {
    app.get_scene().with_read(
        |tree: &SceneTree| -> (f32, f32, Option<NodeId>, bool) {
            tree.get_node(nid)
                .map(|node: &SceneNode| {
                    let lb: LayoutBox = node.get_layout_box();
                    let sy: f32 = lb.get_scroll_offset().get_y();
                    let max_sy: f32 = (lb.get_content_size().get_height()
                        - lb.get_bounds().get_height())
                    .max(0.0);
                    let stop_prop: bool =
                        node.style_ref().get_paint().get_stop_scroll_propagation();
                    (sy, max_sy, node.parent_id(), stop_prop)
                })
                .unwrap_or((0.0, 0.0, None, false))
        },
        (0.0, 0.0, None, false),
    )
}

#[test]
fn sidebar_has_two_independent_scroll_regions_and_fixed_chrome() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("sidebar-dual-scroll-home");
    let ws: PathBuf = make_app_temp_dir("sidebar-dual-scroll-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::MacOs, 1440, 900, &home, &ws);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let (ws_nid, ws_rect_short): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, HIST_WORKSPACE_SCROLL_A11Y)
            .expect("workspace scroll viewport");
    let (th_nid, th_rect_short): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, HIST_THREADS_SCROLL_A11Y)
            .expect("threads scroll viewport");
    assert_ne!(ws_nid, th_nid);
    let (_, _, ws_parent, ws_stop): (f32, f32, Option<NodeId>, bool) =
        overlay_scroll_metrics(&app, ws_nid);
    let (_, _, th_parent, th_stop): (f32, f32, Option<NodeId>, bool) =
        overlay_scroll_metrics(&app, th_nid);
    assert_ne!(ws_parent, th_parent);
    assert!(!ws_stop);
    assert!(!th_stop);
    assert!(ws_rect_short.get_height() > 0.0);
    assert!(th_rect_short.get_height() > 200.0);
    let ws_lbl_before: Rect =
        overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_SIDEBAR_WORKSPACE))
            .expect("workspace section heading");
    let mut snaps: Vec<PluginStatusSnapshot> = state.get_plugin_snapshots().get_untracked();
    let sample_view: PluginViewSpec = snaps
        .iter()
        .find(|s: &&PluginStatusSnapshot| {
            s.get_enabled() && !s.get_manifest().get_views().is_empty()
        })
        .and_then(|s: &PluginStatusSnapshot| s.get_manifest().get_views().first().cloned())
        .expect("at least one enabled plugin view");
    if let Some(first_enabled) = snaps
        .iter_mut()
        .find(|s: &&mut PluginStatusSnapshot| s.get_enabled())
    {
        let views: &mut Vec<PluginViewSpec> = first_enabled.get_mut_manifest().get_mut_views();
        for idx in 0..18_u16 {
            let mut extra: PluginViewSpec = sample_view.clone();
            let _: &mut PluginViewSpec = extra
                .set_id(format!("test.sidebar.extra.{idx}"))
                .set_title(format!("Extra View {idx}"))
                .set_order(500 + idx)
                .set_show_in_sidebar(true);
            views.push(extra);
        }
    }
    let _: bool = state.get_plugin_snapshots().set(snaps);
    for idx in 0..18_u16 {
        let extra_id: String = format!("test.sidebar.extra.{idx}");
        state.set_plugin_pinned_in_sidebar(&extra_id, true);
    }
    let mut threads: Vec<AgentConversationThread> = Vec::with_capacity(28);
    for idx in 0..28_usize {
        threads.push(AgentConversationThread::new(
            format!("sidebar-thread-{idx}"),
            format!("Sidebar Thread {idx}"),
            "2026-12-19T00:00:00Z".to_string(),
            Vec::new(),
            Vec::new(),
        ));
    }
    let _: bool = state.get_threads().set(threads);
    let _: FrameStats = settle_app_animations(&mut app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "sidebar dual scroll audit failed: {:?}",
        report.get_findings()
    );
    let (_, ws_rect_tall): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, HIST_WORKSPACE_SCROLL_A11Y)
            .expect("workspace scroll viewport after seeding");
    let (_, th_rect_tall): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, HIST_THREADS_SCROLL_A11Y)
            .expect("threads scroll viewport after seeding");
    let (_, ws_max_y, _, _): (f32, f32, Option<NodeId>, bool) =
        overlay_scroll_metrics(&app, ws_nid);
    let (_, th_max_y, _, _): (f32, f32, Option<NodeId>, bool) =
        overlay_scroll_metrics(&app, th_nid);
    assert!(
        ws_max_y > 20.0,
        "workspace scroll must overflow: {ws_max_y}"
    );
    assert!(th_max_y > 20.0, "threads scroll must overflow: {th_max_y}");
    let middle_span: f32 = th_rect_tall.bottom() - ws_lbl_before.get_y();
    assert!(
        ws_rect_tall.get_height() <= middle_span * 0.42 + 2.0,
        "workspace scroll must stay capped near 38%: ws_h={} middle={middle_span}",
        ws_rect_tall.get_height()
    );
    assert!(
        (th_rect_tall.bottom() - th_rect_short.bottom()).abs() <= 1.0,
        "footer boundary must stay fixed"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(ws_nid, Point::new(0.0, 24.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (ws_sy_1, _, _, _): (f32, f32, Option<NodeId>, bool) = overlay_scroll_metrics(&app, ws_nid);
    let (th_sy_1, _, _, _): (f32, f32, Option<NodeId>, bool) = overlay_scroll_metrics(&app, th_nid);
    let ws_lbl_after: Rect =
        overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_SIDEBAR_WORKSPACE))
            .expect("workspace heading after scroll");
    assert!((ws_sy_1 - 24.0).abs() <= 0.5);
    assert!(th_sy_1.abs() <= 0.5);
    assert!((ws_lbl_after.get_y() - ws_lbl_before.get_y()).abs() <= 0.5);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(th_nid, Point::new(0.0, 36.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (ws_sy_2, _, _, _): (f32, f32, Option<NodeId>, bool) = overlay_scroll_metrics(&app, ws_nid);
    let (th_sy_2, _, _, _): (f32, f32, Option<NodeId>, bool) = overlay_scroll_metrics(&app, th_nid);
    assert!((ws_sy_2 - 24.0).abs() <= 0.5);
    assert!((th_sy_2 - 36.0).abs() <= 0.5);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn responsive_forms_pair_on_wide_and_chat_inspector_clears_top_without_stale_pill() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert!(!CHAT_CHARTER_EMPTY_HINT.contains(" / /charter"));
    let home: PathBuf = make_app_temp_dir("responsive-forms-home");
    let ws: PathBuf = make_app_temp_dir("responsive-forms-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::MacOs, 1440, 900, &home.join("wide"), &ws);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    state.open_settings_tab(1);
    state.open_empty_model_form();
    let _: FrameStats = settle_app_animations(&mut app);
    let key_wide: Rect = overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_MODELS_FIELD_KEY))
        .expect("wide models API key label");
    let model_wide: Rect =
        overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_MODELS_FIELD_MODEL))
            .expect("wide models model ID label");
    assert!(
        (key_wide.get_y() - model_wide.get_y()).abs() <= 4.0
            && model_wide.get_x() > key_wide.get_x() + 80.0,
        "models key/model fields must sit side-by-side on wide viewport: key={key_wide:?} model={model_wide:?}"
    );
    let _: bool = state.pop_top_overlay();
    let _: FrameStats = settle_app_animations(&mut app);
    state.switch_center_view(WorkspaceCenterView::Swarm);
    let _: FrameStats = settle_app_animations(&mut app);
    let name_wide: Rect =
        overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_SWARM_FIELD_PROF_NAME))
            .expect("swarm name label");
    let role_wide: Rect = overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_COMMON_ROLE))
        .expect("swarm role label");
    assert!(
        (name_wide.get_y() - role_wide.get_y()).abs() <= 4.0
            && role_wide.get_x() > name_wide.get_x() + 80.0,
        "swarm name/role fields must sit side-by-side on wide viewport: name={name_wide:?} role={role_wide:?}"
    );
    let s_model_wide: Rect =
        overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_SWARM_FIELD_PROF_MODEL))
            .expect("swarm model label");
    let s_ws_wide: Rect = overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_SWARM_ROW_WS_LABEL))
        .expect("swarm workspace label");
    assert!(
        (s_model_wide.get_y() - s_ws_wide.get_y()).abs() <= 4.0
            && s_ws_wide.get_x() > s_model_wide.get_x() + 80.0,
        "swarm model/workspace fields must sit side-by-side on wide viewport: model={s_model_wide:?} ws={s_ws_wide:?}"
    );
    state.switch_center_view(WorkspaceCenterView::Chat);
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_chat_turn(ChatRole::User, "You", "/yolo".to_string(), Vec::new());
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Switched permission posture.".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, scroll_before): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat scroll viewport before charter");
    let (_, spacer_before): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, CHAT_TOP_SPACER_A11Y)
            .expect("chat top spacer before charter");
    state.toggle_chat_inspector_tab(ChatInspectorTab::Charter);
    let _: FrameStats = settle_app_animations(&mut app);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (_, scroll_after): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat scroll viewport after charter");
    let (_, pop_rect): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, CHAT_DETACHED_POPOVER_A11Y)
            .expect("charter inspector popover");
    let (_, spacer_after): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, CHAT_TOP_SPACER_A11Y)
            .expect("chat top spacer after charter");
    assert!((scroll_after.get_y() - scroll_before.get_y()).abs() <= 0.01);
    assert!((scroll_after.get_height() - scroll_before.get_height()).abs() <= 0.01);
    assert!(
        spacer_after.get_height() > spacer_before.get_height() + pop_rect.get_height() - 1.0,
        "top spacer must expand to clear floating inspector: before={spacer_before:?} after={spacer_after:?} pop={pop_rect:?}"
    );
    assert!(
        overlay_find_visible_a11y_node(&app, t(loc, I18N_KEY_CHAT_JUMP_TO_LATEST_A11Y)).is_none(),
        "jump-to-latest pill must stay hidden on non-overflowing chat"
    );
    let _: Option<SessionSnapshotSummary> = state.capture_active_session_snapshot(
        "Before Compact",
        SessionSnapshotTrigger::AutoBeforeCompact,
    );
    state.toggle_chat_inspector_tab(ChatInspectorTab::Snapshots);
    let _: FrameStats = settle_app_animations(&mut app);
    for _ in 0..4 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let snap_title_r: Rect =
        overlay_find_visible_text_rect(&app, t(loc, I18N_KEY_CHAT_SNAPSHOTS_TITLE))
            .expect("snapshots inspector title");
    let (_, snap_save_r): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, t(loc, I18N_KEY_CHAT_SNAPSHOTS_SAVE))
            .expect("snapshots save button");
    let (_, snap_close_r): (NodeId, Rect) =
        overlay_find_visible_a11y_node(&app, CHAT_INSPECTOR_CLOSE_A11Y)
            .expect("snapshots close button");
    assert!(
        (snap_save_r.get_y() + snap_save_r.get_height() * 0.5
            - (snap_close_r.get_y() + snap_close_r.get_height() * 0.5))
            .abs()
            <= 4.0
            && snap_save_r.right() <= snap_close_r.get_x() - 2.0
            && snap_save_r.get_x() > snap_title_r.get_x(),
        "snapshots save button must sit inline in header left of close: title={snap_title_r:?} save={snap_save_r:?} close={snap_close_r:?}"
    );
    let has_dup_trigger_meta: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes().iter().any(|n: &SceneNode| {
                n.get_alive()
                    && matches!(*n.get_kind(), NodeKind::Text(ref txt) if txt.starts_with("Before Compact · "))
            })
        },
        false,
    );
    assert!(
        !has_dup_trigger_meta,
        "snapshot subtitle must not repeat trigger label when equal to title"
    );
    let (mut narrow_app, narrow_state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::Ios, 320, 800, &home.join("narrow"), &ws);
    let _: FrameStats = settle_app_animations(&mut narrow_app);
    narrow_state.open_settings_tab(1);
    narrow_state.open_empty_model_form();
    let _: FrameStats = settle_app_animations(&mut narrow_app);
    let key_narrow: Rect =
        overlay_find_visible_text_rect(&narrow_app, t(loc, I18N_KEY_MODELS_FIELD_KEY))
            .expect("narrow models API key label");
    let model_narrow: Rect =
        overlay_find_visible_text_rect(&narrow_app, t(loc, I18N_KEY_MODELS_FIELD_MODEL))
            .expect("narrow models model ID label");
    assert!(
        model_narrow.get_y() > key_narrow.get_y() + 12.0,
        "models key/model fields must stack on narrow viewport: key={key_narrow:?} model={model_narrow:?}"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

fn ov_is_descendant(tree: &SceneTree, node_id: NodeId, ancestor: NodeId) -> bool {
    let mut current: Option<NodeId> = Some(node_id);
    while let Some(nid) = current {
        if nid == ancestor {
            return true;
        }
        let Some(node) = tree.get_node(nid) else {
            return false;
        };
        current = node.parent_id();
    }
    false
}

fn ov_find_settings_dialog(tree: &SceneTree, settings_label: &str) -> Option<NodeId> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let is_dialog: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            a.get_role() == A11yRole::Dialog && a.get_label() == settings_label
        });
        if !is_dialog {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if tree.is_node_structurally_visible(nid) {
            return Some(nid);
        }
    }
    None
}

fn ov_find_structural_node(
    app: &App,
    label: &str,
    role: Option<A11yRole>,
    nth: usize,
) -> Option<NodeId> {
    let settings_label: &str = t(AppLocale::En, I18N_KEY_NAV_SETTINGS);
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<NodeId> {
            let dialog_opt: Option<NodeId> = ov_find_settings_dialog(tree, settings_label);
            let mut a11y_hits: Vec<(f32, f32, usize, NodeId)> = Vec::new();
            let mut text_fallback: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(dialog_id) = dialog_opt
                    && !ov_is_descendant(tree, nid, dialog_id)
                {
                    continue;
                }
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                let Some(bounds) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    continue;
                }
                let is_group_wrapper: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Group
                        && tree.children_iter(nid).any(|cid: NodeId| {
                            tree.get_node(cid).is_some_and(|child: &SceneNode| {
                                child
                                    .a11y_props_ref()
                                    .is_some_and(|ca: &A11yProps| ca.get_label() == label)
                            })
                        })
                });
                let role_ok: bool = match role {
                    Some(want) => node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_role() == want),
                    None => true,
                };
                let label_ok: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label);
                if !is_group_wrapper && role_ok && label_ok {
                    a11y_hits.push((bounds.get_y(), bounds.get_x(), idx, nid));
                    continue;
                }
                if role.is_none()
                    && nth == 0
                    && text_fallback.is_none()
                    && let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt.trim() == label
                {
                    text_fallback = Some(node.parent_id().unwrap_or(nid));
                }
            }
            a11y_hits.sort_by(
                |a: &(f32, f32, usize, NodeId), b: &(f32, f32, usize, NodeId)| {
                    a.0.total_cmp(&b.0)
                        .then_with(|| a.1.total_cmp(&b.1))
                        .then_with(|| a.2.cmp(&b.2))
                },
            );
            a11y_hits
                .get(nth)
                .map(|entry: &(f32, f32, usize, NodeId)| entry.3)
                .or(text_fallback)
        },
        None,
    )
}

fn ov_scroll_and_click_node(app: &mut App, node_id: NodeId, x_frac: f32) -> Rect {
    let wid: WindowId = app.get_window_state().get_id();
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
        let mut prev_y: Option<f32> = None;
        for _ in 0..8 {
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
            if let Some(last_y) = prev_y
                && (tb.get_y() - last_y).abs() < 0.5
            {
                break;
            }
            prev_y = Some(tb.get_y());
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
        .expect("missing bounds for structural control");
    let cx: f32 = bounds.get_x() + (bounds.get_width() * x_frac).max(4.0);
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(app);
    bounds
}

fn ov_scroll_and_click(app: &mut App, label: &str, role: Option<A11yRole>, nth: usize) -> Rect {
    let node_id: NodeId = ov_find_structural_node(app, label, role, nth)
        .unwrap_or_else(|| panic!("missing structural control `{label}` (nth={nth})"));
    ov_scroll_and_click_node(app, node_id, 0.5)
}

fn ov_type_into_input(app: &mut App, placeholder: &str, text: &str) {
    let node_id: NodeId = ov_find_structural_node(app, placeholder, None, 0)
        .unwrap_or_else(|| panic!("missing structural input `{placeholder}`"));
    let _: Rect = ov_scroll_and_click_node(app, node_id, 0.25);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
    let _: FrameStats = settle_app_animations(app);
}

fn ov_scene_contains_text(app: &App, needle: &str) -> bool {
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
fn settings_agent_safety_sandbox_pairing_and_update_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let base: PathBuf = make_app_temp_dir("cov-settings-safety");
    let home: PathBuf = base.join("home");
    let ws: PathBuf = base.join("ws");
    let extra_ro: PathBuf = base.join("extra-ro");
    let extra_rw: PathBuf = base.join("extra-rw");
    let extra_dn: PathBuf = base.join("extra-denied");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&extra_ro).unwrap();
    fs::create_dir_all(&extra_rw).unwrap();
    fs::create_dir_all(&extra_dn).unwrap();
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::MacOs, 1280, 900, &home, &ws);
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_custom_system_persona("Concise senior engineer.".to_string())
        .set_reduced_motion(true);
    state.update_preferences(prefs);
    state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut app);
    let verified_lbl: &str = t(loc, I18N_KEY_SETTINGS_UPD_SHA256_OK);
    let mut upd_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = upd_snap
        .set_phase(ReleaseUpdatePhase::ReadyToInstall)
        .set_current_version("0.6.24".to_string())
        .set_latest_version("0.6.25".to_string())
        .set_sha256_verified(true)
        .set_detail(format!("Ready ({verified_lbl})"));
    let expected_detail: String = I18nLabels::localize_updater_detail(loc, &upd_snap);
    let _: bool = state.get_release_update_snapshot().set(upd_snap);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(ov_scene_contains_text(&app, verified_lbl));
    assert!(ov_scene_contains_text(&app, &expected_detail));
    let _: bool = state
        .get_release_update_snapshot()
        .set(ReleaseUpdateSnapshot::default());
    state.open_settings_tab(2);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(ov_scene_contains_text(&app, "24"));
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SETTINGS_PAIRING_APPLY),
        Some(A11yRole::Button),
        0,
    );
    let start_regime: SubAgentExecutionRegime = state
        .subagent_config_store_snapshot()
        .get_execution_regime();
    let mut saw_delegated: bool = start_regime == SubAgentExecutionRegime::Delegated;
    for _ in 0..3 {
        let cur_regime: SubAgentExecutionRegime = state
            .subagent_config_store_snapshot()
            .get_execution_regime();
        let cur_lbl: &str = match cur_regime {
            SubAgentExecutionRegime::Auto => t(loc, I18N_KEY_COMMON_AUTO),
            SubAgentExecutionRegime::Solo => t(loc, I18N_KEY_COMMON_SOLO),
            SubAgentExecutionRegime::Delegated => t(loc, I18N_KEY_COMMON_DELEGATED),
        };
        let _: Rect = ov_scroll_and_click(&mut app, cur_lbl, Some(A11yRole::Button), 0);
        let next_regime: SubAgentExecutionRegime = state
            .subagent_config_store_snapshot()
            .get_execution_regime();
        if next_regime == SubAgentExecutionRegime::Delegated {
            saw_delegated = true;
        }
    }
    assert!(saw_delegated);
    assert_eq!(
        state
            .subagent_config_store_snapshot()
            .get_execution_regime(),
        start_regime
    );
    let add_lbl: &str = t(loc, I18N_KEY_SANDBOX_BTN_ADD);
    let rm_lbl: &str = t(loc, I18N_KEY_SANDBOX_BTN_REMOVE);
    let ro_add_a11y: String = format!("{add_lbl}: {}", t(loc, I18N_KEY_SANDBOX_EXTRA_RO_LABEL));
    let _: Rect = ov_scroll_and_click(&mut app, &ro_add_a11y, Some(A11yRole::Button), 0);
    assert!(ov_scene_contains_text(
        &app,
        "Sandbox path entry cannot be empty"
    ));
    let ro_str: String = extra_ro.to_string_lossy().into_owned();
    ov_type_into_input(
        &mut app,
        t(loc, I18N_KEY_SANDBOX_EXTRA_RO_PLACEHOLDER),
        &ro_str,
    );
    let _: Rect = ov_scroll_and_click(&mut app, &ro_add_a11y, Some(A11yRole::Button), 0);
    let ro_saved: String = state
        .get_user_preferences()
        .get_untracked()
        .get_sandbox_allowed_read_paths()
        .first()
        .cloned()
        .expect("saved read-only path");
    let ro_rm_a11y: String = format!("{rm_lbl}: {ro_saved}");
    let _: Rect = ov_scroll_and_click(&mut app, &ro_rm_a11y, Some(A11yRole::Button), 0);
    assert!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_sandbox_allowed_read_paths()
            .is_empty()
    );
    let rw_add_a11y: String = format!("{add_lbl}: {}", t(loc, I18N_KEY_SANDBOX_EXTRA_RW_LABEL));
    let rw_str: String = extra_rw.to_string_lossy().into_owned();
    ov_type_into_input(
        &mut app,
        t(loc, I18N_KEY_SANDBOX_EXTRA_RW_PLACEHOLDER),
        &rw_str,
    );
    let _: Rect = ov_scroll_and_click(&mut app, &rw_add_a11y, Some(A11yRole::Button), 0);
    let rw_saved: String = state
        .get_user_preferences()
        .get_untracked()
        .get_sandbox_allowed_write_paths()
        .first()
        .cloned()
        .expect("saved read-write path");
    let rw_rm_a11y: String = format!("{rm_lbl}: {rw_saved}");
    let _: Rect = ov_scroll_and_click(&mut app, &rw_rm_a11y, Some(A11yRole::Button), 0);
    assert!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_sandbox_allowed_write_paths()
            .is_empty()
    );
    let dn_add_a11y: String = format!("{add_lbl}: {}", t(loc, I18N_KEY_SANDBOX_DENIED_PATHS_LABEL));
    let dn_str: String = extra_dn.to_string_lossy().into_owned();
    ov_type_into_input(
        &mut app,
        t(loc, I18N_KEY_SANDBOX_DENIED_PATHS_PLACEHOLDER),
        &dn_str,
    );
    let _: Rect = ov_scroll_and_click(&mut app, &dn_add_a11y, Some(A11yRole::Button), 0);
    let dn_saved: String = state
        .get_user_preferences()
        .get_untracked()
        .get_sandbox_denied_paths()
        .first()
        .cloned()
        .expect("saved denied path");
    let dn_rm_a11y: String = format!("{rm_lbl}: {dn_saved}");
    let _: Rect = ov_scroll_and_click(&mut app, &dn_rm_a11y, Some(A11yRole::Button), 0);
    assert!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_sandbox_denied_paths()
            .is_empty()
    );
    let mode_lbl: &str = t(loc, I18N_KEY_SANDBOX_MODE_LABEL);
    let ws_mode_a11y: String = format!(
        "{mode_lbl}: {}",
        t(loc, I18N_KEY_SANDBOX_MODE_WORKSPACE_WRITE)
    );
    let ro_mode_a11y: String = format!("{mode_lbl}: {}", t(loc, I18N_KEY_SANDBOX_MODE_READ_ONLY));
    let _: Rect = ov_scroll_and_click(&mut app, &ws_mode_a11y, Some(A11yRole::Button), 0);
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    let _: Rect = ov_scroll_and_click(&mut app, &ro_mode_a11y, Some(A11yRole::Button), 0);
    assert_eq!(
        state.sandbox_engine().policy().get_mode(),
        SandboxMode::ReadOnly
    );
    let _: SandboxDecision = state
        .sandbox_engine()
        .check_path(&ws.join("src/lib.rs"), SandboxAccessKind::Write);
    assert!(!state.sandbox_blocked_audit(10).is_empty());
    let _: Rect = ov_scroll_and_click(&mut app, &ws_mode_a11y, Some(A11yRole::Button), 0);
    assert!(ov_scene_contains_text(&app, "lib.rs"));
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SANDBOX_AUDIT_CLEAR),
        Some(A11yRole::Button),
        0,
    );
    assert!(state.sandbox_blocked_audit(10).is_empty());
    let net_lbl: &str = t(loc, I18N_KEY_SANDBOX_NET_LABEL);
    let loopback_a11y: String =
        format!("{net_lbl}: {}", t(loc, I18N_KEY_SANDBOX_NET_LOOPBACK_ONLY));
    let allow_all_a11y: String = format!("{net_lbl}: {}", t(loc, I18N_KEY_SANDBOX_NET_ENABLED));
    let deny_all_a11y: String = format!("{net_lbl}: {}", t(loc, I18N_KEY_SANDBOX_NET_DISABLED));
    let allow_hosts_a11y: String =
        format!("{net_lbl}: {}", t(loc, I18N_KEY_SANDBOX_NET_ALLOW_HOSTS));
    let _: Rect = ov_scroll_and_click(&mut app, &loopback_a11y, Some(A11yRole::Button), 0);
    assert_eq!(
        state.sandbox_engine().policy().get_network(),
        &SandboxNetworkPolicy::LoopbackOnly
    );
    let _: Rect = ov_scroll_and_click(&mut app, &allow_all_a11y, Some(A11yRole::Button), 0);
    assert_eq!(
        state.sandbox_engine().policy().get_network(),
        &SandboxNetworkPolicy::AllowAll
    );
    let _: Rect = ov_scroll_and_click(&mut app, &deny_all_a11y, Some(A11yRole::Button), 0);
    assert_eq!(
        state.sandbox_engine().policy().get_network(),
        &SandboxNetworkPolicy::DenyAll
    );
    state.set_sandbox_network_policy(SandboxNetworkPolicy::AllowHosts(vec![
        "example.org".to_string(),
    ]));
    let next_rev: u64 = state.get_sandbox_revision().get_untracked().wrapping_add(1);
    let _: bool = state.get_sandbox_revision().set(next_rev);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Rect = ov_scroll_and_click(&mut app, &allow_hosts_a11y, Some(A11yRole::Button), 0);
    assert!(
        ov_find_structural_node(
            &app,
            t(loc, I18N_KEY_SANDBOX_NET_HOSTS_PLACEHOLDER),
            None,
            0
        )
        .is_some()
    );
    state.toggle_theme_mode();
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn settings_peer_bridge_a2a_mcp_qr_and_import_error_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let base: PathBuf = make_app_temp_dir("cov-settings-peer");
    let home: PathBuf = base.join("home");
    let ws: PathBuf = base.join("ws");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&ws).unwrap();
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::MacOs, 1280, 900, &home, &ws);
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_reduced_motion(true);
    state.update_preferences(prefs);
    let mcp_spec: McpServerSpec = McpServerSpec::new(
        "demo-probe-mcp".to_string(),
        McpTransportKind::Stdio,
        "/nonexistent-euv-mcp-bin-cov".to_string(),
    );
    let _: bool = state.get_configured_mcp_servers().set(vec![mcp_spec]);
    let mut probe_errs: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> =
        probe_errs.insert("demo-probe-mcp".to_string(), "binary not found".to_string());
    let _: bool = state.get_mcp_probe_errors().set(probe_errs);
    assert!(state.start_local_a2a_server("127.0.0.1:0", None).is_ok());
    let mut card: A2aAgentCard = A2aAgentCard::default();
    let _: &mut A2aAgentCard = card
        .set_name("Peer Worker".to_string())
        .set_version("1.2.3".to_string())
        .set_skills(vec![A2aAgentSkill::new(
            "review".to_string(),
            "Review".to_string(),
            "Reviews diffs".to_string(),
        )]);
    let mut peer: A2aPeerProfile = A2aPeerProfile::create(
        "peer-cov".to_string(),
        "Peer Worker".to_string(),
        "http://127.0.0.1:9420".to_string(),
        String::new(),
    );
    let _: &mut A2aPeerProfile = peer.set_card(Some(card));
    let _: bool = state.get_a2a_peers().set(vec![peer]);
    state.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SETTINGS_SEC_MCP_A2A_PEERS),
        None,
        0,
    );
    assert!(ov_scene_contains_text(&app, "binary not found"));
    assert!(ov_scene_contains_text(&app, "1.2.3"));
    assert!(ov_scene_contains_text(
        &app,
        t(loc, I18N_KEY_SIDEBAR_STATUS_RUNNING)
    ));
    let probe_a11y: String = format!("{} demo-probe-mcp", t(loc, I18N_KEY_COMMON_TEST));
    let _: Rect = ov_scroll_and_click(&mut app, &probe_a11y, Some(A11yRole::Button), 0);
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SETTINGS_A2A_BTN_STOP),
        Some(A11yRole::Button),
        0,
    );
    assert!(!state.get_a2a_server_running().get_untracked());
    assert_eq!(
        state.get_a2a_status_notice().get_untracked(),
        t(loc, I18N_KEY_SETTINGS_MSG_A2A_SERVER_STOPPED)
    );
    let _: Rect = ov_scroll_and_click(&mut app, t(loc, I18N_KEY_SETTINGS_SEC_PAIRING), None, 0);
    let _: bool = state.get_qr_generator_mode().set(QR_GEN_MODE_CONFIG_SYNC);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_QR_BTN_COPY_URI),
        Some(A11yRole::Button),
        0,
    );
    assert_eq!(
        state.get_status_banner().get_untracked(),
        t(loc, I18N_KEY_SETTINGS_LOG_QR_COPIED)
    );
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SETTINGS_SEC_STORAGE_SYNC),
        None,
        0,
    );
    let copy_path_lbl: &str = t(loc, I18N_KEY_SETTINGS_BTN_COPY_PATH);
    let _: Rect = ov_scroll_and_click(&mut app, copy_path_lbl, Some(A11yRole::Button), 0);
    let _: Rect = ov_scroll_and_click(&mut app, copy_path_lbl, Some(A11yRole::Button), 1);
    let copied_path_count: usize = state
        .get_log_entries()
        .get_untracked()
        .iter()
        .filter(|entry: &&LogEntry| {
            entry.get_message().as_str() == t(loc, I18N_KEY_SETTINGS_LOG_PATH_COPIED)
        })
        .count();
    assert!(copied_path_count >= 2);
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SETTINGS_STORAGE_BTN_EXPORT),
        Some(A11yRole::Button),
        0,
    );
    assert!(ov_scene_contains_text(&app, SET_STORAGE_EXPORT_OK));
    let vault_path: PathBuf = state.active_secrets_vault_path();
    let _: Result<(), io::Error> = fs::remove_file(&vault_path);
    fs::create_dir_all(vault_path.join("blocker")).unwrap();
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SETTINGS_STORAGE_BTN_IMPORT),
        Some(A11yRole::Button),
        0,
    );
    assert!(ov_scene_contains_text(&app, "failed"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&vault_path);
    state.stop_local_a2a_server();
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn swarm_panel_profiles_roster_collab_and_board_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let base: PathBuf = make_app_temp_dir("cov-swarm-panel");
    let home: PathBuf = base.join("home");
    let ws: PathBuf = base.join("ws");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&ws).unwrap();
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) =
        boot_overlay_app(PlatformKind::MacOs, 1280, 900, &home, &ws);
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_reduced_motion(true);
    state.update_preferences(prefs);
    state.select_plugin_view(VIEW_ID_BUILTIN_SWARM);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SWARM_TAB_BOARD),
        Some(A11yRole::Tab),
        0,
    );
    assert!(ov_scene_contains_text(
        &app,
        t(loc, I18N_KEY_SWARM_EMPTY_BOARD)
    ));
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SWARM_TAB_ROSTER),
        Some(A11yRole::Tab),
        0,
    );
    let collab_btn_lbl: &str = t(loc, I18N_KEY_SWARM_BTN_COLLABORATE);
    let _: Rect = ov_scroll_and_click(&mut app, collab_btn_lbl, Some(A11yRole::Button), 0);
    assert!(ov_scene_contains_text(
        &app,
        t(loc, I18N_KEY_SWARM_ERR_GOAL_REQUIRED)
    ));
    ov_type_into_input(
        &mut app,
        t(loc, I18N_KEY_SWARM_PLACEHOLDER_COLLAB_GOAL),
        "Audit module",
    );
    let _: Rect = ov_scroll_and_click(&mut app, collab_btn_lbl, Some(A11yRole::Button), 0);
    assert!(ov_scene_contains_text(
        &app,
        t(loc, I18N_KEY_SWARM_ERR_NO_TARGETS)
    ));
    ov_type_into_input(
        &mut app,
        t(loc, I18N_KEY_SWARM_PLACEHOLDER_COLLAB_TARGETS),
        "adhoc-agent",
    );
    let _: Rect = ov_scroll_and_click(&mut app, collab_btn_lbl, Some(A11yRole::Button), 0);
    assert!(!state.subagent_scheduler().list_tasks().is_empty());
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SWARM_TAB_PROFILES),
        Some(A11yRole::Tab),
        0,
    );
    let save_btn_lbl: &str = t(loc, I18N_KEY_SWARM_BTN_SAVE_PROFILE);
    let _: Rect = ov_scroll_and_click(&mut app, save_btn_lbl, Some(A11yRole::Button), 0);
    assert!(ov_scene_contains_text(
        &app,
        t(loc, I18N_KEY_SWARM_ERR_NAME_REQUIRED)
    ));
    ov_type_into_input(
        &mut app,
        t(loc, I18N_KEY_SWARM_PLACEHOLDER_PROF_NAME),
        "worker-rw",
    );
    let _: Rect = ov_scroll_and_click(&mut app, save_btn_lbl, Some(A11yRole::Button), 0);
    assert!(ov_scene_contains_text(&app, "worker-rw"));
    assert!(ov_scene_contains_text(
        &app,
        t(loc, I18N_KEY_COMMON_READ_WRITE)
    ));
    let tasks_before_spawn: usize = state.subagent_scheduler().list_tasks().len();
    let _: Rect = ov_scroll_and_click(
        &mut app,
        t(loc, I18N_KEY_SWARM_BTN_SPAWN_SHORT),
        Some(A11yRole::Button),
        0,
    );
    assert!(state.subagent_scheduler().list_tasks().len() > tasks_before_spawn);
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}
