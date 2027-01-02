use super::*;

#[test]
fn desktop_tablet_and_mobile_single_page_codex_workspace_pass_ui_anomaly_auditor() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("anomaly");
    seed_sample_workspace(&ws);
    let viewports: [(
        PlatformKind,
        u32,
        u32,
        f32,
        SafeAreaInsets,
        WorkspaceViewportMode,
    ); 4] = [
        (
            PlatformKind::MacOs,
            1280,
            820,
            2.0,
            SafeAreaInsets::default(),
            WorkspaceViewportMode::Desktop,
        ),
        (
            PlatformKind::MacOs,
            1440,
            900,
            2.0,
            SafeAreaInsets::default(),
            WorkspaceViewportMode::Desktop,
        ),
        (
            PlatformKind::IpadOs,
            820,
            1024,
            2.0,
            SafeAreaInsets::new(24.0, 0.0, 20.0, 0.0),
            WorkspaceViewportMode::Tablet,
        ),
        (
            PlatformKind::Ios,
            390,
            844,
            3.0,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            WorkspaceViewportMode::Mobile,
        ),
    ];
    let center_views: [WorkspaceCenterView; 4] = [
        WorkspaceCenterView::Chat,
        WorkspaceCenterView::Terminal,
        WorkspaceCenterView::Swarm,
        WorkspaceCenterView::Skills,
    ];
    let mobile_tabs: [&str; 3] = [MOBILE_TAB_HISTORY, MOBILE_TAB_CHAT, MOBILE_TAB_TOOLS];
    for (platform, w, h, scale, safe_area, expected_mode) in viewports.into_iter() {
        assert_eq!(AgentClientState::classify_viewport(w as f32), expected_mode);
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            w,
            h,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_initial_scale(scale);
        spec.set_safe_area(safe_area);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        state.open_file_preview("src/lib.rs");
        assert!(state.get_code_modal_open().get_untracked());
        assert_eq!(
            state.get_center_view().get_untracked(),
            WorkspaceCenterView::Chat
        );
        let modal_stats: FrameStats = settle_app_animations(&mut app);
        assert_ne!(modal_stats.get_frame_hash(), 0);
        let modal_report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            modal_report.get_error_count(),
            0,
            "Code modal UI anomaly errors on {:?} {}x{}: {:?}",
            platform,
            w,
            h,
            modal_report.get_findings()
        );
        state.close_overlay(OverlayLayer::CodeViewer);
        if expected_mode == WorkspaceViewportMode::Mobile {
            state.push_overlay(OverlayLayer::MobileFilesDrawer);
            let drawer_stats: FrameStats = settle_app_animations(&mut app);
            assert_ne!(drawer_stats.get_frame_hash(), 0);
            let drawer_report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                drawer_report.get_error_count(),
                0,
                "Mobile files drawer UI anomaly errors: {:?}",
                drawer_report.get_findings()
            );
            state.open_file_preview("src/lib.rs");
            assert!(state.get_mobile_files_drawer_open().get_untracked());
            assert!(state.get_code_modal_open().get_untracked());
            let fs_stats: FrameStats = settle_app_animations(&mut app);
            assert_ne!(fs_stats.get_frame_hash(), 0);
            let fs_report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                fs_report.get_error_count(),
                0,
                "Mobile fullscreen code viewer UI anomaly errors: {:?}",
                fs_report.get_findings()
            );
            assert!(state.pop_top_overlay());
            assert!(!state.get_code_modal_open().get_untracked());
            assert!(state.get_mobile_files_drawer_open().get_untracked());
            assert!(state.pop_top_overlay());
            assert!(!state.get_mobile_files_drawer_open().get_untracked());
        }
        for dark_mode in [false, true] {
            if dark_mode {
                state.toggle_theme_mode();
            }
            if expected_mode == WorkspaceViewportMode::Mobile {
                for tab in mobile_tabs.iter() {
                    state.select_mobile_tab(tab);
                    let first_stats: FrameStats = app.step_frame().unwrap();
                    for _ in 0..30 {
                        if !app.has_active_animations() {
                            break;
                        }
                        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                    }
                    assert_ne!(first_stats.get_frame_hash(), 0);
                    let report: UiAnomalyReport =
                        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
                    assert_eq!(
                        report.get_error_count(),
                        0,
                        "UI anomaly errors on {:?} {}x{} dark={} mobile_tab={}: {:?}",
                        platform,
                        w,
                        h,
                        dark_mode,
                        tab,
                        report.get_findings()
                    );
                }
            } else {
                for view_kind in center_views.iter() {
                    state.switch_center_view(*view_kind);
                    let first_stats: FrameStats = app.step_frame().unwrap();
                    for _ in 0..30 {
                        if !app.has_active_animations() {
                            break;
                        }
                        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                    }
                    assert_ne!(first_stats.get_frame_hash(), 0);
                    let report: UiAnomalyReport =
                        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
                    assert_eq!(
                        report.get_error_count(),
                        0,
                        "UI anomaly errors on {:?} {}x{} dark={} center_view={:?}: {:?}",
                        platform,
                        w,
                        h,
                        dark_mode,
                        view_kind,
                        report.get_findings()
                    );
                }
            }
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn custom_models_modal_saves_profiles_and_passes_ui_anomaly_auditor() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("models-ui");
    seed_sample_workspace(&ws);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_model_config_path(ws.join("models.json"));
    let presets: Vec<ProviderPresetSpec> = ModelConfigStore::default_provider_presets();
    state.apply_provider_preset(&presets[4]);
    let _: bool = state
        .get_model_form_api_key()
        .set("sk-demo-test".to_string());
    state.save_model_form_and_activate().unwrap();
    assert_eq!(
        state.get_active_model().get_untracked(),
        PRESET_MODEL_DEEPSEEK
    );
    assert!(ws.join("models.json").is_file());
    state.open_models_settings();
    let mut stats: FrameStats = app.step_frame().unwrap();
    for _ in 0..30 {
        if !app.has_active_animations() {
            break;
        }
        stats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(state.get_settings_modal_open().get_untracked());
    assert_eq!(state.get_settings_active_tab().get_untracked(), 1);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Models tab UI anomaly errors: {:?}",
        report.get_findings()
    );
    state.open_settings_tab(0);
    assert!(state.get_settings_modal_open().get_untracked());
    assert_eq!(state.get_settings_active_tab().get_untracked(), 0);
    let settings_stats: FrameStats = settle_app_animations(&mut app);
    assert_ne!(settings_stats.get_frame_hash(), 0);
    let settings_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        settings_report.get_error_count(),
        0,
        "Settings modal UI anomaly errors: {:?}",
        settings_report.get_findings()
    );
    assert!(state.pop_top_overlay());
    assert!(!state.get_settings_modal_open().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn headless_smoke_renders_deterministic_frame_hash() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("smoke");
    seed_sample_workspace(&ws);
    let first: FrameStats =
        AgentClientState::run_headless_smoke(RenderMode::Software, ws.clone()).unwrap();
    ReactiveRuntime::reset();
    let second: FrameStats =
        AgentClientState::run_headless_smoke(RenderMode::Software, ws.clone()).unwrap();
    assert!(first.get_draw_commands() > 0);
    assert_eq!(first.get_frame_hash(), second.get_frame_hash());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn right_code_tree_displays_clean_basenames_supports_collapse_and_filter() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("code-tree-ux");
    seed_sample_workspace(&ws);
    let deep_dir: PathBuf = ws.join("app").join("src").join("pages").join("models");
    fs::create_dir_all(&deep_dir).unwrap();
    fs::write(
        deep_dir.join("custom_provider_panel.rs"),
        "pub fn panel() {}\n",
    )
    .unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1440,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let tree: FileTreeNode = state.get_workspace_tree().get_untracked();
    let expanded: BTreeSet<String> = state.get_expanded_dirs().get_untracked();
    let initial_rows: Vec<CodeTreeVisibleRow> = flatten_visible_tree_rows(&tree, &expanded, "");
    assert!(
        initial_rows
            .iter()
            .all(|r: &CodeTreeVisibleRow| { !r.get_display_name().contains('/') })
    );
    assert!(
        !initial_rows
            .iter()
            .any(|r: &CodeTreeVisibleRow| r.get_rel_path() == "src/lib.rs"),
        "explorer subdirectories must start collapsed by default"
    );
    state.toggle_tree_dir("src");
    let expanded_rows: Vec<CodeTreeVisibleRow> =
        flatten_visible_tree_rows(&tree, &state.get_expanded_dirs().get_untracked(), "");
    let src_row: &CodeTreeVisibleRow = expanded_rows
        .iter()
        .find(|r: &&CodeTreeVisibleRow| r.get_rel_path() == "src/lib.rs")
        .unwrap();
    assert_eq!(src_row.get_display_name(), "lib.rs");
    state.toggle_tree_dir("src");
    let collapsed_rows: Vec<CodeTreeVisibleRow> =
        flatten_visible_tree_rows(&tree, &state.get_expanded_dirs().get_untracked(), "");
    assert!(
        !collapsed_rows
            .iter()
            .any(|r: &CodeTreeVisibleRow| r.get_rel_path() == "src/lib.rs")
    );
    let filtered_rows: Vec<CodeTreeVisibleRow> = flatten_visible_tree_rows(
        &tree,
        &state.get_expanded_dirs().get_untracked(),
        "custom_provider",
    );
    assert_eq!(filtered_rows.len(), 1);
    assert_eq!(
        filtered_rows[0].get_display_name(),
        "custom_provider_panel.rs"
    );
    assert_eq!(filtered_rows[0].get_parent_dir(), "app/src/pages/models");
    let _: bool = state
        .get_tree_filter_query()
        .set("custom_provider".to_string());
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Filtered code tree UI anomaly errors: {:?}",
        report.get_findings()
    );
    let light_vsc: VscodeExplorerPalette =
        VscodeIconTheme::active_explorer_palette(ThemeMode::Light);
    let dark_vsc: VscodeExplorerPalette = VscodeIconTheme::active_explorer_palette(ThemeMode::Dark);
    assert_ne!(light_vsc.get_sidebar_bg(), dark_vsc.get_sidebar_bg());
    assert_ne!(light_vsc.get_hover_bg(), light_vsc.get_sidebar_bg());
    assert_ne!(dark_vsc.get_hover_bg(), dark_vsc.get_sidebar_bg());
    let icon_theme: Arc<VscodeIconTheme> = VscodeIconTheme::active();
    if !icon_theme.get_icon_definitions().is_empty() {
        assert!(
            icon_theme
                .resolve_file_icon_path("main.rs", ThemeMode::Light)
                .is_some()
        );
        assert!(
            icon_theme
                .resolve_folder_icon_path("src", false, false, ThemeMode::Light)
                .is_some()
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn right_code_editor_pane_scrolls_horizontally_and_shows_reachable_scrollbar_on_wide_tall_file() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("code-hscroll");
    seed_sample_workspace(&ws);
    let mut wide_lines: Vec<String> = Vec::with_capacity(140);
    for idx in 1..=140usize {
        wide_lines.push(format!(
            "pub fn wide_function_line_{idx:03}(alpha_param: &str, beta_param: &str, gamma_param: &str, delta_param: &str, epsilon_param: usize) -> usize {{ alpha_param.len() + beta_param.len() + gamma_param.len() + delta_param.len() + epsilon_param }}"
        ));
    }
    fs::write(ws.join("src/wide_tall.rs"), wide_lines.join("\n")).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.open_file_preview("src/wide_tall.rs");
    let _: FrameStats = app.step_frame().unwrap();
    let h_scroll_info: Option<(NodeId, Rect, f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut best: Option<(NodeId, Rect, f32, f32)> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() || !matches!(node.get_kind(), NodeKind::ScrollView) {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                let lb: LayoutBox = node.get_layout_box();
                let vw: f32 = lb.get_content_bounds().get_width();
                let cw: f32 = lb.get_content_size().get_width();
                let max_x: f32 = (cw - vw).max(0.0);
                if max_x > 40.0
                    && let Some(r) = tree.node_screen_bounds(nid)
                    && r.get_x() > 400.0
                {
                    best = Some((nid, r, vw, cw));
                    break;
                }
            }
            best
        },
        None,
    );
    let (h_node, h_rect, vw, cw): (NodeId, Rect, f32, f32) =
        h_scroll_info.expect("right code editor must expose a horizontally scrollable view");
    assert!(
        cw > vw + 100.0,
        "code content_width ({cw}) must exceed viewport_width ({vw})"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let hover_pt: Point = Point::new(h_rect.get_x() + 60.0, (h_rect.get_y() + 80.0).min(760.0));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(hover_pt.get_x(), hover_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(160.0, 0.0)));
    for _ in 0..25 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let sx: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(h_node)
                .expect("h_node")
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(
        sx > 80.0,
        "horizontal scroll over right code editor must advance scroll_x, got {sx} (rect={h_rect:?}, vw={vw}, cw={cw})"
    );
    let bottom_sb_y: f32 = 820.0 - 4.0;
    let bottom_sb_x: f32 = h_rect.get_x() + vw * 0.7;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(bottom_sb_x, bottom_sb_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(bottom_sb_x, bottom_sb_y),
    ));
    for _ in 0..25 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let sx_after_sb: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(h_node)
                .expect("h_node")
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(
        sx_after_sb > sx + 20.0,
        "clicking visible bottom horizontal scrollbar track must scroll horizontally on tall files: before={sx}, after={sx_after_sb}, h_rect={h_rect:?}"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn full_feature_and_display_audit_across_all_views_commands_overlays_and_viewports() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("full-audit");
    seed_sample_workspace(&ws);
    let skill_dir: PathBuf = ws.join(".agents/skills/demo-skill");
    fs::create_dir_all(skill_dir.join("references")).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: demo-skill\ndescription: Demo skill with sub-files\n---\n# Demo Skill\n",
    )
    .unwrap();
    fs::write(
        skill_dir.join("references/guide.rs"),
        "pub fn guide_helper() -> usize { 42 }\n",
    )
    .unwrap();
    fs::write(
        ws.join(".mcp.json"),
        r#"{"mcpServers":{"local-demo":{"command":"npx","args":["-y","demo-mcp"]}}}"#,
    )
    .unwrap();
    ReactiveRuntime::reset();
    let mut desk_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    desk_spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(desk_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    for cmd in [
        "/help",
        "/status",
        "/model",
        "/yolo on",
        "/yolo off",
        "/skills",
        "/mcp",
    ] {
        state.submit_user_input(cmd);
        assert!(state.get_composer_draft().get_untracked().is_empty());
        let _: FrameStats = settle_app_animations(&mut app);
        let report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            report.get_error_count(),
            0,
            "Desktop command `{cmd}` UI anomaly errors: {:?}",
            report.get_findings()
        );
    }
    state.submit_user_input("/models");
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_settings_modal_open().get_untracked());
    assert_eq!(state.get_settings_active_tab().get_untracked(), 1);
    state.submit_user_input("/settings");
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_settings_modal_open().get_untracked());
    assert_eq!(state.get_settings_active_tab().get_untracked(), 0);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: usize = settle_motion_frames(&mut app, 25);
    assert!(!state.get_settings_modal_open().get_untracked());
    state.switch_center_view(WorkspaceCenterView::Skills);
    let _: usize = settle_motion_frames(&mut app, 25);
    assert!(
        state
            .get_progressive_state()
            .get_untracked()
            .get_discovered()
            .iter()
            .any(|m: &SkillMetadata| {
                m.get_name() == "demo-skill"
                    && m.get_resource_paths()
                        .iter()
                        .any(|p: &String| p.contains("references/guide.rs"))
            })
    );
    state.open_local_file_preview(
        skill_dir
            .join("references/guide.rs")
            .to_string_lossy()
            .as_ref(),
        "demo-skill/references/guide.rs",
    );
    let _: usize = settle_motion_frames(&mut app, 25);
    assert!(state.get_code_modal_open().get_untracked());
    let skill_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        skill_report.get_error_count(),
        0,
        "Desktop Skills + sub-file editor UI anomaly errors: {:?}",
        skill_report.get_findings()
    );
    state.switch_center_view(WorkspaceCenterView::Chat);
    state.close_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = app.step_frame().unwrap();
    let composer_input: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive()
                        && matches!(node.get_kind(), NodeKind::Input(inp) if inp.get_multiline())
                    {
                        return Some(NodeId::new(idx as u32, node.get_generation()));
                    }
                }
                None
            },
            None,
        )
        .expect("chat composer multiline input");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(composer_input));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("zhongwen".to_string(), Some((8, 8))),
    ));
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Commit("中文测试".to_string()),
    ));
    app.dispatch_window_event(WindowEvent::TextInput(wid, "\u{F700}\u{F702}".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(state.get_composer_draft().get_untracked(), "中文测试");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_composer_draft().get_untracked().is_empty());
    ReactiveRuntime::reset();
    let mut mob_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    mob_spec.set_initial_scale(3.0);
    mob_spec.set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut mob_app, mob_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(mob_spec).unwrap();
    let mob_wid: WindowId = mob_app.get_window_state().get_id();
    let _: FrameStats = mob_app.step_frame().unwrap();
    let navigation_count: usize = mob_app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut nav_count: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node_is_hidden_by_display_none(tree, nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Navigation)
                {
                    nav_count += 1;
                }
            }
            nav_count
        },
        0,
    );
    assert_eq!(
        navigation_count, 0,
        "Mobile must not render a bottom navigation dock"
    );
    let mob_composer_bottom: f32 = mob_app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if n.get_alive()
                    && n.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_label().contains("composer") || a.get_label().contains("Composer")
                    })
                {
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    return tree
                        .node_screen_bounds(nid)
                        .map(|r: Rect| r.bottom())
                        .unwrap_or(9999.0);
                }
            }
            0.0
        },
        9999.0,
    );
    assert!(
        mob_composer_bottom <= 844.0 - 34.0 + 1.0,
        "Mobile composer bottom ({mob_composer_bottom}) must stay above OS bottom safe area (810.0)"
    );
    mob_state.push_overlay(OverlayLayer::MobileFilesDrawer);
    mob_state.open_file_preview("src/lib.rs");
    let _: FrameStats = mob_app.step_frame().unwrap();
    assert!(mob_state.get_code_modal_open().get_untracked());
    assert!(mob_state.get_mobile_files_drawer_open().get_untracked());
    mob_app.dispatch_window_event(WindowEvent::KeyDown(
        mob_wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = mob_app.step_frame().unwrap();
    assert!(!mob_state.get_code_modal_open().get_untracked());
    assert!(mob_state.get_mobile_files_drawer_open().get_untracked());
    mob_app.dispatch_window_event(WindowEvent::KeyDown(
        mob_wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: usize = settle_motion_frames(&mut mob_app, 25);
    assert!(!mob_state.get_mobile_files_drawer_open().get_untracked());
    let mob_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&mob_app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        mob_report.get_error_count(),
        0,
        "Mobile full flow UI anomaly errors: {:?}",
        mob_report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn llm_tool_approval_surfaces_gate_resolves_cleanly_and_populates_composer_and_hover_tokens() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("approval-telemetry");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let call: LlmToolCall = LlmToolCall::new(
        "call-1".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        r#"{"command":"echo approved_ok"}"#.to_string(),
    );
    let (_, _, maybe_approval): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(state.get_engine(), &call);
    let pending: LlmPendingApproval = maybe_approval
        .expect("AskAlways run_command tool call must surface LlmPendingApproval for UI gate");
    assert!(!pending.get_approval_id().is_empty());
    let gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: pending.get_approval_id().clone(),
        title: GATE_TITLE_APPROVAL.to_string(),
        command_or_path: pending.get_command_or_path().clone(),
        risk_summary: pending.get_reason().clone(),
        allow_yolo_shortcut: true,
    };
    state.get_last_turn_elapsed_ms().set(1420);
    state.get_session_total_tokens().set(2450);
    state.get_last_context_tokens().set(3840);
    state.push_chat_turn_with_usage(
        ChatRole::Assistant,
        "gpt-5",
        "Waiting for permission approval.".to_string(),
        vec![gate],
        Some("↑1.2k ↓1.3k tok".to_string()),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let telemetry: String = state.get_composer_telemetry().get_untracked();
    assert!(
        telemetry.contains("1.4s")
            && telemetry.contains("2.5k tok")
            && telemetry.contains("ctx 3%"),
        "composer telemetry must render elapsed, tokens, and context %, got `{telemetry}`"
    );
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(msgs.last().unwrap().get_token_usage(), "↑1.2k ↓1.3k tok");
    assert!(
        state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::ApprovalGate { .. }))
    );
    let gate_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        gate_report.get_error_count(),
        0,
        "ApprovalGate + composer telemetry UI anomaly errors: {:?}",
        gate_report.get_findings()
    );
    state.resolve_approval(pending.get_approval_id(), true, false);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        !state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::ApprovalGate { .. })),
        "resolved ApprovalGate must be dismissed from dynamic_blocks"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn find_text_node_center(app: &App, needle: &str) -> Option<(f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched_text: bool = match node.get_kind() {
                    NodeKind::Text(txt) => txt.contains(needle),
                    _ => false,
                };
                let matched_a11y: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().contains(needle));
                if matched_text || matched_a11y {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((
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

fn dispatch_click(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

#[test]
fn code_block_fullscreen_persists_across_resize_and_safe_area_events() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("code-fullscreen");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1320,
        840,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let code_msg: ChatMessageData = ChatMessageData::new(
        "fs-code-msg-1".to_string(),
        ChatRole::Assistant,
        "Assistant".to_string(),
        "12:00".to_string(),
        "```rust\npub fn fullscreen_demo() -> u32 {\n    42\n}\n```".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![code_msg]);
    let _: FrameStats = app.step_frame().unwrap();
    let fs_pos: (f32, f32) = find_text_node_center(&app, "Fullscreen")
        .expect("EuvCodeBlock Fullscreen button must be mounted in chat code block");
    dispatch_click(&mut app, fs_pos.0, fs_pos.1);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "clicking EuvCodeBlock Fullscreen button must enter fullscreen overlay"
    );
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(28.0, 0.0, 0.0, 0.0),
    ));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1400, 880, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "EuvCodeBlock fullscreen portal must survive SafeAreaChanged and Resized events within Desktop mode"
    );
    assert!(state.pop_top_overlay());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!EuvOverlayStack::has_fullscreen());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn code_block_fullscreen_persists_across_new_messages_and_window_eviction() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("code-fullscreen-new-messages");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1320,
        840,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let first_code_msg: ChatMessageData = ChatMessageData::new(
        "fs-hist-msg-1".to_string(),
        ChatRole::Assistant,
        "Assistant".to_string(),
        "12:00:00".to_string(),
        "```rust\npub fn keep_fullscreen_alive() -> usize {\n    99\n}\n```".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![first_code_msg.clone()]);
    let _: FrameStats = app.step_frame().unwrap();
    let fs_pos: (f32, f32) = find_text_node_center(&app, "Fullscreen")
        .expect("EuvCodeBlock Fullscreen button must be mounted in chat history");
    dispatch_click(&mut app, fs_pos.0, fs_pos.1);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "clicking Fullscreen must open the fullscreen code overlay"
    );
    let mut growing_msgs: Vec<ChatMessageData> = vec![
        first_code_msg.clone(),
        ChatMessageData::new(
            "fs-hist-msg-2".to_string(),
            ChatRole::User,
            "You".to_string(),
            "12:00:05".to_string(),
            "Follow-up question while inspecting code fullscreen".to_string(),
        ),
        ChatMessageData::new(
            "fs-hist-msg-3".to_string(),
            ChatRole::Assistant,
            "Assistant".to_string(),
            "12:00:06".to_string(),
            "Here is a new reply arriving while fullscreen is active.".to_string(),
        ),
    ];
    let _: bool = state.get_chat_messages().set(growing_msgs.clone());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "new chat messages must not close an active code block fullscreen overlay"
    );
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Text {
            markdown: "Streaming update chunk 1...".to_string(),
        }]);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "live streaming chunks must not close an active history code block fullscreen overlay"
    );
    let _: bool = state.get_composer_streaming().set(false);
    let _: bool = state.get_streaming_timeline().set(Vec::new());
    for idx in 4..42usize {
        growing_msgs.push(ChatMessageData::new(
            format!("fs-hist-msg-{idx}"),
            if idx % 2 == 0 {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            if idx % 2 == 0 { "You" } else { "Assistant" }.to_string(),
            format!("Window sliding message #{idx}"),
            "12:01:00".to_string(),
        ));
    }
    let _: bool = state.get_chat_messages().set(growing_msgs.clone());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "evicting the originating message beyond the 30-message window must keep fullscreen open via parking host"
    );
    assert!(state.pop_top_overlay());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!EuvOverlayStack::has_fullscreen());
    let _: bool = state.get_chat_messages().set(Vec::new());
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Text {
            markdown: "```rust\npub fn live_stream_block() -> bool {\n    true\n}\n```".to_string(),
        }]);
    let _: FrameStats = app.step_frame().unwrap();
    let live_fs_pos: (f32, f32) = find_text_node_center(&app, "Fullscreen")
        .expect("live streaming code block must expose Fullscreen button");
    dispatch_click(&mut app, live_fs_pos.0, live_fs_pos.1);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "live streaming code block Fullscreen button must open overlay"
    );
    let committed_stream_msg: ChatMessageData = ChatMessageData::new(
        "fs-stream-committed-1".to_string(),
        ChatRole::Assistant,
        "Assistant".to_string(),
        "12:02:00".to_string(),
        "```rust\npub fn live_stream_block() -> bool {\n    true\n}\n```".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![committed_stream_msg]);
    let _: bool = state.get_composer_streaming().set(false);
    let _: bool = state.get_streaming_timeline().set(Vec::new());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "finishing streaming and committing the message into history must keep fullscreen open"
    );
    assert!(state.pop_top_overlay());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!EuvOverlayStack::has_fullscreen());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn inline_dynamic_ui_without_delete_and_streaming_markdown_deltas() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("inline-streaming");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let card: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Inline Card Title".to_string(),
        description: "Rendered inline inside message list without close button".to_string(),
        tone: DynamicTone::Primary,
    };
    state.push_chat_turn(
        ChatRole::Assistant,
        "gpt-5",
        "Check this inline dynamic widget below.".to_string(),
        vec![card],
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        find_text_node_center(&app, "Inline Card Title").is_some(),
        "inline DynamicUiBlock must render inside the chat message list"
    );
    assert!(
        find_text_node_center(&app, CHAT_SEC_DYNAMIC_TITLE).is_none(),
        "legacy separate Dynamic AI UI header with close button must not be rendered"
    );
    let _: bool = state
        .get_streaming_msg_author()
        .set("gpt-5-stream".to_string());
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_msg_content()
        .set("## Streaming Heading\n\n- First ".to_string());
    state.refresh_composer_telemetry();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        find_text_node_center(&app, "Streaming Heading").is_some(),
        "incremental streaming Markdown heading must render during active SSE stream"
    );
    let _: bool = state.get_streaming_msg_content().set(
        "## Streaming Heading\n\n- First item\n- Second item\n\n```rust\nfn streamed_fn() {}\n```"
            .to_string(),
    );
    state.refresh_composer_telemetry();
    let _: FrameStats = app.step_frame().unwrap();
    let stream_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        stream_report.get_error_count(),
        0,
        "Streaming Markdown + inline dynamic UI anomaly errors: {:?}",
        stream_report.get_findings()
    );
    let _: bool = state.get_composer_streaming().set(false);
    let _: bool = state.get_streaming_msg_content().set(String::new());
    let _: FrameStats = app.step_frame().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn scheduled_tasks_sidebar_view_and_automatic_periodic_agent_wakeup() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("scheduled-tasks");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let active_loc: AppLocale = state.active_locale_untracked();
    let sched_nav_lbl: &str = t(active_loc, I18N_KEY_NAV_SCHEDULES);
    assert!(
        find_text_node_center(&app, sched_nav_lbl).is_none(),
        "Scheduled Tasks must not duplicate inside the sidebar when launched from Plugins Center"
    );
    let plugins_nav_lbl: &str = t(active_loc, I18N_KEY_NAV_PLUGINS);
    let plugins_nav_pos: (f32, f32) = find_text_node_center(&app, plugins_nav_lbl)
        .expect("Plugins sidebar nav item must appear directly in sidebar");
    dispatch_click(&mut app, plugins_nav_pos.0, plugins_nav_pos.1);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_PLUGINS
    );
    let open_btn_lbl: &str = t(active_loc, I18N_KEY_PLUGINS_BTN_OPEN);
    assert!(
        find_text_node_center(&app, open_btn_lbl).is_some(),
        "Plugins Center must render Open action buttons for plugin views"
    );
    state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_center_view().get_untracked(),
        WorkspaceCenterView::Schedules
    );
    let created: ScheduledAgentTask = state
        .add_scheduled_task("Auto Status Probe", "/status", 60)
        .expect("add_scheduled_task must succeed");
    let task_id: String = created.get_id().clone();
    let _: FrameStats = settle_app_animations(&mut app);
    let sched_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        sched_report.get_error_count(),
        0,
        "Scheduled Tasks view UI anomaly errors: {:?}",
        sched_report.get_findings()
    );
    let mut tasks: Vec<ScheduledAgentTask> = state.get_scheduled_tasks().get_untracked();
    if let Some(entry) = tasks
        .iter_mut()
        .find(|t: &&mut ScheduledAgentTask| t.get_id().as_str() == task_id.as_str())
    {
        let _: &mut ScheduledAgentTask = entry.set_next_run_epoch_secs(0);
    }
    let _: bool = state.get_scheduled_tasks().set(tasks);
    let triggered: bool = state.poll_scheduled_tasks();
    assert!(
        triggered,
        "due scheduled task must wake up and invoke the agent"
    );
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        msgs.iter()
            .any(|m: &ChatMessageData| m.get_role() == ChatRole::User
                && m.get_content() == "/status"),
        "scheduled task wakeup must submit its configured prompt to the agent"
    );
    let updated_runs: u64 = state
        .get_scheduled_tasks()
        .get_untracked()
        .iter()
        .find(|t: &&ScheduledAgentTask| t.get_id().as_str() == task_id.as_str())
        .map(|t: &ScheduledAgentTask| t.get_run_count())
        .unwrap_or(0);
    assert_eq!(updated_runs, 1);
    state.toggle_scheduled_task(&task_id);
    assert!(
        !state
            .get_scheduled_tasks()
            .get_untracked()
            .iter()
            .find(|t: &&ScheduledAgentTask| t.get_id().as_str() == task_id.as_str())
            .unwrap()
            .get_enabled()
    );
    state.delete_scheduled_task(&task_id);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn sample_backdrop_pixels(app: &App, points: &[(u32, u32)]) -> Vec<[u8; 4]> {
    let fb: &Framebuffer = app
        .get_renderer()
        .framebuffer()
        .expect("software renderer must expose framebuffer");
    points
        .iter()
        .map(|&(px, py): &(u32, u32)| {
            let c: Color = fb
                .get_pixel(px, py)
                .expect("probe point inside framebuffer");
            [c.get_red(), c.get_green(), c.get_blue(), c.get_alpha()]
        })
        .collect()
}

fn settle_motion_frames(app: &mut App, max_frames: usize) -> usize {
    let mut frames: usize = 0;
    while frames < max_frames {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        frames = frames.saturating_add(1);
        if !app.has_active_animations() {
            break;
        }
    }
    frames
}

#[test]
fn hovering_overlay_tabs_and_surfaces_keeps_backdrop_mask_pixels_invariant() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("overlay-backdrop-hover");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    state.push_overlay(OverlayLayer::SettingsModal);
    let settle_modal: usize = settle_motion_frames(&mut app, 25);
    assert!(settle_modal <= 25 && !app.has_active_animations());
    let backdrop_probes: [(u32, u32); 4] = [(40, 40), (1240, 40), (40, 780), (1240, 780)];
    let baseline: Vec<[u8; 4]> = sample_backdrop_pixels(&app, &backdrop_probes);
    let loc: AppLocale = state.active_locale_untracked();
    let general_tab: (f32, f32) =
        find_text_node_center(&app, SET_TAB_GENERAL).expect("General tab must exist");
    let agent_tab: (f32, f32) = find_text_node_center(&app, t(loc, I18N_KEY_SETTINGS_TAB_AGENT))
        .expect("Agent tab must exist");
    let models_tab: (f32, f32) =
        find_text_node_center(&app, SET_TAB_MODELS).expect("Models tab must exist");
    let header_title: (f32, f32) =
        find_text_node_center(&app, t(loc, I18N_KEY_SHELL_MODAL_SETTINGS))
            .expect("Settings modal title must exist");
    let hover_targets: [(&str, f32, f32); 6] = [
        (
            "modal-header-non-interactive",
            header_title.0,
            header_title.1,
        ),
        ("tab-agent", agent_tab.0, agent_tab.1),
        ("tab-models", models_tab.0, models_tab.1),
        ("tab-general-active", general_tab.0, general_tab.1),
        ("backdrop-outer-mask", 40.0, 400.0),
        ("tab-agent-again", agent_tab.0, agent_tab.1),
    ];
    for (label, hx, hy) in hover_targets.into_iter() {
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(hx, hy)));
        let _: FrameStats = app.step_frame().unwrap();
        let after: Vec<[u8; 4]> = sample_backdrop_pixels(&app, &backdrop_probes);
        assert_eq!(
            after, baseline,
            "Settings modal backdrop mask pixels changed while hovering `{label}` at ({hx}, {hy})"
        );
    }
    state.close_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = app.step_frame().unwrap();
    ReactiveRuntime::reset();
    let mut tab_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::IpadOs,
        RenderMode::Software,
        900,
        760,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    tab_spec.set_initial_scale(1.0);
    let (mut tab_app, tab_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(tab_spec).unwrap();
    tab_state.set_ui_locale(AppLocale::En);
    let tab_wid: WindowId = tab_app.get_window_state().get_id();
    let _: FrameStats = tab_app.step_frame().unwrap();
    tab_state.push_overlay(OverlayLayer::TabletHistoryDrawer);
    let settle_drawer: usize = settle_motion_frames(&mut tab_app, 25);
    assert!(settle_drawer <= 25 && !tab_app.has_active_animations());
    let drawer_probes: [(u32, u32); 3] = [(800, 100), (800, 400), (800, 700)];
    let drawer_base: Vec<[u8; 4]> = sample_backdrop_pixels(&tab_app, &drawer_probes);
    let drawer_title: (f32, f32) = find_text_node_center(&tab_app, SHELL_DRAWER_HISTORY_TITLE)
        .expect("Tablet history drawer title must exist");
    let drawer_chat_tab: (f32, f32) =
        find_text_node_center(&tab_app, "Chat").expect("Drawer Chat nav item must exist");
    for (label, hx, hy) in [
        ("drawer-title", drawer_title.0, drawer_title.1),
        ("drawer-chat-tab", drawer_chat_tab.0, drawer_chat_tab.1),
        ("drawer-backdrop", 800.0, 300.0),
    ] {
        tab_app.dispatch_window_event(WindowEvent::PointerMove(
            tab_wid,
            PointerEvent::mouse(hx, hy),
        ));
        let _: FrameStats = tab_app.step_frame().unwrap();
        let after: Vec<[u8; 4]> = sample_backdrop_pixels(&tab_app, &drawer_probes);
        assert_eq!(
            after, drawer_base,
            "Tablet history drawer backdrop mask pixels changed while hovering `{label}` at ({hx}, {hy})"
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn unified_motion_system_settles_cleanly_and_honors_reduced_motion() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("unified-motion");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_active_animations());
    let mut reduced_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = reduced_prefs.set_reduced_motion(true);
    state.update_preferences(reduced_prefs);
    state.select_plugin_view(VIEW_ID_MEMORY);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_active_animations());
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.has_active_animations());
    let reduced_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(reduced_report.get_error_count(), 0);
    state.close_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = app.step_frame().unwrap();
    let mut normal_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = normal_prefs.set_reduced_motion(false);
    state.update_preferences(normal_prefs);
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    assert!(app.has_active_animations());
    let view_frames: usize = settle_motion_frames(&mut app, 25);
    assert!(view_frames <= 25 && !app.has_active_animations());
    state.push_overlay(OverlayLayer::SettingsModal);
    assert!(app.has_active_animations());
    let modal_frames: usize = settle_motion_frames(&mut app, 25);
    assert!(modal_frames <= 25 && !app.has_active_animations());
    let settled_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(settled_report.get_error_count(), 0);
    state.close_overlay(OverlayLayer::SettingsModal);
    assert!(app.has_active_animations());
    let modal_exit_frames: usize = settle_motion_frames(&mut app, 25);
    assert!(modal_exit_frames <= 25 && !app.has_active_animations());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn send_dispatch_queue_interrupt_and_regenerate_message_work_deterministically() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("send-dispatch-regen");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let legacy_prefs: UserPreferences = serde_json::from_str("{}").unwrap();
    assert_eq!(
        legacy_prefs.get_send_dispatch_mode(),
        SendDispatchMode::Queue
    );
    let interrupt_prefs: UserPreferences =
        serde_json::from_str("{\"send_dispatch_mode\":\"interrupt\"}").unwrap();
    assert_eq!(
        interrupt_prefs.get_send_dispatch_mode(),
        SendDispatchMode::Interrupt
    );
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_send_dispatch_mode(),
        SendDispatchMode::Queue
    );
    let (tx_q, rx_q): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let cancel_q: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let gen_q: u64 = state.get_active_llm_generation().get().wrapping_add(1);
    state.get_active_llm_generation().set(gen_q);
    *state.pending_llm_rx.borrow_mut() = Some((gen_q, rx_q));
    *state.llm_cancel_flag.borrow_mut() = Some(Arc::clone(&cancel_q));
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_msg_author()
        .set("mock-model".to_string());
    let _: bool = state
        .get_composer_draft()
        .set("blocked while streaming".to_string());
    state.submit_user_input("blocked while streaming");
    assert!(!cancel_q.load(Ordering::Acquire));
    assert_eq!(
        state.get_queued_user_prompts().get_untracked(),
        vec!["blocked while streaming".to_string()]
    );
    assert!(state.get_composer_draft().get_untracked().is_empty());
    let done_turn: LlmAgentTurnResult = LlmAgentTurnResult::new(
        "First assistant answer.".to_string(),
        "mock-model".to_string(),
        0,
        45,
        10,
        12,
    );
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx_q.send(LlmStreamEvent::Completed(Box::new(Ok(done_turn))));
    assert!(state.poll_pending_llm_turn());
    let after_drain: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(after_drain.iter().any(|msg: &ChatMessageData| {
        msg.get_role() == ChatRole::Assistant
            && msg.get_content().contains("First assistant answer.")
    }));
    assert!(after_drain.iter().any(|msg: &ChatMessageData| {
        msg.get_role() == ChatRole::User && msg.get_content().contains("blocked while streaming")
    }));
    state.submit_user_input("/sendmode interrupt");
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_send_dispatch_mode(),
        SendDispatchMode::Interrupt
    );
    state.submit_user_input("/clear");
    assert!(state.get_chat_messages().get_untracked().is_empty());
    let u1: ChatMessageData = ChatMessageData::new(
        "msg-u1".to_string(),
        ChatRole::User,
        "You".to_string(),
        "Explain ownership".to_string(),
        "00:00".to_string(),
    );
    let a1: ChatMessageData = ChatMessageData::new(
        "msg-a1".to_string(),
        ChatRole::Assistant,
        "mock-model".to_string(),
        "Initial assistant answer".to_string(),
        "00:01".to_string(),
    );
    let u2: ChatMessageData = ChatMessageData::new(
        "msg-u2".to_string(),
        ChatRole::User,
        "You".to_string(),
        "Follow up question".to_string(),
        "00:02".to_string(),
    );
    let a2: ChatMessageData = ChatMessageData::new(
        "msg-a2".to_string(),
        ChatRole::Assistant,
        "mock-model".to_string(),
        "Follow up answer".to_string(),
        "00:03".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![u1, a1, u2, a2]);
    let mut blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> = BTreeMap::new();
    let stale_blk: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Stale".to_string(),
        description: "Should be pruned on regenerate".to_string(),
        tone: DynamicTone::Neutral,
    };
    let _: Option<Vec<DynamicUiBlock>> = blocks_map.insert("msg-a1".to_string(), vec![stale_blk]);
    let _: bool = state.get_message_blocks().set(blocks_map);
    let gen_before_regen: u64 = state.get_active_llm_generation().get();
    assert!(state.regenerate_message("msg-a1"));
    assert!(state.get_active_llm_generation().get() > gen_before_regen);
    let msgs_after_regen: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(msgs_after_regen.first().unwrap().get_id(), "msg-u1");
    assert!(
        !msgs_after_regen
            .iter()
            .any(|msg: &ChatMessageData| msg.get_id() == "msg-a1" || msg.get_id() == "msg-u2")
    );
    assert!(
        !state
            .get_message_blocks()
            .get_untracked()
            .contains_key("msg-a1")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn composer_toolbar_controls_render_in_one_row_with_unified_visual_spec() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("composer-toolbar-row");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let _: bool = state
        .get_queued_user_prompts()
        .set(vec!["queued test prompt".to_string()]);
    let _: FrameStats = app.step_frame().unwrap();
    let expected_labels: [&str; 5] = [
        CHAT_ATTACH_A11Y_BTN,
        CHAT_VOICE_A11Y_MIC,
        CHAT_VOICE_CALL_A11Y_BTN,
        CHAT_DISPATCH_A11Y_TOGGLE,
        CHAT_DISPATCH_A11Y_CLEAR_QUEUE,
    ];
    let (send_mode_pos, clear_queue_pos): ((f32, f32), (f32, f32)) = app.get_scene().with_read(
        |tree: &SceneTree| -> ((f32, f32), (f32, f32)) {
            let mut parents: Vec<NodeId> = Vec::with_capacity(expected_labels.len());
            let mut bounds_list: Vec<Rect> = Vec::with_capacity(expected_labels.len());
            let mut idle_paints: Vec<PaintStyle> = Vec::with_capacity(expected_labels.len());
            let mut hover_paints: Vec<PaintStyle> = Vec::with_capacity(expected_labels.len());
            let mut text_specs: Vec<Option<(f32, FontWeight, Color)>> =
                Vec::with_capacity(expected_labels.len());
            for label in expected_labels.iter() {
                let mut matched_id: Option<NodeId> = None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let is_target: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Button && a.get_label() == *label
                    });
                    if is_target {
                        matched_id = Some(NodeId::new(idx as u32, node.get_generation()));
                        break;
                    }
                }
                let nid: NodeId =
                    matched_id.expect("expected composer toolbar chip must be mounted");
                assert!(
                    !node_is_hidden_by_display_none(tree, nid),
                    "composer toolbar chip {label} must be visible after expanding More"
                );
                let node: &SceneNode = tree.get_node(nid).expect("mounted toolbar chip node");
                let parent_id: NodeId = node.parent_id().expect("toolbar chip must have parent");
                let bounds: Rect = tree.node_screen_bounds(nid).expect("chip screen bounds");
                let idle_paint: PaintStyle = *node.paint_ref();
                let hover_paint: PaintStyle = node
                    .hover_paint()
                    .expect("composer toolbar chip must define hover style");
                let mut text_spec: Option<(f32, FontWeight, Color)> = None;
                for child_id in tree.children_vec(nid) {
                    if let Some(child_node) = tree.get_node(child_id)
                        && matches!(child_node.get_kind(), NodeKind::Text(_))
                    {
                        let ts: &TextStyle = child_node.text_ref();
                        text_spec = Some((ts.get_font_size(), ts.get_weight(), ts.get_color()));
                    }
                }
                parents.push(parent_id);
                bounds_list.push(bounds);
                idle_paints.push(idle_paint);
                hover_paints.push(hover_paint);
                text_specs.push(text_spec);
            }
            let mut primary_min_x: f32 = f32::MAX;
            let mut primary_max_right: f32 = 0.0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node_is_hidden_by_display_none(tree, nid) {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_label().as_str() == CHAT_ATTACH_A11Y_BTN
                        || a.get_label().as_str() == CHAT_VOICE_A11Y_MIC
                        || a.get_label().as_str() == CHAT_VOICE_CALL_A11Y_BTN
                }) && let Some(bounds) = tree.node_screen_bounds(nid)
                {
                    primary_min_x = primary_min_x.min(bounds.get_x());
                    primary_max_right = primary_max_right.max(bounds.right());
                }
            }
            let primary_toolbar_width: f32 = (primary_max_right - primary_min_x).max(0.0);
            assert!(
                primary_toolbar_width > 0.0 && primary_toolbar_width < 240.0,
                "ultra-compact primary composer toolbar width {primary_toolbar_width}px must be < 240px"
            );
            let shared_parent: NodeId = parents[1];
            let row_y: f32 = bounds_list[1].get_y();
            let expected_radius: CornerRadius = CornerRadius::all(RADIUS_PILL);
            for idx in 0..expected_labels.len() {
                assert_eq!(
                    parents[idx], shared_parent,
                    "composer control {idx} must share the unified composer toolbar parent"
                );
                if idx > 0 {
                    assert!(
                        (bounds_list[idx].get_y() - row_y).abs() < 0.5,
                        "secondary chip {idx} y={} must match row y={row_y}",
                        bounds_list[idx].get_y()
                    );
                }
                assert!(
                    (bounds_list[idx].get_height() - CHAT_TOOLBAR_CHIP_HEIGHT_PX).abs() < 0.5,
                    "chip {idx} height={} must equal {CHAT_TOOLBAR_CHIP_HEIGHT_PX}",
                    bounds_list[idx].get_height()
                );
                assert_eq!(idle_paints[idx].get_radius(), expected_radius);
                assert_eq!(hover_paints[idx].get_radius(), expected_radius);
                assert_eq!(
                    hover_paints[idx].get_border(),
                    idle_paints[idx].get_border()
                );
                if idx < 3 {
                    assert!(
                        (bounds_list[idx].get_width() - CHAT_TOOLBAR_CHIP_HEIGHT_PX).abs() < 0.5,
                        "icon-only voice chip {idx} width={} must equal {CHAT_TOOLBAR_CHIP_HEIGHT_PX}",
                        bounds_list[idx].get_width()
                    );
                    assert!(
                        text_specs[idx].is_none(),
                        "compact voice icon button {idx} must be icon-only"
                    );
                } else {
                    let (font_px, weight, _): (f32, FontWeight, Color) =
                        text_specs[idx].expect("text pill chip must contain text child");
                    assert!((font_px - CHAT_TOOLBAR_CHIP_FONT_PX).abs() < 0.01);
                    assert_eq!(weight, FontWeight::Medium);
                }
                if idx > 1 {
                    assert!(
                        bounds_list[idx].get_x() > bounds_list[idx - 1].right() + 1.0,
                        "secondary chip {idx} x={} must sit strictly right of chip {} right={}",
                        bounds_list[idx].get_x(),
                        idx - 1,
                        bounds_list[idx - 1].right()
                    );
                }
            }
            for idx in 1..4 {
                assert_eq!(
                    idle_paints[idx].background_color(),
                    idle_paints[0].background_color()
                );
                assert_eq!(idle_paints[idx].get_border(), idle_paints[0].get_border());
                assert_eq!(
                    hover_paints[idx].background_color(),
                    hover_paints[0].background_color()
                );
            }
            (
                (
                    bounds_list[3].get_x() + bounds_list[3].get_width() * 0.5,
                    bounds_list[3].get_y() + bounds_list[3].get_height() * 0.5,
                ),
                (
                    bounds_list[4].get_x() + bounds_list[4].get_width() * 0.5,
                    bounds_list[4].get_y() + bounds_list[4].get_height() * 0.5,
                ),
            )
        },
        ((0.0, 0.0), (0.0, 0.0)),
    );
    dispatch_click(&mut app, send_mode_pos.0, send_mode_pos.1);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_send_dispatch_mode(),
        SendDispatchMode::Interrupt
    );
    dispatch_click(&mut app, clear_queue_pos.0, clear_queue_pos.1);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_queued_user_prompts().get_untracked().is_empty());
    let report_light: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report_light.get_error_count(),
        0,
        "Light composer toolbar UI anomaly errors: {:?}",
        report_light.get_findings()
    );
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let report_dark: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report_dark.get_error_count(),
        0,
        "Dark composer toolbar UI anomaly errors: {:?}",
        report_dark.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_agent_context_inspector_strip_and_inline_call_cards_render_cleanly() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-inspector-ui");
    seed_sample_workspace(&ws);
    let skill_dir: PathBuf = ws.join(".agents").join("skills").join("rust-audit");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: rust-audit\ndescription: Enforces Rust architecture and clippy standards\n---\n# Rust Audit\nVerify clippy.\n",
    )
    .unwrap();
    fs::write(
        ws.join(".mcp.json"),
        "{\"mcpServers\":{\"github\":{\"url\":\"https://mcp.example.com/github\",\"type\":\"http\"}}}",
    )
    .unwrap();
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1440,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    assert_eq!(state.get_chat_inspector_tab().get_untracked(), None);
    let skills: Vec<LoadedSkillSummary> = state.loaded_skill_summaries();
    assert!(
        skills
            .iter()
            .any(|s: &LoadedSkillSummary| s.get_name() == "rust-audit")
    );
    let mcps: Vec<LoadedMcpSummary> = state.loaded_mcp_summaries();
    assert!(
        mcps.iter()
            .any(|m: &LoadedMcpSummary| m.get_name() == "github")
    );
    let _: FrameStats = app.step_frame().unwrap();
    let collapsed_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        collapsed_report.get_error_count(),
        0,
        "Collapsed chat inspector UI anomaly errors: {:?}",
        collapsed_report.get_findings()
    );
    let _: usize = settle_motion_frames(&mut app, 10);
    let legacy_run_details: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            find_a11y_button_y_and_center(tree, CHAT_RUN_DETAILS_TOGGLE_A11Y)
                .map(|(_, cx, cy): (f32, f32, f32)| (cx, cy))
        },
        None,
    );
    assert!(
        legacy_run_details.is_none(),
        "Run Details toggle must be removed from the chat surface"
    );
    let overflow_pos: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_a11y_button_y_and_center(tree, SHELL_BTN_MORE_ACTIONS)
                    .map(|(_, cx, cy): (f32, f32, f32)| (cx, cy))
            },
            None,
        )
        .expect("More Actions overflow button must mount in top-right header");
    dispatch_click(&mut app, overflow_pos.0, overflow_pos.1);
    let _: usize = settle_motion_frames(&mut app, 10);
    let mut item_rects: Vec<Rect> = Vec::new();
    let inspector_locale: AppLocale = state.active_locale_untracked();
    let wanted_labels: [String; 6] = [
        CHAT_INSPECTOR_A11Y_SKILLS.to_string(),
        CHAT_INSPECTOR_A11Y_MCP.to_string(),
        CHAT_INSPECTOR_A11Y_CALLS.to_string(),
        t(inspector_locale, I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_A11Y).to_string(),
        CHAT_INSPECTOR_A11Y_CHARTER.to_string(),
        t(inspector_locale, I18N_KEY_CHAT_OUTPUT_LEVEL_A11Y).to_string(),
    ];
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for label in wanted_labels.iter() {
                let matched_before: usize = item_rects.len();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let is_target: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        matches!(a.get_role(), A11yRole::Button | A11yRole::TabList)
                            && a.get_label() == label.as_str()
                    });
                    if is_target {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        assert!(
                            !node_is_hidden_by_display_none(tree, nid),
                            "inspector menu item {label} must be visible inside More Actions overflow popover"
                        );
                        let bounds: Rect =
                            tree.node_screen_bounds(nid).expect("inspector menu item bounds");
                        item_rects.push(bounds);
                        break;
                    }
                }
                assert_eq!(
                    item_rects.len(),
                    matched_before + 1,
                    "inspector menu item {label} must mount exactly once"
                );
            }
        },
        (),
    );
    assert_eq!(item_rects.len(), wanted_labels.len());
    for (idx, r) in item_rects.iter().enumerate() {
        assert!((r.get_height() - SHELL_OVERFLOW_MENU_ITEM_H_PX).abs() < 0.5);
        if idx > 0 {
            assert!(r.get_y() > item_rects[idx - 1].get_y());
        }
    }
    let expanded_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        expanded_report.get_error_count(),
        0,
        "Expanded chat inspector UI anomaly errors: {:?}",
        expanded_report.get_findings()
    );
    dispatch_click(&mut app, overflow_pos.0, overflow_pos.1);
    let _: usize = settle_motion_frames(&mut app, 6);
    let msg_id: String = state.push_chat_turn_with_usage_returning_id(
        ChatRole::Assistant,
        "test-model",
        "Checked repository and GitHub issues.".to_string(),
        Vec::new(),
        None,
    );
    let mut mcp_rec: AgentCallRecord = AgentCallRecord::new(
        "rec-mcp-1".to_string(),
        AgentCallCategory::McpCall,
        "github".to_string(),
        "search_issues".to_string(),
        r#"{"query":"inspector"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    mcp_rec.set_output_text(r#"{"matched":2}"#.to_string());
    mcp_rec.set_duration_ms(38);
    mcp_rec.set_timestamp("14:20:01".to_string());
    let mut tool_rec: AgentCallRecord = AgentCallRecord::new(
        "rec-tool-1".to_string(),
        AgentCallCategory::ToolCall,
        CALL_SOURCE_BUILTIN.to_string(),
        "read_file".to_string(),
        r#"{"path":"src/lib.rs"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    tool_rec.set_output_text("pub fn demo() {}".to_string());
    tool_rec.set_duration_ms(7);
    tool_rec.set_timestamp("14:20:02".to_string());
    state.bind_turn_call_records_to_message(&msg_id, &[mcp_rec, tool_rec]);
    state.load_progressive_skill("rust-audit");
    assert!(
        state
            .get_thread_call_records()
            .get_untracked()
            .iter()
            .any(|r: &AgentCallRecord| r.get_category() == AgentCallCategory::SkillLoad)
    );
    state.toggle_call_record_expanded("rec-mcp-1");
    for tab in [
        ChatInspectorTab::Skills,
        ChatInspectorTab::Mcp,
        ChatInspectorTab::Calls,
    ] {
        state.toggle_chat_inspector_tab(tab);
        assert_eq!(state.get_chat_inspector_tab().get_untracked(), Some(tab));
        let _: FrameStats = app.step_frame().unwrap();
        for _ in 0..24 {
            if !app.has_active_animations() {
                break;
            }
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            rep.get_error_count(),
            0,
            "Expanded inspector tab {:?} UI anomaly errors: {:?}",
            tab,
            rep.get_findings()
        );
    }
    for filter in [
        ChatTraceFilter::Mcp,
        ChatTraceFilter::Tools,
        ChatTraceFilter::Skills,
        ChatTraceFilter::All,
    ] {
        state.select_chat_trace_filter(filter);
        let _: FrameStats = app.step_frame().unwrap();
    }
    state.toggle_theme_mode();
    let _: FrameStats = settle_app_animations(&mut app);
    let dark_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        dark_rep.get_error_count(),
        0,
        "Dark expanded inspector UI anomaly errors: {:?}",
        dark_rep.get_findings()
    );
    state.toggle_chat_inspector_tab(ChatInspectorTab::Calls);
    assert_eq!(state.get_chat_inspector_tab().get_untracked(), None);
    let _: FrameStats = app.step_frame().unwrap();
    ReactiveRuntime::reset();
    let mut mobile_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    mobile_spec.set_initial_scale(3.0);
    mobile_spec.set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut mobile_app, mobile_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(mobile_spec).unwrap();
    mobile_state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
    let _: FrameStats = mobile_app.step_frame().unwrap();
    for _ in 0..24 {
        if !mobile_app.has_active_animations() {
            break;
        }
        let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let mob_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&mobile_app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        mob_rep.get_error_count(),
        0,
        "Mobile chat inspector UI anomaly errors: {:?}",
        mob_rep.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn charter_inspector_chip_slash_commands_and_compaction_render_zero_anomalies() {
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("charter_inspector_ui");
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1440,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = app.step_frame().unwrap();
    let mut initial_charter: TaskCharter = state.get_task_charter().get_untracked();
    assert!(initial_charter.init_goal_if_empty("Deliver societal-rule multi-agent coordination"));
    let _: bool = state.get_task_charter().set(initial_charter);
    state.submit_user_input("/charter pin constraint Zero std::sync::Mutex");
    state.submit_user_input("/charter add milestone Implement dual-anchor lock");
    state.submit_user_input("/charter add milestone Add Charter inspector pill");
    state.submit_user_input("/charter done m-1");
    state.submit_user_input("/charter decide Keep system prompt prefix static");
    state.submit_user_input("/charter focus Verify UI anomaly audit");
    state.submit_user_input("/coord status");
    let _: Vec<TerritoryLease> = state
        .coordination_blackboard()
        .claim_paths("builder-1", &["runtime/src/coordination".to_string()], true)
        .expect("claim lease");
    let _: BlackboardFact = state.coordination_blackboard().publish_fact(
        "build.wasm",
        "0 warnings in euv-agent-*",
        "builder-1",
    );
    state.refresh_blackboard_snapshot();
    for idx in 0..8 {
        state.push_chat_turn(
            ChatRole::User,
            "User",
            format!("Long task discussion turn {idx}: {}", "detail ".repeat(30)),
            Vec::new(),
        );
    }
    assert!(state.compact_active_conversation(COMPACT_TRIGGER_MANUAL));
    let after_compact_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        after_compact_msgs[0]
            .get_content()
            .contains(COMPACT_CHARTER_HEADING)
    );
    assert!(
        after_compact_msgs[0]
            .get_content()
            .contains("Zero std::sync::Mutex")
    );
    assert!(
        after_compact_msgs[0]
            .get_content()
            .contains("Add Charter inspector pill")
    );
    assert_eq!(
        state
            .get_task_charter()
            .get_untracked()
            .get_compaction_count(),
        1
    );
    let mut metrics: CoordinationMetrics = state.get_coordination_metrics().get_untracked();
    let _: &mut CoordinationMetrics = metrics
        .set_schema_tokens_saved(960)
        .set_folded_tokens_saved(420)
        .set_tool_calls_attempted(10)
        .set_tool_calls_succeeded(9)
        .set_tool_calls_repaired(2)
        .set_doom_loops_prevented(1)
        .set_active_tool_count(9)
        .set_total_tool_count(35);
    let _: bool = state.get_coordination_metrics().set(metrics);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Charter);
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Charter)
    );
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        if !app.has_active_animations() {
            break;
        }
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let light_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        light_rep.get_error_count(),
        0,
        "Light Charter inspector drawer UI anomaly errors: {:?}",
        light_rep.get_findings()
    );
    let overflow_pos: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_a11y_button_y_and_center(tree, SHELL_BTN_MORE_ACTIONS)
                    .map(|(_, cx, cy): (f32, f32, f32)| (cx, cy))
            },
            None,
        )
        .expect("More Actions overflow button must mount");
    dispatch_click(&mut app, overflow_pos.0, overflow_pos.1);
    let _: usize = settle_motion_frames(&mut app, 6);
    let mut charter_bounds: Option<Rect> = None;
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let is_charter: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label() == CHAT_INSPECTOR_A11Y_CHARTER
                });
                if is_charter {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    charter_bounds = tree.node_screen_bounds(nid);
                    break;
                }
            }
        },
        (),
    );
    let bounds: Rect = charter_bounds.expect("charter menu item must mount inside overflow menu");
    assert!((bounds.get_height() - SHELL_OVERFLOW_MENU_ITEM_H_PX).abs() <= 0.5);
    dispatch_click(&mut app, overflow_pos.0, overflow_pos.1);
    let _: usize = settle_motion_frames(&mut app, 6);
    state.toggle_theme_mode();
    let _: FrameStats = settle_app_animations(&mut app);
    let dark_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        dark_rep.get_error_count(),
        0,
        "Dark Charter inspector drawer UI anomaly errors: {:?}",
        dark_rep.get_findings()
    );
    state.submit_user_input("/charter reset");
    assert!(
        !state
            .get_task_charter()
            .get_untracked()
            .has_active_content()
    );
    assert!(
        state
            .coordination_blackboard()
            .snapshot()
            .get_leases()
            .is_empty()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave7_multi_viewport_light_dark_zero_anomalies_drawers_and_swipe_gestures() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave7-multi-vp");
    seed_sample_workspace(&ws);
    let matrix: [(PlatformKind, u32, u32, SafeAreaInsets); 7] = [
        (
            PlatformKind::Android,
            360,
            800,
            SafeAreaInsets::new(28.0, 0.0, 16.0, 0.0),
        ),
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
            SafeAreaInsets::new(32.0, 0.0, 20.0, 0.0),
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
            SafeAreaInsets::new(24.0, 0.0, 20.0, 0.0),
        ),
        (PlatformKind::MacOs, 1280, 800, SafeAreaInsets::default()),
        (PlatformKind::MacOs, 1920, 1080, SafeAreaInsets::default()),
    ];
    for (platform, width, height, safe) in matrix.into_iter() {
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_initial_scale(1.0);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        state.set_ui_locale(AppLocale::En);
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_system_event(SystemEvent::SafeAreaChanged(safe));
        let _: usize = settle_motion_frames(&mut app, 25);
        for is_dark in [false, true] {
            let currently_dark: bool =
                state.get_theme().get_mode().get_untracked() == ThemeMode::Dark;
            if currently_dark != is_dark {
                state.toggle_theme_mode();
                let _: FrameStats = app.step_frame().unwrap();
            }
            let theme_tag: &str = if is_dark { "Dark" } else { "Light" };
            for view_id in [
                VIEW_ID_CORE_CHAT,
                VIEW_ID_ANALYTICS,
                VIEW_ID_BUILTIN_SCHEDULES,
                VIEW_ID_BUILTIN_SKILLS,
            ] {
                state.select_plugin_view(view_id);
                let _: usize = settle_motion_frames(&mut app, 25);
                let rep: UiAnomalyReport =
                    UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
                assert_eq!(
                    rep.get_error_count(),
                    0,
                    "Wave 7 {width}x{height} {theme_tag} view={view_id} UI errors: {:?}",
                    rep.get_findings()
                );
            }
            state.push_overlay(OverlayLayer::SettingsModal);
            let _: usize = settle_motion_frames(&mut app, 25);
            let settings_rep: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                settings_rep.get_error_count(),
                0,
                "Wave 7 {width}x{height} {theme_tag} Settings UI errors: {:?}",
                settings_rep.get_findings()
            );
            state.close_overlay(OverlayLayer::SettingsModal);
            let _: usize = settle_motion_frames(&mut app, 25);
            state.select_plugin_view(VIEW_ID_CORE_CHAT);
            let _: usize = settle_motion_frames(&mut app, 25);
        }
        if width < 1024 {
            let swipe_y: f32 = (height as f32) * 0.5;
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::mouse(8.0, swipe_y),
            ));
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(96.0, swipe_y),
            ));
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::mouse(96.0, swipe_y),
            ));
            let _: usize = settle_motion_frames(&mut app, 25);
            assert!(
                state.get_tablet_history_drawer_open().get_untracked(),
                "left edge-swipe must open Left Sidebar drawer on {width}x{height}"
            );
            let left_bounds: Rect = app
                .get_scene()
                .with_read(
                    |tree: &SceneTree| -> Option<Rect> {
                        for (idx, node) in tree.get_nodes().iter().enumerate() {
                            if node.get_alive()
                                && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                                    a.get_role() == A11yRole::Dialog
                                        && a.get_label() == SHELL_DRAWER_HISTORY_TITLE
                                })
                            {
                                return tree.node_screen_bounds(NodeId::new(
                                    idx as u32,
                                    node.get_generation(),
                                ));
                            }
                        }
                        None
                    },
                    None,
                )
                .expect("Left sidebar drawer dialog bounds");
            let expected_left_w: f32 = compute_drawer_width(width as f32, DrawerSide::Left);
            assert!(left_bounds.get_x().abs() <= 1.0);
            assert!(left_bounds.get_y().abs() <= 1.0);
            assert!((left_bounds.get_height() - (height as f32)).abs() <= 1.0);
            assert!((left_bounds.get_width() - expected_left_w).abs() <= 1.0);
            let left_rep: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                left_rep.get_error_count(),
                0,
                "Wave 7 {width}x{height} Left drawer UI errors: {:?}",
                left_rep.get_findings()
            );
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::mouse(140.0, swipe_y),
            ));
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(40.0, swipe_y),
            ));
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::mouse(40.0, swipe_y),
            ));
            let _: usize = settle_motion_frames(&mut app, 25);
            assert!(
                !state.get_tablet_history_drawer_open().get_untracked(),
                "swipe-left must close Left Sidebar drawer on {width}x{height}"
            );
            let right_edge_x: f32 = (width as f32) - 8.0;
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::mouse(right_edge_x, swipe_y),
            ));
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(right_edge_x - 96.0, swipe_y),
            ));
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::mouse(right_edge_x - 96.0, swipe_y),
            ));
            let _: usize = settle_motion_frames(&mut app, 25);
            assert!(
                state.get_mobile_files_drawer_open().get_untracked(),
                "right edge-swipe must open Right Files drawer on {width}x{height}"
            );
            let right_files_a11y: &str = t(
                state.active_locale_untracked(),
                I18N_KEY_EXPLORER_A11Y_MOBILE_FILES,
            );
            let right_bounds: Rect = app
                .get_scene()
                .with_read(
                    |tree: &SceneTree| -> Option<Rect> {
                        for (idx, node) in tree.get_nodes().iter().enumerate() {
                            if node.get_alive()
                                && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                                    a.get_role() == A11yRole::Dialog
                                        && a.get_label() == right_files_a11y
                                })
                            {
                                return tree.node_screen_bounds(NodeId::new(
                                    idx as u32,
                                    node.get_generation(),
                                ));
                            }
                        }
                        None
                    },
                    None,
                )
                .expect("Right files drawer dialog bounds");
            if is_mobile_files_bottom_sheet(width as f32) {
                let expected_sheet_h: f32 = compute_bottom_sheet_height(height as f32);
                assert!((right_bounds.get_width() - (width as f32)).abs() <= 1.0);
                assert!((right_bounds.get_height() - expected_sheet_h).abs() <= 1.5);
                assert!(right_bounds.get_y() > 20.0);
                assert!((right_bounds.bottom() - (height as f32)).abs() <= 1.5);
            } else {
                let expected_right_w: f32 = compute_drawer_width(width as f32, DrawerSide::Right);
                assert!((right_bounds.right() - (width as f32)).abs() <= 1.0);
                assert!(right_bounds.get_y().abs() <= 1.0);
                assert!((right_bounds.get_height() - (height as f32)).abs() <= 1.0);
                assert!((right_bounds.get_width() - expected_right_w).abs() <= 1.0);
            }
            let right_rep: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                right_rep.get_error_count(),
                0,
                "Wave 7 {width}x{height} Right drawer UI errors: {:?}",
                right_rep.get_findings()
            );
            if is_mobile_files_bottom_sheet(width as f32) {
                let handle_x: f32 = (width as f32) * 0.5;
                let handle_y: f32 = right_bounds.get_y() + 10.0;
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    PointerEvent::mouse(handle_x, handle_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse(handle_x, handle_y + 120.0),
                ));
                app.dispatch_window_event(WindowEvent::PointerUp(
                    wid,
                    PointerEvent::mouse(handle_x, handle_y + 120.0),
                ));
                let _: usize = settle_motion_frames(&mut app, 25);
                assert!(
                    !state.get_mobile_files_drawer_open().get_untracked(),
                    "swipe-down must close Mobile Files bottom sheet on {width}x{height}"
                );
            } else {
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    PointerEvent::mouse((width as f32) - 160.0, swipe_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse((width as f32) - 40.0, swipe_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerUp(
                    wid,
                    PointerEvent::mouse((width as f32) - 40.0, swipe_y),
                ));
                let _: usize = settle_motion_frames(&mut app, 25);
                assert!(
                    !state.get_mobile_files_drawer_open().get_untracked(),
                    "swipe-right must close Right Files drawer on {width}x{height}"
                );
            }
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave7_ime_lift_voice_call_fullscreen_context_ring_workspace_switch_and_home_btn() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave7-ime-vcall");
    let alt_ws: PathBuf = make_app_temp_dir("wave7-alt-ws");
    seed_sample_workspace(&ws);
    let alt_skill_dir: PathBuf = alt_ws.join(".agents/skills/alt-check");
    fs::create_dir_all(&alt_skill_dir).unwrap();
    fs::write(
        alt_skill_dir.join("SKILL.md"),
        "---\nname: alt-check\ndescription: Alternate workspace skill\n---\n# Alt Check\n",
    )
    .unwrap();
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        360,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    app.dispatch_system_event(SystemEvent::SafeAreaChanged(SafeAreaInsets::new(
        28.0, 0.0, 20.0, 0.0,
    )));
    let _: usize = settle_motion_frames(&mut app, 25);
    let default_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    assert_eq!(default_prefs.get_output_level(), ChatOutputLevel::AiOnly);
    assert!(!default_prefs.get_telemetry().get_show_composer_telemetry());
    assert!(!state.get_right_pane_open().get_untracked());
    let mut telemetry_prefs: UserPreferences = default_prefs;
    let _: &mut UserPreferences =
        telemetry_prefs.set_telemetry(TelemetryVisibility::new(true, false, false, false));
    let _: bool = state.get_user_preferences().set(telemetry_prefs);
    let _: usize = settle_motion_frames(&mut app, 25);
    let composer_locale: AppLocale = state.active_locale_untracked();
    let primary_labels: [&str; 3] = [
        CHAT_ATTACH_A11Y_BTN,
        CHAT_VOICE_A11Y_MIC,
        CHAT_VOICE_CALL_A11Y_BTN,
    ];
    for label in primary_labels.iter() {
        let visible: bool = app.get_scene().with_read(
            |tree: &SceneTree| find_a11y_button_y_and_center(tree, label).is_some(),
            false,
        );
        assert!(visible, "primary composer action {label} must be visible");
    }
    let more_pos: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_a11y_button_y_and_center(tree, CHAT_ATTACH_A11Y_BTN)
                    .map(|(_, cx, cy): (f32, f32, f32)| (cx, cy))
            },
            None,
        )
        .expect("composer + popover toggle must be clickable");
    dispatch_click(&mut app, more_pos.0, more_pos.1);
    let _: usize = settle_motion_frames(&mut app, 25);
    for label in [
        CHAT_PLUS_ACTION_ATTACH_A11Y,
        t(composer_locale, I18N_KEY_VISION_CAMERA),
        t(composer_locale, I18N_KEY_VISION_SCREEN_SHARE),
    ]
    .iter()
    {
        let visible: bool = app.get_scene().with_read(
            |tree: &SceneTree| find_a11y_button_y_and_center(tree, label).is_some(),
            false,
        );
        assert!(
            visible,
            "composer + popover action {label} must be visible when opened"
        );
    }
    dispatch_click(&mut app, more_pos.0, more_pos.1);
    let _: usize = settle_motion_frames(&mut app, 25);
    let high_ctx_tokens: u64 = state.active_context_window_tokens() * 65 / 100;
    state.get_last_context_tokens().set(high_ctx_tokens);
    let _: bool = state.get_composer_telemetry().set("ctx 65%".to_string());
    let _: usize = settle_motion_frames(&mut app, 10);
    let ring_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| find_a11y_button_y_and_center(tree, CHAT_CONTEXT_RING_A11Y).is_some(),
        false,
    );
    assert!(
        ring_visible,
        "circular context ring gauge must be visible on a 360px phone when context > 50%"
    );
    let (base_composer_bottom, toolbar_w): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| -> (f32, f32) {
            let mut input_bottom: f32 = 0.0;
            let mut min_x: f32 = f32::MAX;
            let mut max_right: f32 = 0.0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node_is_hidden_by_display_none(tree, nid) {
                    continue;
                }
                if matches!(node.get_kind(), NodeKind::Input(inp) if inp.get_multiline())
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                {
                    input_bottom = bounds.bottom();
                }
                if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_label().as_str() == CHAT_ATTACH_A11Y_BTN
                        || a.get_label().as_str() == CHAT_VOICE_A11Y_MIC
                        || a.get_label().as_str() == CHAT_VOICE_CALL_A11Y_BTN
                }) && let Some(bounds) = tree.node_screen_bounds(nid)
                {
                    min_x = min_x.min(bounds.get_x());
                    max_right = max_right.max(bounds.right());
                }
            }
            (input_bottom, (max_right - min_x).max(0.0))
        },
        (0.0, 999.0),
    );
    assert!(
        toolbar_w > 0.0 && toolbar_w < 240.0,
        "360px mobile primary composer toolbar width {toolbar_w}px must stay < 240px"
    );
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 280.0,
    });
    let _: usize = settle_motion_frames(&mut app, 25);
    let ime_composer_bottom: f32 = app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive()
                    && matches!(node.get_kind(), NodeKind::Input(inp) if inp.get_multiline())
                    && let Some(b) =
                        tree.node_screen_bounds(NodeId::new(idx as u32, node.get_generation()))
                {
                    return b.bottom();
                }
            }
            9999.0
        },
        9999.0,
    );
    assert!(
        ime_composer_bottom <= 800.0 - 280.0 + 1.0,
        "composer bottom ({ime_composer_bottom}) must lift cleanly above 280px soft keyboard (520.0)"
    );
    assert!(
        base_composer_bottom - ime_composer_bottom >= 220.0,
        "composer must lift significantly when keyboard opens (base={base_composer_bottom}, ime={ime_composer_bottom})"
    );
    let ime_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        ime_rep.get_error_count(),
        0,
        "360x800 Mobile IME-open UI errors: {:?}",
        ime_rep.get_findings()
    );
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    let _: usize = settle_motion_frames(&mut app, 25);
    state.push_overlay(OverlayLayer::VoiceCallOverlay);
    let _: usize = settle_motion_frames(&mut app, 25);
    let vcall_bounds: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<Rect> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Dialog
                                && a.get_label() == SHELL_MODAL_VOICE_CALL_TITLE
                        })
                    {
                        return tree
                            .node_screen_bounds(NodeId::new(idx as u32, node.get_generation()));
                    }
                }
                None
            },
            None,
        )
        .expect("full-screen Voice Call dialog must be mounted");
    assert!(vcall_bounds.get_x().abs() <= 1.0);
    assert!(vcall_bounds.get_y().abs() <= 1.0);
    assert!((vcall_bounds.get_width() - 360.0).abs() <= 1.0);
    assert!((vcall_bounds.get_height() - 800.0).abs() <= 1.0);
    let vcall_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        vcall_rep.get_error_count(),
        0,
        "360x800 Full-screen Voice Call UI errors: {:?}",
        vcall_rep.get_findings()
    );
    state.close_overlay(OverlayLayer::VoiceCallOverlay);
    let _: usize = settle_motion_frames(&mut app, 25);
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: usize = settle_motion_frames(&mut app, 25);
    let home_center: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<(f32, f32)> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Button && a.get_label() == SHELL_BTN_HOME_CHAT
                        })
                        && let Some(b) =
                            tree.node_screen_bounds(NodeId::new(idx as u32, node.get_generation()))
                    {
                        return Some((
                            b.get_x() + b.get_width() * 0.5,
                            b.get_y() + b.get_height() * 0.5,
                        ));
                    }
                }
                None
            },
            None,
        )
        .expect("Topbar home-to-chat button must exist");
    dispatch_click(&mut app, home_center.0, home_center.1);
    let _: usize = settle_motion_frames(&mut app, 25);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    let switched: String = state
        .switch_workspace_root(&alt_ws.to_string_lossy())
        .expect("switch_workspace_root must succeed on valid dir");
    assert!(Path::new(&switched).is_dir());
    assert_eq!(state.get_workspace_path().get_untracked(), switched);
    assert!(
        state
            .get_recent_workspaces()
            .get_untracked()
            .iter()
            .any(|p: &String| p == &switched)
    );
    assert!(
        state
            .get_progressive_state()
            .get_untracked()
            .get_discovered()
            .iter()
            .any(|s: &SkillMetadata| s.get_name() == "alt-check")
    );
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: usize = settle_motion_frames(&mut app, 25);
    let skills_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        skills_rep.get_error_count(),
        0,
        "Switched-workspace Skills URL Manager UI errors: {:?}",
        skills_rep.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&alt_ws);
}

fn node_is_hidden_by_display_none(tree: &SceneTree, start_id: NodeId) -> bool {
    let mut cur: Option<NodeId> = Some(start_id);
    while let Some(nid) = cur {
        let Some(node) = tree.get_node(nid) else {
            return true;
        };
        if node.get_style().get_layout().get_display() == Display::None {
            return true;
        }
        cur = node.parent_id();
    }
    false
}

fn find_visible_text_y(tree: &SceneTree, needle: &str) -> Option<f32> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if node_is_hidden_by_display_none(tree, nid) {
            continue;
        }
        let matched: bool = match node.get_kind() {
            NodeKind::Text(t) => t.contains(needle),
            _ => false,
        };
        if matched && let Some(b) = tree.node_screen_bounds(nid) {
            return Some(b.get_y());
        }
    }
    None
}

fn find_a11y_button_y_and_center(tree: &SceneTree, label_needle: &str) -> Option<(f32, f32, f32)> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if node_is_hidden_by_display_none(tree, nid) {
            continue;
        }
        if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            a.get_role() == A11yRole::Button && a.get_label().contains(label_needle)
        }) && let Some(b) = tree.node_screen_bounds(nid)
        {
            return Some((
                b.get_y(),
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            ));
        }
    }
    None
}

#[test]
fn wave8_chat_collapsed_code_empty_bubble_hidden_order_pretty_json_and_thinking() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave8-chat-ux");
    seed_sample_workspace(&ws);
    let viewports: [(u32, u32, PlatformKind); 3] = [
        (360, 800, PlatformKind::Android),
        (768, 1024, PlatformKind::IpadOs),
        (1280, 800, PlatformKind::MacOs),
    ];
    for (vw, vh, platform) in viewports.into_iter() {
        for dark_mode in [false, true] {
            ReactiveRuntime::reset();
            let mut spec: AgentBootSpec = AgentBootSpec::new(
                platform,
                RenderMode::Software,
                vw,
                vh,
                ws.clone(),
                PermissionMode::AutoSafe,
            );
            spec.set_initial_scale(1.0);
            let (mut app, state): (App, AgentClientState) =
                AgentClientState::create_app_for_platform(spec).unwrap();
            state.set_ui_locale(AppLocale::En);
            state.set_chat_output_level(ChatOutputLevel::FullProcess);
            if dark_mode {
                state.toggle_theme_mode();
            }
            let live_rec: AgentCallRecord = AgentCallRecord::new(
                "w8-live-call-1".to_string(),
                AgentCallCategory::ToolCall,
                "builtin".to_string(),
                "read_file".to_string(),
                "{\"path\":\"src/lib.rs\",\"limit\":20}".to_string(),
                AgentCallStatus::Running,
            );
            let _: bool = state
                .get_streaming_msg_author()
                .set("Wave8 Live Agent".to_string());
            let _: bool = state.get_streaming_msg_content().set(String::new());
            let _: bool = state
                .get_streaming_reasoning_content()
                .set("Analyzing repository layout before replying.".to_string());
            let _: bool = state.get_streaming_call_records().set(vec![live_rec]);
            let _: bool = state.get_composer_streaming().set(true);
            let _: usize = settle_motion_frames(&mut app, 20);
            let (has_empty_bubble, live_y_think, live_y_tool): (bool, Option<f32>, Option<f32>) =
                app.get_scene().with_read(
                    |tree: &SceneTree| -> (bool, Option<f32>, Option<f32>) {
                        let empty_bubble: bool =
                            find_visible_text_y(tree, "Wave8 Live Agent").is_some();
                        let y_t: Option<f32> =
                            find_a11y_button_y_and_center(tree, CHAT_REASONING_LIVE_BADGE)
                                .map(|v: (f32, f32, f32)| v.0);
                        let y_c: Option<f32> = find_a11y_button_y_and_center(tree, "read_file")
                            .map(|v: (f32, f32, f32)| v.0);
                        (empty_bubble, y_t, y_c)
                    },
                    (true, None, None),
                );
            assert!(
                !has_empty_bubble,
                "empty streaming AI reply bubble must NOT mount on {vw}x{vh} dark={dark_mode}"
            );
            assert!(
                live_y_think.is_some() && live_y_tool.is_some(),
                "live thinking card and tool card must mount while streaming text is empty"
            );
            assert!(
                live_y_think.unwrap() < live_y_tool.unwrap(),
                "live thinking card must render strictly above live tool card"
            );
            let _: bool = state.get_streaming_msg_content().set(
                "WAVE8_LIVE_REPLY_MARKER\n\n```rust\nfn wave8_live_code() -> u32 { 7 }\n```"
                    .to_string(),
            );
            let _: usize = settle_motion_frames(&mut app, 20);
            let (y_think_2, y_tool_2, y_reply_2): (Option<f32>, Option<f32>, Option<f32>) =
                app.get_scene().with_read(
                    |tree: &SceneTree| -> (Option<f32>, Option<f32>, Option<f32>) {
                        let y_t: Option<f32> =
                            find_a11y_button_y_and_center(tree, CHAT_REASONING_LIVE_BADGE)
                                .map(|v: (f32, f32, f32)| v.0);
                        let y_c: Option<f32> = find_a11y_button_y_and_center(tree, "read_file")
                            .map(|v: (f32, f32, f32)| v.0);
                        let y_r: Option<f32> = find_visible_text_y(tree, "WAVE8_LIVE_REPLY_MARKER");
                        (y_t, y_c, y_r)
                    },
                    (None, None, None),
                );
            assert!(
                y_think_2.is_some() && y_tool_2.is_some() && y_reply_2.is_some(),
                "live thinking, tool call, and reply bubble must all render once text arrives"
            );
            assert!(
                y_think_2.unwrap() < y_tool_2.unwrap() && y_tool_2.unwrap() < y_reply_2.unwrap(),
                "strict top-to-bottom order violated: think={y_think_2:?}, tool={y_tool_2:?}, reply={y_reply_2:?}"
            );
            let live_rep: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                live_rep.get_error_count(),
                0,
                "Live streaming thinking+tool+reply UI errors on {vw}x{vh} dark={dark_mode}: {:?}",
                live_rep.get_findings()
            );
            let _: bool = state.get_composer_streaming().set(false);
            let _: bool = state.get_streaming_msg_content().set(String::new());
            let _: bool = state.get_streaming_reasoning_content().set(String::new());
            let _: bool = state.get_streaming_call_records().set(Vec::new());
            let persisted_id: String = "w8-msg-persisted-1".to_string();
            let mut persisted_call: AgentCallRecord = AgentCallRecord::new(
                "w8-persisted-call-1".to_string(),
                AgentCallCategory::ToolCall,
                "builtin".to_string(),
                "write_file".to_string(),
                "{\"path\":\"src/wave8_demo.rs\",\"mode\":\"create\"}".to_string(),
                AgentCallStatus::Succeeded,
            );
            let _: &mut AgentCallRecord = persisted_call
                .set_message_id(persisted_id.clone())
                .set_output_text("{\"ok\":true,\"written_bytes\":64}".to_string())
                .set_duration_ms(18);
            let mut reasonings: BTreeMap<String, String> = BTreeMap::new();
            let _: Option<String> = reasonings.insert(
                persisted_id.clone(),
                "Persisted Wave8 chain-of-thought reasoning trace.".to_string(),
            );
            let persisted_msg: ChatMessageData = ChatMessageData::new(
                persisted_id,
                ChatRole::Assistant,
                "Wave8 Assistant".to_string(),
                "12:00".to_string(),
                "PERSISTED_REPLY_MARKER\n\n```rust\nfn wave8_collapsed_demo() -> u32 {\n    42\n}\n```"
                    .to_string(),
            );
            let _: bool = state.get_message_reasonings().set(reasonings);
            let _: bool = state.get_thread_call_records().set(vec![persisted_call]);
            let _: bool = state.get_chat_messages().set(vec![persisted_msg]);
            let _: usize = settle_motion_frames(&mut app, 20);
            let (p_y_think, p_y_tool, p_y_reply): (Option<f32>, Option<f32>, Option<f32>) =
                app.get_scene().with_read(
                    |tree: &SceneTree| -> (Option<f32>, Option<f32>, Option<f32>) {
                        let think_hit: Option<(f32, f32, f32)> =
                            find_a11y_button_y_and_center(tree, CHAT_REASONING_TITLE);
                        let tool_hit: Option<(f32, f32, f32)> =
                            find_a11y_button_y_and_center(tree, "write_file");
                        let y_r: Option<f32> = find_visible_text_y(tree, "PERSISTED_REPLY_MARKER");
                        (
                            think_hit.map(|v: (f32, f32, f32)| v.0),
                            tool_hit.map(|v: (f32, f32, f32)| v.0),
                            y_r,
                        )
                    },
                    (None, None, None),
                );
            let (code_hidden_default, expand_btn): (bool, Option<(f32, f32)>) =
                app.get_scene().with_read(
                    |tree: &SceneTree| -> (bool, Option<(f32, f32)>) {
                        let code_vis: bool =
                            find_visible_text_y(tree, "wave8_collapsed_demo").is_some();
                        let exp_center: Option<(f32, f32)> =
                            find_a11y_button_y_and_center(tree, "Expand")
                                .map(|hit: (f32, f32, f32)| (hit.1, hit.2));
                        (!code_vis, exp_center)
                    },
                    (false, None),
                );
            let (persisted_reasoning_hidden_default, reasoning_btn_center): (
                bool,
                Option<(f32, f32)>,
            ) = app.get_scene().with_read(
                |tree: &SceneTree| -> (bool, Option<(f32, f32)>) {
                    let think_hit: Option<(f32, f32, f32)> =
                        find_a11y_button_y_and_center(tree, CHAT_REASONING_TITLE);
                    let reasoning_body_vis: bool =
                        find_visible_text_y(tree, "Persisted Wave8 chain-of-thought").is_some();
                    (
                        !reasoning_body_vis,
                        think_hit.map(|v: (f32, f32, f32)| (v.1, v.2)),
                    )
                },
                (false, None),
            );
            assert!(
                p_y_think.is_some() && p_y_tool.is_some() && p_y_reply.is_some(),
                "persisted thinking, tool call, and reply bubble must render"
            );
            assert!(
                p_y_think.unwrap() < p_y_tool.unwrap() && p_y_tool.unwrap() < p_y_reply.unwrap(),
                "persisted strict order violated on {vw}x{vh} dark={dark_mode}"
            );
            assert!(
                code_hidden_default,
                "Markdown fenced code block in Chat must be collapsed by default (expand_btn={expand_btn:?})"
            );
            assert!(
                persisted_reasoning_hidden_default,
                "persisted thinking card must start collapsed by default"
            );
            let exp_pt: (f32, f32) =
                expand_btn.expect("collapsed EuvCodeBlock must show Expand button");
            dispatch_click(&mut app, exp_pt.0, exp_pt.1);
            let _: usize = settle_motion_frames(&mut app, 15);
            let code_expanded_vis: bool = app.get_scene().with_read(
                |tree: &SceneTree| -> bool {
                    find_visible_text_y(tree, "wave8_collapsed_demo").is_some()
                },
                false,
            );
            assert!(
                code_expanded_vis,
                "clicking Expand on collapsed chat code block must reveal code body"
            );
            let think_pt: (f32, f32) =
                reasoning_btn_center.expect("persisted thinking card header button must exist");
            dispatch_click(&mut app, think_pt.0, think_pt.1);
            let _: usize = settle_motion_frames(&mut app, 15);
            let reasoning_expanded_vis: bool = app.get_scene().with_read(
                |tree: &SceneTree| -> bool {
                    find_visible_text_y(tree, "Persisted Wave8 chain-of-thought").is_some()
                },
                false,
            );
            assert!(
                reasoning_expanded_vis,
                "clicking persisted thinking card must expand full reasoning trace"
            );
            state.toggle_call_record_expanded("w8-persisted-call-1");
            let _: usize = settle_motion_frames(&mut app, 15);
            let (has_formatted_ctrl, has_raw_ctrl, has_pretty_in_key, has_pretty_out_key): (
                bool,
                bool,
                bool,
                bool,
            ) = app.get_scene().with_read(
                |tree: &SceneTree| -> (bool, bool, bool, bool) {
                    let mut has_fmt: bool = false;
                    let mut has_raw: bool = false;
                    let mut has_in: bool = false;
                    let mut has_out: bool = false;
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if node_is_hidden_by_display_none(tree, nid) {
                            continue;
                        }
                        if let NodeKind::Text(t) = node.get_kind() {
                            let s: &str = t.trim();
                            if s == "Formatted" {
                                has_fmt = true;
                            }
                            if s == "Raw" {
                                has_raw = true;
                            }
                            if s.contains("src/wave8_demo.rs") {
                                has_in = true;
                            }
                            if s.contains("written_bytes") {
                                has_out = true;
                            }
                        }
                    }
                    (has_fmt, has_raw, has_in, has_out)
                },
                (false, false, false, false),
            );
            assert!(
                has_formatted_ctrl && has_raw_ctrl,
                "expanded tool call inspector must expose Formatted/Raw controls"
            );
            assert!(
                has_pretty_in_key && has_pretty_out_key,
                "expanded tool call inspector must display structured JSON input and output"
            );
            let persisted_rep: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                persisted_rep.get_error_count(),
                0,
                "Expanded thinking + JSON tool call + expanded code block UI errors on {vw}x{vh} dark={dark_mode}: {:?}",
                persisted_rep.get_findings()
            );
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn color_relative_luminance(c: Color) -> f32 {
    let r: f32 = (c.get_red() as f32) / 255.0;
    let g: f32 = (c.get_green() as f32) / 255.0;
    let b: f32 = (c.get_blue() as f32) / 255.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn count_stale_dark_structural_surfaces(
    tree: &SceneTree,
    dark_pal: ThemePalette,
    light_pal: ThemePalette,
) -> Vec<(u32, f32, f32, Color)> {
    let dark_surfaces: [Color; 5] = [
        dark_pal.get_background(),
        dark_pal.get_card(),
        dark_pal.get_muted(),
        dark_pal.get_accent(),
        Color::hex(EVA_DARK_BG),
    ];
    let allowed_light_darks: [Color; 2] = [light_pal.get_primary(), light_pal.get_foreground()];
    let mut offenders: Vec<(u32, f32, f32, Color)> = Vec::new();
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if node_is_hidden_by_display_none(tree, nid) {
            continue;
        }
        let Some(bg) = node.get_style().get_paint().background_color() else {
            continue;
        };
        if bg.get_alpha() < 200 {
            continue;
        }
        let Some(bounds) = tree.node_screen_bounds(nid) else {
            continue;
        };
        if bounds.get_width() < 120.0 || bounds.get_height() < 36.0 {
            continue;
        }
        if allowed_light_darks.contains(&bg) {
            continue;
        }
        let matches_dark_surface: bool = dark_surfaces.contains(&bg);
        let too_dark: bool = color_relative_luminance(bg) < 0.25;
        if matches_dark_surface || too_dark {
            offenders.push((idx as u32, bounds.get_width(), bounds.get_height(), bg));
        }
    }
    offenders
}

#[test]
fn wave8_dark_to_light_live_theme_switch_full_tree_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave8-dark-to-light-ws");
    seed_sample_workspace(&ws);
    let cfg_dir: PathBuf = ws.join(HEADLESS_SESSION_CONFIG_DIR);
    fs::create_dir_all(&cfg_dir).unwrap();
    let mut dark_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = dark_prefs.set_theme_mode("dark".to_string());
    let mut dark_bundle: ClientConfigBundle = ClientConfigBundle::default();
    let _: &mut ClientConfigBundle = dark_bundle.set_preferences(dark_prefs);
    let cfg_path: PathBuf = cfg_dir.join(CLIENT_CONFIG_FILE_NAME);
    AgentConfigStore::save_bundle(&cfg_path, &dark_bundle).unwrap();
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark,
        "app must cold-boot in Dark mode from persisted config"
    );
    let dark_pal: ThemePalette = state.get_theme().get_tokens().get().get_palette();
    let mid: String = "w8-d2l-msg".to_string();
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "w8-d2l-call".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "read_file".to_string(),
        "{\"path\":\"src/lib.rs\"}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec
        .set_message_id(mid.clone())
        .set_output_text("{\"ok\":true}".to_string())
        .set_duration_ms(12);
    let mut rmap: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = rmap.insert(
        mid.clone(),
        "Dark-mode reasoning before switch.".to_string(),
    );
    let msg: ChatMessageData = ChatMessageData::new(
        mid,
        ChatRole::Assistant,
        "Assistant".to_string(),
        "12:00".to_string(),
        "Dark->Light check\n\n```rust\nfn theme_test() -> bool { true }\n```".to_string(),
    );
    let _: bool = state.get_message_reasonings().set(rmap);
    let _: bool = state.get_thread_call_records().set(vec![call_rec]);
    state.toggle_call_record_expanded("w8-d2l-call");
    let _: bool = state.get_chat_messages().set(vec![msg]);
    let _: usize = settle_motion_frames(&mut app, 20);
    let dark_root_lum: f32 = app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            tree.children_vec(tree.get_root())
                .into_iter()
                .next()
                .and_then(|rid: NodeId| tree.get_node(rid))
                .and_then(|n: &SceneNode| n.get_style().get_paint().background_color())
                .map(color_relative_luminance)
                .unwrap_or(1.0)
        },
        1.0,
    );
    assert!(
        dark_root_lum < 0.20,
        "initial Dark mode root luminance must be dark (<0.20), got {dark_root_lum}"
    );
    state.toggle_theme_mode();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    let light_pal: ThemePalette = state.get_theme().get_tokens().get().get_palette();
    let _: usize = settle_motion_frames(&mut app, 25);
    let (light_root_lum, chat_offenders): (f32, Vec<(u32, f32, f32, Color)>) =
        app.get_scene().with_read(
            |tree: &SceneTree| -> (f32, Vec<(u32, f32, f32, Color)>) {
                let lum: f32 = tree
                    .children_vec(tree.get_root())
                    .into_iter()
                    .next()
                    .and_then(|rid: NodeId| tree.get_node(rid))
                    .and_then(|n: &SceneNode| n.get_style().get_paint().background_color())
                    .map(color_relative_luminance)
                    .unwrap_or(0.0);
                let bad: Vec<(u32, f32, f32, Color)> =
                    count_stale_dark_structural_surfaces(tree, dark_pal, light_pal);
                (lum, bad)
            },
            (0.0, Vec::new()),
        );
    assert!(
        light_root_lum > 0.80,
        "switched Light mode root luminance must be bright (>0.80), got {light_root_lum}"
    );
    assert!(
        chat_offenders.is_empty(),
        "Dark -> Light live switch left stale dark structural surfaces on Chat+Sidebar+Explorer: {chat_offenders:?}"
    );
    let chat_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        chat_rep.get_error_count(),
        0,
        "Dark -> Light Chat UI anomaly errors: {:?}",
        chat_rep.get_findings()
    );
    state.toggle_chat_inspector_tab(ChatInspectorTab::Calls);
    let _: usize = settle_motion_frames(&mut app, 20);
    let insp_offenders: Vec<(u32, f32, f32, Color)> = app.get_scene().with_read(
        |tree: &SceneTree| count_stale_dark_structural_surfaces(tree, dark_pal, light_pal),
        Vec::new(),
    );
    assert!(
        insp_offenders.is_empty(),
        "Dark -> Light left stale dark surfaces in Chat Inspector drawer: {insp_offenders:?}"
    );
    let insp_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        insp_rep.get_error_count(),
        0,
        "Dark -> Light Inspector errors: {:?}",
        insp_rep.get_findings()
    );
    state.toggle_chat_inspector_tab(ChatInspectorTab::Calls);
    let plugin_views: [&str; 3] = [
        VIEW_ID_BUILTIN_SCHEDULES,
        VIEW_ID_ANALYTICS,
        VIEW_ID_BUILTIN_SKILLS,
    ];
    for vid in plugin_views.iter() {
        state.select_plugin_view(vid);
        let _: usize = settle_motion_frames(&mut app, 20);
        let view_offenders: Vec<(u32, f32, f32, Color)> = app.get_scene().with_read(
            |tree: &SceneTree| count_stale_dark_structural_surfaces(tree, dark_pal, light_pal),
            Vec::new(),
        );
        assert!(
            view_offenders.is_empty(),
            "Dark -> Light left stale dark surfaces on view `{vid}`: {view_offenders:?}"
        );
        let view_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            view_rep.get_error_count(),
            0,
            "Dark -> Light UI errors on view `{vid}`: {:?}",
            view_rep.get_findings()
        );
    }
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    state.open_file_preview("src/lib.rs");
    let _: usize = settle_motion_frames(&mut app, 20);
    let code_offenders: Vec<(u32, f32, f32, Color)> = app.get_scene().with_read(
        |tree: &SceneTree| count_stale_dark_structural_surfaces(tree, dark_pal, light_pal),
        Vec::new(),
    );
    assert!(
        code_offenders.is_empty(),
        "Dark -> Light left stale dark surfaces on Explorer Code Viewer modal: {code_offenders:?}"
    );
    let code_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        code_rep.get_error_count(),
        0,
        "Dark -> Light Code Viewer errors: {:?}",
        code_rep.get_findings()
    );
    state.close_overlay(OverlayLayer::CodeViewer);
    let overlays: [OverlayLayer; 2] = [OverlayLayer::SettingsModal, OverlayLayer::VoiceCallOverlay];
    for layer in overlays.into_iter() {
        state.push_overlay(layer);
        let _: usize = settle_motion_frames(&mut app, 20);
        let ov_offenders: Vec<(u32, f32, f32, Color)> = app.get_scene().with_read(
            |tree: &SceneTree| count_stale_dark_structural_surfaces(tree, dark_pal, light_pal),
            Vec::new(),
        );
        assert!(
            ov_offenders.is_empty(),
            "Dark -> Light left stale dark surfaces on overlay {layer:?}: {ov_offenders:?}"
        );
        let ov_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            ov_rep.get_error_count(),
            0,
            "Dark -> Light UI errors on overlay {layer:?}: {:?}",
            ov_rep.get_findings()
        );
        let _: bool = state.pop_top_overlay();
        let _: usize = settle_motion_frames(&mut app, 15);
    }
    state.select_design_scheme(DesignScheme::all()[1]);
    let _: usize = settle_motion_frames(&mut app, 20);
    let claude_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        claude_rep.get_error_count(),
        0,
        "Light Claude scheme switch errors: {:?}",
        claude_rep.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn read_bounds_by_a11y(app_ref: &App, target_label: &str) -> Option<Rect> {
    app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node_is_hidden_by_display_none(tree, nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().as_str() == target_label)
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                {
                    return Some(bounds);
                }
            }
            None
        },
        None,
    )
}

#[test]
fn chat_floating_slash_and_plus_portals_cause_zero_sibling_reflow_and_zero_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    for (label, width, height) in [("desktop", 1440u32, 900u32), ("mobile", 390u32, 844u32)] {
        ReactiveRuntime::reset();
        let ws: PathBuf = make_app_temp_dir(&format!("chat_floating_portals_{label}"));
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::MacOs,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_initial_scale(2.0);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        let _: usize = settle_motion_frames(&mut app, 12);

        let scroll_before: Rect = read_bounds_by_a11y(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat stream scroll bounds before overlays");
        let plus_btn_before: Rect = read_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("plus attach button bounds before overlays");
        assert!(read_bounds_by_a11y(&app, CHAT_PLUS_MENU_A11Y).is_none());
        assert!(read_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y).is_none());

        dispatch_click(
            &mut app,
            plus_btn_before.get_x() + plus_btn_before.get_width() * 0.5,
            plus_btn_before.get_y() + plus_btn_before.get_height() * 0.5,
        );
        let _: usize = settle_motion_frames(&mut app, 25);

        let plus_menu_rect: Rect = read_bounds_by_a11y(&app, CHAT_PLUS_MENU_A11Y)
            .expect("floating plus menu portal must open visibly");
        assert!(plus_menu_rect.bottom() <= plus_btn_before.get_y() + 4.0);
        let scroll_with_plus: Rect = read_bounds_by_a11y(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat stream scroll bounds with plus menu");
        let plus_btn_with_plus: Rect = read_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("plus button bounds with plus menu");
        assert!((scroll_with_plus.get_y() - scroll_before.get_y()).abs() <= 0.01);
        assert!((scroll_with_plus.get_height() - scroll_before.get_height()).abs() <= 0.01);
        assert!((plus_btn_with_plus.get_y() - plus_btn_before.get_y()).abs() <= 0.01);
        let plus_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            plus_rep.get_error_count(),
            0,
            "{label} floating plus portal UI errors: {:?}",
            plus_rep.get_findings()
        );

        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(read_bounds_by_a11y(&app, CHAT_PLUS_MENU_A11Y).is_none());
        let plus_btn_after_close: Rect = read_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("plus button bounds after Escape close");
        assert!((plus_btn_after_close.get_y() - plus_btn_before.get_y()).abs() <= 0.01);

        let _: bool = state.get_composer_draft().set("/he".to_string());
        let _: usize = settle_motion_frames(&mut app, 25);
        let slash_rect: Rect = read_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y)
            .expect("floating slash suggestions portal must open visibly");
        assert!(slash_rect.bottom() <= plus_btn_before.get_y() + 4.0);
        let scroll_with_slash: Rect = read_bounds_by_a11y(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat stream scroll bounds with slash portal");
        let plus_btn_with_slash: Rect = read_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("plus button bounds with slash portal");
        assert!((scroll_with_slash.get_y() - scroll_before.get_y()).abs() <= 0.01);
        assert!((scroll_with_slash.get_height() - scroll_before.get_height()).abs() <= 0.01);
        assert!((plus_btn_with_slash.get_y() - plus_btn_before.get_y()).abs() <= 0.01);
        let slash_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            slash_rep.get_error_count(),
            0,
            "{label} floating slash portal UI errors: {:?}",
            slash_rep.get_findings()
        );

        let _: bool = state.get_composer_draft().set(String::new());
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(read_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y).is_none());
        let plus_btn_final: Rect = read_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("plus button bounds after clearing slash draft");
        assert!((plus_btn_final.get_y() - plus_btn_before.get_y()).abs() <= 0.01);
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
}

#[test]
fn slash_command_popup_is_scrollable_bounded_below_header_and_keyboard_navigable() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let cases: [(PlatformKind, u32, u32, f32, SafeAreaInsets, f32, &str); 2] = [
        (
            PlatformKind::MacOs,
            1280,
            800,
            1.0,
            SafeAreaInsets::default(),
            CHAT_SLASH_POPOVER_MAX_H_DESKTOP_PX,
            "desktop",
        ),
        (
            PlatformKind::Ios,
            390,
            844,
            2.0,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            CHAT_SLASH_POPOVER_MAX_H_MOBILE_PX,
            "mobile",
        ),
    ];
    for (platform, width, height, scale, safe_area, cap_h, label) in cases.into_iter() {
        let ws: PathBuf = make_app_temp_dir(&format!("slash-popup-{label}"));
        seed_sample_workspace(&ws);
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let _: &mut AgentBootSpec = spec.set_initial_scale(scale).set_safe_area(safe_area);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        state.set_ui_locale(AppLocale::En);
        let _: usize = settle_motion_frames(&mut app, 15);
        let input_id: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| -> Option<NodeId> {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            if let Some(b) = tree.node_screen_bounds(nid)
                                && b.get_width() > 20.0
                                && b.get_height() > 10.0
                            {
                                return Some(nid);
                            }
                        }
                    }
                    None
                },
                None,
            )
            .expect("chat composer input node");
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
            },
            (),
        );
        let _: bool = state.get_composer_draft().set("/".to_string());
        let _: usize = settle_motion_frames(&mut app, 25);
        let slash_rect: Rect = read_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y)
            .unwrap_or_else(|| panic!("{label} slash popup must be visible"));
        let min_top: f32 = safe_area.get_top() + 44.0;
        assert!(
            slash_rect.get_y() >= min_top - 2.0,
            "{label} slash popup overlapped top header: y={} min_top={min_top}",
            slash_rect.get_y()
        );
        assert!(
            slash_rect.get_height() <= cap_h + 2.0,
            "{label} slash popup exceeded height cap {cap_h}: h={}",
            slash_rect.get_height()
        );
        let (row_count, scroll_content_h, scroll_viewport_h): (usize, f32, f32) =
            app.get_scene().with_read(
                |tree: &SceneTree| -> (usize, f32, f32) {
                    let Some(tray_id) = tree.get_nodes().iter().enumerate().find_map(
                        |(idx, n): (usize, &SceneNode)| {
                            if n.get_alive()
                                && n.a11y_props_ref().is_some_and(|p: &A11yProps| {
                                    p.get_label() == CHAT_SLASH_SUGGESTIONS_A11Y
                                })
                            {
                                Some(NodeId::new(idx as u32, n.get_generation()))
                            } else {
                                None
                            }
                        },
                    ) else {
                        return (0, 0.0, 0.0);
                    };
                    let Some(scroll_id) = tree.children_iter(tray_id).next() else {
                        return (0, 0.0, 0.0);
                    };
                    let count: usize = tree.children_iter(scroll_id).count();
                    let lb: LayoutBox = tree
                        .get_node(scroll_id)
                        .map(|n: &SceneNode| n.get_layout_box())
                        .unwrap_or_default();
                    (
                        count,
                        lb.get_content_size().get_height(),
                        lb.get_bounds().get_height(),
                    )
                },
                (0, 0.0, 0.0),
            );
        assert!(
            row_count > 8,
            "{label} slash popup must expose all commands (> 8), got {row_count}"
        );
        assert!(
            scroll_content_h > scroll_viewport_h + 4.0,
            "{label} slash popup inner list must be scrollable: content_h={scroll_content_h} viewport_h={scroll_viewport_h}"
        );
        let rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            rep.get_error_count(),
            0,
            "{label} slash popup anomalies: {:?}",
            rep.get_findings()
        );
        let wid: WindowId = app.get_window_state().get_id();
        for key in [
            KeyCode::ArrowDown,
            KeyCode::PageDown,
            KeyCode::ArrowUp,
            KeyCode::PageUp,
            KeyCode::ArrowDown,
        ] {
            app.dispatch_window_event(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(key, Modifiers::default(), false),
            ));
            let _: usize = settle_motion_frames(&mut app, 4);
        }
        let msgs_before: usize = state.get_chat_messages().get_untracked().len();
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
        ));
        let _: usize = settle_motion_frames(&mut app, 25);
        let picked: String = state.get_composer_draft().get_untracked();
        let msgs_after: usize = state.get_chat_messages().get_untracked().len();
        assert!(
            (picked.starts_with('/') && picked.len() > 2)
                || (picked.is_empty() && msgs_after > msgs_before),
            "{label} Enter must apply or execute selected slash command, got draft={picked:?} msgs={msgs_before}->{msgs_after}"
        );
        assert!(
            read_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y).is_none(),
            "{label} Enter selection must dismiss slash popup"
        );
        let _: bool = state.get_composer_draft().set("/".to_string());
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(read_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y).is_some());
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(
            read_bounds_by_a11y(&app, CHAT_SLASH_SUGGESTIONS_A11Y).is_none(),
            "{label} Escape must close slash popup"
        );
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
}

#[test]
fn command_palette_and_search_inputs_mount_leading_search_icon_without_esc_badge() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("palette-search-leading");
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
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: usize = settle_motion_frames(&mut app, 15);
    state.push_overlay(OverlayLayer::CommandPalette);
    let _: usize = settle_motion_frames(&mut app, 20);
    let (esc_count, has_leading_canvas): (usize, bool) = app.get_scene().with_read(
        |tree: &SceneTree| -> (usize, bool) {
            let mut esc_hits: usize = 0;
            let mut leading_hit: bool = false;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let Some(b) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if b.get_width() <= 0.5 || b.get_height() <= 0.5 {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.trim() == "ESC"
                {
                    esc_hits = esc_hits.saturating_add(1);
                }
                if matches!(node.get_kind(), NodeKind::Input(_))
                    && let Some(parent_id) = node.parent_id()
                {
                    let mut stack: Vec<NodeId> = tree.children_iter(parent_id).collect();
                    let mut has_icon: bool = false;
                    while let Some(cid) = stack.pop() {
                        if let Some(cn) = tree.get_node(cid)
                            && cn.get_alive()
                        {
                            if matches!(cn.get_kind(), NodeKind::Canvas(_)) {
                                has_icon = true;
                                break;
                            }
                            stack.extend(tree.children_iter(cid));
                        }
                    }
                    if has_icon {
                        leading_hit = true;
                    }
                }
            }
            (esc_hits, leading_hit)
        },
        (0, false),
    );
    assert_eq!(
        esc_count, 0,
        "Command Palette must not display redundant ESC badge text"
    );
    assert!(
        has_leading_canvas,
        "Command Palette search EuvInput must mount a leading search icon inside its input container"
    );
    let pal_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        pal_rep.get_error_count(),
        0,
        "Command Palette anomalies: {:?}",
        pal_rep.get_findings()
    );
    state.close_overlay(OverlayLayer::CommandPalette);
    let _: usize = settle_motion_frames(&mut app, 15);
    for view_id in [VIEW_ID_CORE_PLUGINS, VIEW_ID_BUILTIN_TERMINAL] {
        state.select_plugin_view(view_id);
        let _: usize = settle_motion_frames(&mut app, 15);
        let view_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            view_rep.get_error_count(),
            0,
            "search input view `{view_id}` anomalies: {:?}",
            view_rep.get_findings()
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn file_preview_open_never_white_screens_and_handles_large_binary_error_and_disabled_explorer() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("file-preview-white-screen");
    let home: PathBuf = make_app_temp_dir("file-preview-white-screen-home");
    seed_sample_workspace(&ws);
    fs::write(
        ws.join("normal.rs"),
        "fn main() {\n    println!(\"hello\");\n}\n",
    )
    .unwrap();
    let mut huge_lines: String = String::new();
    for i in 0..2_000usize {
        huge_lines.push_str(&format!("let line_{i}: usize = {i};\n"));
    }
    fs::write(ws.join("huge.rs"), huge_lines).unwrap();
    let mut binary_blob: Vec<u8> = vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x0E, 0xFF, 0xFE];
    for _ in 0..64usize {
        binary_blob.extend_from_slice(&[0x01, 0x02, 0x80, 0xFF, 0x05, 0x06, 0x07, 0x1F]);
    }
    fs::write(ws.join("blob.bin"), &binary_blob).unwrap();

    ReactiveRuntime::reset();
    let mut mob_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        412,
        915,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = mob_spec.set_initial_scale(2.0);
    let (mut mob_app, mob_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(mob_spec, Some(home.join("mob")))
            .unwrap();
    mob_state.set_ui_locale(AppLocale::En);
    let mut prefs: UserPreferences = mob_state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_reduced_motion(false);
    mob_state.update_preferences(prefs);
    let _: usize = settle_motion_frames(&mut mob_app, 20);

    mob_state.open_file_preview("normal.rs");
    let _: usize = settle_motion_frames(&mut mob_app, 35);
    assert!(mob_state.get_file_preview().get_untracked().is_some());
    let normal_opacity: Option<f32> = mob_app.get_scene().with_read(
        |tree: &SceneTree| -> Option<f32> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains("println!")
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    return Some(tree.node_effective_opacity(nid));
                }
            }
            None
        },
        None,
    );
    assert!(
        normal_opacity.is_some_and(|op: f32| op >= 0.99),
        "mobile file preview text must reach full opacity (never white-screen), got {normal_opacity:?}"
    );
    let mob_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&mob_app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        mob_rep.get_error_count(),
        0,
        "mobile code sheet anomalies: {:?}",
        mob_rep.get_findings()
    );

    mob_state.open_file_preview("huge.rs");
    let _: usize = settle_motion_frames(&mut mob_app, 25);
    let truncated_banner_shown: bool = mob_app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes().iter().any(|n: &SceneNode| {
                n.get_alive()
                    && matches!(
                        n.get_kind(),
                        NodeKind::Text(txt) if txt.contains("1500")
                    )
            })
        },
        false,
    );
    assert!(
        truncated_banner_shown,
        "large file preview must render bounded truncation notice"
    );

    mob_state.open_file_preview("blob.bin");
    let _: usize = settle_motion_frames(&mut mob_app, 25);
    assert!(mob_state.get_file_preview().get_untracked().is_some());

    mob_state.open_file_preview("does-not-exist-999.rs");
    let _: usize = settle_motion_frames(&mut mob_app, 25);
    assert!(
        !mob_state.get_status_banner().get_untracked().is_empty(),
        "missing file preview must surface diagnostic status"
    );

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
    let _: usize = settle_motion_frames(&mut desk_app, 15);
    let _: Result<(), PluginActionError> =
        desk_state.toggle_plugin(PLUGIN_ID_BUILTIN_EXPLORER, false);
    let _: usize = settle_motion_frames(&mut desk_app, 10);
    desk_state.open_file_preview("normal.rs");
    let _: usize = settle_motion_frames(&mut desk_app, 25);
    let desk_code_visible: bool = desk_app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, n): (usize, &SceneNode)| {
                    if !n.get_alive() {
                        return false;
                    }
                    if let NodeKind::Text(txt) = n.get_kind()
                        && txt.contains("println!")
                    {
                        let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                        return tree
                            .node_screen_bounds(nid)
                            .is_some_and(|b: Rect| b.get_width() > 5.0 && b.get_height() > 5.0)
                            && tree.node_effective_opacity(nid) >= 0.99;
                    }
                    false
                })
        },
        false,
    );
    assert!(
        desk_code_visible,
        "desktop file preview must remain visible even when Explorer plugin is disabled"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn chat_composer_model_picker_popover_lists_models_switches_and_dismisses() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let cases: [(&str, PlatformKind, u32, u32, f32, f32); 2] = [
        (
            "desktop",
            PlatformKind::MacOs,
            1280,
            800,
            1.0,
            CHAT_MODEL_PICKER_MAX_H_DESKTOP_PX,
        ),
        (
            "mobile",
            PlatformKind::Ios,
            390,
            844,
            2.0,
            CHAT_MODEL_PICKER_MAX_H_MOBILE_PX,
        ),
    ];
    let menu_a11y: &str = t(AppLocale::En, I18N_KEY_MODELS_TITLE);
    for (label, platform, width, height, scale, cap_h) in cases.into_iter() {
        ReactiveRuntime::reset();
        let ws: PathBuf = make_app_temp_dir(&format!("model-picker-ws-{label}"));
        let home: PathBuf = make_app_temp_dir(&format!("model-picker-home-{label}"));
        seed_sample_workspace(&ws);
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let _: &mut AgentBootSpec = spec.set_initial_scale(scale);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
        state.set_ui_locale(AppLocale::En);
        let mut store: ModelConfigStore = ModelConfigStore::default();
        for (idx, (pid, pname, mid)) in [
            ("p-alpha", "Alpha", "alpha-1"),
            ("p-beta", "Beta", "beta-2"),
            ("p-gamma", "Gamma", "gamma-3"),
        ]
        .into_iter()
        .enumerate()
        {
            let mut prof: ModelProviderProfile = ModelProviderProfile::default();
            let _: &mut ModelProviderProfile = prof
                .set_id(pid.to_string())
                .set_name(pname.to_string())
                .set_model_id(mid.to_string())
                .set_base_url("https://example.invalid/v1".to_string());
            store.upsert_profile(prof, idx == 0).unwrap();
        }
        let _: bool = state.get_model_store().set(store);
        let _: bool = state.select_model_profile("p-alpha");
        let _: usize = settle_motion_frames(&mut app, 15);
        assert!(read_bounds_by_a11y(&app, menu_a11y).is_none());
        let scroll_before: Rect = read_bounds_by_a11y(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat stream scroll bounds before model picker");
        let plus_btn_before: Rect = read_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("plus button bounds before model picker");
        let alpha_pill_rect: Rect = read_bounds_by_a11y(&app, "Alpha · alpha-1")
            .expect("initial Alpha model pill must be visible");
        dispatch_click(
            &mut app,
            alpha_pill_rect.get_x() + alpha_pill_rect.get_width() * 0.5,
            alpha_pill_rect.get_y() + alpha_pill_rect.get_height() * 0.5,
        );
        let _: usize = settle_motion_frames(&mut app, 25);
        assert_eq!(
            state
                .get_model_store()
                .get_untracked()
                .get_active_profile_id(),
            "p-alpha",
            "{label}: clicking model pill must open list instead of silently cycling"
        );
        let picker_rect: Rect = read_bounds_by_a11y(&app, menu_a11y)
            .expect("model picker popover menu must open visibly");
        assert!(
            picker_rect.bottom() <= alpha_pill_rect.get_y() + 4.0,
            "{label}: model picker must float cleanly above composer pill"
        );
        let scroll_open: Rect = read_bounds_by_a11y(&app, CHAT_STREAM_SCROLL_A11Y)
            .expect("chat stream scroll bounds with model picker");
        let plus_btn_open: Rect = read_bounds_by_a11y(&app, CHAT_ATTACH_A11Y_BTN)
            .expect("plus button bounds with model picker");
        assert!((scroll_open.get_y() - scroll_before.get_y()).abs() <= 0.01);
        assert!((scroll_open.get_height() - scroll_before.get_height()).abs() <= 0.01);
        assert!((plus_btn_open.get_y() - plus_btn_before.get_y()).abs() <= 0.01);
        assert!(read_bounds_by_a11y(&app, "Alpha · alpha-1 · Active").is_some());
        assert!(read_bounds_by_a11y(&app, "Beta · beta-2").is_some());
        let gamma_row_rect: Rect = read_bounds_by_a11y(&app, "Gamma · gamma-3")
            .expect("Gamma model row must appear in picker popover");
        let open_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            open_rep.get_error_count(),
            0,
            "{label} model picker popover UI anomalies: {:?}",
            open_rep.get_findings()
        );
        dispatch_click(
            &mut app,
            gamma_row_rect.get_x() + gamma_row_rect.get_width() * 0.5,
            gamma_row_rect.get_y() + gamma_row_rect.get_height() * 0.5,
        );
        let _: usize = settle_motion_frames(&mut app, 25);
        assert_eq!(
            state
                .get_model_store()
                .get_untracked()
                .get_active_profile_id(),
            "p-gamma",
            "{label}: clicking Gamma row must activate p-gamma"
        );
        assert!(
            read_bounds_by_a11y(&app, menu_a11y).is_none(),
            "{label}: selecting a model row must immediately close popover"
        );
        let gamma_pill_rect: Rect = read_bounds_by_a11y(&app, "Gamma · gamma-3")
            .expect("composer pill must update to newly selected Gamma model");
        dispatch_click(
            &mut app,
            gamma_pill_rect.get_x() + gamma_pill_rect.get_width() * 0.5,
            gamma_pill_rect.get_y() + gamma_pill_rect.get_height() * 0.5,
        );
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(read_bounds_by_a11y(&app, menu_a11y).is_some());
        assert!(read_bounds_by_a11y(&app, "Gamma · gamma-3 · Active").is_some());
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(
            read_bounds_by_a11y(&app, menu_a11y).is_none(),
            "{label}: Escape must dismiss model picker popover"
        );
        assert_eq!(
            state
                .get_model_store()
                .get_untracked()
                .get_active_profile_id(),
            "p-gamma"
        );
        dispatch_click(
            &mut app,
            gamma_pill_rect.get_x() + gamma_pill_rect.get_width() * 0.5,
            gamma_pill_rect.get_y() + gamma_pill_rect.get_height() * 0.5,
        );
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(read_bounds_by_a11y(&app, menu_a11y).is_some());
        dispatch_click(&mut app, (width as f32) * 0.5, 110.0);
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(
            read_bounds_by_a11y(&app, menu_a11y).is_none(),
            "{label}: clicking outside must dismiss model picker popover"
        );
        dispatch_click(
            &mut app,
            plus_btn_before.get_x() + plus_btn_before.get_width() * 0.5,
            plus_btn_before.get_y() + plus_btn_before.get_height() * 0.5,
        );
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(read_bounds_by_a11y(&app, CHAT_PLUS_MENU_A11Y).is_some());
        dispatch_click(&mut app, (width as f32) * 0.5, 110.0);
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(
            read_bounds_by_a11y(&app, CHAT_PLUS_MENU_A11Y).is_none(),
            "{label}: clicking outside must dismiss plus menu popover"
        );
        dispatch_click(
            &mut app,
            gamma_pill_rect.get_x() + gamma_pill_rect.get_width() * 0.5,
            gamma_pill_rect.get_y() + gamma_pill_rect.get_height() * 0.5,
        );
        let _: usize = settle_motion_frames(&mut app, 25);
        assert!(read_bounds_by_a11y(&app, menu_a11y).is_some());
        assert!(
            read_bounds_by_a11y(&app, CHAT_PLUS_MENU_A11Y).is_none(),
            "{label}: opening model picker must keep plus menu closed"
        );
        let mut many_store: ModelConfigStore = state.get_model_store().get_untracked();
        for idx in 4u32..=12u32 {
            let mut extra: ModelProviderProfile = ModelProviderProfile::default();
            let _: &mut ModelProviderProfile = extra
                .set_id(format!("p-extra-{idx}"))
                .set_name(format!("Provider Model Extra {idx} Long Display Title"))
                .set_model_id(format!("model-extra-{idx}-preview"))
                .set_base_url("https://example.invalid/v1".to_string());
            many_store.upsert_profile(extra, false).unwrap();
        }
        let _: bool = state.get_model_store().set(many_store);
        let _: usize = settle_motion_frames(&mut app, 12);
        let capped_rect: Rect = read_bounds_by_a11y(&app, menu_a11y)
            .expect("model picker must stay mounted with many models");
        assert!(
            capped_rect.get_height() <= cap_h + 2.0,
            "{label}: model picker height {} exceeded cap {}",
            capped_rect.get_height(),
            cap_h
        );
        let many_rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            many_rep.get_error_count(),
            0,
            "{label} scrollable many-model picker UI anomalies: {:?}",
            many_rep.get_findings()
        );
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
        let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    }
}
