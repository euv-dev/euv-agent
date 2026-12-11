use super::*;

fn assert_mobile_navigation(app: &App) {
    let (navigation_count, nav_tabs): (usize, Vec<(String, f32)>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut nav_count: usize = 0;
            let mut tabs: Vec<(String, f32)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Navigation && a.get_label() == SHELL_MOBILE_NAV_A11Y
                }) {
                    nav_count = nav_count.saturating_add(1);
                    let mut stack: Vec<NodeId> = vec![nid];
                    while let Some(current) = stack.pop() {
                        let current_node: &SceneNode =
                            tree.get_node(current).expect("navigation node");
                        if let Some(a11y) = current_node.a11y_props_ref()
                            && a11y.get_role() == A11yRole::Tab
                            && let Some(bounds) = tree.node_screen_bounds(current)
                        {
                            tabs.push((a11y.get_label().to_string(), bounds.get_x()));
                        }
                        for child in tree.children_vec(current) {
                            stack.push(child);
                        }
                    }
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
    let expected_labels: [String; 5] = [
        SHELL_MOBILE_NAV_CHAT,
        SHELL_MOBILE_NAV_WORKSPACE,
        SHELL_MOBILE_NAV_TASKS,
        SHELL_MOBILE_NAV_TOOLS,
        SHELL_MOBILE_NAV_MORE,
    ]
    .map(|label: &str| label.to_string());
    assert_eq!(
        nav_labels.as_slice(),
        expected_labels.as_slice(),
        "Mobile bottom navigation must expose Chat Workspace Tasks Tools More in order"
    );
}

fn scene_contains_a11y_label(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == needle)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return true;
                    }
                }
            }
            false
        },
        false,
    )
}

fn assert_zero_anomalies(app: &mut App, label: &str) {
    let stats: FrameStats = settle_app_animations(app);
    assert_ne!(stats.get_frame_hash(), 0, "{label}: zero frame hash");
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "{label} UI anomaly errors: {:?}",
        report.get_findings()
    );
}

#[test]
fn plugins_center_core_lock_mobile_no_bottom_nav_and_ui_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("plugins-center");
    seed_sample_workspace(&ws);
    let viewports: [(PlatformKind, u32, u32, f32, SafeAreaInsets, bool); 2] = [
        (
            PlatformKind::MacOs,
            1280,
            820,
            2.0,
            SafeAreaInsets::default(),
            false,
        ),
        (
            PlatformKind::Ios,
            390,
            844,
            3.0,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            true,
        ),
    ];
    let core_ids: [&str; 5] = [
        PLUGIN_ID_CORE_CHAT,
        PLUGIN_ID_CORE_MODELS,
        PLUGIN_ID_CORE_PERMISSIONS,
        PLUGIN_ID_CORE_THEME,
        PLUGIN_ID_CORE_PLUGINS,
    ];
    for (platform, w, h, scale, safe_area, is_mobile) in viewports.into_iter() {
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
        assert_eq!(state.get_plugin_snapshots().get_untracked().len(), 17);
        for core_id in core_ids.into_iter() {
            assert!(state.is_plugin_enabled(core_id));
            assert_eq!(
                state.toggle_plugin(core_id, false),
                Err(PluginActionError::CorePluginLocked {
                    plugin_id: core_id.to_string(),
                })
            );
            assert_eq!(
                state.uninstall_plugin(core_id),
                Err(PluginActionError::CorePluginLocked {
                    plugin_id: core_id.to_string(),
                })
            );
            assert!(state.is_plugin_enabled(core_id));
        }
        state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
        assert_zero_anomalies(&mut app, &format!("Plugins Center Light {platform:?}"));
        if is_mobile {
            assert_mobile_navigation(&app);
        }
        for tab in [1_usize, 2_usize, 3_usize, 0_usize] {
            let _: bool = state.get_plugin_filter_tab().set(tab);
            assert_zero_anomalies(&mut app, &format!("Plugins tab {tab} {platform:?}"));
        }
        let _: bool = state.get_plugin_search_query().set("memory".to_string());
        assert_zero_anomalies(&mut app, &format!("Plugins search {platform:?}"));
        let _: bool = state.get_plugin_search_query().set(String::new());
        state.toggle_theme_mode();
        assert_zero_anomalies(&mut app, &format!("Plugins Center Dark {platform:?}"));
        if is_mobile {
            for vid in [
                VIEW_ID_CORE_CHAT,
                VIEW_ID_MEMORY,
                VIEW_ID_DEEPSEARCH,
                VIEW_ID_REPLAY,
            ] {
                state.select_plugin_view(vid);
                let _: FrameStats = app.step_frame().unwrap();
                assert_zero_anomalies(&mut app, &format!("Mobile view {vid} {platform:?}"));
                assert_mobile_navigation(&app);
            }
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn optional_plugin_toggle_hides_explorer_and_surfaces_enable_action_panel() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("optional-toggle");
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
    assert!(state.is_plugin_enabled(PLUGIN_ID_BUILTIN_EXPLORER));
    assert!(state.is_plugin_enabled(PLUGIN_ID_BUILTIN_MEMORY));
    assert_zero_anomalies(&mut app, "Initial desktop with explorer enabled");
    assert!(scene_contains_a11y_label(&app, SHELL_BTN_FILES));
    state
        .toggle_plugin(PLUGIN_ID_BUILTIN_EXPLORER, false)
        .unwrap();
    assert!(!state.is_plugin_enabled(PLUGIN_ID_BUILTIN_EXPLORER));
    assert_zero_anomalies(&mut app, "Desktop after disabling explorer");
    assert!(!scene_contains_a11y_label(&app, SHELL_BTN_FILES));
    state
        .toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, false)
        .unwrap();
    assert!(!state.is_plugin_enabled(PLUGIN_ID_BUILTIN_MEMORY));
    let before_blocks: usize = state.get_dynamic_blocks().get_untracked().len();
    state.submit_user_input("/memory");
    let after_blocks: Vec<DynamicUiBlock> = state.get_dynamic_blocks().get_untracked();
    assert!(after_blocks.len() > before_blocks);
    let has_enable_panel: bool = after_blocks.iter().any(|blk: &DynamicUiBlock| match blk {
        DynamicUiBlock::ActionPanel { title, actions, .. } => {
            title == MSG_PLUGIN_DISABLED_TITLE
                && actions.iter().any(|act: &DynamicActionItem| {
                    act.get_command().contains(PLUGIN_ID_BUILTIN_MEMORY)
                })
        }
        _ => false,
    });
    assert!(has_enable_panel);
    assert_zero_anomalies(&mut app, "Disabled plugin enable prompt");
    state
        .toggle_plugin(PLUGIN_ID_BUILTIN_EXPLORER, true)
        .unwrap();
    state.toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, true).unwrap();
    assert!(state.is_plugin_enabled(PLUGIN_ID_BUILTIN_EXPLORER));
    assert!(state.is_plugin_enabled(PLUGIN_ID_BUILTIN_MEMORY));
    assert_zero_anomalies(&mut app, "Desktop after re-enabling explorer and memory");
    assert!(scene_contains_a11y_label(&app, SHELL_BTN_FILES));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn dynamic_external_plugin_hot_import_execute_view_reload_and_uninstall_e2e() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("dyn-import-e2e");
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
    let manifest_json: &str = r#"{
        "schema_version": 1,
        "id": "e2e.custom-ext",
        "name": "E2E Custom Pulse",
        "version": "1.0.0",
        "description": "In-memory dynamic E2E plugin with custom command and sidebar view.",
        "category": "custom",
        "author": "E2E Suite",
        "icon": "sparkles",
        "default_enabled": true,
        "capabilities": ["slash_commands", "sidebar_view"],
        "views": [{
            "id": "e2e.custom-ext.view",
            "title": "Custom Pulse",
            "icon": "sparkles",
            "slot": "center_view",
            "order": 75,
            "show_in_sidebar": true,
            "default_blocks": [{
                "component": "callout",
                "title": "Custom View Mounted",
                "description": "Rendered natively via DynamicUiBlock without recompilation.",
                "tone": "primary"
            }]
        }],
        "commands": [{
            "trigger": "/e2e-echo",
            "usage": "/e2e-echo <text>",
            "description": "Echo text into a live metric card.",
            "response_template": "Echoed: {{args}}",
            "blocks": [{
                "component": "metric_grid",
                "title": "E2E Echo Card",
                "items": [{
                    "label": "Payload",
                    "value": "{{args}}",
                    "delta": "Live",
                    "tone": "success"
                }]
            }]
        }]
    }"#;
    let outcome: DynamicImportOutcome =
        state.import_plugin_from_json(manifest_json, false).unwrap();
    assert_eq!(outcome.get_manifest().get_id(), "e2e.custom-ext");
    assert!(state.is_plugin_enabled("e2e.custom-ext"));
    state.submit_user_input("/e2e-echo hello-microkernel");
    let outputs: BTreeMap<String, Vec<DynamicUiBlock>> =
        state.get_plugin_view_outputs().get_untracked();
    assert!(outputs.contains_key("e2e.custom-ext"));
    state.select_plugin_view("e2e.custom-ext.view");
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        "e2e.custom-ext.view"
    );
    assert_zero_anomalies(&mut app, "Dynamically imported external plugin view");
    let reloaded: PluginManifest = state.reload_plugin("e2e.custom-ext").unwrap();
    assert_eq!(reloaded.get_id(), "e2e.custom-ext");
    assert_zero_anomalies(&mut app, "External plugin view after hot reload");
    state.uninstall_plugin("e2e.custom-ext").unwrap();
    assert!(!state.is_plugin_enabled("e2e.custom-ext"));
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    assert_zero_anomalies(&mut app, "Fallback to chat after uninstall");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn rich_first_party_plugins_memory_deepsearch_and_replay_render_cleanly() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("rich-plugins-e2e");
    seed_sample_workspace(&ws);
    let mem_path: PathBuf = default_memory_store_path();
    let prev_mem_bytes: Option<Vec<u8>> = fs::read(&mem_path).ok();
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
    state.select_plugin_view(VIEW_ID_MEMORY);
    assert!(state.dispatch_plugin_command("/remember e2e-temp-memory-fact"));
    assert!(state.dispatch_plugin_command("/recall e2e-temp-memory-fact"));
    assert!(state.dispatch_plugin_command("/memory"));
    assert!(
        state
            .get_plugin_view_outputs()
            .get_untracked()
            .contains_key(PLUGIN_ID_BUILTIN_MEMORY)
    );
    assert_zero_anomalies(&mut app, "Rich Memory view");
    state.select_plugin_view(VIEW_ID_DEEPSEARCH);
    assert!(state.dispatch_plugin_command("/deepsearch greet"));
    assert!(
        state
            .get_plugin_view_outputs()
            .get_untracked()
            .contains_key(PLUGIN_ID_BUILTIN_DEEPSEARCH)
    );
    assert_zero_anomalies(&mut app, "Rich DeepSearch view");
    state.select_plugin_view(VIEW_ID_REPLAY);
    assert!(state.dispatch_plugin_command("/replay"));
    assert!(state.dispatch_plugin_command("/evals"));
    assert!(
        state
            .get_plugin_view_outputs()
            .get_untracked()
            .contains_key(PLUGIN_ID_BUILTIN_REPLAY)
    );
    assert_zero_anomalies(&mut app, "Rich Replay and Evals view");
    match prev_mem_bytes {
        Some(bytes) => {
            let _: Result<(), io::Error> = fs::write(&mem_path, bytes);
        }
        None => {
            let _: Result<(), io::Error> = fs::remove_file(&mem_path);
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn command_palette_and_deep_customization_studio_pass_e2e_and_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("palette-prefs-e2e");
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
    state.push_overlay(OverlayLayer::CommandPalette);
    assert_zero_anomalies(&mut app, "Command Palette empty query");
    let _: bool = state.get_command_palette_query().set("mem".to_string());
    assert_zero_anomalies(&mut app, "Command Palette fuzzy query mem");
    let _: bool = state.get_command_palette_query().set("theme".to_string());
    assert_zero_anomalies(&mut app, "Command Palette fuzzy query theme");
    state.close_overlay(OverlayLayer::CommandPalette);
    state.push_overlay(OverlayLayer::SettingsModal);
    assert_zero_anomalies(&mut app, "Settings Customization Studio default");
    let mut next_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let mut next_tel: TelemetryVisibility = next_prefs.get_telemetry();
    let _: &mut TelemetryVisibility = next_tel.set_show_elapsed_time(false);
    let _: &mut UserPreferences = next_prefs
        .set_design_scheme("linear".to_string())
        .set_theme_mode(THEME_MODE_DARK.to_string())
        .set_density(UiDensity::Compact)
        .set_corner_radius(CornerRadiusPreset::Rounded)
        .set_font_scale(FontScalePreset::Scale110)
        .set_reading_lane_width(ReadingLaneWidth::Wide)
        .set_sidebar_width_px(292.0)
        .set_custom_system_persona("Concise Rust architect".to_string())
        .set_telemetry(next_tel);
    state.update_preferences(next_prefs);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::Linear
    );
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let cfg_path: PathBuf = state.active_client_config_path();
    let (loaded_bundle, _): (ClientConfigBundle, SecretVaultStore) =
        load_client_config_bundle(&cfg_path);
    let loaded_back: UserPreferences = loaded_bundle.get_preferences().clone();
    assert_eq!(loaded_back.get_design_scheme(), "linear");
    assert!(loaded_back.is_dark_mode());
    assert_eq!(loaded_back.get_density(), UiDensity::Compact);
    assert_eq!(loaded_back.get_corner_radius(), CornerRadiusPreset::Rounded);
    assert_eq!(loaded_back.get_font_scale(), FontScalePreset::Scale110);
    assert_eq!(loaded_back.get_reading_lane_width(), ReadingLaneWidth::Wide);
    assert_eq!(loaded_back.get_sidebar_width_px(), 292.0);
    assert_eq!(
        loaded_back.get_custom_system_persona(),
        "Concise Rust architect"
    );
    assert!(!loaded_back.get_telemetry().get_show_elapsed_time());
    assert_zero_anomalies(&mut app, "Settings Studio Linear Dark Compact");
    state.close_overlay(OverlayLayer::SettingsModal);
    for _ in 0..25 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app.has_active_animations() {
            break;
        }
    }
    assert_zero_anomalies(&mut app, "Chat Welcome Stage Linear Dark Compact");
    state.reset_preferences();
    let reset_snap: UserPreferences = state.get_user_preferences().get_untracked();
    assert_eq!(reset_snap.get_design_scheme(), DEFAULT_DESIGN_SCHEME);
    assert!(!reset_snap.is_dark_mode());
    assert!(reset_snap.get_custom_system_persona().is_empty());
    assert_zero_anomalies(&mut app, "Chat Welcome Stage after reset");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
