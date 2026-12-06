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
        let modal_stats: FrameStats = app.step_frame().unwrap();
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
            let drawer_stats: FrameStats = app.step_frame().unwrap();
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
            let fs_stats: FrameStats = app.step_frame().unwrap();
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
    let (mut app, mut state): (App, AgentClientState) =
        create_agent_app_for_platform(spec).unwrap();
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
    let settings_stats: FrameStats = app.step_frame().unwrap();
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
    let _: FrameStats = app.step_frame().unwrap();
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
            let _ = tree.update_focus(Some(composer_input));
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
    let has_bottom_nav: bool = mob_app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|n: &SceneNode| {
                n.get_alive()
                    && n.a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Navigation)
            })
        },
        false,
    );
    assert!(
        !has_bottom_nav,
        "Mobile must not render a bottom navigation bar"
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
    let _: FrameStats = mob_app.step_frame().unwrap();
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
