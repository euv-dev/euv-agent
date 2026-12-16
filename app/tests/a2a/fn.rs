use super::*;

fn find_text_center_in_app(app: &App, label: &str) -> Option<(f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found: Option<(f32, f32)> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == label
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        found = Some((
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            found
        },
        None,
    )
}

fn scroll_text_into_view_and_click_a2a(app: &mut App, label: &str) {
    let found: Option<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut result: Option<(NodeId, Rect)> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == label
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        result = Some((nid, bounds));
                    }
                }
            }
            result
        },
        None,
    );
    let Some((nid, _)) = found else {
        return;
    };
    let scroll_ancestors: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<NodeId> {
            let mut out: Vec<NodeId> = Vec::new();
            let mut cur: Option<NodeId> = Some(nid);
            while let Some(id) = cur {
                let Some(n) = tree.get_node(id) else {
                    break;
                };
                if matches!(n.get_kind(), NodeKind::ScrollView) {
                    out.push(id);
                }
                cur = n.parent_id();
            }
            out.reverse();
            out
        },
        Vec::new(),
    );
    for scroll_id in scroll_ancestors.into_iter() {
        let pair: Option<(Rect, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| -> Option<(Rect, Rect)> {
                Some((
                    tree.node_screen_bounds(scroll_id)?,
                    tree.node_screen_bounds(nid)?,
                ))
            },
            None,
        );
        if let Some((sb, target_bounds)) = pair {
            let sx: f32 = sb.get_x() + sb.get_width() * 0.5;
            let sy: f32 = sb.get_y() + sb.get_height() * 0.5;
            let dx: f32 = target_bounds.get_x() + target_bounds.get_width() * 0.5 - sx;
            let dy: f32 = target_bounds.get_y() + target_bounds.get_height() * 0.5 - sy;
            if dx.abs() > 4.0 || dy.abs() > 4.0 {
                let wid: WindowId = app.get_window_state().get_id();
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse(sx, sy),
                ));
                app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
                let _: FrameStats = settle_app_animations(app);
            }
        }
    }
    if let Some((cx, cy)) = find_text_center_in_app(app, label) {
        click_point_in_app(app, cx, cy);
        let _: FrameStats = settle_app_animations(app);
    }
}

fn click_point_in_app(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

#[test]
fn a2a_slash_commands_server_lifecycle_and_async_discovery_send_work_end_to_end() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("a2a_slash_e2e");
    seed_sample_workspace(&ws);
    let (_app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        ws,
        PermissionMode::Yolo,
    )
    .expect("create app");
    assert!(!state.get_a2a_server_running().get_untracked());
    state.submit_user_input("/a2a start 0");
    assert!(state.get_a2a_server_running().get_untracked());
    let card_url: String = state.get_a2a_server_url().get_untracked();
    assert!(card_url.contains("/.well-known/agent.json"));
    let base_url: String = card_url
        .strip_suffix("/.well-known/agent.json")
        .unwrap_or(&card_url)
        .to_string();
    state.submit_user_input(&format!("/a2a add loopback {base_url}"));
    let mut discovered_card: bool = false;
    for _ in 0..80 {
        let _: bool = state.poll_voice_events();
        let peers: Vec<A2aPeerProfile> = state.get_a2a_peers().get_untracked();
        if peers
            .iter()
            .any(|p: &A2aPeerProfile| p.get_name() == "loopback" && p.try_get_card().is_some())
        {
            discovered_card = true;
            break;
        }
        sleep(Duration::from_millis(25));
    }
    assert!(discovered_card);
    state.submit_user_input("/a2a send loopback verify A2A streaming reply");
    let mut got_reply: bool = false;
    for _ in 0..80 {
        let _: bool = state.poll_voice_events();
        let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
        if msgs.iter().any(|m: &ChatMessageData| {
            m.get_role() == ChatRole::Assistant
                && m.get_content().contains("verify A2A streaming reply")
        }) {
            got_reply = true;
            break;
        }
        sleep(Duration::from_millis(25));
    }
    assert!(got_reply);
    assert!(!state.list_local_a2a_tasks().is_empty());
    state.submit_user_input("/a2a tasks");
    state.submit_user_input("/a2a status");
    state.submit_user_input("/a2a stop");
    assert!(!state.get_a2a_server_running().get_untracked());
}

#[test]
fn settings_peer_tab_a2a_section_renders_with_zero_ui_anomalies_on_mobile_and_desktop() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("a2a_settings_ui");
    seed_sample_workspace(&ws);
    let viewports: [(u32, u32); 2] = [(360, 800), (1280, 800)];
    for (vw, vh) in viewports.into_iter() {
        let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
            true,
            RenderMode::Software,
            vw,
            vh,
            1.0,
            ws.clone(),
            PermissionMode::Yolo,
        )
        .expect("create app");
        let _: A2aPeerProfile = state
            .add_or_update_a2a_peer("demo-agent", "http://127.0.0.1:9420", "")
            .expect("add peer");
        state.push_overlay(OverlayLayer::SettingsModal);
        let _: FrameStats = settle_app_animations(&mut app);
        scroll_text_into_view_and_click_a2a(&mut app, SET_TAB_EXTENSIONS);
        scroll_text_into_view_and_click_a2a(&mut app, SET_SEC_MCP_A2A_TITLE);
        assert!(
            find_text_center_in_app(&app, SET_SEC_A2A_TITLE).is_some(),
            "A2A Protocol section must render inside Settings Extensions & Sync tab at {vw}x{vh}"
        );
        let report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            report.get_error_count(),
            0,
            "A2A Settings Peer tab errors at {vw}x{vh}: {:?}",
            report.get_findings()
        );
        state.stop_local_a2a_server();
    }
}
