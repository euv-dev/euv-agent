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
        reset_reactive_runtime();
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
            create_agent_app_for_platform(spec).unwrap();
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
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    state.set_model_config_path(ws.join("models.json"));
    let presets: Vec<ProviderPresetSpec> = default_provider_presets();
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
    state.push_overlay(OverlayLayer::ModelsModal);
    let mut stats: FrameStats = app.step_frame().unwrap();
    for _ in 0..30 {
        if !app.has_active_animations() {
            break;
        }
        stats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_ne!(stats.get_frame_hash(), 0);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Models modal UI anomaly errors: {:?}",
        report.get_findings()
    );
    state.push_overlay(OverlayLayer::SettingsModal);
    assert!(state.get_models_modal_open().get_untracked());
    assert!(state.get_settings_modal_open().get_untracked());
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
    assert!(state.get_models_modal_open().get_untracked());
    assert!(state.pop_top_overlay());
    assert!(!state.get_models_modal_open().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn headless_smoke_renders_deterministic_frame_hash() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("smoke");
    seed_sample_workspace(&ws);
    let first: FrameStats = run_headless_agent_smoke(RenderMode::Software, ws.clone()).unwrap();
    reset_reactive_runtime();
    let second: FrameStats = run_headless_agent_smoke(RenderMode::Software, ws.clone()).unwrap();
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
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let tree: FileTreeNode = state.get_workspace_tree().get_untracked();
    let expanded: BTreeSet<String> = state.get_expanded_dirs().get_untracked();
    let initial_rows: Vec<CodeTreeVisibleRow> = flatten_visible_tree_rows(&tree, &expanded, "");
    assert!(
        initial_rows
            .iter()
            .all(|r: &CodeTreeVisibleRow| { !r.get_display_name().contains('/') })
    );
    let src_row: &CodeTreeVisibleRow = initial_rows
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
    let light_vsc: VscodeExplorerPalette = active_vscode_explorer_palette(ThemeMode::Light);
    let dark_vsc: VscodeExplorerPalette = active_vscode_explorer_palette(ThemeMode::Dark);
    assert_ne!(light_vsc.get_sidebar_bg(), dark_vsc.get_sidebar_bg());
    assert_ne!(light_vsc.get_hover_bg(), light_vsc.get_sidebar_bg());
    assert_ne!(dark_vsc.get_hover_bg(), dark_vsc.get_sidebar_bg());
    let icon_theme: Arc<VscodeIconTheme> = active_vscode_icon_theme();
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
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
    reset_reactive_runtime();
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
        create_agent_app_for_platform(desk_spec).unwrap();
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
        let _: FrameStats = app.step_frame().unwrap();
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
    assert!(state.get_models_modal_open().get_untracked());
    state.submit_user_input("/settings");
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_settings_modal_open().get_untracked());
    assert!(state.get_models_modal_open().get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_settings_modal_open().get_untracked());
    assert!(state.get_models_modal_open().get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: usize = settle_motion_frames(&mut app, 25);
    assert!(!state.get_models_modal_open().get_untracked());
    state.switch_center_view(WorkspaceCenterView::Skills);
    let _: FrameStats = app.step_frame().unwrap();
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
    let _: FrameStats = app.step_frame().unwrap();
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
    reset_reactive_runtime();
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
        create_agent_app_for_platform(mob_spec).unwrap();
    let mob_wid: WindowId = mob_app.get_window_state().get_id();
    let _: FrameStats = mob_app.step_frame().unwrap();
    let expected_nav_labels: [&str; 5] = [
        SHELL_MOBILE_NAV_CHAT,
        SHELL_MOBILE_NAV_WORKSPACE,
        SHELL_MOBILE_NAV_TASKS,
        SHELL_MOBILE_NAV_TOOLS,
        SHELL_MOBILE_NAV_MORE,
    ];
    let (navigation_count, nav_tabs): (usize, Vec<(String, f32)>) = mob_app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut nav_count: usize = 0;
            let mut tabs: Vec<(String, f32)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node_is_hidden_by_display_none(tree, nid) {
                    continue;
                }
                let Some(a11y) = node.a11y_props_ref() else {
                    continue;
                };
                if a11y.get_role() == A11yRole::Navigation {
                    nav_count += 1;
                }
            }
            let nav_id: NodeId = tree
                .get_nodes()
                .iter()
                .enumerate()
                .find(|(_, node): &(usize, &SceneNode)| {
                    node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Navigation
                                && a.get_label() == SHELL_MOBILE_NAV_A11Y
                        })
                })
                .map(|(idx, node): (usize, &SceneNode)| {
                    NodeId::new(idx as u32, node.get_generation())
                })
                .expect("Mobile navigation dock must mount");
            let mut stack: Vec<NodeId> = vec![nav_id];
            while let Some(current) = stack.pop() {
                let node: &SceneNode = tree.get_node(current).expect("navigation node");
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Tab
                    && let Some(bounds) = tree.node_screen_bounds(current)
                {
                    tabs.push((a11y.get_label().to_string(), bounds.get_x()));
                }
                for child in tree.children_vec(current) {
                    stack.push(child);
                }
            }
            tabs.sort_by(|left: &(String, f32), right: &(String, f32)| left.1.total_cmp(&right.1));
            (nav_count, tabs)
        },
        (0, Vec::new()),
    );
    assert_eq!(
        navigation_count, 1,
        "Mobile must render one bottom navigation dock"
    );
    let nav_labels: Vec<String> = nav_tabs
        .into_iter()
        .map(|(label, _): (String, f32)| label)
        .collect();
    let expected_labels: [String; 5] = expected_nav_labels.map(|label: &str| label.to_string());
    assert_eq!(
        nav_labels.as_slice(),
        expected_labels.as_slice(),
        "Mobile bottom navigation must expose Chat Workspace Tasks Tools More in order"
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let call: LlmToolCall = LlmToolCall::new(
        "call-1".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        r#"{"command":"echo approved_ok"}"#.to_string(),
    );
    let (_, _, maybe_approval): (String, bool, Option<LlmPendingApproval>) =
        execute_agent_tool_call(state.get_engine(), &call);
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1320,
        840,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    state.open_file_preview("src/lib.rs");
    let _: FrameStats = app.step_frame().unwrap();
    let fs_pos: (f32, f32) = find_text_node_center(&app, "Fullscreen")
        .expect("EuvCodeBlock Fullscreen button must be mounted in the code editor");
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
fn inline_dynamic_ui_without_delete_and_streaming_markdown_deltas() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("inline-streaming");
    seed_sample_workspace(&ws);
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let sched_nav_lbl: &str = t(state.active_locale_untracked(), I18N_KEY_NAV_SCHEDULES);
    let sched_nav_pos: (f32, f32) = find_text_node_center(&app, sched_nav_lbl)
        .expect("Scheduled Tasks sidebar nav item must appear under Chat");
    dispatch_click(&mut app, sched_nav_pos.0, sched_nav_pos.1);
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    state.push_overlay(OverlayLayer::SettingsModal);
    let settle_modal: usize = settle_motion_frames(&mut app, 25);
    assert!(settle_modal <= 25 && !app.has_active_animations());
    let backdrop_probes: [(u32, u32); 4] = [(40, 40), (1240, 40), (40, 780), (1240, 780)];
    let baseline: Vec<[u8; 4]> = sample_backdrop_pixels(&app, &backdrop_probes);
    let loc: AppLocale = state.active_locale_untracked();
    let appearance_tab: (f32, f32) =
        find_text_node_center(&app, t(loc, I18N_KEY_SET_TAB_THEME)).expect("Theme tab must exist");
    let context_tab: (f32, f32) = find_text_node_center(&app, t(loc, I18N_KEY_SET_TAB_CONTEXT))
        .expect("Context tab must exist");
    let peer_tab: (f32, f32) = find_text_node_center(&app, t(loc, I18N_KEY_SET_TAB_PEER))
        .expect("System & Pairing tab must exist");
    let header_title: (f32, f32) =
        find_text_node_center(&app, t(loc, I18N_KEY_SHELL_MODAL_SETTINGS))
            .expect("Settings modal title must exist");
    let hover_targets: [(&str, f32, f32); 6] = [
        (
            "modal-header-non-interactive",
            header_title.0,
            header_title.1,
        ),
        ("tab-context", context_tab.0, context_tab.1),
        ("tab-peer", peer_tab.0, peer_tab.1),
        ("tab-appearance-active", appearance_tab.0, appearance_tab.1),
        ("backdrop-outer-mask", 40.0, 400.0),
        ("tab-context-again", context_tab.0, context_tab.1),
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
    reset_reactive_runtime();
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
        create_agent_app_for_platform(tab_spec).unwrap();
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
    reset_reactive_runtime();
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
    state.submit_user_input("first queued prompt");
    state.submit_user_input("second queued prompt");
    assert!(!cancel_q.load(Ordering::Acquire));
    assert_eq!(
        state.get_queued_user_prompts().get_untracked(),
        vec![
            "first queued prompt".to_string(),
            "second queued prompt".to_string()
        ]
    );
    assert!(state.get_chat_messages().get_untracked().is_empty());
    let done_turn: LlmAgentTurnResult = LlmAgentTurnResult::new(
        "First assistant answer.".to_string(),
        "mock-model".to_string(),
        0,
        45,
        10,
        12,
    );
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx_q.send(LlmStreamEvent::Completed(Ok(done_turn)));
    assert!(state.poll_pending_llm_turn());
    assert_eq!(
        state.get_queued_user_prompts().get_untracked(),
        vec!["second queued prompt".to_string()]
    );
    let after_drain: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(after_drain.iter().any(|msg: &ChatMessageData| {
        msg.get_role() == ChatRole::Assistant
            && msg.get_content().contains("First assistant answer.")
    }));
    assert!(after_drain.iter().any(|msg: &ChatMessageData| {
        msg.get_role() == ChatRole::User && msg.get_content().as_str() == "first queued prompt"
    }));
    state.clear_queued_user_prompts();
    let (tx_old, rx_old): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let cancel_old: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let gen_old: u64 = state.get_active_llm_generation().get().wrapping_add(1);
    state.get_active_llm_generation().set(gen_old);
    *state.pending_llm_rx.borrow_mut() = Some((gen_old, rx_old));
    *state.llm_cancel_flag.borrow_mut() = Some(Arc::clone(&cancel_old));
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_msg_content()
        .set("Half-written reply".to_string());
    let _: bool = state
        .get_streaming_msg_author()
        .set("mock-model".to_string());
    state.submit_user_input("/sendmode interrupt");
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_send_dispatch_mode(),
        SendDispatchMode::Interrupt
    );
    assert!(state.get_composer_streaming().get_untracked());
    state.submit_user_input("urgent interrupt prompt");
    assert!(cancel_old.load(Ordering::Acquire));
    assert!(state.get_active_llm_generation().get() > gen_old);
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx_old.send(LlmStreamEvent::Delta("STALE_JUNK_TOKEN".to_string()));
    assert!(!state.poll_pending_llm_turn());
    let after_interrupt: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(after_interrupt.iter().any(|msg: &ChatMessageData| {
        msg.get_role() == ChatRole::Assistant
            && msg.get_content().contains("Half-written reply")
            && msg.get_content().contains("interrupted")
    }));
    assert!(after_interrupt.iter().any(|msg: &ChatMessageData| {
        msg.get_role() == ChatRole::User && msg.get_content().as_str() == "urgent interrupt prompt"
    }));
    assert!(
        !after_interrupt
            .iter()
            .any(|msg: &ChatMessageData| msg.get_content().contains("STALE_JUNK_TOKEN"))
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let _: bool = state
        .get_queued_user_prompts()
        .set(vec!["queued test prompt".to_string()]);
    let _: FrameStats = app.step_frame().unwrap();
    let more_tray_hidden: bool = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<bool> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive()
                        && node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_label() == CHAT_MORE_TRAY_A11Y)
                    {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        return Some(node_is_hidden_by_display_none(tree, nid));
                    }
                }
                None
            },
            None,
        )
        .expect("composer More tray must mount");
    assert!(more_tray_hidden, "composer More tray must start collapsed");
    let more_center: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_a11y_button_y_and_center(tree, CHAT_MORE_TOGGLE_A11Y)
                    .map(|value: (f32, f32, f32)| (value.1, value.2))
            },
            None,
        )
        .expect("composer More toggle must be visible");
    dispatch_click(&mut app, more_center.0, more_center.1);
    let _: usize = settle_motion_frames(&mut app, 30);
    let expected_labels: [&str; 5] = [
        CHAT_VOICE_A11Y_MIC,
        CHAT_VOICE_A11Y_SPEAK,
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
                        || a.get_label().as_str() == CHAT_MORE_TOGGLE_A11Y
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
                if idx == 0 {
                    assert_ne!(
                        parents[idx], shared_parent,
                        "primary mic chip must stay outside the secondary More tray row"
                    );
                    assert!(
                        bounds_list[idx].right() <= bounds_list[1].get_x()
                            || bounds_list[1].right() <= bounds_list[idx].get_x()
                            || bounds_list[idx].bottom() <= bounds_list[1].get_y()
                            || bounds_list[1].bottom() <= bounds_list[idx].get_y(),
                        "primary mic chip must not overlap the secondary More tray row"
                    );
                } else {
                    assert_eq!(
                        parents[idx], shared_parent,
                        "secondary chip {idx} must share the exact same single-row More tray parent"
                    );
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1440,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
    let controls_hidden: bool = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<bool> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_label() == CHAT_RUN_DETAILS_CONTROLS_A11Y
                        })
                    {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        return Some(node_is_hidden_by_display_none(tree, nid));
                    }
                }
                None
            },
            None,
        )
        .expect("Run Details controls must mount");
    assert!(controls_hidden, "Run Details chips must start collapsed");
    let run_details_center: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_a11y_button_y_and_center(tree, CHAT_RUN_DETAILS_TOGGLE_A11Y)
                    .map(|value: (f32, f32, f32)| (value.1, value.2))
            },
            None,
        )
        .expect("Run Details toggle must be visible");
    dispatch_click(&mut app, run_details_center.0, run_details_center.1);
    let _: usize = settle_motion_frames(&mut app, 30);
    let mut strip_rect: Option<Rect> = None;
    let mut chip_rects: Vec<Rect> = Vec::new();
    let mut chip_radii: Vec<(CornerRadius, CornerRadius)> = Vec::new();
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
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == CHAT_INSPECTOR_STRIP_A11Y)
                {
                    strip_rect = tree.node_screen_bounds(nid);
                }
            }
            for label in wanted_labels.iter() {
                let matched_before: usize = chip_rects.len();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let is_target: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Button && a.get_label() == label.as_str()
                    });
                    if is_target {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        assert!(
                            !node_is_hidden_by_display_none(tree, nid),
                            "inspector chip {label} must be visible after expanding Run Details"
                        );
                        let bounds: Rect =
                            tree.node_screen_bounds(nid).expect("inspector chip bounds");
                        let idle_r: CornerRadius = node.paint_ref().get_radius();
                        let hover_r: CornerRadius = node
                            .hover_paint()
                            .expect("inspector chip hover paint")
                            .get_radius();
                        chip_rects.push(bounds);
                        chip_radii.push((idle_r, hover_r));
                        break;
                    }
                }
                assert_eq!(
                    chip_rects.len(),
                    matched_before + 1,
                    "inspector chip {label} must mount exactly once"
                );
            }
        },
        (),
    );
    let strip_r: Rect = strip_rect.expect("inspector strip must mount");
    assert!(
        strip_r.get_height() <= 34.0,
        "expanded inspector strip height {} exceeded 34px",
        strip_r.get_height()
    );
    assert_eq!(chip_rects.len(), wanted_labels.len());
    let expected_radius: CornerRadius = CornerRadius::all(RADIUS_PILL);
    for (idx, r) in chip_rects.iter().enumerate() {
        assert!((r.get_height() - CHAT_TOOLBAR_CHIP_HEIGHT_PX).abs() < 0.5);
        assert!((r.get_y() - chip_rects[0].get_y()).abs() < 0.5);
        assert_eq!(chip_radii[idx].0, expected_radius);
        assert_eq!(chip_radii[idx].1, expected_radius);
        if idx > 0 {
            assert!(r.get_x() > chip_rects[idx - 1].right() + 1.0);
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
    reset_reactive_runtime();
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
        create_agent_app_for_platform(mobile_spec).unwrap();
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
    reset_reactive_runtime();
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
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
    let mut charter_bounds: Option<Rect> = None;
    let mut charter_radii: Option<(CornerRadius, CornerRadius)> = None;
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
                    let idle_r: CornerRadius = node.paint_ref().get_radius();
                    let hover_r: CornerRadius = node
                        .hover_paint()
                        .expect("charter chip hover paint")
                        .get_radius();
                    charter_radii = Some((idle_r, hover_r));
                    break;
                }
            }
        },
        (),
    );
    let bounds: Rect = charter_bounds.expect("charter chip must mount");
    assert!((bounds.get_height() - CHAT_TOOLBAR_CHIP_HEIGHT_PX).abs() <= 0.5);
    let expected_radius: CornerRadius = CornerRadius::all(RADIUS_PILL);
    assert_eq!(charter_radii, Some((expected_radius, expected_radius)));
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
        reset_reactive_runtime();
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
            create_agent_app_for_platform(spec).unwrap();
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
            let right_bounds: Rect = app
                .get_scene()
                .with_read(
                    |tree: &SceneTree| -> Option<Rect> {
                        for (idx, node) in tree.get_nodes().iter().enumerate() {
                            if node.get_alive()
                                && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                                    a.get_role() == A11yRole::Dialog
                                        && a.get_label() == EXP_MOBILE_FILES_A11Y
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
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        360,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
    let secondary_labels: [&str; 5] = [
        t(composer_locale, I18N_KEY_VISION_CAMERA),
        t(composer_locale, I18N_KEY_VISION_SCREEN_SHARE),
        CHAT_VOICE_A11Y_SPEAK,
        CHAT_VOICE_CALL_A11Y_BTN,
        CHAT_DISPATCH_A11Y_TOGGLE,
    ];
    let (more_tray_hidden, ring_hidden): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| -> (bool, bool) {
            let mut tray_hidden: bool = false;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive()
                    && node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == CHAT_MORE_TRAY_A11Y)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    tray_hidden = node_is_hidden_by_display_none(tree, nid);
                    break;
                }
            }
            (
                tray_hidden,
                find_a11y_button_y_and_center(tree, CHAT_CONTEXT_RING_A11Y).is_none(),
            )
        },
        (false, false),
    );
    assert!(
        more_tray_hidden,
        "360px composer More tray must start collapsed"
    );
    assert!(
        ring_hidden,
        "context ring must stay hidden while More is collapsed"
    );
    let more_center: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_a11y_button_y_and_center(tree, CHAT_MORE_TOGGLE_A11Y)
                    .map(|value: (f32, f32, f32)| (value.1, value.2))
            },
            None,
        )
        .expect("360px composer More toggle must be visible");
    dispatch_click(&mut app, more_center.0, more_center.1);
    let _: usize = settle_motion_frames(&mut app, 30);
    for label in secondary_labels.iter() {
        let visible: bool = app.get_scene().with_read(
            |tree: &SceneTree| find_a11y_button_y_and_center(tree, label).is_some(),
            false,
        );
        assert!(
            visible,
            "secondary composer action {label} must appear after More"
        );
    }
    let ring_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| find_a11y_button_y_and_center(tree, CHAT_CONTEXT_RING_A11Y).is_some(),
        false,
    );
    assert!(
        ring_visible,
        "circular context ring gauge must mount after expanding More on a 360px phone"
    );
    let collapse_center: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_a11y_button_y_and_center(tree, CHAT_MORE_TOGGLE_A11Y)
                    .map(|value: (f32, f32, f32)| (value.1, value.2))
            },
            None,
        )
        .expect("360px composer More toggle must remain visible");
    dispatch_click(&mut app, collapse_center.0, collapse_center.1);
    let _: usize = settle_motion_frames(&mut app, 30);
    let more_tray_hidden_after: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive()
                    && node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == CHAT_MORE_TRAY_A11Y)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    return node_is_hidden_by_display_none(tree, nid);
                }
            }
            false
        },
        false,
    );
    assert!(
        more_tray_hidden_after,
        "360px composer More tray must collapse cleanly"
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
                        || a.get_label().as_str() == CHAT_MORE_TOGGLE_A11Y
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

fn find_button_center_by_text(tree: &SceneTree, exact_text: &str) -> Option<(f32, f32)> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if node_is_hidden_by_display_none(tree, nid) {
            continue;
        }
        let matched: bool = match node.get_kind() {
            NodeKind::Text(t) => t.trim() == exact_text,
            _ => false,
        };
        if matched && let Some(b) = tree.node_screen_bounds(nid) {
            return Some((
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            ));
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
            reset_reactive_runtime();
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
                create_agent_app_for_platform(spec).unwrap();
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
                            find_button_center_by_text(tree, "Expand");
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
            let (json_headers_count, has_pretty_in_key, has_pretty_out_key): (usize, bool, bool) =
                app.get_scene().with_read(
                    |tree: &SceneTree| -> (usize, bool, bool) {
                        let mut json_hdrs: usize = 0;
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
                                if s == "JSON" {
                                    json_hdrs = json_hdrs.saturating_add(1);
                                }
                                if s.contains("src/wave8_demo.rs") {
                                    has_in = true;
                                }
                                if s.contains("written_bytes") {
                                    has_out = true;
                                }
                            }
                        }
                        (json_hdrs, has_in, has_out)
                    },
                    (0, false, false),
                );
            assert!(
                json_headers_count >= 2,
                "expanded tool call Input & Output must both render via EuvCodeBlock JSON, found {json_headers_count}"
            );
            assert!(
                has_pretty_in_key && has_pretty_out_key,
                "expanded tool call EuvCodeBlock must display formatted JSON input and output"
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
    save_client_config_bundle(&cfg_path, &dark_bundle).unwrap();
    reset_reactive_runtime();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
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
    let overlays: [OverlayLayer; 3] = [
        OverlayLayer::SettingsModal,
        OverlayLayer::ModelsModal,
        OverlayLayer::VoiceCallOverlay,
    ];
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
