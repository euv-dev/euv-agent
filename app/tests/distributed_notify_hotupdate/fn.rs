use super::*;

#[test]
fn notification_click_deep_links_route_to_updates_voice_peer_and_chat() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("deep_link_notify");
    let state: AgentClientState = AgentClientState::initialize(
        dir.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert_eq!(
        state.release_update_notification_target(),
        AGENT_DEEP_LINK_UPDATES
    );
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_UPDATES));
    assert!(state.get_settings_modal_open().get_untracked());
    assert_eq!(state.get_settings_active_tab().get_untracked(), 0);
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_VOICE));
    assert!(!state.get_settings_modal_open().get_untracked());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_VOICE
    );
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_PEER));
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS
    );
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_CHAT));
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    state.show_clickable_notice("Update ready".to_string(), AGENT_DEEP_LINK_UPDATES);
    assert!(state.activate_export_notice_target());
    assert!(state.get_settings_modal_open().get_untracked());
    assert!(state.get_export_notice().get_untracked().is_empty());
    assert!(!state.activate_export_notice_target());
    assert!(!state.navigate_from_deep_link("https://unrelated.example.com"));
    assert!(AgentClientState::is_supported_qr_payload("ABCD-EFGH"));
    assert!(AgentClientState::is_supported_qr_payload(
        "euv-agent://signal?v=2&srv=https%3A%2F%2Fdevhub.vip&code=ABCD-EFGH"
    ));
    state.show_clickable_notice("Click update".to_string(), AGENT_DEEP_LINK_UPDATES);
    assert_eq!(
        state.get_export_notice_target().get_untracked(),
        AGENT_DEEP_LINK_UPDATES
    );
    state.show_plain_notice("Copied transcript".to_string());
    assert!(state.get_export_notice_target().get_untracked().is_empty());
    assert!(!state.activate_export_notice_target());
    state.push_overlay(OverlayLayer::CommandPalette);
    state.push_overlay(OverlayLayer::ExportModal);
    state.push_overlay(OverlayLayer::CodeViewer);
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_VOICE));
    assert!(!state.get_command_palette_open().get_untracked());
    assert!(!state.get_export_modal_open().get_untracked());
    assert!(!state.get_code_modal_open().get_untracked());
    assert!(state.get_overlay_stack().get_untracked().is_empty());
    state.push_overlay(OverlayLayer::CommandPalette);
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_UPDATES));
    assert!(!state.get_command_palette_open().get_untracked());
    assert!(state.get_settings_modal_open().get_untracked());
    assert_eq!(
        parse_progress_percent_from_text("42% (28 / 67 MB)"),
        Some(42)
    );
    assert_eq!(parse_progress_percent_from_text("100% done"), Some(100));
    assert_eq!(parse_progress_percent_from_text("Downloading..."), None);
    let captured: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let cap_clone: Arc<Mutex<Vec<(String, String)>>> = Arc::clone(&captured);
    OmniMemoryStore::set_notification_handler(Some(Arc::new(
        move |title: &str, body: &str| -> bool {
            if let Ok(mut guard) = cap_clone.lock() {
                guard.push((title.to_string(), body.to_string()));
            }
            true
        },
    )));
    let notify_call: LlmToolCall = LlmToolCall::new(
        "notify-1".to_string(),
        TOOL_SEND_NOTIFICATION.to_string(),
        r#"{"title":"Agent Done","body":"Task finished"}"#.to_string(),
    );
    let (notify_out, notify_mutated, notify_approval): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(state.get_engine(), &notify_call);
    OmniMemoryStore::set_notification_handler(None);
    assert!(!notify_mutated);
    assert!(notify_approval.is_none());
    let notify_json: Value = from_str(&notify_out).unwrap();
    assert_eq!(
        notify_json.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        notify_json.get("sent").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    let recorded: Vec<(String, String)> = captured.lock().unwrap().clone();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].0, "Agent Done");
    assert_eq!(recorded[0].1, "Task finished");
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn signal_mesh_client_control_qr_dispatch_and_hot_update_url_matching() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("signal_mesh_hot_upd");
    let state: AgentClientState = AgentClientState::initialize(
        dir.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_signaling_server_url(),
        DEFAULT_SIGNALING_SERVER_URL
    );
    let set_srv: Value = state
        .execute_client_control_action(ClientControlAction::SignalMeshControl {
            op: "set_server".to_string(),
            server_url: Some("https://devhub.vip/".to_string()),
            topology_mode: None,
            network_name: None,
            role: None,
            max_nodes: None,
            join_code: None,
            scope: None,
            target_node_id: None,
            target_role: None,
            message: None,
        })
        .unwrap();
    assert_eq!(
        set_srv.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        set_srv.get("server_url").and_then(|v: &Value| v.as_str()),
        Some("https://devhub.vip")
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "set_server".to_string(),
                server_url: Some("ftp://invalid".to_string()),
                topology_mode: None,
                network_name: None,
                role: None,
                max_nodes: None,
                join_code: None,
                scope: None,
                target_node_id: None,
                target_role: None,
                message: None,
            })
            .is_err()
    );
    let status_val: Value = state
        .execute_client_control_action(ClientControlAction::SignalMeshControl {
            op: "status".to_string(),
            server_url: None,
            topology_mode: None,
            network_name: None,
            role: None,
            max_nodes: None,
            join_code: None,
            scope: None,
            target_node_id: None,
            target_role: None,
            message: None,
        })
        .unwrap();
    assert_eq!(
        status_val
            .get("connected")
            .and_then(|v: &Value| v.as_bool()),
        Some(false)
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "join".to_string(),
                server_url: None,
                topology_mode: None,
                network_name: None,
                role: Some("agent".to_string()),
                max_nodes: None,
                join_code: Some(String::new()),
                scope: None,
                target_node_id: None,
                target_role: None,
                message: None,
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "reconnect".to_string(),
                server_url: None,
                topology_mode: None,
                network_name: None,
                role: None,
                max_nodes: None,
                join_code: None,
                scope: None,
                target_node_id: None,
                target_role: None,
                message: None,
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "create_invite".to_string(),
                server_url: None,
                topology_mode: None,
                network_name: None,
                role: Some("worker".to_string()),
                max_nodes: None,
                join_code: None,
                scope: None,
                target_node_id: None,
                target_role: None,
                message: None,
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "topology".to_string(),
                server_url: None,
                topology_mode: None,
                network_name: None,
                role: None,
                max_nodes: None,
                join_code: None,
                scope: None,
                target_node_id: None,
                target_role: None,
                message: None,
            })
            .is_err()
    );
    let health_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let health_addr: SocketAddr = health_listener.local_addr().unwrap();
    let health_server: JoinHandle<()> = spawn(move || {
        let Ok((mut stream, _)) = health_listener.accept() else {
            return;
        };
        let mut buf: [u8; 512] = [0u8; 512];
        let _: io::Result<usize> = stream.read(&mut buf);
        let body: &str = r#"{"ok":true,"protocol":"euv-signal/v2","version":"0.77.15","active_networks":2,"active_nodes":5,"max_nodes_per_network":32,"idle_ttl_secs":3600,"reconnect_grace_secs":120,"supported_topologies":["direct","hub_spoke","mesh","hybrid"]}"#;
        let resp: String = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _: io::Result<()> = stream.write_all(resp.as_bytes());
        let _: io::Result<()> = stream.flush();
    });
    let health_res: Value = state
        .execute_client_control_action(ClientControlAction::SignalMeshControl {
            op: "health".to_string(),
            server_url: Some(format!("http://{health_addr}")),
            topology_mode: None,
            network_name: None,
            role: None,
            max_nodes: None,
            join_code: None,
            scope: None,
            target_node_id: None,
            target_role: None,
            message: None,
        })
        .unwrap();
    health_server.join().unwrap();
    assert_eq!(
        health_res.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        health_res
            .get("result")
            .and_then(|r: &Value| r.get("active_networks"))
            .and_then(|n: &Value| n.as_u64()),
        Some(2)
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "relay".to_string(),
                server_url: None,
                topology_mode: None,
                network_name: None,
                role: None,
                max_nodes: None,
                join_code: None,
                scope: Some("broadcast".to_string()),
                target_node_id: None,
                target_role: None,
                message: Some("hello mesh".to_string()),
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "kick".to_string(),
                server_url: None,
                topology_mode: None,
                network_name: None,
                role: None,
                max_nodes: None,
                join_code: None,
                scope: None,
                target_node_id: Some("peer-2".to_string()),
                target_role: None,
                message: None,
            })
            .is_err()
    );
    let leave_res: Value = state
        .execute_client_control_action(ClientControlAction::SignalMeshControl {
            op: "leave".to_string(),
            server_url: None,
            topology_mode: None,
            network_name: None,
            role: None,
            max_nodes: None,
            join_code: None,
            scope: None,
            target_node_id: None,
            target_role: None,
            message: None,
        })
        .unwrap();
    assert_eq!(
        leave_res.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    let close_res: Value = state
        .execute_client_control_action(ClientControlAction::SignalMeshControl {
            op: "close".to_string(),
            server_url: None,
            topology_mode: None,
            network_name: None,
            role: None,
            max_nodes: None,
            join_code: None,
            scope: None,
            target_node_id: None,
            target_role: None,
            message: None,
        })
        .unwrap();
    assert_eq!(
        close_res.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "unknown_op".to_string(),
                server_url: None,
                topology_mode: None,
                network_name: None,
                role: None,
                max_nodes: None,
                join_code: None,
                scope: None,
                target_node_id: None,
                target_role: None,
                message: None,
            })
            .is_err()
    );
    state.configure_hot_update_endpoint("http://localhost:8787/", "euv-agent", "dev");
    let prefs: UserPreferences = state.get_user_preferences().get_untracked();
    assert_eq!(prefs.get_hot_update_url(), "http://localhost:8787");
    assert_eq!(prefs.get_hot_update_project(), "euv-agent");
    assert_eq!(prefs.get_hot_update_channel(), "dev");
    let mut evt: ReleaseActivatedEvent = ReleaseActivatedEvent::default();
    let _: &mut ReleaseActivatedEvent = evt
        .set_project("euv-agent".to_string())
        .set_channel("dev".to_string())
        .set_server_url("http://127.0.0.1:8787".to_string())
        .set_advertised_urls(vec!["http://localhost:8787".to_string()]);
    assert!(AgentClientState::hot_update_url_matches_event(
        "http://localhost:8787",
        &evt
    ));
    assert!(!AgentClientState::hot_update_url_matches_event(
        "http://localhost:9999",
        &evt
    ));
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn distributed_signal_server_messages_topology_rendering_and_guest_deep_links() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("signal_topo_ui");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        2800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    fn make_node(id: &str, name: &str, role: SignalNodeRole, online: bool) -> SignalNodeInfo {
        let mut meta: SignalNodeMetadata = SignalNodeMetadata::default();
        let _: &mut SignalNodeMetadata = meta
            .set_device_id(format!("dev-{id}"))
            .set_device_name(name.to_string());
        SignalNodeInfo::new(
            id.to_string(),
            role,
            online,
            meta,
            1_700_000_000_000,
            1_700_000_000_000,
        )
    }
    let nodes: Vec<SignalNodeInfo> = vec![
        make_node("node-hub", "Mac Hub", SignalNodeRole::Hub, true),
        make_node("node-agent", "Linux Agent", SignalNodeRole::Agent, true),
        make_node("node-worker", "GPU Worker", SignalNodeRole::Worker, true),
        make_node(
            "node-ctrl",
            "iPhone Ctrl",
            SignalNodeRole::Controller,
            false,
        ),
        make_node("node-relay", "Edge Relay", SignalNodeRole::Relay, true),
    ];
    let edges: Vec<SignalTopologyEdge> = vec![
        SignalTopologyEdge::new(
            "node-hub".to_string(),
            "node-agent".to_string(),
            SignalLinkTransport::DirectLan,
            Some(2),
            true,
            1_700_000_000_000,
        ),
        SignalTopologyEdge::new(
            "node-hub".to_string(),
            "node-worker".to_string(),
            SignalLinkTransport::WebRtc,
            Some(14),
            true,
            1_700_000_000_000,
        ),
        SignalTopologyEdge::new(
            "node-agent".to_string(),
            "node-relay".to_string(),
            SignalLinkTransport::SignalRelay,
            Some(32),
            true,
            1_700_000_000_000,
        ),
        SignalTopologyEdge::new(
            "ghost-from".to_string(),
            "node-hub".to_string(),
            SignalLinkTransport::SignalRelay,
            None,
            false,
            1_700_000_000_000,
        ),
        SignalTopologyEdge::new(
            "node-hub".to_string(),
            "ghost-to".to_string(),
            SignalLinkTransport::SignalRelay,
            None,
            false,
            1_700_000_000_000,
        ),
    ];
    fn make_topo(
        nodes: &[SignalNodeInfo],
        edges: &[SignalTopologyEdge],
        mode: SignalTopologyMode,
    ) -> SignalTopologySnapshot {
        let mut topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
        let _: &mut SignalTopologySnapshot = topo
            .set_network_id("net-alpha".to_string())
            .set_network_name(Some("Alpha Mesh".to_string()))
            .set_topology_mode(mode)
            .set_epoch(3)
            .set_max_nodes(16)
            .set_hub_node_id("node-hub".to_string())
            .set_nodes(nodes.to_vec())
            .set_edges(edges.to_vec())
            .set_expires_at_ms(1_800_000_000_000);
        topo
    }
    let invite: SignalInviteInfo = SignalInviteInfo::new(
        "inv-1".to_string(),
        "ABCD-EFGH".to_string(),
        "sec-256".to_string(),
        vec![SignalNodeRole::Agent, SignalNodeRole::Worker],
        10,
        9,
        1_800_000_000_000,
    );
    state.apply_signal_server_message(SignalServerMessage::NetworkCreated {
        network_id: "net-alpha".to_string(),
        node_id: "node-hub".to_string(),
        node_secret: "secret-hub".to_string(),
        role: SignalNodeRole::Hub,
        invite: invite.clone(),
        topology: make_topo(&nodes, &edges, SignalTopologyMode::HubSpoke),
    });
    assert!(state.get_signal_connected().get_untracked());
    assert_eq!(state.get_signal_join_code().get_untracked(), "ABCD-EFGH");
    assert!(
        state
            .get_signal_invite_qr_matrix()
            .get_untracked()
            .is_some()
    );
    assert_eq!(state.get_signal_saved_networks().get_untracked().len(), 1);
    assert_eq!(
        state
            .signal_status_json()
            .get("node_count")
            .and_then(|v: &Value| v.as_u64()),
        Some(5)
    );
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_PEER));
    state.apply_signal_server_message(SignalServerMessage::TopologyUpdated {
        topology: make_topo(&[], &[], SignalTopologyMode::Mesh),
    });
    let _: FrameStats = settle_app_animations(&mut app);
    state.apply_signal_server_message(SignalServerMessage::TopologyUpdated {
        topology: make_topo(&nodes[..1], &[], SignalTopologyMode::Mesh),
    });
    let _: FrameStats = settle_app_animations(&mut app);
    for mode in [
        SignalTopologyMode::Direct,
        SignalTopologyMode::HubSpoke,
        SignalTopologyMode::Mesh,
        SignalTopologyMode::Hybrid,
    ] {
        state.apply_signal_server_message(SignalServerMessage::TopologyUpdated {
            topology: make_topo(&nodes, &edges, mode),
        });
        let stats: FrameStats = settle_app_animations(&mut app);
        assert_ne!(stats.get_frame_hash(), 0);
    }
    state.apply_signal_server_message(SignalServerMessage::NodeJoined {
        network_id: "net-alpha".to_string(),
        epoch: 4,
        node: make_node("node-new", "New Node", SignalNodeRole::Agent, true),
    });
    state.apply_signal_server_message(SignalServerMessage::NodeLeft {
        network_id: "net-alpha".to_string(),
        epoch: 5,
        node_id: "node-new".to_string(),
        role: SignalNodeRole::Agent,
        device_id: "dev-node-new".to_string(),
        reason: "left".to_string(),
    });
    state.apply_signal_server_message(SignalServerMessage::InviteCreated {
        network_id: "net-alpha".to_string(),
        invite: SignalInviteInfo::new(
            "inv-2".to_string(),
            "JKLM-NPQR".to_string(),
            "sec-2".to_string(),
            Vec::new(),
            5,
            5,
            1_800_000_000_000,
        ),
    });
    assert_eq!(state.get_signal_join_code().get_untracked(), "JKLM-NPQR");
    state.apply_signal_server_message(SignalServerMessage::Relay {
        network_id: "net-alpha".to_string(),
        epoch: 5,
        seq: 1,
        scope: SignalRouteScope::Broadcast,
        from_node_id: "node-agent".to_string(),
        from_role: SignalNodeRole::Agent,
        from_device_id: "dev-node-agent".to_string(),
        to_node_id: "node-hub".to_string(),
        server_ts_ms: 1_700_000_001_000,
        ttl: 3,
        hop_path: vec!["node-agent".to_string()],
        msg_id: Some("m1".to_string()),
        correlation_id: None,
        encoding: None,
        payload: json!({"text": "build green"}),
    });
    state.apply_signal_server_message(SignalServerMessage::Relay {
        network_id: "net-alpha".to_string(),
        epoch: 5,
        seq: 2,
        scope: SignalRouteScope::Unicast,
        from_node_id: "node-worker".to_string(),
        from_role: SignalNodeRole::Worker,
        from_device_id: "dev-node-worker".to_string(),
        to_node_id: "node-hub".to_string(),
        server_ts_ms: 1_700_000_002_000,
        ttl: 3,
        hop_path: vec!["node-worker".to_string()],
        msg_id: Some("m2".to_string()),
        correlation_id: None,
        encoding: None,
        payload: json!("plain-relay-msg"),
    });
    assert_eq!(state.get_signal_relay_log().get_untracked().len(), 2);
    state.apply_signal_server_message(SignalServerMessage::Error {
        code: "rate_limited".to_string(),
        message: "slow down".to_string(),
        network_id: Some("net-alpha".to_string()),
    });
    state.on_signal_transport_error("socket reset".to_string());
    state.apply_signal_server_message(SignalServerMessage::Authenticated {
        network_id: "net-alpha".to_string(),
        node_id: "node-hub".to_string(),
        role: SignalNodeRole::Hub,
        topology: make_topo(&nodes, &edges, SignalTopologyMode::Mesh),
    });
    state.apply_signal_server_message(SignalServerMessage::NetworkJoined {
        network_id: "net-alpha".to_string(),
        node_id: "node-agent".to_string(),
        node_secret: "secret-agent".to_string(),
        role: SignalNodeRole::Agent,
        topology: make_topo(&nodes, &edges, SignalTopologyMode::Mesh),
    });
    state.apply_signal_server_message(SignalServerMessage::TopologySnapshot {
        topology: make_topo(&nodes, &edges, SignalTopologyMode::Mesh),
    });
    state.apply_signal_server_message(SignalServerMessage::NetworkClosed {
        network_id: "net-alpha".to_string(),
        reason: "hub_closed".to_string(),
    });
    assert!(!state.get_signal_connected().get_untracked());
    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_UPDATES));
    let upd_stats: FrameStats = settle_app_animations(&mut app);
    assert_ne!(upd_stats.get_frame_hash(), 0);
    let mut guest_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = guest_init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(1.0)
        .set_platform_name("macos".to_string())
        .set_locale("en".to_string())
        .set_app_version("0.10.6".to_string());
    let mut guest: AgentGuestApp = AgentGuestApp::init(guest_init);
    guest.set_dirty(false);
    guest.handle_event(GuestHostEvent::System(SystemEvent::DeepLink(
        AGENT_DEEP_LINK_PEER.to_string(),
    )));
    assert!(guest.get_dirty());
    guest.set_dirty(false);
    guest.handle_event(GuestHostEvent::System(SystemEvent::DeepLink(
        AGENT_DEEP_LINK_UPDATES.to_string(),
    )));
    assert!(guest.get_dirty());
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn desktop_signal_poll_idle_sleep_device_id_reconnect_and_bare_code_preserve_custom_server() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("signal_poll_reconnect");
    let state: AgentClientState = AgentClientState::initialize(
        dir.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    fn read_client_frame(stream: &mut TcpStream) -> Option<(u8, Vec<u8>)> {
        let mut head: [u8; 2] = [0u8; 2];
        stream.read_exact(&mut head).ok()?;
        let op: u8 = head[0] & 0x0F;
        let masked: bool = (head[1] & 0x80) != 0;
        let len_code: u8 = head[1] & 0x7F;
        let payload_len: usize = if len_code < 126 {
            usize::from(len_code)
        } else if len_code == 126 {
            let mut ext: [u8; 2] = [0u8; 2];
            stream.read_exact(&mut ext).ok()?;
            usize::from(u16::from_be_bytes(ext))
        } else {
            let mut ext: [u8; 8] = [0u8; 8];
            stream.read_exact(&mut ext).ok()?;
            u64::from_be_bytes(ext) as usize
        };
        let mut mask: [u8; 4] = [0u8; 4];
        if masked {
            stream.read_exact(&mut mask).ok()?;
        }
        let mut payload: Vec<u8> = vec![0u8; payload_len];
        stream.read_exact(&mut payload).ok()?;
        if masked {
            for (idx, byte) in payload.iter_mut().enumerate() {
                *byte ^= mask[idx % 4];
            }
        }
        Some((op, payload))
    }
    fn write_server_frame(stream: &mut TcpStream, opcode: u8, payload: &[u8]) {
        let mut frame: Vec<u8> = Vec::with_capacity(payload.len() + 10);
        frame.push(0x80 | (opcode & 0x0F));
        if payload.len() < 126 {
            frame.push(payload.len() as u8);
        } else {
            frame.push(126);
            frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        }
        frame.extend_from_slice(payload);
        stream.write_all(&frame).unwrap();
        stream.flush().unwrap();
    }
    fn accept_ws(listener: &TcpListener) -> TcpStream {
        let (mut stream, _): (TcpStream, SocketAddr) = listener.accept().unwrap();
        let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut req_buf: Vec<u8> = Vec::new();
        let mut chunk: [u8; 256] = [0u8; 256];
        loop {
            let n: usize = stream.read(&mut chunk).unwrap();
            req_buf.extend_from_slice(&chunk[..n]);
            if req_buf.windows(4).any(|w: &[u8]| w == b"\r\n\r\n") {
                break;
            }
        }
        let req_text: String = String::from_utf8_lossy(&req_buf).into_owned();
        let ws_key: String = req_text
            .lines()
            .find_map(|line: &str| {
                let (k, v): (&str, &str) = line.split_once(':')?;
                if k.trim().eq_ignore_ascii_case("sec-websocket-key") {
                    Some(v.trim().to_string())
                } else {
                    None
                }
            })
            .unwrap();
        let accept: String = SignalMeshClient::compute_ws_accept_key(&ws_key);
        let resp: String = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        stream.write_all(resp.as_bytes()).unwrap();
        stream.flush().unwrap();
        stream
    }
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let recorded_auth_device_id: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let auth_dev_clone: Arc<Mutex<String>> = Arc::clone(&recorded_auth_device_id);
    let saw_net_secret_join: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let net_sec_flag: Arc<AtomicBool> = Arc::clone(&saw_net_secret_join);
    let server: JoinHandle<()> = spawn(move || {
        let mut s1: TcpStream = accept_ws(&listener);
        let (_, p1): (u8, Vec<u8>) = read_client_frame(&mut s1).unwrap();
        let msg1: SignalClientMessage = from_str(&String::from_utf8_lossy(&p1)).unwrap();
        let joined_device_id: String = match msg1 {
            SignalClientMessage::JoinNetwork {
                join_code,
                device_id,
                ..
            } => {
                assert_eq!(join_code.as_deref(), Some("9K3M-7P2Q"));
                device_id
            }
            other => panic!("expected JoinNetwork, got {other:?}"),
        };
        let mut meta: SignalNodeMetadata = SignalNodeMetadata::default();
        let _: &mut SignalNodeMetadata = meta
            .set_device_id(joined_device_id)
            .set_device_name("Mac Studio".to_string());
        let node: SignalNodeInfo = SignalNodeInfo::new(
            "node-assigned-99".to_string(),
            SignalNodeRole::Agent,
            true,
            meta,
            1_700_000_000_000,
            1_700_000_000_000,
        );
        let mut topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
        let _: &mut SignalTopologySnapshot = topo
            .set_network_id("net-custom-srv".to_string())
            .set_network_name(Some("Custom Mesh".to_string()))
            .set_topology_mode(SignalTopologyMode::Mesh)
            .set_epoch(1)
            .set_max_nodes(16)
            .set_nodes(vec![node]);
        let joined_resp: SignalServerMessage = SignalServerMessage::NetworkJoined {
            network_id: "net-custom-srv".to_string(),
            node_id: "node-assigned-99".to_string(),
            node_secret: "secret-assigned-99".to_string(),
            role: SignalNodeRole::Agent,
            topology: topo.clone(),
        };
        let joined_json: String = to_string(&joined_resp).unwrap();
        write_server_frame(&mut s1, 0x1, joined_json.as_bytes());
        let _: Option<(u8, Vec<u8>)> = read_client_frame(&mut s1);
        drop(s1);

        let mut s2: TcpStream = accept_ws(&listener);
        let (_, p2): (u8, Vec<u8>) = read_client_frame(&mut s2).unwrap();
        let msg2: SignalClientMessage = from_str(&String::from_utf8_lossy(&p2)).unwrap();
        if let SignalClientMessage::Auth {
            node_id,
            secret,
            device_id,
            ..
        } = msg2
        {
            assert_eq!(node_id, "node-assigned-99");
            assert_eq!(secret, "secret-assigned-99");
            if let Ok(mut guard) = auth_dev_clone.lock() {
                *guard = device_id;
            }
        } else {
            panic!("expected Auth on reconnect");
        }
        let authed: SignalServerMessage = SignalServerMessage::Authenticated {
            network_id: "net-custom-srv".to_string(),
            node_id: "node-assigned-99".to_string(),
            role: SignalNodeRole::Agent,
            topology: topo,
        };
        let authed_json: String = to_string(&authed).unwrap();
        write_server_frame(&mut s2, 0x1, authed_json.as_bytes());
        let _: Option<(u8, Vec<u8>)> = read_client_frame(&mut s2);
        drop(s2);

        let mut s3: TcpStream = accept_ws(&listener);
        let (_, p3): (u8, Vec<u8>) = read_client_frame(&mut s3).unwrap();
        let msg3: SignalClientMessage = from_str(&String::from_utf8_lossy(&p3)).unwrap();
        if let SignalClientMessage::JoinNetwork {
            join_code,
            network_id,
            join_secret,
            ..
        } = msg3
            && join_code.is_none()
            && network_id.as_deref() == Some("net-qr-only")
            && join_secret.as_deref() == Some("sec-qr-256")
        {
            net_sec_flag.store(true, Ordering::Release);
        }
        let _: Option<(u8, Vec<u8>)> = read_client_frame(&mut s3);
    });
    let custom_srv: String = format!("http://{addr}");
    let _: String = state.set_signaling_server_url(&custom_srv).unwrap();
    let qr_outcome: QrScanDispatchOutcome = state.handle_scanned_qr_payload("9K3M-7P2Q").unwrap();
    assert_eq!(qr_outcome, QrScanDispatchOutcome::DistributedSignalStarted);
    assert_eq!(
        state.get_signal_server_url_input().get_untracked(),
        custom_srv
    );
    assert!(state.has_active_background_work());
    assert!(state.has_pending_mobile_runtime_work());
    for _ in 0..80 {
        state.poll_runtime_background_ticks();
        if state.get_signal_connected().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(state.get_signal_connected().get_untracked());
    let saved_profiles: Vec<SavedSignalNetworkProfile> =
        state.get_signal_saved_networks().get_untracked();
    assert_eq!(saved_profiles.len(), 1);
    assert_eq!(saved_profiles[0].get_node_id(), "node-assigned-99");
    assert_ne!(saved_profiles[0].get_device_id(), "node-assigned-99");
    assert!(saved_profiles[0].get_device_id().starts_with("euv-node-"));
    let expected_device_id: String = saved_profiles[0].get_device_id().clone();
    state.stop_signal_session();
    assert!(!state.get_signal_connected().get_untracked());

    state
        .reconnect_saved_signal_network("net-custom-srv")
        .unwrap();
    for _ in 0..80 {
        state.poll_runtime_background_ticks();
        if state.get_signal_connected().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(state.get_signal_connected().get_untracked());
    assert_eq!(
        recorded_auth_device_id.lock().unwrap().as_str(),
        expected_device_id.as_str()
    );
    state.stop_signal_session();

    let mut deep_payload: SignalInviteQrPayload = SignalInviteQrPayload::default();
    let _: &mut SignalInviteQrPayload = deep_payload
        .set_server_url(custom_srv)
        .set_network_id("net-qr-only".to_string())
        .set_join_secret("sec-qr-256".to_string());
    let deep_link_uri: String = deep_payload.to_signal_uri();
    assert!(!deep_link_uri.contains("code="));
    assert!(state.navigate_from_deep_link(&deep_link_uri));
    for _ in 0..80 {
        if saw_net_secret_join.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(saw_net_secret_join.load(Ordering::Acquire));
    state.stop_signal_session();
    server.join().unwrap();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn hot_update_cli_parity_env_keys_proxy_disconnect_safe_poll_chat_inset_and_web_f3() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let prev_signing: Option<String> = env::var("EUV_UPDATE_SIGNING_KEY").ok();
    let prev_legacy: Option<String> = env::var("EUV_OTA_SIGNING_KEY").ok();
    let prev_proxy: Option<String> = env::var("EUV_PROXY_URL").ok();
    let prev_cache: Option<String> = env::var("EUV_UPDATE_CACHE_DIR").ok();
    let prev_url: Option<String> = env::var("EUV_UPDATE_URL").ok();
    unsafe {
        env::remove_var("EUV_UPDATE_SIGNING_KEY");
        env::remove_var("EUV_OTA_SIGNING_KEY");
        env::remove_var("EUV_PROXY_URL");
        env::remove_var("EUV_UPDATE_CACHE_DIR");
        env::remove_var("EUV_UPDATE_URL");
    }
    assert_eq!(resolve_hot_update_verify_key(), b"euv-dev-ota-key-2026");
    unsafe {
        env::set_var("EUV_OTA_SIGNING_KEY", "legacy-key-1");
    }
    assert_eq!(resolve_hot_update_verify_key(), b"legacy-key-1");
    unsafe {
        env::set_var("EUV_UPDATE_SIGNING_KEY", "primary-cli-key-2");
        env::set_var("EUV_PROXY_URL", "http://127.0.0.1:7890/");
        env::set_var("EUV_UPDATE_CACHE_DIR", "/tmp/euv-agent-hot-cache-test");
        env::set_var("EUV_UPDATE_URL", "http://127.0.0.1:8787");
    }
    assert_eq!(resolve_hot_update_verify_key(), b"primary-cli-key-2");
    let cfg: UpdateClientConfig = build_hot_update_client_config(
        "http://127.0.0.1:8787".to_string(),
        "euv-agent".to_string(),
        "dev".to_string(),
        resolve_hot_update_verify_key(),
    );
    assert!(cfg.get_host_abi() >= 2);
    assert!(cfg.get_max_artifact_bytes() > 0);
    assert!(cfg.get_http_timeout_ms() > 0);
    assert!(cfg.get_mailbox_capacity() > 0);
    assert_eq!(cfg.proxy_url_str(), Some("http://127.0.0.1:7890"));
    assert_eq!(
        cfg.cache_dir_path(),
        Some(Path::new("/tmp/euv-agent-hot-cache-test"))
    );

    let ws: PathBuf = make_app_temp_dir("hot_upd_parity_ws");
    seed_sample_workspace(&ws);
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
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    state.configure_hot_update_endpoint("", "euv-agent", "dev");
    assert!(!hub.is_hot_updates_connected());
    assert!(!state.connect_configured_hot_updates());
    assert!(!hub.is_hot_updates_connected());
    let mut live_status: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = live_status.set_connected(true).set_active_release_seq(7);
    hub.update_hot_update_status(live_status);
    assert!(state.has_active_background_work());
    assert!(state.has_pending_mobile_runtime_work());
    assert!(state.poll_release_updater());
    assert_eq!(
        state.get_export_notice_target().get_untracked(),
        AGENT_DEEP_LINK_UPDATES
    );
    assert!(state.get_hot_update_status().get_untracked().contains("r7"));
    state.configure_hot_update_endpoint("", "euv-agent", "dev");

    let _: FrameStats = settle_app_animations(&mut app);
    let has_zero_inset_stream: bool = app.get_context().get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                let lay: LayoutStyle = node.style_ref().get_layout();
                lay.get_flex_direction() == FlexDirection::Column
                    && lay.get_width() == Length::Percent(100.0)
                    && lay.get_padding() == Edges::new(0.0, 0.0, 0.0, 0.0)
                    && lay.get_row_gap() > 0.0
            })
        },
        false,
    );
    assert!(has_zero_inset_stream);
    assert_eq!(map_web_dom_key("F3", "F3"), KeyCode::F3);
    assert_eq!(map_web_dom_key("F3", ""), KeyCode::F3);

    unsafe {
        match prev_signing {
            Some(v) => env::set_var("EUV_UPDATE_SIGNING_KEY", v),
            None => env::remove_var("EUV_UPDATE_SIGNING_KEY"),
        }
        match prev_legacy {
            Some(v) => env::set_var("EUV_OTA_SIGNING_KEY", v),
            None => env::remove_var("EUV_OTA_SIGNING_KEY"),
        }
        match prev_proxy {
            Some(v) => env::set_var("EUV_PROXY_URL", v),
            None => env::remove_var("EUV_PROXY_URL"),
        }
        match prev_cache {
            Some(v) => env::set_var("EUV_UPDATE_CACHE_DIR", v),
            None => env::remove_var("EUV_UPDATE_CACHE_DIR"),
        }
        match prev_url {
            Some(v) => env::set_var("EUV_UPDATE_URL", v),
            None => env::remove_var("EUV_UPDATE_URL"),
        }
    }
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn signal_mesh_ui_buttons_live_ops_helpers_and_guest_fallback_coverage() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    assert_eq!(parse_progress_percent_from_text("% no digits"), None);
    assert_eq!(parse_progress_percent_from_text("150%"), Some(100));
    assert_eq!(
        resolve_signal_store_path(Path::new("config.json")),
        PathBuf::from(".").join(SIGNAL_STORE_FILE_NAME)
    );
    for idx in 0..=4usize {
        let mode: SignalTopologyMode = signal_topology_mode_from_index(idx);
        assert!(signal_topology_mode_index(mode) <= 3);
    }
    for idx in 0..=5usize {
        let role: SignalNodeRole = signal_node_role_from_index(idx);
        assert!(signal_node_role_index(role) <= 4);
    }
    for plat in [
        DevicePlatform::MacOs,
        DevicePlatform::Linux,
        DevicePlatform::Windows,
        DevicePlatform::Android,
        DevicePlatform::Ios,
        DevicePlatform::IpadOs,
        DevicePlatform::HarmonyOs,
        DevicePlatform::Web,
    ] {
        assert!(!signal_platform_tag(plat).is_empty());
    }
    assert!(parse_agent_deep_link("euv-agent:///").is_none());
    assert_eq!(
        parse_signal_topology_mode(Some("direct")),
        SignalTopologyMode::Direct
    );
    assert_eq!(parse_signal_topology_mode(None), SignalTopologyMode::Mesh);
    assert_eq!(
        parse_signal_node_role(Some("worker"), SignalNodeRole::Agent),
        SignalNodeRole::Worker
    );
    assert_eq!(
        parse_signal_route_scope(Some("unicast"), false, false),
        SignalRouteScope::Unicast
    );
    assert_eq!(
        parse_signal_route_scope(Some("role"), false, false),
        SignalRouteScope::Role
    );
    assert_eq!(
        parse_signal_route_scope(Some("broadcast"), false, false),
        SignalRouteScope::Broadcast
    );
    assert_eq!(
        parse_signal_route_scope(Some("hub"), false, false),
        SignalRouteScope::Hub
    );
    assert_eq!(
        parse_signal_route_scope(None, true, false),
        SignalRouteScope::Unicast
    );
    assert_eq!(
        parse_signal_route_scope(None, false, true),
        SignalRouteScope::Role
    );
    assert_eq!(
        parse_signal_route_scope(None, false, false),
        SignalRouteScope::Broadcast
    );
    assert_eq!(summarize_signal_relay_payload(&json!({"text": "hi"})), "hi");
    assert_eq!(summarize_signal_relay_payload(&json!("raw")), "raw");
    assert_eq!(summarize_signal_relay_payload(&json!(42)), "42");

    let prev_proj: Option<String> = env::var("EUV_UPDATE_PROJECT").ok();
    let prev_chan: Option<String> = env::var("EUV_UPDATE_CHANNEL").ok();
    let prev_proxy: Option<String> = env::var("EUV_PROXY_URL").ok();
    let prev_https: Option<String> = env::var("HTTPS_PROXY").ok();
    let prev_http: Option<String> = env::var("HTTP_PROXY").ok();
    unsafe {
        env::set_var("EUV_UPDATE_PROJECT", "custom-proj");
        env::set_var("EUV_UPDATE_CHANNEL", "beta");
        env::remove_var("EUV_PROXY_URL");
        env::set_var("HTTPS_PROXY", "http://127.0.0.1:8118/");
        env::remove_var("HTTP_PROXY");
    }
    assert_eq!(
        resolve_hot_update_env_project().as_deref(),
        Some("custom-proj")
    );
    assert_eq!(resolve_hot_update_env_channel().as_deref(), Some("beta"));
    assert_eq!(
        resolve_hot_update_env_proxy_url().as_deref(),
        Some("http://127.0.0.1:8118")
    );
    unsafe {
        match prev_proj {
            Some(v) => env::set_var("EUV_UPDATE_PROJECT", v),
            None => env::remove_var("EUV_UPDATE_PROJECT"),
        }
        match prev_chan {
            Some(v) => env::set_var("EUV_UPDATE_CHANNEL", v),
            None => env::remove_var("EUV_UPDATE_CHANNEL"),
        }
        match prev_proxy {
            Some(v) => env::set_var("EUV_PROXY_URL", v),
            None => env::remove_var("EUV_PROXY_URL"),
        }
        match prev_https {
            Some(v) => env::set_var("HTTPS_PROXY", v),
            None => env::remove_var("HTTPS_PROXY"),
        }
        match prev_http {
            Some(v) => env::set_var("HTTP_PROXY", v),
            None => env::remove_var("HTTP_PROXY"),
        }
    }

    let mut fallback_guest: AgentGuestApp = AgentGuestApp::init(GuestHostInit::default());
    fallback_guest.agent_state = None;
    fallback_guest.app = None;
    for uri in [
        AGENT_DEEP_LINK_VOICE,
        AGENT_DEEP_LINK_PEER,
        "euv-agent://signal?v=2&code=ABCD-EF23",
        AGENT_DEEP_LINK_CHAT,
        "euv-agent://unknown",
    ] {
        fallback_guest.set_dirty(false);
        fallback_guest.handle_event(GuestHostEvent::System(SystemEvent::DeepLink(
            uri.to_string(),
        )));
        assert!(fallback_guest.get_dirty());
    }

    let ws: PathBuf = make_app_temp_dir("signal_ui_live_ops");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        2800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let notify_call: LlmToolCall = LlmToolCall::new(
        "notify-default".to_string(),
        TOOL_SEND_NOTIFICATION.to_string(),
        r#"{"title":"Default Notify","body":"Body"}"#.to_string(),
    );
    let _: (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(state.get_engine(), &notify_call);

    fn find_button_center(app: &App, label: &str) -> Option<Point> {
        app.get_scene().with_read(
            |tree: &SceneTree| -> Option<Point> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == label
                    {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if tree.is_node_visible(nid)
                            && let Some(bounds) = tree.node_screen_bounds(nid)
                            && bounds.get_width() > 0.0
                            && bounds.get_height() > 0.0
                        {
                            return Some(Point::new(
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
    fn click_label(app: &mut App, label: &str) -> bool {
        let Some(pt) = find_button_center(app, label) else {
            return false;
        };
        let wid: WindowId = app.get_window_state().get_id();
        let ev: PointerEvent = PointerEvent::mouse(pt.get_x(), pt.get_y());
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
        let _: FrameStats = settle_app_animations(app);
        true
    }
    fn write_srv_text(stream: &mut TcpStream, msg: &SignalServerMessage) {
        let payload: Vec<u8> = to_string(msg).unwrap().into_bytes();
        let mut frame: Vec<u8> = Vec::with_capacity(payload.len() + 10);
        frame.push(0x81);
        if payload.len() < 126 {
            frame.push(payload.len() as u8);
        } else {
            frame.push(126);
            frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        }
        frame.extend_from_slice(&payload);
        let _: io::Result<()> = stream.write_all(&frame);
        let _: io::Result<()> = stream.flush();
    }

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let srv_stop_clone: Arc<AtomicBool> = Arc::clone(&srv_stop);
    let _: io::Result<()> = listener.set_nonblocking(true);
    let srv_handle: JoinHandle<()> = spawn(move || {
        while !srv_stop_clone.load(Ordering::Acquire) {
            if let Ok((mut stream, _)) = listener.accept() {
                let _: io::Result<()> = stream.set_nonblocking(false);
                let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_millis(200)));
                let mut req_buf: Vec<u8> = Vec::new();
                let mut chunk: [u8; 256] = [0u8; 256];
                while let Ok(n) = stream.read(&mut chunk) {
                    if n == 0 {
                        break;
                    }
                    req_buf.extend_from_slice(&chunk[..n]);
                    if req_buf.windows(4).any(|w: &[u8]| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let req_text: String = String::from_utf8_lossy(&req_buf).into_owned();
                if let Some(ws_key) = req_text.lines().find_map(|line: &str| {
                    let (k, v): (&str, &str) = line.split_once(':')?;
                    if k.trim().eq_ignore_ascii_case("sec-websocket-key") {
                        Some(v.trim().to_string())
                    } else {
                        None
                    }
                }) {
                    let accept: String = SignalMeshClient::compute_ws_accept_key(&ws_key);
                    let resp: String = format!(
                        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
                    );
                    let _: io::Result<()> = stream.write_all(resp.as_bytes());
                    let _: io::Result<()> = stream.flush();
                    let mut hub_meta: SignalNodeMetadata = SignalNodeMetadata::default();
                    let _: &mut SignalNodeMetadata = hub_meta
                        .set_device_id("dev-live-hub".to_string())
                        .set_device_name("Live Hub".to_string());
                    let mut peer_meta: SignalNodeMetadata = SignalNodeMetadata::default();
                    let _: &mut SignalNodeMetadata = peer_meta
                        .set_device_id("dev-live-peer".to_string())
                        .set_device_name("Live Peer".to_string());
                    let mut topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
                    let _: &mut SignalTopologySnapshot = topo
                        .set_network_id("net-live-ui".to_string())
                        .set_network_name(Some("Live UI Mesh".to_string()))
                        .set_topology_mode(SignalTopologyMode::Mesh)
                        .set_epoch(1)
                        .set_max_nodes(16)
                        .set_hub_node_id("node-live-hub".to_string())
                        .set_nodes(vec![
                            SignalNodeInfo::new(
                                "node-live-hub".to_string(),
                                SignalNodeRole::Hub,
                                true,
                                hub_meta,
                                1,
                                1,
                            ),
                            SignalNodeInfo::new(
                                "node-live-peer".to_string(),
                                SignalNodeRole::Agent,
                                true,
                                peer_meta,
                                1,
                                1,
                            ),
                        ]);
                    let inv: SignalInviteInfo = SignalInviteInfo::new(
                        "inv-live".to_string(),
                        "ABCD-EF23".to_string(),
                        "sec-live".to_string(),
                        Vec::new(),
                        8,
                        8,
                        9_999_999_999_000,
                    );
                    write_srv_text(
                        &mut stream,
                        &SignalServerMessage::NetworkCreated {
                            network_id: "net-live-ui".to_string(),
                            node_id: "node-live-hub".to_string(),
                            node_secret: "sec-live-hub".to_string(),
                            role: SignalNodeRole::Hub,
                            invite: inv,
                            topology: topo,
                        },
                    );
                    let mut drain: [u8; 512] = [0u8; 512];
                    for _ in 0..10 {
                        if srv_stop_clone.load(Ordering::Acquire) {
                            break;
                        }
                        let _: io::Result<usize> = stream.read(&mut drain);
                        sleep(Duration::from_millis(10));
                    }
                }
            } else {
                sleep(Duration::from_millis(10));
            }
        }
    });
    let srv_url: String = format!("http://{addr}");
    let _: bool = state
        .get_host_bridge_url()
        .set_if_changed("http://127.0.0.1:47890".to_string());
    let _: String = state.set_signaling_server_url(&srv_url).unwrap();

    let create_res: Value = state
        .execute_client_control_action(ClientControlAction::SignalMeshControl {
            op: "create".to_string(),
            server_url: Some(srv_url.clone()),
            topology_mode: Some("mesh".to_string()),
            network_name: Some(String::new()),
            role: Some("hub".to_string()),
            max_nodes: Some(8),
            join_code: None,
            scope: None,
            target_node_id: None,
            target_role: None,
            message: None,
        })
        .unwrap();
    assert_eq!(
        create_res.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    for _ in 0..80 {
        state.poll_runtime_background_ticks();
        if state.get_signal_connected().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(state.get_signal_connected().get_untracked());

    assert!(state.create_signal_invite(SignalNodeRole::Worker).is_ok());
    assert!(state.query_signal_topology().is_ok());
    assert!(
        state
            .send_signal_relay(SignalRouteScope::Broadcast, None, None, "")
            .is_err()
    );
    assert!(
        state
            .send_signal_relay(SignalRouteScope::Broadcast, None, None, "hello all")
            .is_ok()
    );
    assert!(
        state
            .send_signal_relay(
                SignalRouteScope::Unicast,
                Some("node-live-peer".to_string()),
                None,
                "hello peer"
            )
            .is_ok()
    );
    assert!(
        state
            .send_signal_relay(SignalRouteScope::Hub, None, None, "hello hub")
            .is_ok()
    );
    assert!(
        state
            .send_signal_relay(
                SignalRouteScope::Role,
                None,
                Some(SignalNodeRole::Worker),
                "hello workers"
            )
            .is_ok()
    );
    for idx in 0..(SIGNAL_MAX_RELAY_LOG_ENTRIES + 4) {
        let _: Result<(), String> = state.send_signal_relay(
            SignalRouteScope::Broadcast,
            None,
            None,
            &format!("msg-{idx}"),
        );
    }
    assert_eq!(
        state.get_signal_relay_log().get_untracked().len(),
        SIGNAL_MAX_RELAY_LOG_ENTRIES
    );
    assert!(state.kick_signal_node("").is_err());
    assert!(state.kick_signal_node("node-live-peer").is_ok());
    let saved_res: Value = state
        .execute_client_control_action(ClientControlAction::SignalMeshControl {
            op: CC_SIG_OP_SAVED.to_string(),
            server_url: None,
            topology_mode: None,
            network_name: None,
            role: None,
            max_nodes: None,
            join_code: None,
            scope: None,
            target_node_id: None,
            target_role: None,
            message: None,
        })
        .unwrap();
    assert_eq!(
        saved_res.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SignalMeshControl {
                op: "health".to_string(),
                server_url: Some("ftp://bad".to_string()),
                topology_mode: None,
                network_name: None,
                role: None,
                max_nodes: None,
                join_code: None,
                scope: None,
                target_node_id: None,
                target_role: None,
                message: None,
            })
            .is_err()
    );
    assert!(
        state
            .join_signal_network("not-a-code-or-uri", SignalNodeRole::Agent)
            .is_err()
    );
    let sync_qr: QrScanDispatchOutcome = state.handle_scanned_qr_payload_sync("ABCD-EF23").unwrap();
    assert_eq!(sync_qr, QrScanDispatchOutcome::DistributedSignalStarted);
    for _ in 0..60 {
        state.poll_runtime_background_ticks();
        if state.get_signal_connected().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }

    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_PEER));
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_MINT_INVITE));
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_REFRESH_TOPOLOGY));
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_PAIR_BTN_COPY_URI));
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_KICK));
    let _: bool = state
        .get_signal_relay_target_input()
        .set_if_changed("node-live-peer".to_string());
    let _: bool = state
        .get_signal_relay_input()
        .set_if_changed("ui unicast msg".to_string());
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_SEND_RELAY));
    let _: bool = state
        .get_signal_relay_target_input()
        .set_if_changed(String::new());
    let _: bool = state.get_signal_relay_input().set_if_changed(String::new());
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_SEND_RELAY));
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_RECONNECT));
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_CLOSE_NETWORK));
    let _: bool = state
        .get_signal_network_name_input()
        .set_if_changed("UI Net".to_string());
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_CREATE));
    for _ in 0..60 {
        state.poll_runtime_background_ticks();
        if state.get_signal_connected().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_LEAVE));
    let _: bool = state
        .get_signal_join_code_input()
        .set_if_changed("invalid-code".to_string());
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_SIGNAL_BTN_JOIN));
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_PAIR_BTN_SCAN_QR));

    assert!(state.reconnect_saved_signal_network("missing-net").is_err());
    assert!(state.reconnect_saved_signal_network("").is_ok());
    state.stop_signal_session();

    assert!(state.navigate_from_deep_link(AGENT_DEEP_LINK_UPDATES));
    let _: bool = state
        .get_hot_update_url_input()
        .set_if_changed("http://127.0.0.1:8787".to_string());
    let _: bool = state
        .get_hot_update_status()
        .set_if_changed("Connected: http://127.0.0.1:8787".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_PAIR_BTN_CONNECT));
    let _: bool = click_label(&mut app, t(loc, I18N_KEY_PAIR_BTN_DISCONNECT));

    srv_stop.store(true, Ordering::Release);
    srv_handle.join().unwrap();
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}
