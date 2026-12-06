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
