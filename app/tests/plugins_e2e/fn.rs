use super::*;

fn assert_mobile_navigation(app: &App) {
    let navigation_count: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    node.get_alive()
                        && node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Navigation)
                })
                .count()
        },
        0,
    );
    assert_eq!(
        navigation_count, 0,
        "Mobile must not render a bottom navigation dock"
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
        assert_eq!(state.get_plugin_snapshots().get_untracked().len(), 18);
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
        state.set_ui_locale(AppLocale::ZhCn);
        assert_zero_anomalies(&mut app, &format!("Plugins Center Light ZhCn {platform:?}"));
        let explorer_layout: Option<(Rect, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut title_rect: Option<Rect> = None;
                let mut switch_rect: Option<Rect> = None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == "工作区浏览器"
                        && let Some(rect) = tree.node_screen_bounds(nid)
                    {
                        title_rect = Some(rect);
                    }
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_role() == A11yRole::Switch
                        && a11y.get_label().contains("工作区浏览器")
                        && let Some(rect) = tree.node_screen_bounds(nid)
                    {
                        switch_rect = Some(rect);
                    }
                }
                title_rect.zip(switch_rect)
            },
            None,
        );
        let (title_rect, switch_rect): (Rect, Rect) = explorer_layout
            .unwrap_or_else(|| panic!("Missing explorer plugin card title/switch in {platform:?}"));
        assert!(
            switch_rect.get_x() > title_rect.get_x(),
            "{platform:?}: plugin toggle switch wrapped below title instead of staying on the same row: title={title_rect:?} switch={switch_rect:?}"
        );
        assert!(
            (switch_rect.get_y() - title_rect.get_y()).abs() < 24.0,
            "{platform:?}: plugin toggle switch Y drifted onto another line: title={title_rect:?} switch={switch_rect:?}"
        );
        state.set_ui_locale(AppLocale::En);
        assert_zero_anomalies(&mut app, &format!("Plugins Center Light En {platform:?}"));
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
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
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
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
    let mem_path: PathBuf = MemoryPlugin::default_store_path();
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
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
        AgentConfigStore::load_bundle(&cfg_path);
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

fn p2e_node_visible(tree: &SceneTree, node_id: NodeId) -> bool {
    let mut current: Option<NodeId> = Some(node_id);
    while let Some(nid) = current {
        let Some(node) = tree.get_node(nid) else {
            return false;
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        current = node.parent_id();
    }
    true
}

fn p2e_is_descendant(tree: &SceneTree, node_id: NodeId, ancestor: NodeId) -> bool {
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

fn p2e_find_active_dialog(tree: &SceneTree) -> Option<NodeId> {
    let mut found: Option<NodeId> = None;
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if node
            .a11y_props_ref()
            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Dialog)
            && p2e_node_visible(tree, nid)
            && tree
                .node_screen_bounds(nid)
                .is_some_and(|b: Rect| b.get_width() > 0.0 && b.get_height() > 0.0)
        {
            found = Some(nid);
        }
    }
    found
}

fn p2e_find_visible_node(app: &App, label: &str, exact: bool) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let dialog_opt: Option<NodeId> = p2e_find_active_dialog(tree);
            let mut a11y_hits: Vec<(f32, f32, usize, NodeId)> = Vec::new();
            let mut text_fallback: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(dialog_id) = dialog_opt
                    && !p2e_is_descendant(tree, nid, dialog_id)
                {
                    continue;
                }
                if !p2e_node_visible(tree, nid) {
                    continue;
                }
                let Some(bounds) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    continue;
                }
                let a11y_matches: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    if exact {
                        a.get_label() == label
                    } else {
                        a.get_label().contains(label)
                    }
                });
                let is_group_wrapper: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Group
                        && tree.children_iter(nid).any(|cid: NodeId| {
                            tree.get_node(cid).is_some_and(|child: &SceneNode| {
                                child.a11y_props_ref().is_some_and(|ca: &A11yProps| {
                                    if exact {
                                        ca.get_label() == label
                                    } else {
                                        ca.get_label().contains(label)
                                    }
                                })
                            })
                        })
                });
                if a11y_matches && !is_group_wrapper {
                    a11y_hits.push((bounds.get_y(), bounds.get_x(), idx, nid));
                    continue;
                }
                if text_fallback.is_none()
                    && let NodeKind::Text(ref txt) = *node.get_kind()
                {
                    let matched: bool = if exact {
                        txt.trim() == label
                    } else {
                        txt.contains(label)
                    };
                    if matched {
                        text_fallback = Some(node.parent_id().unwrap_or(nid));
                    }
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
                .first()
                .map(|entry: &(f32, f32, usize, NodeId)| entry.3)
                .or(text_fallback)
        },
        None,
    )
}

fn p2e_scroll_into_view(app: &mut App, node_id: NodeId) {
    let vp_w: f32 = app.get_window_state().get_logical_width();
    let vp_h: f32 = app.get_window_state().get_logical_height();
    let sx: f32 = vp_w * 0.55;
    let sy: f32 = vp_h * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..10 {
        let bounds_opt: Option<Rect> = app
            .get_scene()
            .with_read(|tree: &SceneTree| tree.node_screen_bounds(node_id), None);
        let Some(bounds) = bounds_opt else {
            return;
        };
        let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
        if cy >= 80.0 && cy <= vp_h - 80.0 {
            return;
        }
        let delta_y: f32 = cy - sy;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(sx, sy)));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, delta_y)));
        let _: FrameStats = app.step_frame().unwrap();
    }
}

fn p2e_click_node(app: &mut App, node_id: NodeId, x_ratio: f32) {
    p2e_scroll_into_view(app, node_id);
    let bounds: Rect = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.node_screen_bounds(node_id), None)
        .expect("missing node bounds for click");
    let x: f32 = bounds.get_x() + bounds.get_width() * x_ratio;
    let y: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
}

fn p2e_click_exact(app: &mut App, label: &str) {
    let nid: NodeId = p2e_find_visible_node(app, label, true)
        .unwrap_or_else(|| panic!("missing visible control `{label}`"));
    p2e_click_node(app, nid, 0.5);
}

#[cfg(not(target_arch = "wasm32"))]
fn p2e_type_into_placeholder(app: &mut App, placeholder: &str, text: &str) {
    let nid: NodeId = p2e_find_visible_node(app, placeholder, true)
        .unwrap_or_else(|| panic!("missing visible input `{placeholder}`"));
    p2e_click_node(app, nid, 0.35);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
    let _: FrameStats = app.step_frame().unwrap();
}

fn p2e_scene_has_text_contains(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, node): (usize, &SceneNode)| {
                    if !node.get_alive() {
                        return false;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !p2e_node_visible(tree, nid) {
                        return false;
                    }
                    matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt.contains(needle))
                })
        },
        false,
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn p2e_wait_for<F>(app: &mut App, timeout_steps: usize, mut pred: F) -> bool
where
    F: FnMut(&App) -> bool,
{
    for _ in 0..timeout_steps {
        let _: FrameStats = app.step_frame().unwrap();
        if pred(app) {
            return true;
        }
        sleep(Duration::from_millis(25));
    }
    let _: FrameStats = app.step_frame().unwrap();
    pred(app)
}

#[cfg(not(target_arch = "wasm32"))]
fn p2e_write_skill_file(root: &Path, name: &str, body: &str) {
    let skill_dir: PathBuf = root.join(".agents").join("skills").join(name);
    fs::create_dir_all(&skill_dir).unwrap();
    let content: String = format!("---\nname: {name}\ndescription: Desc {name}\n---\n\n{body}\n");
    fs::write(skill_dir.join("SKILL.md"), content).unwrap();
}

#[test]
fn round10_plugins_studio_samples_notices_and_theme_pack_chip_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("p2e-r10-studio-home");
    let ws: PathBuf = make_app_temp_dir("p2e-r10-studio-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        2600,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    let theme_manifest: &str = r##"{
        "schema_version": 1,
        "id": "e2e.cov-theme-pack",
        "name": "Cov Theme Pack",
        "version": "1.0.0",
        "description": "Plugin contributing a theme pack chip.",
        "category": "custom",
        "author": "Cov Suite",
        "icon": "sparkles",
        "default_enabled": true,
        "capabilities": ["theme_pack"],
        "theme_pack": {
            "id": "tp-cov",
            "label": "Cov Theme",
            "base_scheme": "linear",
            "prefer_dark": true,
            "accent_hex": "#3b82f6",
            "radius_scale": 1.0
        }
    }"##;
    let _: DynamicImportOutcome = state.import_plugin_from_json(theme_manifest, true).unwrap();
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_PLUGINS_CHIP_THEME_PACK)
    ));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_SAMPLE_CMD));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_SAMPLE_CLI));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_SAMPLE_SKILL));
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_PLUGINS_STUDIO)
    ));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_IMPORT_FOLDER));
    assert_eq!(
        state.get_plugin_status_notice().get_untracked(),
        t(loc, I18N_KEY_PLUGINS_ERR_EMPTY_PATH)
    );
    let missing_dir: String = ws.join("no-such-plugin-dir").to_string_lossy().to_string();
    let _: bool = state.get_plugin_import_path_input().set(missing_dir);
    let _: FrameStats = app.step_frame().unwrap();
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_IMPORT_FOLDER));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_CLEAR));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_IMPORT_JSON));
    assert_eq!(
        state.get_plugin_status_notice().get_untracked(),
        t(loc, I18N_KEY_PLUGINS_ERR_EMPTY_JSON)
    );
    let _: bool = state
        .get_plugin_import_json_input()
        .set("{invalid-json".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_IMPORT_JSON));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PLUGINS_BTN_CLEAR));
    assert!(
        state
            .get_plugin_import_json_input()
            .get_untracked()
            .is_empty()
    );
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    let mut mega: ModelProviderProfile = ModelProviderProfile::new(
        "cov-mega".to_string(),
        "Cov Mega".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "sk-cov-mega".to_string(),
        "mega-1m".to_string(),
    );
    let _: &mut ModelProviderProfile = mega.set_context_window(1_048_576);
    let mut tiny: ModelProviderProfile = ModelProviderProfile::new(
        "cov-tiny".to_string(),
        "Cov Tiny".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "sk-cov-tiny".to_string(),
        "tiny-512".to_string(),
    );
    let _: &mut ModelProviderProfile = tiny.set_context_window(512);
    store.upsert_profile(mega, true).unwrap();
    store.upsert_profile(tiny, false).unwrap();
    let _: bool = state.get_model_store().set(store);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SETTINGS_TAB_MODELS));
    let _: FrameStats = settle_app_animations(&mut app);
    let expected_m: String = t_replace(loc, I18N_KEY_MODELS_CTX_M, &[(I18N_PH_VAL, "1.0")]);
    let expected_n: String = t_replace(loc, I18N_KEY_MODELS_CTX_N, &[(I18N_PH_VAL, "512")]);
    assert!(p2e_scene_has_text_contains(&app, &expected_m));
    assert!(p2e_scene_has_text_contains(&app, &expected_n));
    state.close_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::CommandPalette);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state
        .get_command_palette_query()
        .set("zzzz-nomatch-cov".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_PALETTE_EMPTY)
    ));
    state.close_overlay(OverlayLayer::CommandPalette);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_skills_manager_and_progressive_states_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let server_stop: Arc<AtomicBool> = Arc::clone(&stop_flag);
    let req_count: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let server_reqs: Arc<AtomicU64> = Arc::clone(&req_count);
    let server: JoinHandle<()> = spawn(move || {
        let body: &str = "---\nname: remote-demo\ndescription: Demo remote skill\n---\n\n# Remote Demo\n\nBody.\n";
        let resp: String = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/markdown; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        while !server_stop.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: Result<(), io::Error> =
                        stream.set_read_timeout(Some(Duration::from_millis(500)));
                    let mut req_buf: [u8; 2048] = [0u8; 2048];
                    let _: usize = stream.read(&mut req_buf).unwrap_or(0);
                    let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                    let _: u64 = server_reqs.fetch_add(1, Ordering::Release);
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    let home: PathBuf = make_app_temp_dir("p2e-r10-skills-home");
    let ws: PathBuf = make_app_temp_dir("p2e-r10-skills-ws");
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        2600,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_SKILLS_MGR_EMPTY_TITLE)
    ));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_A11Y_TOGGLE_SCOPE));
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_SKILLS_SCOPE_BTN_GLOBAL)
    ));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_A11Y_TOGGLE_SCOPE));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_BTN_FETCH));
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_SKILLS_ERR_EMPTY_URL)
    ));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_TAB_MCP));
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_SKILLS_MCP_EMPTY_TITLE)
    ));
    let mut prog_mcp: ProgressiveContextState = state.get_progressive_state().get_untracked();
    let mut disabled_srv: DiscoveredMcpServer = DiscoveredMcpServer::new(
        "cov-global-mcp".to_string(),
        RuleScope::GlobalUser,
        "stdio".to_string(),
        "npx demo-mcp".to_string(),
        ws.join("mcp.json").to_string_lossy().to_string(),
    );
    let _: &mut DiscoveredMcpServer = disabled_srv.set_disabled(true);
    let mut srvs: Vec<DiscoveredMcpServer> = prog_mcp.get_mcp_servers().clone();
    srvs.push(disabled_srv);
    let _: &mut ProgressiveContextState = prog_mcp.set_mcp_servers(srvs);
    let _: bool = state.get_progressive_state().set(prog_mcp);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_SKILLS_BADGE_DISABLED)
    ));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_TAB_SKILLS));
    let _: FrameStats = settle_app_animations(&mut app);
    for dup_name in ["dup-a", "dup-b", "dup-c"] {
        p2e_write_skill_file(&ws, dup_name, "Workspace version");
        p2e_write_skill_file(&home, dup_name, "Global version");
    }
    p2e_write_skill_file(&ws, "multi-cov", "Multi file skill");
    let multi_dir: PathBuf = ws.join(".agents").join("skills").join("multi-cov");
    fs::write(multi_dir.join("a.md"), "A").unwrap();
    fs::write(multi_dir.join("b.md"), "B").unwrap();
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_A11Y_REFRESH));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_PROGRESSIVE_A11Y_RESCAN));
    let _: FrameStats = settle_app_animations(&mut app);
    let keep_ws_a: String = format!("{} dup-a", t(loc, I18N_KEY_SKILLS_KEEP_WORKSPACE));
    let keep_gl_b: String = format!("{} dup-b", t(loc, I18N_KEY_SKILLS_KEEP_GLOBAL));
    let rename_gl_c: String = format!("{} dup-c", t(loc, I18N_KEY_SKILLS_RENAME_GLOBAL));
    p2e_click_exact(&mut app, &keep_ws_a);
    p2e_click_exact(&mut app, &keep_gl_b);
    p2e_click_exact(&mut app, &rename_gl_c);
    let mut prog_skills: ProgressiveContextState = state.get_progressive_state().get_untracked();
    let has_multi_files: bool = prog_skills
        .get_discovered()
        .iter()
        .any(|m: &SkillMetadata| m.get_name() == "multi-cov" && m.get_resource_paths().len() >= 2);
    if !has_multi_files {
        let mut discovered: Vec<SkillMetadata> = prog_skills
            .get_discovered()
            .iter()
            .filter(|m: &&SkillMetadata| m.get_name() != "multi-cov")
            .cloned()
            .collect();
        let mut meta: SkillMetadata = SkillMetadata::new(
            "multi-cov".to_string(),
            "multi-cov".to_string(),
            "Multi file skill".to_string(),
            AgentRuleVendor::AgentSkills,
            RuleScope::WorkspaceRoot,
            multi_dir.join("SKILL.md").to_string_lossy().to_string(),
        );
        let _: &mut SkillMetadata = meta
            .set_root_dir(multi_dir.to_string_lossy().to_string())
            .set_resource_paths(vec!["a.md".to_string(), "b.md".to_string()]);
        discovered.push(meta);
        let _: &mut ProgressiveContextState = prog_skills.set_discovered(discovered);
        let _: bool = state.get_progressive_state().set(prog_skills);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let expand_multi_a11y: String = t_replace(
        loc,
        I18N_KEY_PROGRESSIVE_A11Y_EXPAND,
        &[(I18N_PH_NAME, "multi-cov")],
    );
    p2e_click_exact(&mut app, &expand_multi_a11y);
    assert!(p2e_scene_has_text_contains(
        &app,
        t(loc, I18N_KEY_PROGRESSIVE_FILES_HEADER)
    ));
    let skill_url: String = format!("http://{addr}/remote-demo/SKILL.md");
    let url_placeholder: &str = t(loc, I18N_KEY_SKILLS_URL_PLACEHOLDER);
    let fetch_lbl: &str = t(loc, I18N_KEY_SKILLS_BTN_FETCH);
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_TAB_MCP));
    p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_TAB_SKILLS));
    let _: FrameStats = settle_app_animations(&mut app);
    p2e_type_into_placeholder(&mut app, url_placeholder, &skill_url);
    p2e_click_exact(&mut app, fetch_lbl);
    let refetch_a11y: String = format!("{} remote-demo", t(loc, I18N_KEY_SKILLS_A11Y_REFETCH));
    let installed_ok: bool = p2e_wait_for(&mut app, 120, |cur: &App| {
        scene_contains_a11y_label(cur, &refetch_a11y)
    });
    assert!(
        installed_ok,
        "remote-demo failed to install via loopback (reqs={}, file={}, empty_err={})",
        req_count.load(Ordering::Acquire),
        ws.join(".agents")
            .join("skills")
            .join("remote-demo")
            .join("SKILL.md")
            .is_file(),
        p2e_scene_has_text_contains(&app, t(loc, I18N_KEY_SKILLS_ERR_EMPTY_URL))
    );
    p2e_click_exact(&mut app, &refetch_a11y);
    let refetched_msg: String = t_replace(
        loc,
        I18N_KEY_SKILLS_MSG_REFETCHED,
        &[
            (I18N_PH_NAME, "remote-demo"),
            (
                I18N_PH_SCOPE,
                I18nLabels::skill_install_scope(loc, SkillInstallScope::WorkspaceDotAgents),
            ),
        ],
    );
    let fetching_lbl: &str = t(loc, I18N_KEY_SKILLS_BTN_FETCHING);
    let refetched_ok: bool = p2e_wait_for(&mut app, 120, |cur: &App| {
        p2e_scene_has_text_contains(cur, &refetched_msg)
            || (req_count.load(Ordering::Acquire) >= 2
                && p2e_find_visible_node(cur, fetching_lbl, true).is_none()
                && p2e_find_visible_node(cur, fetch_lbl, true).is_some())
    });
    assert!(
        refetched_ok,
        "remote-demo refetch did not settle (reqs={})",
        req_count.load(Ordering::Acquire)
    );
    let keep_existing_a11y: &str = t(loc, I18N_KEY_SKILLS_A11Y_KEEP_EXISTING);
    let autorename_a11y: &str = t(loc, I18N_KEY_SKILLS_A11Y_AUTORENAME);
    let overwrite_a11y: &str = t(loc, I18N_KEY_SKILLS_A11Y_OVERWRITE);
    for resolution_a11y in [keep_existing_a11y, autorename_a11y, overwrite_a11y] {
        p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_TAB_MCP));
        p2e_click_exact(&mut app, t(loc, I18N_KEY_SKILLS_TAB_SKILLS));
        let _: FrameStats = settle_app_animations(&mut app);
        p2e_type_into_placeholder(&mut app, url_placeholder, &skill_url);
        p2e_click_exact(&mut app, fetch_lbl);
        let conflict_ok: bool = p2e_wait_for(&mut app, 120, |cur: &App| {
            scene_contains_a11y_label(cur, resolution_a11y)
        });
        assert!(conflict_ok, "missing conflict action `{resolution_a11y}`");
        p2e_click_exact(&mut app, resolution_a11y);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    stop_flag.store(true, Ordering::Release);
    server.join().unwrap();
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
