use super::*;

struct TempWorkspaceGuard {
    dir: PathBuf,
}

impl Drop for TempWorkspaceGuard {
    fn drop(&mut self) {
        let _: Result<(), io::Error> = fs::remove_dir_all(&self.dir);
    }
}

fn create_fullscreen_app(prefix: &str) -> (App, AgentClientState, TempWorkspaceGuard) {
    let ws: PathBuf = make_app_temp_dir(prefix);
    seed_sample_workspace(&ws);
    let guard: TempWorkspaceGuard = TempWorkspaceGuard { dir: ws.clone() };
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(false);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1320,
        840,
        ws,
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).expect("create fullscreen e2e app");
    let _: FrameStats = settle_app_animations(&mut app);
    (app, state, guard)
}

fn is_node_visible_in_scene(tree: &SceneTree, nid: NodeId) -> bool {
    let mut cur: Option<NodeId> = Some(nid);
    while let Some(id) = cur {
        let Some(node) = tree.get_node(id) else {
            return false;
        };
        if !node.get_alive() {
            return false;
        }
        if node.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        if node.style_ref().get_paint().get_opacity() <= 0.01 {
            return false;
        }
        cur = node.parent_id();
    }
    true
}

fn effective_z_index(tree: &SceneTree, nid: NodeId) -> i32 {
    let mut best_z: i32 = i32::MIN;
    let mut cur: Option<NodeId> = Some(nid);
    while let Some(id) = cur {
        let Some(node) = tree.get_node(id) else {
            break;
        };
        let z: i32 = node.style_ref().get_layout().get_z_index();
        if z > best_z {
            best_z = z;
        }
        cur = node.parent_id();
    }
    best_z
}

fn find_visible_action_center(app: &App, label: &str) -> Option<(f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut best: Option<(i32, u8, (f32, f32))> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !is_node_visible_in_scene(tree, nid) {
                    continue;
                }
                let exact_text: bool = match node.get_kind() {
                    NodeKind::Text(txt) => txt.trim() == label,
                    _ => false,
                };
                let contains_text: bool = match node.get_kind() {
                    NodeKind::Text(txt) => txt.contains(label),
                    _ => false,
                };
                let exact_a11y_btn: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label().trim() == label
                });
                let contains_a11y: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().contains(label));
                let priority: u8 = if exact_a11y_btn {
                    4
                } else if exact_text {
                    3
                } else if contains_a11y {
                    2
                } else if contains_text {
                    1
                } else {
                    0
                };
                if priority == 0 {
                    continue;
                }
                let Some(bounds) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    continue;
                }
                let center: (f32, f32) = (
                    bounds.get_x() + bounds.get_width() * 0.5,
                    bounds.get_y() + bounds.get_height() * 0.5,
                );
                let z: i32 = effective_z_index(tree, nid);
                let replace: bool = match best {
                    None => true,
                    Some((prev_z, prev_prio, _)) => {
                        z > prev_z || (z == prev_z && priority > prev_prio)
                    }
                };
                if replace {
                    best = Some((z, priority, center));
                }
            }
            best.map(|(_, _, pt): (i32, u8, (f32, f32))| pt)
        },
        None,
    )
}

fn dispatch_click_with_frame_steps(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    let _: FrameStats = app.step_frame().expect("step frame after pointer move");
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    let _: FrameStats = app
        .step_frame()
        .expect("step frame between pointer down and up");
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(app);
}

fn dispatch_escape_without_inner_click(app: &mut App) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(app);
}

fn dispatch_external_exit(app: &mut App) {
    app.set_immersive_fullscreen(false);
    let _: usize = EuvFullscreenContext::sync_external_exit();
    let _: FrameStats = settle_app_animations(app);
}

fn assert_fullscreen_fully_closed(app: &App) {
    assert!(!EuvFullscreenContext::is_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Windowed
    );
}

fn collect_dialog_subtree_snapshot(app: &App, dialog_label: &str) -> Vec<(u32, u32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut root_id: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Dialog && a.get_label() == dialog_label
                });
                if matched {
                    root_id = Some(NodeId::new(idx as u32, node.get_generation()));
                    break;
                }
            }
            let Some(start) = root_id else {
                return Vec::new();
            };
            let mut out: Vec<(u32, u32)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![start];
            while let Some(cur) = stack.pop() {
                let Some(node) = tree.get_node(cur) else {
                    continue;
                };
                if !node.get_alive() {
                    continue;
                }
                out.push((cur.get_index(), cur.get_generation()));
                for child in tree.children_iter(cur) {
                    stack.push(child);
                }
            }
            out
        },
        Vec::new(),
    )
}

#[test]
fn chat_history_code_block_fullscreen_closes_via_pointer_click_escape_and_external_exit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let (mut app, state, _ws_guard): (App, AgentClientState, TempWorkspaceGuard) =
        create_fullscreen_app("fs-e2e-history");
    let code_msg: ChatMessageData = ChatMessageData::new(
        "fs-e2e-hist-1".to_string(),
        ChatRole::Assistant,
        "Assistant".to_string(),
        "10:00".to_string(),
        "```rust\npub fn history_fullscreen_check() -> u32 {\n    7\n}\n```".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![code_msg]);
    let _: FrameStats = settle_app_animations(&mut app);
    let close_lbl: String = UiI18nStrings::current().get_close().to_string();
    let fs_pt: (f32, f32) = find_visible_action_center(&app, "Fullscreen")
        .expect("chat history code block must show Fullscreen button");
    dispatch_click_with_frame_steps(&mut app, fs_pt.0, fs_pt.1);
    assert!(EuvFullscreenContext::is_active());
    assert!(EuvOverlayStack::has_fullscreen());
    let close_pt: (f32, f32) = find_visible_action_center(&app, close_lbl.as_str())
        .expect("fullscreen code block must expose visible Close button");
    dispatch_click_with_frame_steps(&mut app, close_pt.0, close_pt.1);
    assert!(!EuvOverlayStack::has_fullscreen());
    assert_fullscreen_fully_closed(&app);
    let fs_pt_esc: (f32, f32) = find_visible_action_center(&app, "Fullscreen")
        .expect("Fullscreen button must remain clickable after Close");
    dispatch_click_with_frame_steps(&mut app, fs_pt_esc.0, fs_pt_esc.1);
    assert!(EuvFullscreenContext::is_active());
    dispatch_escape_without_inner_click(&mut app);
    assert!(!EuvOverlayStack::has_fullscreen());
    assert_fullscreen_fully_closed(&app);
    let fs_pt_ext: (f32, f32) = find_visible_action_center(&app, "Fullscreen")
        .expect("Fullscreen button must reopen before external exit");
    dispatch_click_with_frame_steps(&mut app, fs_pt_ext.0, fs_pt_ext.1);
    assert!(EuvFullscreenContext::is_active());
    dispatch_external_exit(&mut app);
    assert!(!EuvOverlayStack::has_fullscreen());
    assert_fullscreen_fully_closed(&app);
}

#[test]
fn streaming_code_block_parked_in_fs_parking_host_closes_via_real_pointer_click_and_escape() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let (mut app, state, _ws_guard): (App, AgentClientState, TempWorkspaceGuard) =
        create_fullscreen_app("fs-e2e-streaming-parked");
    let close_lbl: String = UiI18nStrings::current().get_close().to_string();
    let _: bool = state.get_chat_messages().set(Vec::new());
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Text {
            markdown: "```rust\npub fn parked_stream_block() -> bool {\n    true\n}\n```"
                .to_string(),
        }]);
    let _: FrameStats = settle_app_animations(&mut app);
    let live_fs_pt: (f32, f32) = find_visible_action_center(&app, "Fullscreen")
        .expect("live streaming code block must expose Fullscreen button");
    dispatch_click_with_frame_steps(&mut app, live_fs_pt.0, live_fs_pt.1);
    assert!(EuvFullscreenContext::is_active());
    assert!(EuvOverlayStack::has_fullscreen());
    let committed_msg: ChatMessageData = ChatMessageData::new(
        "fs-e2e-stream-done".to_string(),
        ChatRole::Assistant,
        "Assistant".to_string(),
        "10:02".to_string(),
        "```rust\npub fn parked_stream_block() -> bool {\n    true\n}\n```".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![committed_msg]);
    let _: bool = state.get_composer_streaming().set(false);
    let _: bool = state.get_streaming_timeline().set(Vec::new());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(EuvFullscreenContext::is_active());
    assert!(EuvOverlayStack::has_fullscreen());
    let parked_close_pt: (f32, f32) = find_visible_action_center(&app, close_lbl.as_str())
        .expect("parked streaming fullscreen code block must expose clickable Close button");
    dispatch_click_with_frame_steps(&mut app, parked_close_pt.0, parked_close_pt.1);
    assert!(!EuvOverlayStack::has_fullscreen());
    assert_fullscreen_fully_closed(&app);
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Text {
            markdown: "```rust\npub fn parked_stream_escape() -> usize {\n    9\n}\n```"
                .to_string(),
        }]);
    let _: FrameStats = settle_app_animations(&mut app);
    let live_fs_pt_2: (f32, f32) = find_visible_action_center(&app, "Fullscreen")
        .expect("second live streaming code block must expose Fullscreen button");
    dispatch_click_with_frame_steps(&mut app, live_fs_pt_2.0, live_fs_pt_2.1);
    assert!(EuvFullscreenContext::is_active());
    let _: bool = state.get_composer_streaming().set(false);
    let _: bool = state.get_streaming_timeline().set(Vec::new());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(EuvFullscreenContext::is_active());
    dispatch_escape_without_inner_click(&mut app);
    assert!(!EuvOverlayStack::has_fullscreen());
    assert_fullscreen_fully_closed(&app);
}

#[test]
fn evicted_code_block_parked_in_fs_parking_host_closes_via_real_pointer_click() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let (mut app, state, _ws_guard): (App, AgentClientState, TempWorkspaceGuard) =
        create_fullscreen_app("fs-e2e-evicted-parked");
    let close_lbl: String = UiI18nStrings::current().get_close().to_string();
    let origin_msg: ChatMessageData = ChatMessageData::new(
        "fs-e2e-evict-origin".to_string(),
        ChatRole::Assistant,
        "Assistant".to_string(),
        "10:05".to_string(),
        "```rust\npub fn evicted_window_code() -> u64 {\n    12345\n}\n```".to_string(),
    );
    let mut msgs: Vec<ChatMessageData> = vec![origin_msg];
    let _: bool = state.get_chat_messages().set(msgs.clone());
    let _: FrameStats = settle_app_animations(&mut app);
    let fs_pt: (f32, f32) = find_visible_action_center(&app, "Fullscreen")
        .expect("originating code block must expose Fullscreen button");
    dispatch_click_with_frame_steps(&mut app, fs_pt.0, fs_pt.1);
    assert!(EuvFullscreenContext::is_active());
    assert!(EuvOverlayStack::has_fullscreen());
    for idx in 1..40_usize {
        msgs.push(ChatMessageData::new(
            format!("fs-e2e-evict-pad-{idx}"),
            if idx % 2 == 0 {
                ChatRole::Assistant
            } else {
                ChatRole::User
            },
            if idx % 2 == 0 { "Assistant" } else { "You" }.to_string(),
            "10:06".to_string(),
            format!("Eviction filler turn #{idx}"),
        ));
    }
    let _: bool = state.get_chat_messages().set(msgs);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(EuvFullscreenContext::is_active());
    assert!(EuvOverlayStack::has_fullscreen());
    let close_pt: (f32, f32) = find_visible_action_center(&app, close_lbl.as_str())
        .expect("evicted parked fullscreen code block must expose clickable Close button");
    dispatch_click_with_frame_steps(&mut app, close_pt.0, close_pt.1);
    assert!(!EuvOverlayStack::has_fullscreen());
    assert_fullscreen_fully_closed(&app);
}

#[test]
fn topology_and_chart_fullscreen_modals_close_via_click_escape_and_do_not_rebuild_when_closed() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let (mut app, state, _ws_guard): (App, AgentClientState, TempWorkspaceGuard) =
        create_fullscreen_app("fs-e2e-modals");
    let loc: AppLocale = state.active_locale_untracked();
    let topo_close_lbl: &str = t(loc, I18N_KEY_TOPOLOGY_FULLSCREEN_CLOSE);
    let topo_dialog_lbl: &str = t(loc, I18N_KEY_CHAT_A11Y_TOPOLOGY_FULLSCREEN_DIALOG);
    let chart_close_lbl: &str = t(loc, I18N_KEY_CHART_FULLSCREEN_CLOSE);
    let chart_dialog_lbl: &str = t(loc, I18N_KEY_ANALYTICS_A11Y_CHART_FULLSCREEN_DIALOG);
    state.open_topology_fullscreen();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_topology_fullscreen_open().get_untracked());
    let topo_open_nodes: Vec<(u32, u32)> = collect_dialog_subtree_snapshot(&app, topo_dialog_lbl);
    assert!(topo_open_nodes.len() > 4);
    let topo_close_pt: (f32, f32) = find_visible_action_center(&app, topo_close_lbl)
        .expect("TopologyFullscreenModal must expose visible Close button");
    dispatch_click_with_frame_steps(&mut app, topo_close_pt.0, topo_close_pt.1);
    assert!(!state.get_topology_fullscreen_open().get_untracked());
    assert_fullscreen_fully_closed(&app);
    state.open_topology_fullscreen();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_topology_fullscreen_open().get_untracked());
    dispatch_escape_without_inner_click(&mut app);
    assert!(!state.get_topology_fullscreen_open().get_untracked());
    assert_fullscreen_fully_closed(&app);
    let topo_closed_before: Vec<(u32, u32)> =
        collect_dialog_subtree_snapshot(&app, topo_dialog_lbl);
    for idx in 0..3_usize {
        let _: bool = state.get_chat_messages().set(vec![ChatMessageData::new(
            format!("bg-topo-msg-{idx}"),
            ChatRole::Assistant,
            "Assistant".to_string(),
            "10:10".to_string(),
            format!("Background update #{idx}"),
        )]);
        state.select_topology_node(Some(format!("node-{idx}")));
        let _: FrameStats = app.step_frame().expect("step frame during closed topology");
    }
    let topo_closed_after: Vec<(u32, u32)> = collect_dialog_subtree_snapshot(&app, topo_dialog_lbl);
    assert_eq!(topo_closed_after, topo_closed_before);
    assert!(topo_closed_after.len() < topo_open_nodes.len());
    let mut usage_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = usage_ev
        .set_timestamp_epoch_secs(current_epoch_secs())
        .set_thread_id(state.get_active_thread_id().get_untracked())
        .set_thread_title("Chart Fullscreen Thread".to_string())
        .set_provider_name("OpenAI".to_string())
        .set_model_id("gpt-5".to_string())
        .set_prompt_tokens(1_200)
        .set_completion_tokens(300)
        .set_total_tokens(1_500)
        .set_elapsed_ms(400)
        .set_success(true);
    state.record_session_usage_event(usage_ev.clone());
    state.open_chart_fullscreen(AnalyticsFullscreenChartKind::TokenTrend);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_chart_fullscreen_open().get_untracked());
    let chart_open_nodes: Vec<(u32, u32)> = collect_dialog_subtree_snapshot(&app, chart_dialog_lbl);
    assert!(chart_open_nodes.len() > 4);
    let chart_close_pt: (f32, f32) = find_visible_action_center(&app, chart_close_lbl)
        .expect("ChartFullscreenModal must expose visible Close button");
    dispatch_click_with_frame_steps(&mut app, chart_close_pt.0, chart_close_pt.1);
    assert!(!state.get_chart_fullscreen_open().get_untracked());
    assert_fullscreen_fully_closed(&app);
    state.open_chart_fullscreen(AnalyticsFullscreenChartKind::TokenTrend);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_chart_fullscreen_open().get_untracked());
    dispatch_escape_without_inner_click(&mut app);
    assert!(!state.get_chart_fullscreen_open().get_untracked());
    assert_fullscreen_fully_closed(&app);
    let chart_closed_before: Vec<(u32, u32)> =
        collect_dialog_subtree_snapshot(&app, chart_dialog_lbl);
    for idx in 1..=3_u64 {
        let mut next_ev: SessionUsageEvent = usage_ev.clone();
        let _: &mut SessionUsageEvent = next_ev
            .set_timestamp_epoch_secs(current_epoch_secs().saturating_add(idx))
            .set_prompt_tokens(1_200 + idx * 100)
            .set_total_tokens(1_500 + idx * 100);
        state.record_session_usage_event(next_ev);
        let _: FrameStats = app.step_frame().expect("step frame during closed chart");
    }
    let chart_closed_after: Vec<(u32, u32)> =
        collect_dialog_subtree_snapshot(&app, chart_dialog_lbl);
    assert_eq!(chart_closed_after, chart_closed_before);
    assert!(chart_closed_after.len() < chart_open_nodes.len());
}
