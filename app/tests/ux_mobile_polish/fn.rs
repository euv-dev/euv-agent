use super::*;

fn find_visible_node_by_a11y(app: &App, label: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let mut cur: Option<NodeId> = Some(nid);
                let mut hidden: bool = false;
                while let Some(cid) = cur {
                    let Some(cn) = tree.get_node(cid) else {
                        hidden = true;
                        break;
                    };
                    if cn.style_ref().get_layout().get_display() == Display::None {
                        hidden = true;
                        break;
                    }
                    cur = cn.parent_id();
                }
                if hidden {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_label() == label
                    && let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 0.5
                    && rect.get_height() > 0.5
                {
                    return Some((nid, rect));
                }
            }
            None
        },
        None,
    )
}

fn collect_visible_scroll_nodes(app: &App) -> Vec<(NodeId, Rect, Size, Point)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<(NodeId, Rect, Size, Point)> {
            let mut out: Vec<(NodeId, Rect, Size, Point)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node.style_ref().get_layout().get_overflow() != Overflow::Scroll {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let mut cur: Option<NodeId> = Some(nid);
                let mut hidden: bool = false;
                while let Some(cid) = cur {
                    let Some(cn) = tree.get_node(cid) else {
                        hidden = true;
                        break;
                    };
                    if cn.style_ref().get_layout().get_display() == Display::None {
                        hidden = true;
                        break;
                    }
                    cur = cn.parent_id();
                }
                if hidden {
                    continue;
                }
                if let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 10.0
                    && bounds.get_height() > 10.0
                {
                    let lb: LayoutBox = node.get_layout_box();
                    out.push((nid, bounds, lb.get_content_size(), lb.get_scroll_offset()));
                }
            }
            out
        },
        Vec::new(),
    )
}

fn find_scroll_node_inside_dialog(
    app: &App,
    dialog_label: &str,
) -> Vec<(NodeId, Rect, Size, Point)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<(NodeId, Rect, Size, Point)> {
            let mut dialog_root: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_label() == dialog_label
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let mut cur: Option<NodeId> = Some(nid);
                    let mut hidden: bool = false;
                    while let Some(cid) = cur {
                        let Some(cn) = tree.get_node(cid) else {
                            hidden = true;
                            break;
                        };
                        if cn.style_ref().get_layout().get_display() == Display::None {
                            hidden = true;
                            break;
                        }
                        cur = cn.parent_id();
                    }
                    if !hidden {
                        dialog_root = Some(nid);
                        break;
                    }
                }
            }
            let Some(root_id) = dialog_root else {
                return Vec::new();
            };
            let mut out: Vec<(NodeId, Rect, Size, Point)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if node.style_ref().get_layout().get_display() == Display::None {
                    continue;
                }
                if node.style_ref().get_layout().get_overflow() == Overflow::Scroll
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 10.0
                    && bounds.get_height() > 10.0
                {
                    let lb: LayoutBox = node.get_layout_box();
                    out.push((nid, bounds, lb.get_content_size(), lb.get_scroll_offset()));
                }
                for child in tree.children_iter(nid) {
                    stack.push(child);
                }
            }
            out
        },
        Vec::new(),
    )
}

fn dispatch_wheel_scroll_down(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 240.0)));
    let _: FrameStats = app.step_frame().unwrap();
}

fn dispatch_touch_scroll_down(app: &mut App, x: f32, start_y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, x, start_y),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for step in 1..=8 {
        let cur_y: f32 = start_y - (step as f32) * 18.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(1, x, cur_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, x, start_y - 144.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
}

#[test]
fn mobile_buttons_remain_compact_and_well_proportioned() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("mobile-btn-sizes");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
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
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, hist_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, SHELL_BTN_HISTORY).expect("history topbar button");
    let (_, new_chat_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, SHELL_BTN_NEW_CHAT).expect("new chat topbar button");
    let (_, more_rect): (NodeId, Rect) = find_visible_node_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
        .expect("more actions topbar button");
    assert!(
        hist_rect.get_width() <= 34.5 && hist_rect.get_height() <= 34.5,
        "mobile topbar history button too large: {}x{}",
        hist_rect.get_width(),
        hist_rect.get_height()
    );
    assert!(
        new_chat_rect.get_width() <= 34.5 && new_chat_rect.get_height() <= 34.5,
        "mobile topbar new-chat button too large: {}x{}",
        new_chat_rect.get_width(),
        new_chat_rect.get_height()
    );
    assert!(
        more_rect.get_width() <= 34.5 && more_rect.get_height() <= 34.5,
        "mobile topbar overflow button too large: {}x{}",
        more_rect.get_width(),
        more_rect.get_height()
    );
    let (_, mic_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, CHAT_VOICE_A11Y_MIC).expect("composer mic button");
    assert!(
        mic_rect.get_width() <= 34.5 && mic_rect.get_height() <= 34.5,
        "mobile composer mic button too large: {}x{}",
        mic_rect.get_width(),
        mic_rect.get_height()
    );
    let (_, call_rect): (NodeId, Rect) = find_visible_node_by_a11y(&app, CHAT_VOICE_CALL_A11Y_BTN)
        .expect("composer voice call button");
    assert!(
        call_rect.get_width() <= 34.5 && call_rect.get_height() <= 34.5,
        "mobile composer voice call button too large: {}x{}",
        call_rect.get_width(),
        call_rect.get_height()
    );
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, close_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, EXP_BTN_CLOSE_MODAL).expect("settings modal close button");
    assert!(
        close_rect.get_width() <= 34.5 && close_rect.get_height() <= 34.5,
        "mobile modal close button too large: {}x{}",
        close_rect.get_width(),
        close_rect.get_height()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chrome_scroll_auto_hide_and_reveal_animate_smoothly() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chrome-anim");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        780,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    for idx in 0..14 {
        state.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            format!("Chrome animation message {idx} verifying smooth slide-fade transitions."),
            Vec::new(),
        );
    }
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!app.has_active_animations());
    state.handle_chat_scroll(0.0, 0.0, false, false);
    state.handle_chat_scroll(96.0, 96.0, false, false);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(state.get_chrome_hidden().get_untracked());
    assert!(
        app.has_active_animations(),
        "hiding scroll chrome must start smooth slide/fade transitions instead of snapping immediately"
    );
    let _: FrameStats = app.step_game_frame(0.08).unwrap();
    assert!(
        find_visible_node_by_a11y(&app, SHELL_BTN_HISTORY).is_some(),
        "header must remain displayed mid-transition while sliding out"
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        find_visible_node_by_a11y(&app, SHELL_BTN_HISTORY).is_none(),
        "header must become Display::None after hide transition settles"
    );
    assert!(
        find_visible_node_by_a11y(&app, "AI chat message composer").is_none(),
        "composer must become Display::None after hide transition settles"
    );
    state.handle_chat_scroll(32.0, -48.0, false, false);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(!state.get_chrome_hidden().get_untracked());
    assert!(
        app.has_active_animations(),
        "revealing scroll chrome must start smooth slide/fade transitions instead of snapping immediately"
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(find_visible_node_by_a11y(&app, SHELL_BTN_HISTORY).is_some());
    assert!(find_visible_node_by_a11y(&app, "AI chat message composer").is_some());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_composer_bottom_spacing_does_not_double_count_safe_area() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    for (label, platform, safe_bottom) in [
        ("ios-34", PlatformKind::Ios, 34.0_f32),
        ("android-48", PlatformKind::Android, 48.0_f32),
        ("desktop-0", PlatformKind::MacOs, 0.0_f32),
    ] {
        let ws: PathBuf = make_app_temp_dir(&format!("composer-bottom-{label}"));
        seed_sample_workspace(&ws);
        let home: PathBuf = ws.join("isolated-home");
        fs::create_dir_all(&home).unwrap();
        let is_mob: bool = matches!(platform, PlatformKind::Ios | PlatformKind::Android);
        let vp_w: u32 = if is_mob { 390 } else { 1280 };
        let vp_h: u32 = 844;
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            vp_w,
            vp_h,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let top_safe: f32 = if is_mob { 47.0 } else { 0.0 };
        let _: &mut AgentBootSpec =
            spec.set_safe_area(SafeAreaInsets::new(top_safe, 0.0, safe_bottom, 0.0));
        let (mut app, _state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
        let _: FrameStats = settle_app_animations(&mut app);
        let (_, comp_rect): (NodeId, Rect) =
            find_visible_node_by_a11y(&app, "AI chat message composer")
                .expect("composer must be visible");
        let safe_floor_y: f32 = (vp_h as f32) - safe_bottom;
        let gap_above_safe: f32 = safe_floor_y - comp_rect.bottom();
        assert!(
            (-1.0..=14.0).contains(&gap_above_safe),
            "{label}: composer bottom {} sits too far above safe floor {} (gap={gap_above_safe:.1}px)",
            comp_rect.bottom(),
            safe_floor_y
        );
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
}

#[test]
fn all_pages_and_modals_scroll_when_content_overflows_viewport() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("all-pages-scroll");
    seed_sample_workspace(&ws);
    for idx in 0..24 {
        fs::write(
            ws.join(format!("module_{idx:02}.rs")),
            format!("pub fn fn_{idx}() -> usize {{ {idx} }}\n"),
        )
        .unwrap();
    }
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        520,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_safe_area(SafeAreaInsets::new(24.0, 0.0, 20.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let mut extra_threads: Vec<AgentConversationThread> = Vec::new();
    for idx in 0..16 {
        extra_threads.push(AgentConversationThread::new(
            format!("thread-scroll-{idx}"),
            format!("Scroll Audit Thread {idx}"),
            "2026-12-14T00:00:00Z".to_string(),
            vec![ChatMessageData::new(
                format!("msg-scroll-{idx}"),
                ChatRole::User,
                CHAT_AUTHOR_USER.to_string(),
                format!("Sample conversation message {idx} for scroll verification."),
                "00:00".to_string(),
            )],
            Vec::new(),
        ));
    }
    let _: bool = state.get_threads().set(extra_threads);
    let mut extra_logs: Vec<LogEntry> = Vec::new();
    for idx in 0..40 {
        extra_logs.push(LogEntry::new(
            idx as u64,
            "12:00:00".to_string(),
            LogLevel::Info,
            "test".to_string(),
            format!("Scroll audit log line {idx} ensuring overflow"),
        ));
    }
    let _: bool = state.get_log_entries().set(extra_logs);
    let mut extra_scheds: Vec<ScheduledAgentTask> = Vec::new();
    for idx in 0..12 {
        extra_scheds.push(ScheduledAgentTask::new(
            format!("sched-{idx}"),
            format!("Scheduled Audit Task {idx}"),
            "/status".to_string(),
            300,
            true,
        ));
    }
    let _: bool = state.get_scheduled_tasks().set(extra_scheds);
    let mut plugin_outputs: BTreeMap<String, Vec<DynamicUiBlock>> =
        state.get_plugin_view_outputs().get_untracked();
    let mut search_blocks: Vec<DynamicUiBlock> = Vec::new();
    for idx in 0..12 {
        search_blocks.push(DynamicUiBlock::Callout {
            title: format!("DeepSearch Match {idx}"),
            description: format!("Detailed match content for scroll check {idx}."),
            tone: DynamicTone::Neutral,
        });
    }
    let _: Option<Vec<DynamicUiBlock>> =
        plugin_outputs.insert(PLUGIN_ID_BUILTIN_DEEPSEARCH.to_string(), search_blocks);
    let _: bool = state.get_plugin_view_outputs().set(plugin_outputs);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let export_title: &str = t(loc, I18N_KEY_EXPORT_MODAL_TITLE);
    let attach_title: &str = t(loc, I18N_KEY_ATTACH_MODAL_TITLE);
    let files_drawer_title: &str = t(loc, I18N_KEY_EXPLORER_A11Y_MOBILE_FILES);
    let mut broken_views: Vec<String> = Vec::new();
    for (layer, dialog_label) in [
        (OverlayLayer::SettingsModal, SHELL_MODAL_SETTINGS_TITLE),
        (OverlayLayer::CommandPalette, PAL_MODAL_TITLE),
        (OverlayLayer::ExportModal, export_title),
        (OverlayLayer::AttachModal, attach_title),
        (
            OverlayLayer::TabletHistoryDrawer,
            SHELL_DRAWER_HISTORY_TITLE,
        ),
        (OverlayLayer::MobileFilesDrawer, files_drawer_title),
    ] {
        state.push_overlay(layer);
        let _: FrameStats = settle_app_animations(&mut app);
        let scrolls: Vec<(NodeId, Rect, Size, Point)> =
            find_scroll_node_inside_dialog(&app, dialog_label);
        let mut wheel_ok: bool = false;
        let mut touch_ok: bool = false;
        let mut diag: Vec<String> = Vec::new();
        for (nid, bounds, csize, _) in scrolls.iter() {
            let max_y: f32 = (csize.get_height() - bounds.get_height()).max(0.0);
            diag.push(format!(
                "bounds=({:.0},{:.0},{:.1}x{:.1}),content_h={:.1},max_y={:.1}",
                bounds.get_x(),
                bounds.get_y(),
                bounds.get_width(),
                bounds.get_height(),
                csize.get_height(),
                max_y
            ));
            if max_y > 1.0 {
                let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
                let cy: f32 = bounds.get_y() + bounds.get_height() * 0.65;
                dispatch_wheel_scroll_down(&mut app, cx, cy);
                let after_wheel: f32 = app.get_scene().with_read(
                    |tree: &SceneTree| -> f32 {
                        tree.get_node(*nid)
                            .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                            .unwrap_or(0.0)
                    },
                    0.0,
                );
                if after_wheel > 0.5 {
                    wheel_ok = true;
                }
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(*nid, Point::new(0.0, 0.0));
                    },
                    (),
                );
                let _: FrameStats = app.step_frame().unwrap();
                dispatch_touch_scroll_down(&mut app, cx, cy);
                let after_touch: f32 = app.get_scene().with_read(
                    |tree: &SceneTree| -> f32 {
                        tree.get_node(*nid)
                            .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                            .unwrap_or(0.0)
                    },
                    0.0,
                );
                if after_touch > 0.5 {
                    touch_ok = true;
                }
            }
        }
        if !wheel_ok || !touch_ok {
            broken_views.push(format!(
                "Modal({layer:?}, wheel={wheel_ok}, touch={touch_ok}): [{}]",
                diag.join("; ")
            ));
        }
        state.close_overlay(layer);
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let views_to_check: [&str; 10] = [
        VIEW_ID_ANALYTICS,
        VIEW_ID_CORE_PLUGINS,
        VIEW_ID_BUILTIN_SCHEDULES,
        VIEW_ID_BUILTIN_SWARM,
        VIEW_ID_BUILTIN_SKILLS,
        VIEW_ID_BUILTIN_TERMINAL,
        VIEW_ID_VOICE,
        VIEW_ID_DEEPSEARCH,
        VIEW_ID_MEMORY,
        VIEW_ID_REPLAY,
    ];
    for vid in views_to_check.iter() {
        state.select_plugin_view(vid);
        let _: FrameStats = settle_app_animations(&mut app);
        let scrolls: Vec<(NodeId, Rect, Size, Point)> = collect_visible_scroll_nodes(&app);
        let mut wheel_ok: bool = false;
        let mut touch_ok: bool = false;
        let mut diag: Vec<String> = Vec::new();
        for (nid, bounds, csize, _) in scrolls.iter() {
            let max_y: f32 = (csize.get_height() - bounds.get_height()).max(0.0);
            diag.push(format!(
                "bounds=({:.0},{:.0},{:.1}x{:.1}),content_h={:.1},max_y={:.1}",
                bounds.get_x(),
                bounds.get_y(),
                bounds.get_width(),
                bounds.get_height(),
                csize.get_height(),
                max_y
            ));
            if max_y > 1.0 {
                let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
                let cy: f32 = bounds.get_y() + bounds.get_height() * 0.65;
                dispatch_wheel_scroll_down(&mut app, cx, cy);
                let after_wheel: f32 = app.get_scene().with_read(
                    |tree: &SceneTree| -> f32 {
                        tree.get_node(*nid)
                            .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                            .unwrap_or(0.0)
                    },
                    0.0,
                );
                if after_wheel > 0.5 {
                    wheel_ok = true;
                }
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(*nid, Point::new(0.0, 0.0));
                    },
                    (),
                );
                let _: FrameStats = app.step_frame().unwrap();
                dispatch_touch_scroll_down(&mut app, cx, cy);
                let after_touch: f32 = app.get_scene().with_read(
                    |tree: &SceneTree| -> f32 {
                        tree.get_node(*nid)
                            .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                            .unwrap_or(0.0)
                    },
                    0.0,
                );
                if after_touch > 0.5 {
                    touch_ok = true;
                }
            }
        }
        if !wheel_ok || !touch_ok {
            broken_views.push(format!(
                "View({vid}, wheel={wheel_ok}, touch={touch_ok}): [{}]",
                diag.join("; ")
            ));
        }
    }
    assert!(
        broken_views.is_empty(),
        "Views/modals failed to scroll when overflowing compact viewport: {broken_views:#?}"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn existing_voice_models_are_reused_without_redownload_on_reinstall() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let models_dir: PathBuf = make_app_temp_dir("voice-reuse-models");
    let spec: BuiltInVoiceModelSpec = VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_PIPER_EN)
        .expect("piper-en spec must exist")
        .clone();
    let mut offline_spec: BuiltInVoiceModelSpec = spec.clone();
    let _: &mut BuiltInVoiceModelSpec =
        offline_spec.set_download_url("http://127.0.0.1:1/must-not-download.tar.bz2".to_string());
    let model_subdir: PathBuf = models_dir.join(offline_spec.get_id().as_str());
    fs::create_dir_all(&model_subdir).unwrap();
    let weight_file: PathBuf = model_subdir.join(offline_spec.get_filename().as_str());
    fs::write(&weight_file, b"pre-existing-onnx-model-bytes").unwrap();
    let mut progress_stages: Vec<String> = Vec::new();
    let reused: PathBuf = VoiceEngineHandle::download_spec_with_progress(
        &offline_spec,
        &models_dir,
        &mut |_: u64, _: Option<u64>, stage: &str| {
            progress_stages.push(stage.to_string());
        },
    )
    .expect("existing downloaded voice model must be reused without network fetch");
    assert_eq!(reused, weight_file);
    assert_eq!(
        fs::read(&weight_file).unwrap(),
        b"pre-existing-onnx-model-bytes"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&models_dir);
    let reuse_home: PathBuf = make_app_temp_dir("voice-call-reuse-home");
    let reuse_ws: PathBuf = make_app_temp_dir("voice-call-reuse-ws");
    seed_sample_workspace(&reuse_ws);
    let stt_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO)
            .expect("cohere nano spec must exist")
            .clone();
    let tts_spec: BuiltInVoiceModelSpec =
        VoiceEngineHandle::find_model_spec(VOICE_MODEL_ID_PIPER_ZH)
            .expect("piper-zh spec must exist")
            .clone();
    let voice_root: PathBuf = reuse_home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(VOICE_MODELS_PARENT_DIR)
        .join(VOICE_MODELS_SUBDIR_NAME);
    for mspec in [&stt_spec, &tts_spec].into_iter() {
        let dir: PathBuf = voice_root.join(mspec.get_id().as_str());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(mspec.get_filename().as_str()), b"cached-weight").unwrap();
    }
    ReactiveRuntime::reset();
    let reuse_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        reuse_ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_reuse_app, reuse_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(reuse_spec, Some(reuse_home.clone()))
            .unwrap();
    let mut vcfg: VoiceConfig = reuse_state.get_voice_config().get_untracked();
    let _: &mut VoiceConfig = vcfg
        .set_active_stt_model_id(VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string())
        .set_active_tts_model_id(VOICE_MODEL_ID_PIPER_ZH.to_string());
    reuse_state.update_voice_config(vcfg);
    reuse_state.download_default_voice_call_models();
    assert!(
        reuse_state
            .get_voice_downloading_model_id()
            .get_untracked()
            .is_none(),
        "already installed STT/TTS models must not trigger background re-downloads"
    );
    assert_eq!(
        reuse_state.get_voice_notice().get_untracked(),
        t(AppLocale::En, I18N_KEY_STATE_MSG_VOICE_CALL_REUSED)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&reuse_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&reuse_home);
}

#[test]
fn mobile_web_top_header_sits_flush_without_top_obstruction_and_preserves_real_cutouts() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("web-header-flush");
    seed_sample_workspace(&ws);
    let land_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Web,
        RenderMode::Software,
        844,
        390,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_initial_scale(3.0).set_safe_area(land_safe);
    let (mut app, _): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    settle_app_animations(&mut app);
    let inspect_header: fn(&App) -> Option<(Rect, Edges)> =
        |app_ref: &App| -> Option<(Rect, Edges)> {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        let lay: LayoutStyle = node.style_ref().get_layout();
                        if matches!(node.get_kind(), NodeKind::Portal)
                            && lay.get_z_index() == Z_INDEX_CHROME
                            && lay.get_display() == Display::Flex
                            && lay.top_offset() == Some(0.0)
                            && let Some(row_id) = tree.children_iter(nid).next()
                            && let Some(row_node) = tree.get_node(row_id)
                            && let Some(row_rect) = tree.node_screen_bounds(row_id)
                        {
                            return Some((
                                row_rect,
                                row_node.style_ref().get_layout().get_padding(),
                            ));
                        }
                    }
                    None
                },
                None,
            )
        };
    let (hdr_rect, hdr_pad): (Rect, Edges) =
        inspect_header(&app).expect("agent mobile web header_row must exist");
    assert!(
        hdr_rect.get_y().abs() < 0.01 && hdr_pad.get_top().abs() < 0.01,
        "agent mobile web landscape header with safe.top==0 must sit flush with 0 top padding, got rect={hdr_rect:?} pad={hdr_pad:?}"
    );
    assert!(
        hdr_pad.get_left() >= 59.0 && hdr_pad.get_right() >= 59.0,
        "agent mobile web header must keep landscape side cutout clearance, got {hdr_pad:?}"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let notch_safe: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 3.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, notch_safe));
    settle_app_animations(&mut app);
    let (_, notch_pad): (Rect, Edges) =
        inspect_header(&app).expect("agent notched web header_row must exist");
    assert!(
        notch_pad.get_top() >= 59.0,
        "agent real top safe area must still push header controls below notch, got {notch_pad:?}"
    );
    assert_eq!(
        PlatformCapabilities::sanitize_web_safe_area_insets(
            SafeAreaInsets::new(36.0, 0.0, 24.0, 0.0),
            false,
            755.0,
            915.0,
            0.0,
        ),
        SafeAreaInsets::new(0.0, 0.0, 24.0, 0.0)
    );
    assert_eq!(
        PlatformCapabilities::sanitize_web_safe_area_insets(
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
            true,
            852.0,
            852.0,
            0.0,
        ),
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0)
    );
    assert_eq!(
        PlatformCapabilities::sanitize_web_safe_area_insets(
            SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
            false,
            340.0,
            393.0,
            0.0,
        ),
        SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn run_details_removed_from_chat_height_reclaimed_and_options_moved_to_overflow_menu() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-mobile-polish-run-details-overflow");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    settle_app_animations(&mut app);
    assert!(
        find_visible_node_by_a11y(&app, CHAT_RUN_DETAILS_TOGGLE_A11Y).is_none(),
        "Run Details toggle must not mount in chat"
    );
    let (_, top_spacer_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, CHAT_TOP_SPACER_A11Y)
            .expect("top safe scroll spacer must mount");
    assert!(
        top_spacer_rect.get_height() <= 60.0,
        "chat top spacer must reclaim Run Details height, got {}",
        top_spacer_rect.get_height()
    );
    let (_, more_rect): (NodeId, Rect) = find_visible_node_by_a11y(&app, SHELL_BTN_MORE_ACTIONS)
        .expect("top-right More Actions button must mount");
    let wid: WindowId = app.get_window_state().get_id();
    let click_rect: fn(&mut App, WindowId, Rect) = |a: &mut App, w: WindowId, r: Rect| {
        let cx: f32 = r.get_x() + r.get_width() * 0.5;
        let cy: f32 = r.get_y() + r.get_height() * 0.5;
        a.dispatch_window_event(WindowEvent::PointerMove(w, PointerEvent::mouse(cx, cy)));
        a.dispatch_window_event(WindowEvent::PointerDown(w, PointerEvent::mouse(cx, cy)));
        a.dispatch_window_event(WindowEvent::PointerUp(w, PointerEvent::mouse(cx, cy)));
        settle_app_animations(a);
    };
    click_rect(&mut app, wid, more_rect);
    let loc: AppLocale = state.active_locale_untracked();
    let expected_items: [&str; 6] = [
        CHAT_INSPECTOR_A11Y_SKILLS,
        CHAT_INSPECTOR_A11Y_MCP,
        CHAT_INSPECTOR_A11Y_CALLS,
        t(loc, I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_A11Y),
        CHAT_INSPECTOR_A11Y_CHARTER,
        t(loc, I18N_KEY_CHAT_OUTPUT_LEVEL_A11Y),
    ];
    for label in expected_items {
        assert!(
            find_visible_node_by_a11y(&app, label).is_some(),
            "Run Details option {label} must appear in top-right overflow menu"
        );
    }
    let (_, calls_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, CHAT_INSPECTOR_A11Y_CALLS).unwrap();
    click_rect(&mut app, wid, calls_rect);
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Calls)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn assistant_message_actions_sit_tightly_below_bubble_and_settings_uses_scrollable_single_row_tabs()
{
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-mobile-polish-msg-actions-and-settings-tabs");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.push_chat_turn(
        ChatRole::Assistant,
        "TestModel",
        "Compact assistant message body for action spacing check.".to_string(),
        Vec::new(),
    );
    settle_app_animations(&mut app);
    let (_, read_rect): (NodeId, Rect) = find_visible_node_by_a11y(&app, CHAT_MSG_READ_ALOUD_A11Y)
        .expect("assistant Read Aloud button must mount");
    let (_, regen_rect): (NodeId, Rect) = find_visible_node_by_a11y(&app, CHAT_MSG_REGEN_A11Y)
        .expect("assistant Regenerate button must mount");
    assert!(
        (read_rect.get_y() - regen_rect.get_y()).abs() <= 1.0,
        "message action buttons must align on one horizontal row: read={read_rect:?} regen={regen_rect:?}"
    );
    let bubble_bottom: f32 = app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            let mut found: f32 = 0.0;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains("Compact assistant message body")
                {
                    let mut cur: Option<NodeId> = node.parent_id();
                    while let Some(pid) = cur {
                        if let Some(pnode) = tree.get_node(pid)
                            && pnode.paint_ref().get_border().get_width() > 0.0
                            && let Some(r) = tree.node_screen_bounds(pid)
                        {
                            found = r.bottom();
                            break;
                        }
                        cur = tree.get_node(pid).and_then(SceneNode::parent_id);
                    }
                    break;
                }
            }
            found
        },
        0.0,
    );
    assert!(bubble_bottom > 0.0, "assistant bubble bounds must resolve");
    let action_gap: f32 = read_rect.get_y() - bubble_bottom;
    assert!(
        (0.0..=12.0).contains(&action_gap),
        "message action buttons must sit tightly below bubble (<= 12px), got {action_gap}px (bubble_bottom={bubble_bottom}, read_y={})",
        read_rect.get_y()
    );
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 300.0,
    });
    settle_app_animations(&mut app);
    let (_, comp_kb_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, "AI chat message composer")
            .expect("composer must stay visible when keyboard opens");
    let kb_top: f32 = 844.0 - 300.0;
    let kb_gap: f32 = kb_top - comp_kb_rect.bottom();
    assert!(
        (kb_gap - CHAT_COMPOSER_DOCK_PAD_BOTTOM_KB_PX).abs() <= 2.0,
        "keyboard-to-composer bottom gap must match 8dp spec, got {kb_gap}px (comp_bottom={}, kb_top={kb_top})",
        comp_kb_rect.bottom()
    );
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    state.push_overlay(OverlayLayer::SettingsModal);
    settle_app_animations(&mut app);
    let (tab_bar_id, tab_bar_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, SET_TAB_BAR_A11Y)
            .expect("settings mobile tab bar must mount on mobile");
    let is_contained_tabs: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_node(tab_bar_id).is_some_and(|n: &SceneNode| {
                n.style_ref().get_layout().get_overflow() == Overflow::Hidden
            })
        },
        false,
    );
    assert!(
        is_contained_tabs,
        "settings mobile tab bar must use normal equal-width tabs without horizontal overflow"
    );
    let mut tab_ys: Vec<f32> = Vec::new();
    let mut tab_ws: Vec<f32> = Vec::new();
    for tab_lbl in [
        SET_TAB_GENERAL,
        SET_TAB_MODELS,
        t(AppLocale::En, I18N_KEY_SETTINGS_TAB_AGENT),
    ] {
        let (_, r): (NodeId, Rect) = find_visible_node_by_a11y(&app, tab_lbl)
            .unwrap_or_else(|| panic!("settings tab {tab_lbl} must mount"));
        assert!(
            r.get_x() + r.get_width() <= tab_bar_rect.get_x() + tab_bar_rect.get_width() + 1.5,
            "settings tab {tab_lbl} must stay inside mobile tab bar width"
        );
        tab_ys.push(r.get_y());
        tab_ws.push(r.get_width());
    }
    let first_y: f32 = tab_ys[0];
    let first_w: f32 = tab_ws[0];
    for (idx, y_val) in tab_ys.iter().enumerate() {
        assert!(
            (*y_val - first_y).abs() <= 1.0,
            "settings tab #{idx} must sit on a single horizontal row (first_y={first_y}, got={y_val})"
        );
        assert!(
            (tab_ws[idx] - first_w).abs() <= 2.0,
            "settings tab #{idx} must share equal width on mobile (first_w={first_w}, got={})",
            tab_ws[idx]
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn overflow_menu_and_sticky_inspector_keep_standard_gap_below_header_and_transparent_portals_pass_clicks()
 {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux_popover_gap_passthrough");
    seed_sample_workspace(&ws);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).expect("create android app");
    state.set_ui_locale(AppLocale::En);
    settle_app_animations(&mut app);
    let (hdr_h, _, _, _): (f32, Edges, f32, f32) = compute_workspace_header_geometry_for_platform(
        Size::new(390.0, 844.0),
        SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0),
        WorkspaceViewportMode::Mobile,
        false,
        PlatformKind::Android,
    );
    let header_bottom: f32 = hdr_h + 1.0;
    let (_, more_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, SHELL_BTN_MORE_ACTIONS).expect("more actions button");
    let wid: WindowId = app.get_window_state().get_id();
    let mx: f32 = more_rect.get_x() + more_rect.get_width() * 0.5;
    let my: f32 = more_rect.get_y() + more_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(mx, my)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(mx, my)));
    settle_app_animations(&mut app);
    let (_, overflow_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, SHELL_OVERFLOW_MENU_A11Y)
            .expect("overflow menu card must open");
    let overflow_gap: f32 = overflow_rect.get_y() - header_bottom;
    assert!(
        overflow_gap >= SPACE_SM - 1.0,
        "overflow menu must keep >= SPACE_SM ({SPACE_SM}px) gap below header divider, got {overflow_gap}px"
    );
    let (_, skills_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, CHAT_INSPECTOR_A11Y_SKILLS)
            .expect("Skills action inside overflow menu");
    let sx: f32 = skills_rect.get_x() + skills_rect.get_width() * 0.5;
    let sy: f32 = skills_rect.get_y() + skills_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(sx, sy)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(sx, sy)));
    settle_app_animations(&mut app);
    let (_, pop_rect): (NodeId, Rect) = find_visible_node_by_a11y(&app, CHAT_DETACHED_POPOVER_A11Y)
        .expect("sticky top chat inspector popover must open");
    let inspector_gap: f32 = pop_rect.get_y() - header_bottom;
    assert!(
        inspector_gap >= SPACE_SM - 1.0,
        "sticky top chat inspector must keep >= SPACE_SM ({SPACE_SM}px) gap below header divider, got {inspector_gap}px (pop_y={}, header_bottom={header_bottom})",
        pop_rect.get_y()
    );
    state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
    let _: bool = state.get_chrome_hidden().set_if_changed(true);
    settle_app_animations(&mut app);
    state.reveal_chrome();
    settle_app_animations(&mut app);
    let blocking_empty_inspector_portals: usize = app.get_scene().with_read(
        |tree: &SceneTree| -> usize {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    let lay: &LayoutStyle = node.style_ref().layout_ref();
                    node.get_alive()
                        && matches!(node.get_kind(), NodeKind::Portal)
                        && lay.get_z_index() == Z_INDEX_CHROME + 1
                        && lay.get_display() != Display::None
                        && node.style_ref().paint_ref().get_pointer_events() != PointerEvents::None
                })
                .count()
        },
        0,
    );
    assert_eq!(
        blocking_empty_inspector_portals, 0,
        "empty top inspector portal must stay Display::None and PointerEvents::None after chrome hide/reveal"
    );
    let (_, plus_rect): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, CHAT_ATTACH_A11Y_BTN).expect("composer + button");
    let px: f32 = plus_rect.get_x() + plus_rect.get_width() * 0.5;
    let py: f32 = plus_rect.get_y() + plus_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(px, py)));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(px, py)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(px, py)));
    settle_app_animations(&mut app);
    assert!(
        find_visible_node_by_a11y(&app, CHAT_PLUS_ACTION_ATTACH_A11Y).is_some(),
        "composer + button inside bottom chrome portal must remain clickable after chrome hide/reveal"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mobile_host_android_boot_registers_native_bridges_and_viewport_edge_guards() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_mobile_host(PlatformKind::Android, RenderMode::Software)
            .expect("android mobile host app");
    settle_app_animations(&mut app);
    state.pick_workspace_directory_native();
    state.scan_qr_to_pair_pc();
    let _: bool = state.toggle_camera();
    let _: bool = state.toggle_screen_share();
    assert!(!is_latest_chat_message_below_viewport(None, 600.0, 20.0));
    assert!(!is_latest_chat_message_below_viewport(
        Some(f32::NAN),
        600.0,
        20.0
    ));
    assert!(!is_latest_chat_message_below_viewport(
        Some(700.0),
        0.5,
        20.0
    ));
    assert!(is_latest_chat_message_below_viewport(
        Some(650.0),
        600.0,
        f32::NAN
    ));
    assert!(!is_latest_chat_message_below_viewport(
        Some(580.0),
        600.0,
        16.0
    ));
}

#[test]
fn mobile_keyboard_composer_spacing_and_dynamic_stream_input_visibility() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert!((CHAT_COMPOSER_DOCK_PAD_BOTTOM_KB_PX - 12.0).abs() <= 0.01);
    let ws: PathBuf = make_app_temp_dir("mob-kb-dyn-input");
    let home: PathBuf = make_app_temp_dir("mob-kb-dyn-input-home");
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
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(2.0)
        .set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let mut init_state: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = init_state.insert("query".to_string(), json!(""));
    let dyn_block: DynamicUiBlock = DynamicUiBlock::LiveEuvApp {
        app_id: "kb-input-card".to_string(),
        title: "Dynamic Input Card".to_string(),
        initial_state: init_state,
        root: Box::new(EuvDynamicNode::Input {
            state_key: "query".to_string(),
            placeholder: "Type inside dynamic card".to_string(),
        }),
        handlers: BTreeMap::new(),
    };
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Please enter your dynamic value below.".to_string(),
        vec![dyn_block],
    );
    settle_app_animations(&mut app);

    let (scroll_nid, _): (NodeId, Rect) =
        find_visible_node_by_a11y(&app, CHAT_STREAM_SCROLL_A11Y).expect("chat stream scroll node");
    let dyn_input_id: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<NodeId> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() || !matches!(node.get_kind(), NodeKind::Input(_)) {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let mut cur: Option<NodeId> = node.parent_id();
                    while let Some(anc) = cur {
                        if anc == scroll_nid {
                            return Some(nid);
                        }
                        cur = tree.get_node(anc).and_then(|n: &SceneNode| n.parent_id());
                    }
                }
                None
            },
            None,
        )
        .expect("dynamic NodeKind::Input must mount inside stream_scroll_node");

    let dyn_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<Rect> { tree.node_screen_bounds(dyn_input_id) },
            None,
        )
        .expect("dynamic input screen bounds");
    let wid: WindowId = app.get_window_state().get_id();
    let dx: f32 = dyn_rect.get_x() + dyn_rect.get_width() * 0.5;
    let dy: f32 = dyn_rect.get_y() + dyn_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(dx, dy)));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(dx, dy)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(dx, dy)));
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 280.0,
    });
    settle_app_animations(&mut app);

    assert!(
        find_visible_node_by_a11y(&app, CHAT_ATTACH_A11Y_BTN).is_none(),
        "floating bottom composer portal must hide when a dynamic input inside stream is focused with keyboard open"
    );

    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    settle_app_animations(&mut app);
    assert!(
        find_visible_node_by_a11y(&app, CHAT_ATTACH_A11Y_BTN).is_some(),
        "floating bottom composer portal must restore cleanly once keyboard hides"
    );

    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn chat_messages_align_vertically_with_author_names_and_keep_avatar_gap_on_both_sides() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ux-chat-avatar-author-alignment");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();

    let find_text_rect: fn(&App, &str) -> Option<Rect> = |app: &App, needle: &str| {
        app.get_scene().with_read(
            |tree: &SceneTree| -> Option<Rect> {
                let mut stack: Vec<NodeId> = vec![tree.get_root()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if let NodeKind::Text(txt) = node.get_kind()
                            && txt.as_str() == needle
                        {
                            return tree.node_screen_bounds(nid);
                        }
                        for &child in tree.children_vec(nid).iter().rev() {
                            stack.push(child);
                        }
                    }
                }
                None
            },
            None,
        )
    };
    let find_avatar_rect: fn(&App, &str) -> Option<Rect> = |app: &App, initials: &str| {
        app.get_scene().with_read(
            |tree: &SceneTree| -> Option<Rect> {
                for node in tree.get_nodes().iter() {
                    if !node.get_alive() {
                        continue;
                    }
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt.as_str() == initials
                        && let Some(pid) = node.parent_id()
                    {
                        return tree.node_screen_bounds(pid);
                    }
                }
                None
            },
            None,
        )
    };
    let find_bubble_rect: fn(&App, &str) -> Option<Rect> = |app: &App, snippet: &str| {
        app.get_scene().with_read(
            |tree: &SceneTree| -> Option<Rect> {
                for node in tree.get_nodes().iter() {
                    if !node.get_alive() {
                        continue;
                    }
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt.contains(snippet)
                    {
                        let mut cur: Option<NodeId> = node.parent_id();
                        while let Some(pid) = cur {
                            if let Some(pnode) = tree.get_node(pid)
                                && pnode.paint_ref().get_border().get_width() > 0.0
                            {
                                return tree.node_screen_bounds(pid);
                            }
                            cur = tree.get_node(pid).and_then(SceneNode::parent_id);
                        }
                    }
                }
                None
            },
            None,
        )
    };

    for (label, platform, vw, vh) in [
        ("desktop", PlatformKind::MacOs, 1280u32, 820u32),
        ("mobile", PlatformKind::Android, 390u32, 844u32),
        ("ultra_narrow", PlatformKind::Android, 320u32, 640u32),
    ] {
        let case_home: PathBuf = home.join(label);
        fs::create_dir_all(&case_home).unwrap();
        let spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            vw,
            vh,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(case_home)).unwrap();
        state.set_ui_locale(AppLocale::En);
        settle_app_animations(&mut app);

        state.push_chat_turn(
            ChatRole::User,
            "You",
            "User alignment probe message that is intentionally long enough to wrap across multiple lines and verify that its maximum left boundary stops cleanly at the assistant author name edge.".to_string(),
            Vec::new(),
        );
        state.push_chat_turn_with_usage(
            ChatRole::Assistant,
            "Assistant",
            "Assistant alignment probe reply that is intentionally long enough to wrap across multiple lines and verify that its maximum right boundary stops cleanly at the user author name edge."
                .to_string(),
            Vec::new(),
            Some("↑120 ↓45 tok".to_string()),
        );
        let assistant_mid: String = state
            .get_chat_messages()
            .get_untracked()
            .last()
            .map(|m: &ChatMessageData| m.get_id().clone())
            .expect("assistant message id must exist");
        let mut tl_map: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
        let _: Option<Vec<ChatTimelineSegment>> = tl_map.insert(
            assistant_mid,
            vec![
                ChatTimelineSegment::Text {
                    markdown: "Assistant alignment probe reply that is intentionally long enough to wrap across multiple lines and verify that its maximum right boundary stops cleanly at the user author name edge."
                        .to_string(),
                },
                ChatTimelineSegment::Text {
                    markdown: "Continuation segment aligned with author.".to_string(),
                },
            ],
        );
        let _: bool = state.get_message_timelines().set(tl_map);
        settle_app_animations(&mut app);

        let user_author: Rect =
            find_text_rect(&app, "You").expect("user author label must be visible");
        let user_avatar: Rect =
            find_avatar_rect(&app, "ME").expect("user avatar circle must be visible");
        let user_bubble: Rect = find_bubble_rect(&app, "User alignment probe message")
            .expect("user message bubble must be visible");

        let assistant_author: Rect =
            find_text_rect(&app, "Assistant").expect("assistant author label must be visible");
        let assistant_avatar: Rect =
            find_avatar_rect(&app, "AI").expect("assistant avatar circle must be visible");
        let assistant_bubble: Rect = find_bubble_rect(&app, "Assistant alignment probe reply")
            .expect("assistant message bubble must be visible");
        let continuation_bubble: Rect = find_bubble_rect(&app, "Continuation segment aligned")
            .expect("assistant continuation bubble must be visible");
        let (_, regen_btn_rect): (NodeId, Rect) =
            find_visible_node_by_a11y(&app, t(AppLocale::En, I18N_KEY_CHAT_A11Y_MSG_REGEN))
                .expect("assistant Regenerate action button must mount");
        let (assistant_token_nid, assistant_token_rect): (NodeId, Rect) =
            find_visible_node_by_a11y(&app, "Token usage: ↑120 ↓45 tok")
                .expect("assistant token usage readout must mount after Regenerate");

        let collect_action_bar_states: fn(&App) -> Vec<(f32, PointerEvents, Rect)> = |app: &App| {
            app.get_scene().with_read(
                |tree: &SceneTree| -> Vec<(f32, PointerEvents, Rect)> {
                    let mut out: Vec<(f32, PointerEvents, Rect)> = Vec::new();
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_label() == CHAT_MSG_ACTION_BAR_A11Y)
                            && let Some(rect) = tree.node_screen_bounds(nid)
                        {
                            let paint: PaintStyle = node.style_ref().get_paint();
                            out.push((paint.get_opacity(), paint.get_pointer_events(), rect));
                        }
                    }
                    out.sort_by(
                        |a: &(f32, PointerEvents, Rect), b: &(f32, PointerEvents, Rect)| {
                            a.2.get_y().total_cmp(&b.2.get_y())
                        },
                    );
                    out
                },
                Vec::new(),
            )
        };

        let bars_idle: Vec<(f32, PointerEvents, Rect)> = collect_action_bar_states(&app);
        assert_eq!(
            bars_idle.len(),
            2,
            "{label}: both user and assistant messages must mount hover action bars"
        );
        for (op, pe, _) in bars_idle.iter() {
            assert!(
                *op <= 0.01 && *pe == PointerEvents::None,
                "{label}: action bar must stay hidden before hover (opacity={op}, pe={pe:?})"
            );
        }

        let wid: WindowId = app.get_window_state().get_id();
        let asst_cx: f32 = assistant_bubble.get_x() + assistant_bubble.get_width() * 0.5;
        let asst_cy: f32 = assistant_bubble.get_y() + assistant_bubble.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(asst_cx, asst_cy),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let bars_hover_asst: Vec<(f32, PointerEvents, Rect)> = collect_action_bar_states(&app);
        assert!(
            bars_hover_asst[0].0 <= 0.01,
            "{label}: user action bar must remain hidden while hovering assistant message"
        );
        assert!(
            bars_hover_asst[1].0 >= 0.99 && bars_hover_asst[1].1 == PointerEvents::Auto,
            "{label}: assistant action bar must reveal on hover: {:?}",
            bars_hover_asst[1]
        );

        let user_cx: f32 = user_bubble.get_x() + user_bubble.get_width() * 0.5;
        let user_cy: f32 = user_bubble.get_y() + user_bubble.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(user_cx, user_cy),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let bars_hover_user: Vec<(f32, PointerEvents, Rect)> = collect_action_bar_states(&app);
        assert!(
            bars_hover_user[0].0 >= 0.99 && bars_hover_user[0].1 == PointerEvents::Auto,
            "{label}: user action bar must reveal on hover: {:?}",
            bars_hover_user[0]
        );
        assert!(
            bars_hover_user[1].0 <= 0.01,
            "{label}: assistant action bar must hide when pointer moves to user message"
        );
        let fallback_msg: ChatMessageData = ChatMessageData::new(
            "tok-fallback-probe".to_string(),
            ChatRole::User,
            "You".to_string(),
            "12:00".to_string(),
            "Fallback token estimate verification text.".to_string(),
        );
        assert!(
            resolve_message_token_usage_label(&fallback_msg, "")
                .ends_with(CHAT_MSG_TOKEN_USAGE_SUFFIX),
            "{label}: message with empty recorded token_usage must estimate tokens"
        );
        let blank_msg: ChatMessageData = ChatMessageData::new(
            "tok-blank-probe".to_string(),
            ChatRole::Assistant,
            "Assistant".to_string(),
            "12:00".to_string(),
            String::new(),
        );
        assert!(
            resolve_message_token_usage_label(&blank_msg, "Fallback markdown text.")
                .ends_with(CHAT_MSG_TOKEN_USAGE_SUFFIX)
        );
        assert!(resolve_message_token_usage_label(&blank_msg, "   ").is_empty());

        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(2.0, 2.0)));
        let _: FrameStats = app.step_frame().unwrap();
        let bars_after_leave: Vec<(f32, PointerEvents, Rect)> = collect_action_bar_states(&app);
        assert!(
            bars_after_leave
                .iter()
                .all(|(op, _, _): &(f32, PointerEvents, Rect)| *op <= 0.01),
            "{label}: all action bars must hide when pointer leaves messages"
        );

        let token_count: usize = app.get_scene().with_read(
            |tree: &SceneTree| -> usize {
                tree.get_nodes()
                    .iter()
                    .filter(|n: &&SceneNode| {
                        n.get_alive()
                            && n.a11y_props_ref().is_some_and(|a: &A11yProps| {
                                a.get_label().starts_with(CHAT_MSG_TOKEN_USAGE_A11Y_PREFIX)
                            })
                    })
                    .count()
            },
            0,
        );
        assert_eq!(
            token_count, 2,
            "{label}: both user and assistant messages must render per-message token usage"
        );
        let _: NodeId = assistant_token_nid;
        if label == "desktop" {
            let regen_cy: f32 = regen_btn_rect.get_y() + regen_btn_rect.get_height() * 0.5;
            let token_cy: f32 =
                assistant_token_rect.get_y() + assistant_token_rect.get_height() * 0.5;
            assert!(
                assistant_token_rect.get_x() >= regen_btn_rect.right() - 0.5
                    && (token_cy - regen_cy).abs() <= 2.0,
                "{label}: token usage ({assistant_token_rect:?}) must sit immediately after Regenerate ({regen_btn_rect:?})"
            );
        }

        assert!(
            (assistant_bubble.get_x() - assistant_avatar.get_x()).abs() <= 4.0,
            "{label}: assistant bubble left x ({}) must align flush with message lane left ({})",
            assistant_bubble.get_x(),
            assistant_avatar.get_x()
        );
        assert!(
            assistant_bubble.get_x() < assistant_author.get_x(),
            "{label}: assistant bubble left x ({}) must not be indented to author x ({})",
            assistant_bubble.get_x(),
            assistant_author.get_x()
        );
        assert!(
            assistant_bubble.right() <= user_avatar.right() + 4.0,
            "{label}: assistant bubble right ({}) must stay within full message lane right ({})",
            assistant_bubble.right(),
            user_avatar.right()
        );
        assert!(
            (continuation_bubble.get_x() - assistant_avatar.get_x()).abs() <= 4.0,
            "{label}: continuation bubble left x ({}) must align flush with message lane left ({})",
            continuation_bubble.get_x(),
            assistant_avatar.get_x()
        );
        assert!(
            (user_bubble.right() - user_avatar.right()).abs() <= 4.0,
            "{label}: user bubble right x ({}) must align flush with message lane right ({})",
            user_bubble.right(),
            user_avatar.right()
        );
        assert!(
            user_bubble.right() > user_author.right(),
            "{label}: user bubble right x ({}) must not be indented to author right ({})",
            user_bubble.right(),
            user_author.right()
        );
        assert!(
            user_bubble.get_x() >= assistant_avatar.get_x() - 4.0,
            "{label}: user bubble left ({}) must stay within full message lane left ({})",
            user_bubble.get_x(),
            assistant_avatar.get_x()
        );
        assert!(
            user_bubble.get_x() >= 0.0 && user_bubble.right() <= vw as f32 + 0.5,
            "{label}: user bubble must stay within viewport bounds: {user_bubble:?}"
        );
        assert!(
            assistant_bubble.get_x() >= 0.0 && assistant_bubble.right() <= vw as f32 + 0.5,
            "{label}: assistant bubble must stay within viewport bounds: {assistant_bubble:?}"
        );

        let report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            report.get_error_count(),
            0,
            "{label}: chat alignment audit errors: {:?}",
            report.get_findings()
        );
    }

    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

fn find_composer_send_btn_state(app_ref: &App) -> Option<(NodeId, Rect, bool, CursorIcon)> {
    app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label().eq_ignore_ascii_case("Send")
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(rect) = tree.node_screen_bounds(nid)
                        && rect.get_width() > 4.0
                        && rect.get_height() > 4.0
                    {
                        return Some((
                            nid,
                            rect,
                            a11y.get_disabled(),
                            node.get_style().get_paint().get_cursor(),
                        ));
                    }
                }
            }
            None
        },
        None,
    )
}

#[test]
fn attachment_only_send_and_chat_bubble_display_work_end_to_end() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("attach-send-display");
    seed_sample_workspace(&ws);
    let sample_file: PathBuf = ws.join("design-spec.txt");
    fs::write(
        &sample_file,
        "Attachment layout and empty-draft send check\n",
    )
    .expect("write sample attachment file");
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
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
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, _, init_disabled, init_cursor): (NodeId, Rect, bool, CursorIcon) =
        find_composer_send_btn_state(&app).expect("send button must mount");
    assert!(
        init_disabled,
        "empty draft with no attachments must disable Send"
    );
    assert_eq!(init_cursor, CursorIcon::NotAllowed);
    let _: LlmMediaAttachment = state
        .attach_file_from_path("design-spec.txt")
        .expect("attach workspace file");
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, _, att_disabled, att_cursor): (NodeId, Rect, bool, CursorIcon) =
        find_composer_send_btn_state(&app).expect("send button must mount after attach");
    assert!(
        !att_disabled,
        "staged attachment must enable Send even with empty draft"
    );
    assert_eq!(att_cursor, CursorIcon::Pointer);
    let _: bool = state.get_composer_draft().set("temporary text".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_composer_draft().set(String::new());
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, send_rect, after_clear_disabled, after_clear_cursor): (NodeId, Rect, bool, CursorIcon) =
        find_composer_send_btn_state(&app)
            .expect("send button must stay mounted after clearing draft");
    assert!(
        !after_clear_disabled,
        "clearing typed draft while attachment remains staged must keep Send enabled"
    );
    assert_eq!(after_clear_cursor, CursorIcon::Pointer);
    let wid: WindowId = app.get_window_state().get_id();
    let click_pt: PointerEvent = PointerEvent::mouse(
        send_rect.get_x() + send_rect.get_width() * 0.5,
        send_rect.get_y() + send_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, click_pt));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, click_pt));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, click_pt));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_pending_attachments().get_untracked().is_empty(),
        "sending attachment-only message must clear pending_attachments"
    );
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let user_msg: &ChatMessageData = msgs
        .iter()
        .find(|m: &&ChatMessageData| m.get_role() == ChatRole::User)
        .expect("sent attachment-only user message must appear in chat_messages");
    assert_eq!(user_msg.get_attachments().len(), 1);
    assert_eq!(user_msg.get_attachments()[0].get_name(), "design-spec.txt");
    assert!(
        state
            .get_active_thread_title()
            .get_untracked()
            .contains("design-spec.txt"),
        "thread title should reflect attachment filename, got {:?}",
        state.get_active_thread_title().get_untracked()
    );
    let chip_rect_opt: Option<Rect> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains("design-spec.txt (")
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(rect) = tree.node_screen_bounds(nid)
                        && rect.get_width() > 20.0
                        && rect.get_height() > 10.0
                    {
                        return Some(rect);
                    }
                }
            }
            None
        },
        None,
    );
    let chip_rect: Rect = chip_rect_opt.expect(
        "sent attachment filename+size chip must render visibly with non-zero bounds in chat bubble",
    );
    assert!(
        chip_rect.get_width() > 20.0 && chip_rect.get_height() > 10.0,
        "attachment chip bounds invalid: {chip_rect:?}"
    );
    let second_file: PathBuf = ws.join("second-notes.md");
    fs::write(
        &second_file,
        "# Heading\nSecond attachment sent via Enter\n",
    )
    .expect("write second attachment file");
    let _: LlmMediaAttachment = state
        .attach_file_from_path("second-notes.md")
        .expect("attach second file");
    let _: FrameStats = settle_app_animations(&mut app);
    let input_node_opt: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(rect) = tree.node_screen_bounds(nid)
                        && rect.get_width() > 40.0
                        && rect.get_height() > 10.0
                    {
                        return Some(nid);
                    }
                }
            }
            None
        },
        None,
    );
    let input_id: NodeId = input_node_opt.expect("composer input node must exist");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_pending_attachments().get_untracked().is_empty(),
        "pressing Enter with empty draft and staged attachment must send and clear pending_attachments"
    );
    let enter_chip_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, node): (usize, &SceneNode)| {
                    if !node.get_alive() {
                        return false;
                    }
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt.contains("second-notes.md (")
                    {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        return tree
                            .node_screen_bounds(nid)
                            .is_some_and(|r: Rect| r.get_width() > 20.0 && r.get_height() > 10.0);
                    }
                    false
                })
        },
        false,
    );
    assert!(
        enter_chip_visible,
        "Enter-sent attachment chip 'second-notes.md (...)' must render visibly in chat"
    );
    let third_file: PathBuf = ws.join("combined-check.rs");
    fs::write(&third_file, "pub fn answer() -> u32 { 42 }\n").expect("write third attachment file");
    let _: LlmMediaAttachment = state
        .attach_file_from_path("combined-check.rs")
        .expect("attach third file");
    let _: bool = state
        .get_composer_draft()
        .set("Please inspect this file".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, send_rect3, dis3, _): (NodeId, Rect, bool, CursorIcon) =
        find_composer_send_btn_state(&app).expect("send button for combined message");
    assert!(!dis3);
    let click_pt3: PointerEvent = PointerEvent::mouse(
        send_rect3.get_x() + send_rect3.get_width() * 0.5,
        send_rect3.get_y() + send_rect3.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, click_pt3));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, click_pt3));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, click_pt3));
    let _: FrameStats = settle_app_animations(&mut app);
    let (combined_chip_ok, combined_text_ok): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut has_chip: bool = false;
            let mut has_text: bool = false;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind() {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let visible: bool = tree
                        .node_screen_bounds(nid)
                        .is_some_and(|r: Rect| r.get_width() > 20.0 && r.get_height() > 10.0);
                    if visible && txt.contains("combined-check.rs (") {
                        has_chip = true;
                    }
                    if visible && txt.contains("Please inspect this file") {
                        has_text = true;
                    }
                }
            }
            (has_chip, has_text)
        },
        (false, false),
    );
    assert!(
        combined_chip_ok && combined_text_ok,
        "combined attachment + text message must display both chip ({combined_chip_ok}) and text ({combined_text_ok})"
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "attachment chat bubbles must have 0 UI anomalies: {:?}",
        report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
