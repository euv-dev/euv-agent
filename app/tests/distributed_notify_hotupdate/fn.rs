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
    assert_eq!(
        health_res.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        health_res
            .get("result")
            .and_then(|r: &Value| r.get("probing"))
            .and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    health_server.join().unwrap();
    for _ in 0..80 {
        let _: bool = state.poll_voice_events();
        if state.get_signal_last_health().get_untracked().is_some() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let probed_health: SignalHealthResponse = state
        .get_signal_last_health()
        .get_untracked()
        .expect("async signal health probe should populate signal_last_health");
    assert_eq!(probed_health.get_active_networks(), 2);
    assert!(
        state
            .get_signal_status_notice()
            .get_untracked()
            .contains("Signaling healthy:")
    );
    let sig_snap: Value = state.signal_status_json();
    assert_eq!(
        sig_snap
            .get("last_health")
            .and_then(|h: &Value| h.get("active_networks"))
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
    assert!(state.reconnect_saved_signal_network("").is_err());
    state
        .create_signal_network(
            "Reconnect Preserved Net",
            SignalTopologyMode::Mesh,
            SignalNodeRole::Hub,
            None,
        )
        .unwrap();
    for _ in 0..60 {
        state.poll_runtime_background_ticks();
        if state.get_signal_connected().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    state.stop_signal_session();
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

#[test]
fn remote_peer_health_probe_is_non_blocking_rejects_401_and_rebinds_host_with_qr() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("remote-probe-home");
    let ws: PathBuf = make_app_temp_dir("remote-probe-ws");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let host_url1: String = state
        .start_local_peer_host("127.0.0.1:0", "host-tok-1".to_string())
        .unwrap();
    let bound_addr: String = host_url1.trim_start_matches("http://").to_string();
    let host_url2: String = state
        .start_local_peer_host(&bound_addr, "host-tok-2".to_string())
        .expect("restarting peer host on the same bound port must stop previous host cleanly");
    assert_eq!(host_url2, host_url1);
    assert!(
        !state.get_local_pair_qr_uri().get_untracked().is_empty(),
        "start_local_peer_host must sync local_pair_qr_uri"
    );
    let export_client: PeerBridgeClient =
        PeerBridgeClient::new(host_url2.clone(), "host-tok-2".to_string());
    assert!(
        export_client.fetch_config_export().is_ok(),
        "start_local_peer_host must install config_exporter"
    );
    let stall_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let stall_addr: SocketAddr = stall_listener.local_addr().unwrap();
    let stop_stall: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_stall_clone: Arc<AtomicBool> = Arc::clone(&stop_stall);
    let stall_handle: JoinHandle<()> = spawn(move || {
        let Ok((stream, _)) = stall_listener.accept() else {
            return;
        };
        while !stop_stall_clone.load(Ordering::Acquire) {
            sleep(Duration::from_millis(20));
        }
        drop(stream);
    });
    let mut bad_auth_pc: PairedPcProfile = PairedPcProfile::new(
        "pc-bad-401".to_string(),
        "Bad Auth PC".to_string(),
        host_url2.clone(),
        "wrong-secret".to_string(),
        "ws".to_string(),
        "gpt-5".to_string(),
    );
    let _: &mut PairedPcProfile = bad_auth_pc.set_online(true);
    let mut stalled_pc: PairedPcProfile = PairedPcProfile::new(
        "pc-stalled".to_string(),
        "Stalled PC".to_string(),
        format!("http://{stall_addr}"),
        "tok".to_string(),
        "ws".to_string(),
        "gpt-5".to_string(),
    );
    let _: &mut PairedPcProfile = stalled_pc.set_online(true);
    let _: bool = state.get_paired_pcs().set(vec![bad_auth_pc, stalled_pc]);
    let started: Instant = Instant::now();
    state.probe_remote_peer_health("pc-stalled");
    let probe_elapsed_ms: u128 = started.elapsed().as_millis();
    assert!(
        probe_elapsed_ms < 250,
        "probe_remote_peer_health must be non-blocking; took {probe_elapsed_ms}ms"
    );
    assert!(
        state
            .get_reconnecting_remote_pcs()
            .get_untracked()
            .contains("pc-stalled"),
        "in-flight probe must register pc_id in reconnecting_remote_pcs"
    );
    state.probe_remote_peer_health("pc-stalled");
    assert_eq!(
        state.get_reconnecting_remote_pcs().get_untracked().len(),
        1,
        "repeated reconnect clicks must be deduplicated"
    );
    let host_token_before: String = state.get_peer_token_input().get_untracked();
    state.connect_remote_peer_async(&host_url2, "host-tok-2", false);
    for _ in 0..80 {
        state.poll_runtime_background_ticks();
        if !state.get_remote_peer_connecting().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(state.get_peer_connection().get_untracked().get_connected());
    assert_eq!(
        state.get_peer_token_input().get_untracked(),
        host_token_before,
        "connecting to a remote peer must not overwrite local host peer_token_input"
    );
    assert_eq!(
        state.get_remote_peer_token_input().get_untracked(),
        "host-tok-2"
    );
    state.disconnect_remote_peer();
    state.probe_remote_peer_health("pc-bad-401");
    let mut settled_401: bool = false;
    for _ in 0..100 {
        state.poll_runtime_background_ticks();
        if state
            .get_remote_peer_health()
            .get_untracked()
            .get("pc-bad-401")
            .copied()
            == Some(false)
        {
            settled_401 = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(
        settled_401,
        "HTTP 401 on GetDeviceInfo must mark remote_peer_health false"
    );
    let pc_after_401: PairedPcProfile = state.find_paired_pc("pc-bad-401").unwrap();
    assert!(
        !pc_after_401.get_online(),
        "paired_pcs[i].online must sync to false when probe fails"
    );
    state.remove_paired_pc("pc-bad-401");
    assert!(
        !state
            .get_remote_peer_health()
            .get_untracked()
            .contains_key("pc-bad-401"),
        "remove_paired_pc must prune remote_peer_health entry"
    );
    stop_stall.store(true, Ordering::Release);
    state.stop_local_peer_host();
    let _: Result<(), Box<dyn Any + Send>> = stall_handle.join();
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn signal_disconnect_clears_session_preserves_error_notice_invite_and_stable_device_id() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home1: PathBuf = make_app_temp_dir("sig-fix-home1");
    let home2: PathBuf = make_app_temp_dir("sig-fix-home2");
    let ws: PathBuf = make_app_temp_dir("sig-fix-ws");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home1.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        let (mut stream, _): (TcpStream, SocketAddr) = listener.accept().unwrap();
        let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut req_buf: Vec<u8> = Vec::new();
        let mut chunk: [u8; 256] = [0u8; 256];
        loop {
            let n: usize = stream.read(&mut chunk).unwrap();
            if n == 0 {
                return;
            }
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
        let mut h_buf: [u8; 256] = [0u8; 256];
        let _: io::Result<usize> = stream.read(&mut h_buf);
        let err_msg: SignalServerMessage = SignalServerMessage::Error {
            code: "INVALID_SECRET".to_string(),
            message: "node secret rejected".to_string(),
            network_id: None,
        };
        let err_bytes: Vec<u8> = serde_json::to_vec(&err_msg).unwrap();
        let mut text_frame: Vec<u8> = Vec::with_capacity(err_bytes.len() + 4);
        text_frame.push(0x81);
        if err_bytes.len() < 126 {
            text_frame.push(err_bytes.len() as u8);
        } else {
            text_frame.push(126);
            text_frame.extend_from_slice(&(err_bytes.len() as u16).to_be_bytes());
        }
        text_frame.extend_from_slice(&err_bytes);
        stream.write_all(&text_frame).unwrap();
        let mut close_frame: Vec<u8> = vec![0x88, 2];
        close_frame.extend_from_slice(&1008u16.to_be_bytes());
        stream.write_all(&close_frame).unwrap();
        stream.flush().unwrap();
    });
    let _: String = state
        .set_signaling_server_url(&format!("http://{addr}"))
        .unwrap();
    state
        .create_signal_network(
            "Err Test",
            SignalTopologyMode::Mesh,
            SignalNodeRole::Hub,
            None,
        )
        .unwrap();
    for _ in 0..80 {
        state.poll_runtime_background_ticks();
        if !state.has_active_signal_or_hot_update_work() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(
        !state.has_active_signal_or_hot_update_work(),
        "on_signal_disconnected must clear dead signal_session so idle sleep is restored"
    );
    let notice: String = state.get_signal_status_notice().get_untracked();
    assert!(
        notice.contains("INVALID_SECRET"),
        "Error notice must not be overwritten by Disconnected in the same batch; got `{notice}`"
    );
    srv_handle.join().unwrap();

    let sig_dir2: PathBuf = home2.join(AGENT_CONFIG_DIR_NAME);
    fs::create_dir_all(&sig_dir2).unwrap();
    let mut store2: SignalNetworkStore = SignalNetworkStore::default();
    let mut prof2: SavedSignalNetworkProfile = SavedSignalNetworkProfile::default();
    let _: &mut SavedSignalNetworkProfile = prof2
        .set_network_id("net-relocated-1".to_string())
        .set_network_name("Relocated Mesh".to_string())
        .set_server_url("https://devhub.vip".to_string())
        .set_node_id("node-reloc".to_string())
        .set_node_secret("sec-reloc".to_string())
        .set_last_join_code("ABCD-EF23".to_string())
        .set_last_join_secret("join-sec-reloc".to_string());
    store2.upsert_network(prof2);
    SignalMeshClient::save_signal_networks(&sig_dir2.join(SIGNAL_NETWORKS_FILE_NAME), &store2)
        .unwrap();
    let _: String = state.relocate_persistent_home(&home2).unwrap();
    let reloaded_nets: Vec<SavedSignalNetworkProfile> =
        state.get_signal_saved_networks().get_untracked();
    assert!(
        reloaded_nets
            .iter()
            .any(|p: &SavedSignalNetworkProfile| p.get_network_id() == "net-relocated-1"),
        "relocate_persistent_home must reload signal_networks.json"
    );
    let mut auth_topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
    let _: &mut SignalTopologySnapshot = auth_topo
        .set_network_id("net-relocated-1".to_string())
        .set_network_name(Some("Relocated Mesh".to_string()))
        .set_topology_mode(SignalTopologyMode::Mesh);
    state.apply_signal_server_message(SignalServerMessage::NetworkJoined {
        network_id: "net-relocated-1".to_string(),
        node_id: "node-reloc".to_string(),
        node_secret: "sec-reloc".to_string(),
        role: SignalNodeRole::Hub,
        topology: auth_topo,
    });
    let preserved: SavedSignalNetworkProfile = state
        .get_signal_saved_networks()
        .get_untracked()
        .into_iter()
        .find(|p: &SavedSignalNetworkProfile| p.get_network_id() == "net-relocated-1")
        .unwrap();
    assert_eq!(preserved.get_last_join_code(), "ABCD-EF23");
    assert_eq!(preserved.get_last_join_secret(), "join-sec-reloc");
    let stable_dev_1: String = preserved.get_device_id().clone();
    assert!(!stable_dev_1.is_empty());
    sleep(Duration::from_millis(5));
    let mut auth_topo_2: SignalTopologySnapshot = SignalTopologySnapshot::default();
    let _: &mut SignalTopologySnapshot = auth_topo_2
        .set_network_id("net-relocated-2".to_string())
        .set_network_name(Some("Relocated Mesh 2".to_string()))
        .set_topology_mode(SignalTopologyMode::Mesh);
    state.apply_signal_server_message(SignalServerMessage::NetworkJoined {
        network_id: "net-relocated-2".to_string(),
        node_id: "node-reloc-2".to_string(),
        node_secret: "sec-reloc-2".to_string(),
        role: SignalNodeRole::Hub,
        topology: auth_topo_2,
    });
    let stable_dev_2: String = state
        .get_signal_saved_networks()
        .get_untracked()
        .into_iter()
        .find(|p: &SavedSignalNetworkProfile| p.get_network_id() == "net-relocated-2")
        .unwrap()
        .get_device_id()
        .clone();
    assert_eq!(
        stable_dev_1, stable_dev_2,
        "build_local_signal_identity must reuse a stable persisted device_id"
    );
    assert!(state.remove_saved_signal_network("net-relocated-1"));
    assert!(state.remove_saved_signal_network("net-relocated-2"));
    assert!(
        !state
            .get_signal_saved_networks()
            .get_untracked()
            .iter()
            .any(|p: &SavedSignalNetworkProfile| p.get_network_id() == "net-relocated-1")
    );
    let _: io::Result<()> = fs::remove_dir_all(&home1);
    let _: io::Result<()> = fs::remove_dir_all(&home2);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn desktop_chat_clears_scrollbar_gutter_and_renders_full_width_assistant_bubble() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-layout-gutter");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        820,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "你好".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Upstream HTTP 400 from https://api.openai.com/v1/chat/completions: Unsupported parameter: 'max_tokens' is not supported with this model. Use 'max_completion_tokens' instead.".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    fn measure_chat_gutter(target_app: &App, min_scroll_w: f32) -> [f32; 5] {
        let mut found_stream_inner_right_pad: f32 = 0.0;
        let mut scroll_right: f32 = 0.0;
        let mut me_avatar_right: f32 = 0.0;
        let mut user_bubble_right: f32 = 0.0;
        let mut max_assistant_text_w: f32 = 0.0;
        target_app.get_context().get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![tree.get_root()];
                while let Some(id) = stack.pop() {
                    let Some(node) = tree.get_node(id) else {
                        continue;
                    };
                    let b: Rect = node.get_layout_box().get_bounds();
                    if matches!(node.get_kind(), NodeKind::ScrollView)
                        && b.get_width() >= min_scroll_w
                        && let Some(first_child) = tree.children_iter(id).next()
                        && let Some(inner) = tree.get_node(first_child)
                    {
                        let pad: Edges = inner.style_ref().get_layout().get_padding();
                        if pad.get_right() >= found_stream_inner_right_pad {
                            found_stream_inner_right_pad = pad.get_right();
                            scroll_right = b.get_x() + b.get_width();
                        }
                    }
                    if let NodeKind::Text(txt) = node.get_kind() {
                        if txt.trim() == "ME"
                            && let Some(parent_id) = node.parent_id()
                            && let Some(parent_node) = tree.get_node(parent_id)
                        {
                            let pb: Rect = parent_node.get_layout_box().get_bounds();
                            me_avatar_right = me_avatar_right.max(pb.get_x() + pb.get_width());
                        }
                        if txt.trim() == "你好" {
                            let mut cur: Option<NodeId> = node.parent_id();
                            while let Some(anc_id) = cur {
                                if let Some(anc) = tree.get_node(anc_id) {
                                    let has_bg: bool = anc
                                        .style_ref()
                                        .get_paint()
                                        .background_color()
                                        .is_some_and(|c: Color| c.get_alpha() > 0);
                                    let ab: Rect = anc.get_layout_box().get_bounds();
                                    if has_bg && ab.get_width() > 20.0 && ab.get_width() < 400.0 {
                                        user_bubble_right =
                                            user_bubble_right.max(ab.get_x() + ab.get_width());
                                        break;
                                    }
                                    cur = anc.parent_id();
                                } else {
                                    break;
                                }
                            }
                            if user_bubble_right == 0.0 {
                                user_bubble_right = b.get_x() + b.get_width();
                            }
                        }
                        if txt.contains("Unsupported parameter") {
                            max_assistant_text_w = max_assistant_text_w.max(b.get_width());
                        }
                    }
                    for child in tree.children_iter(id) {
                        stack.push(child);
                    }
                }
            },
            (),
        );
        [
            found_stream_inner_right_pad,
            scroll_right,
            me_avatar_right,
            user_bubble_right,
            max_assistant_text_w,
        ]
    }
    let [
        right_pad,
        scroll_right,
        me_right,
        user_bubble_right,
        max_assistant_text_w,
    ]: [f32; 5] = measure_chat_gutter(&app, 500.0);
    assert!(
        right_pad >= 14.0,
        "desktop chat stream_inner_node right padding must clear scrollbar (>= 14px); got {right_pad}"
    );
    assert!(
        scroll_right > 0.0 && me_right > 0.0 && me_right <= scroll_right - 10.0,
        "desktop (ME) avatar right ({me_right}) must stay <= scroll right - 10px ({})",
        scroll_right - 10.0
    );
    assert!(
        user_bubble_right > 0.0 && user_bubble_right <= scroll_right - 10.0,
        "desktop user bubble right ({user_bubble_right}) must stay <= scroll right - 10px ({})",
        scroll_right - 10.0
    );
    assert!(
        max_assistant_text_w >= 480.0,
        "wrapped persisted assistant bubble must span full available width; got {max_assistant_text_w}"
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    let errors: Vec<&UiAnomalyFinding> = report
        .get_findings()
        .iter()
        .filter(|item: &&UiAnomalyFinding| item.get_severity() == UiAnomalySeverity::Error)
        .collect();
    assert!(errors.is_empty(), "desktop chat UI errors: {errors:?}");
    drop(app);
    ReactiveRuntime::reset();
    let (mut compact_app, compact_state): (App, AgentClientState) =
        AgentClientState::create_app_with_viewport(
            true,
            RenderMode::Software,
            540,
            820,
            1.0,
            ws.clone(),
            PermissionMode::AutoSafe,
        )
        .unwrap();
    compact_state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "你好".to_string(),
        Vec::new(),
    );
    compact_state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Compact viewport clearance check.".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut compact_app);
    let [c_right_pad, c_scroll_right, c_me_right, c_bubble_right, _]: [f32; 5] =
        measure_chat_gutter(&compact_app, 300.0);
    assert!(
        c_right_pad >= 12.0,
        "compact chat stream_inner_node right padding must clear scrollbar (>= 12px); got {c_right_pad}"
    );
    assert!(
        c_scroll_right > 0.0 && c_me_right > 0.0 && c_me_right <= c_scroll_right - 10.0,
        "compact (ME) avatar right ({c_me_right}) must stay <= scroll right - 10px ({})",
        c_scroll_right - 10.0
    );
    assert!(
        c_bubble_right > 0.0 && c_bubble_right <= c_scroll_right - 10.0,
        "compact user bubble right ({c_bubble_right}) must stay <= scroll right - 10px ({})",
        c_scroll_right - 10.0
    );
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn async_remote_peer_rpcs_and_signal_presence_fallback_cover_full_lifecycle() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("async-remote-home");
    let local_ws: PathBuf = make_app_temp_dir("async-remote-local-ws");
    let remote_ws: PathBuf = make_app_temp_dir("async-remote-pc-ws");
    seed_sample_workspace(&local_ws);
    seed_sample_workspace(&remote_ws);
    fs::write(remote_ws.join("remote_note.txt"), "hello from remote\n").unwrap();
    let remote_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        remote_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let mut remote_srv: PeerBridgeServer =
        PeerBridgeServer::start("127.0.0.1:0", "remote-tok-99".to_string(), remote_engine).unwrap();
    let remote_url: String = remote_srv.endpoint_url();
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        local_ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.connect_remote_peer_async(&remote_url, "wrong-tok", true);
    for _ in 0..80 {
        if state.poll_remote_async_rpcs() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(
        !state
            .get_remote_peer_connect_error()
            .get_untracked()
            .is_empty()
    );
    state.connect_remote_peer_async(&remote_url, "remote-tok-99", true);
    for _ in 0..80 {
        if state.poll_remote_async_rpcs()
            && state.get_peer_connection().get_untracked().get_connected()
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(state.get_peer_connection().get_untracked().get_connected());
    state.open_file_preview("remote_note.txt");
    state.write_file_content("remote_written.txt", "written asynchronously\n".to_string());
    state.run_command("echo async-ok");
    state.set_permission_mode(PermissionMode::AcceptEdits);
    state.rescan_progressive_rules();
    state.clone_repository("https://127.0.0.1:1/bad.git", Some("../escape".to_string()));
    state.clone_repository("https://127.0.0.1:1/bad.git", Some("safe_sub".to_string()));
    for _ in 0..160 {
        let _: bool = state.poll_remote_async_rpcs();
        let _: bool = state.poll_async_workspace_tree_refresh();
        if remote_ws.join("remote_written.txt").is_file() {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    for _ in 0..40 {
        let _: bool = state.poll_remote_async_rpcs();
        sleep(Duration::from_millis(15));
    }
    assert!(remote_ws.join("remote_written.txt").is_file());
    let paired_pc: PairedPcProfile = PairedPcProfile::new(
        "pc-live-1".to_string(),
        "Live Remote PC".to_string(),
        remote_url.clone(),
        "remote-tok-99".to_string(),
        remote_ws.to_string_lossy().into_owned(),
        "gpt-5".to_string(),
    );
    let _: bool = state.get_paired_pcs().set(vec![paired_pc]);
    state.probe_remote_peer_health("pc-live-1");
    for _ in 0..80 {
        if state.poll_remote_health_probes() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    state.connect_remote_peer_async(&remote_url, "wrong-tok", false);
    for _ in 0..80 {
        if state.poll_remote_async_rpcs() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(
        !state
            .get_remote_peer_connect_error()
            .get_untracked()
            .is_empty()
    );
    state.connect_remote_peer_async(&remote_url, "remote-tok-99", false);
    for _ in 0..80 {
        if state.poll_remote_async_rpcs()
            && state.get_peer_connection().get_untracked().get_connected()
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(state.get_peer_connection().get_untracked().get_connected());
    state.on_foreground_resume();
    remote_srv.stop();
    state.open_file_preview("after_stop.txt");
    for _ in 0..80 {
        if state.poll_remote_async_rpcs() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    state.submit_user_input(&format!("/connect {remote_url} wrong-tok"));
    for _ in 0..80 {
        if state.poll_remote_async_rpcs() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let _: Result<String, String> =
        state.start_local_peer_host("127.0.0.1:0", "host-tok-1".to_string());
    let _: Result<String, String> =
        state.start_local_peer_host("127.0.0.1:0", "host-tok-2".to_string());
    state.stop_local_pc_bridge();
    state.disconnect_remote_peer();
    state.remove_paired_pc("pc-live-1");
    assert!(!state.remove_saved_signal_network("nonexistent-net-id"));
    let headless_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        local_ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut h_app, h_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(headless_spec).unwrap();
    h_state.submit_user_input("/connect http://127.0.0.1:1 bad-tok");
    h_state.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
    let _: bool = h_state.get_remote_peer_connecting().set(true);
    let _: FrameStats = settle_app_animations(&mut h_app);
    let _: bool = h_state.get_remote_peer_connecting().set(false);
    let _: bool = h_state
        .get_remote_peer_connect_error()
        .set("refused".to_string());
    let _: FrameStats = settle_app_animations(&mut h_app);
    let _: bool = h_state.get_remote_peer_connect_error().set(String::new());
    let mut fake_conn: PeerConnectionConfig = PeerConnectionConfig::default();
    let _: &mut PeerConnectionConfig = fake_conn
        .set_connected(true)
        .set_endpoint_url("http://127.0.0.1:9999".to_string());
    let _: bool = h_state.get_peer_connection().set(fake_conn);
    let _: FrameStats = settle_app_animations(&mut h_app);
    let mut fake_conn_named: PeerConnectionConfig = PeerConnectionConfig::default();
    let dev_info: PeerDeviceInfo = PeerDeviceInfo::new(
        "dev-named".to_string(),
        "Studio Mac".to_string(),
        DevicePlatform::MacOs,
        "/tmp".to_string(),
        "0.10.10".to_string(),
        PermissionMode::AutoSafe,
        false,
    );
    let _: &mut PeerConnectionConfig = fake_conn_named
        .set_connected(true)
        .set_endpoint_url("http://127.0.0.1:9999".to_string())
        .set_remote_device(Some(dev_info));
    let _: bool = h_state.get_peer_connection().set(fake_conn_named);
    let _: FrameStats = settle_app_animations(&mut h_app);
    let mut reconn_set: BTreeSet<String> = BTreeSet::new();
    let _: bool = reconn_set.insert("pc-live-1".to_string());
    let _: bool = h_state.get_reconnecting_remote_pcs().set(reconn_set);
    let _: bool = h_state.get_paired_pcs().set(vec![PairedPcProfile::new(
        "pc-live-1".to_string(),
        "Live Remote PC".to_string(),
        remote_url.clone(),
        "remote-tok-99".to_string(),
        "ws".to_string(),
        "gpt-5".to_string(),
    )]);
    let _: FrameStats = settle_app_animations(&mut h_app);

    let legacy_home: PathBuf = make_app_temp_dir("signal-legacy-dev-home");
    let legacy_probe: AgentClientState = AgentClientState::initialize_deferred(
        local_ws.clone(),
        Some(legacy_home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let legacy_sig_path: PathBuf =
        resolve_signal_store_path(&legacy_probe.active_client_config_path());
    let mut legacy_store: SignalNetworkStore = SignalNetworkStore::default();
    let mut legacy_prof: SavedSignalNetworkProfile = SavedSignalNetworkProfile::default();
    let _: &mut SavedSignalNetworkProfile = legacy_prof
        .set_network_id("net-legacy".to_string())
        .set_device_id("migrated-dev-id-77".to_string());
    let _: &mut SignalNetworkStore = legacy_store
        .set_device_id(String::new())
        .set_networks(vec![legacy_prof]);
    SignalMeshClient::save_signal_networks(&legacy_sig_path, &legacy_store).unwrap();
    let legacy_state: AgentClientState = AgentClientState::initialize_deferred(
        local_ws.clone(),
        Some(legacy_home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert_eq!(
        legacy_state.signal_device_id.borrow().as_str(),
        "migrated-dev-id-77"
    );
    let _: io::Result<()> = fs::remove_dir_all(&legacy_home);

    let mut topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
    let mut node_existing: SignalNodeInfo = SignalNodeInfo::default();
    let _: &mut SignalNodeInfo = node_existing
        .set_node_id("node-1".to_string())
        .set_role(SignalNodeRole::Agent)
        .set_online(false);
    let _: &mut SignalTopologySnapshot = topo
        .set_network_id("net-fb-1".to_string())
        .set_network_name(Some("Fallback Net".to_string()))
        .set_topology_mode(SignalTopologyMode::Mesh)
        .set_epoch(1)
        .set_nodes(vec![node_existing]);
    state.apply_signal_server_message(SignalServerMessage::NodeReconnected {
        network_id: "net-fb-1".to_string(),
        epoch: 2,
        node_id: "node-1".to_string(),
        role: SignalNodeRole::Worker,
        device_id: "dev-1".to_string(),
    });
    let _: bool = state.get_signal_topology().set(Some(topo));
    state.apply_signal_server_message(SignalServerMessage::NodeReconnected {
        network_id: "net-fb-1".to_string(),
        epoch: 3,
        node_id: "node-1".to_string(),
        role: SignalNodeRole::Worker,
        device_id: "dev-1".to_string(),
    });
    state.apply_signal_server_message(SignalServerMessage::NodeOffline {
        network_id: "net-fb-1".to_string(),
        epoch: 4,
        node_id: "node-1".to_string(),
        role: SignalNodeRole::Worker,
        device_id: "dev-1".to_string(),
        grace_secs: 0,
    });
    let mut node_upd: SignalNodeInfo = SignalNodeInfo::default();
    let _: &mut SignalNodeInfo = node_upd
        .set_node_id("node-1".to_string())
        .set_role(SignalNodeRole::Hub)
        .set_online(true);
    state.apply_signal_server_message(SignalServerMessage::NodeUpdated {
        network_id: "net-fb-1".to_string(),
        epoch: 5,
        node: node_upd,
    });
    let mut node_added: SignalNodeInfo = SignalNodeInfo::default();
    let mut node_meta: SignalNodeMetadata = SignalNodeMetadata::default();
    let _: &mut SignalNodeMetadata = node_meta.set_device_name("Named Peer".to_string());
    let _: &mut SignalNodeInfo = node_added
        .set_node_id("node-2".to_string())
        .set_role(SignalNodeRole::Agent)
        .set_online(true)
        .set_metadata(node_meta);
    state.apply_signal_server_message(SignalServerMessage::NodeUpdated {
        network_id: "net-fb-1".to_string(),
        epoch: 6,
        node: node_added,
    });
    let mut saved_profile: SavedSignalNetworkProfile = SavedSignalNetworkProfile::default();
    let _: &mut SavedSignalNetworkProfile = saved_profile
        .set_network_id("net-fb-1".to_string())
        .set_network_name("Fallback Net".to_string())
        .set_server_url("http://127.0.0.1:1".to_string())
        .set_node_id("node-1".to_string())
        .set_node_secret("sec-1".to_string())
        .set_last_join_code("ABCD-EF23".to_string())
        .set_role(SignalNodeRole::Agent)
        .set_topology_mode(SignalTopologyMode::Mesh);
    let _: bool = state.get_signal_saved_networks().set(vec![saved_profile]);
    let _: Result<(), String> = state.reconnect_saved_signal_network("net-fb-1");
    state.apply_signal_server_message(SignalServerMessage::Error {
        code: SIGNAL_ERR_CODE_NODE_NOT_FOUND.to_string(),
        message: "node pruned".to_string(),
        network_id: Some("net-fb-1".to_string()),
    });
    state.apply_signal_server_message(SignalServerMessage::Error {
        code: SIGNAL_ERR_CODE_NODE_NOT_FOUND.to_string(),
        message: "already retried".to_string(),
        network_id: Some("net-fb-1".to_string()),
    });
    state.leave_signal_network();
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&local_ws);
    let _: io::Result<()> = fs::remove_dir_all(&remote_ws);
}

#[test]
fn cli_hot_update_surfaces_errors_resets_seq_syncs_guest_and_relocates_url() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let home1: PathBuf = make_app_temp_dir("hot-upd-b13-home1");
    let home2: PathBuf = make_app_temp_dir("hot-upd-b13-home2");
    let ws: PathBuf = make_app_temp_dir("hot-upd-b13-ws");
    seed_sample_workspace(&ws);
    let cfg2_path: PathBuf = home2
        .join(AGENT_CONFIG_DIR_NAME)
        .join(CLIENT_CONFIG_FILE_NAME);
    let mut bundle2: ClientConfigBundle = ClientConfigBundle::default();
    let mut prefs2: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = prefs2
        .set_hot_update_url("http://127.0.0.1:9944".to_string())
        .set_hot_update_project("euv-agent".to_string())
        .set_hot_update_channel("staging".to_string());
    let _: &mut ClientConfigBundle = bundle2.set_preferences(prefs2);
    let _: (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&cfg2_path, &bundle2).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(1.0);
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home1.clone())).unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    assert!(hub.guest_hot_swap().is_some());
    let mut seq5: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = seq5
        .set_connected(true)
        .set_sse_live(true)
        .set_server_url("http://127.0.0.1:8787".to_string())
        .set_active_release_seq(5);
    hub.update_hot_update_status(seq5);
    assert!(state.poll_release_updater());
    assert!(state.get_hot_update_status().get_untracked().contains("r5"));
    let sync_state: GuestUpdaterSyncState = state.build_guest_updater_sync_state();
    assert_eq!(
        sync_state.get_hot_update_status().get_active_release_seq(),
        5
    );
    assert!(sync_state.get_hot_update_status().get_sse_live());
    assert_eq!(
        sync_state.get_hot_update_status().get_server_url(),
        "http://127.0.0.1:8787"
    );
    let mut err_status: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = err_status
        .set_connected(true)
        .set_sse_live(false)
        .set_server_url("http://127.0.0.1:8787".to_string())
        .set_last_error("HMAC signature mismatch".to_string())
        .set_active_release_seq(5);
    hub.update_hot_update_status(err_status);
    assert!(state.poll_release_updater());
    let err_ui: String = state.get_hot_update_status().get_untracked();
    assert!(
        err_ui.contains("HMAC signature mismatch"),
        "poll_release_updater must surface last_error in UI status, got: {err_ui}"
    );
    assert!(!err_ui.starts_with("Connected:"));
    let mut dropped_status: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = dropped_status
        .set_connected(true)
        .set_sse_live(false)
        .set_server_url("http://127.0.0.1:8787".to_string())
        .set_last_error(String::new())
        .set_active_release_seq(5);
    hub.update_hot_update_status(dropped_status);
    let _: bool = state.poll_release_updater();
    let drop_ui: String = state.get_hot_update_status().get_untracked();
    assert!(
        !drop_ui.starts_with("Connected:"),
        "dropped SSE stream must not report Connected, got: {drop_ui}"
    );
    let _: bool = state
        .get_hot_update_url_input()
        .set_if_changed(String::new());
    state.disconnect_hot_updates();
    let mut seq1_restarted: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = seq1_restarted
        .set_connected(true)
        .set_sse_live(true)
        .set_server_url("http://127.0.0.1:8787".to_string())
        .set_active_release_seq(1);
    hub.update_hot_update_status(seq1_restarted);
    assert!(
        state.poll_release_updater(),
        "disconnect_hot_updates must reset hot_update_last_notified_seq so restarted seq=1 notifies UI"
    );
    assert!(state.get_hot_update_status().get_untracked().contains("r1"));
    let mut prefs_with_url: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences =
        prefs_with_url.set_hot_update_url("http://127.0.0.1:8787".to_string());
    let _: bool = state.get_user_preferences().set(prefs_with_url);
    let _: bool = state
        .get_hot_update_url_input()
        .set_if_changed(String::new());
    state.disconnect_hot_updates();
    assert!(
        !state.connect_configured_hot_updates(),
        "disconnect_hot_updates must set hot_update_explicitly_disconnected so empty input does not silently reconnect"
    );
    let _: String = state.relocate_persistent_home(&home2).unwrap();
    assert_eq!(
        state.get_hot_update_url_input().get_untracked(),
        "http://127.0.0.1:9944",
        "relocate_persistent_home must reload hot_update_url from relocated home"
    );
    state.disconnect_hot_updates();
    drop(app);
    let _: io::Result<()> = fs::remove_dir_all(&home1);
    let _: io::Result<()> = fs::remove_dir_all(&home2);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn guest_updater_command_controls_and_background_pause_lifecycle_work_end_to_end() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let home: PathBuf = make_app_temp_dir("guest-cmd-b13-home");
    let ws: PathBuf = make_app_temp_dir("guest-cmd-b13-ws");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.on_background_pause();
    state.on_mobile_background_pause();
    let _: bool = state.on_foreground_resume();
    assert!(!state.pull_hot_updates_now());
    assert!(state.switch_release_wasm_version("").is_err());
    assert!(state.switch_release_wasm_version("missing-sha").is_err());
    state.connect_hot_update_from_guest("http://127.0.0.1:9955", "http://127.0.0.1:7890", "canary");
    assert_eq!(
        state.get_hot_update_url_input().get_untracked(),
        "http://127.0.0.1:9955"
    );
    assert!(state.pull_hot_updates_now());
    state.disconnect_hot_updates();
    assert!(!state.pull_hot_updates_now());
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn tool_call_header_sanitizes_multiline_bash_and_guards_narrow_viewport_overflow() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("tool-call-multiline-guard");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        420,
        820,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_output_level(ChatOutputLevel::FullProcess);
    state.update_preferences(prefs);
    let bash_script: &str = "df -h /\nprintf '=== sizes ===\\n'\nfor d in /usr /var /tmp\ndo\n  if [ -d \"$d\" ]\n  then\n    du -sh \"$d\" 2>/dev/null\n  fi\ndone";
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-multiline-1".to_string(),
        AgentCallCategory::ToolCall,
        "local\nshell".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        format!(r#"{{"command":{}}}"#, to_string(bash_script).unwrap()),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec
        .set_duration_ms(42)
        .set_timestamp("12:00:01\nUTC".to_string())
        .set_output_text(r#"{"stdout":"10G\t/usr\n2G\t/var","stderr":""}"#.to_string());
    let (verb, detail): (String, String) = split_call_verb_and_detail(&call_rec);
    assert!(!verb.contains('\n') && !verb.contains('\r'));
    assert!(!detail.contains('\n') && !detail.contains('\r'));
    let mut long_verb_rec: AgentCallRecord = AgentCallRecord::new(
        "call-narrow-verb-2".to_string(),
        AgentCallCategory::McpCall,
        "mcp".to_string(),
        "mcp_super_long_single_token_enterprise_diagnostics_verb_name".to_string(),
        r#"{"target":"argument_payload_that_must_ellipsis_cleanly_on_narrow_screen"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = long_verb_rec
        .set_duration_ms(128)
        .set_timestamp("12:00:02".to_string())
        .set_output_text("ok\tline".to_string());
    let mut expanded_set: BTreeSet<String> = BTreeSet::new();
    let _: bool = expanded_set.insert("call-multiline-1".to_string());
    let _: bool = state.get_expanded_call_ids().set(expanded_set);
    let msg_1: ChatMessageData = ChatMessageData::new(
        "msg-calls-1".to_string(),
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT.to_string(),
        "12:00:03".to_string(),
        "Checked disk usage.".to_string(),
    );
    let msg_2: ChatMessageData = ChatMessageData::new(
        "msg-calls-2".to_string(),
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT.to_string(),
        "12:00:04".to_string(),
        "Ran enterprise diagnostics.".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![msg_1, msg_2]);
    state.bind_turn_call_records_to_message("msg-calls-1", &[call_rec]);
    state.bind_turn_call_records_to_message("msg-calls-2", &[long_verb_rec]);
    let _: FrameStats = settle_app_animations(&mut app);
    let mut found_header_h: Option<f32> = None;
    let mut found_meta_text: Option<String> = None;
    let mut found_meta_h: Option<f32> = None;
    let mut narrow_latency_clipped: bool = false;
    app.get_context().get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(id) = stack.pop() {
                let Some(node) = tree.get_node(id) else {
                    continue;
                };
                if let NodeKind::Text(txt) = node.get_kind() {
                    let b: Rect = node.get_layout_box().get_bounds();
                    if txt.contains("df -h /")
                        && !txt.contains("local")
                        && let Some(pid) = node.parent_id()
                        && let Some(pnode) = tree.get_node(pid)
                    {
                        found_header_h = Some(pnode.get_layout_box().get_bounds().get_height());
                    }
                    if txt.contains("local") && txt.contains("12:00:01") {
                        found_meta_text = Some(txt.clone());
                        found_meta_h = Some(b.get_height());
                    }
                    if txt.trim() == "128ms"
                        && let Some(pid) = node.parent_id()
                        && let Some(pnode) = tree.get_node(pid)
                    {
                        let pb: Rect = pnode.get_layout_box().get_bounds();
                        if b.get_x() + b.get_width() > pb.get_x() + pb.get_width() + 1.0 {
                            narrow_latency_clipped = true;
                        }
                    }
                }
                for child in tree.children_iter(id) {
                    stack.push(child);
                }
            }
        },
        (),
    );
    let hdr_h: f32 = found_header_h.expect("rendered run_command header row");
    assert!(
        hdr_h <= 38.0,
        "run_command header row must stay single-line (<= 38px), got {hdr_h}"
    );
    let meta_txt: String = found_meta_text.expect("rendered expanded meta_caption");
    assert!(!meta_txt.contains('\n') && !meta_txt.contains('\r'));
    assert!(
        found_meta_h.unwrap_or(99.0) <= 28.0,
        "expanded meta_caption must stay single-line, got {:?}",
        found_meta_h
    );
    assert!(
        !narrow_latency_clipped,
        "narrow viewport long single-token verb must not clip latency badge"
    );
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn chinese_utf8_streaming_split_and_sentinel_never_panic_on_any_prefix() {
    let reply: &str = "你好，我在听。今天想聊点什么？";
    assert_eq!(reply.len(), 45);
    assert!(!reply.is_char_boundary(22));
    let mut cache: StreamingOpenUiParseCache = StreamingOpenUiParseCache::default();
    let mut prefix: String = String::new();
    for ch in reply.chars() {
        prefix.push(ch);
        let stripped: String = SwarmBoardEngine::strip_sentinel_markers_streaming(&prefix);
        assert_eq!(stripped, prefix);
        let (prose, blocks): (String, Vec<DynamicUiBlock>) =
            split_streaming_markdown_and_openui_cached(&stripped, &mut cache);
        assert_eq!(prose, prefix);
        assert!(blocks.is_empty());
    }
    let (final_prose, final_blocks): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui_cached(reply, &mut cache);
    assert_eq!(final_prose, reply);
    assert!(final_blocks.is_empty());
}

#[test]
fn client_control_full_audit_remediation_covers_snapshots_models_admin_extensions_voice_peer_session_and_prefs()
 {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let home: PathBuf = make_app_temp_dir("cc-remediation-home");
    let ws: PathBuf = make_app_temp_dir("cc-remediation-ws");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Hello snapshot".to_string(),
        Vec::new(),
    );
    let snap_created: Value = state
        .execute_client_control_action(ClientControlAction::SnapshotControl {
            op: "create".to_string(),
            label: Some("before-edit".to_string()),
            selector: None,
        })
        .unwrap();
    assert_eq!(snap_created.get("ok").and_then(Value::as_bool), Some(true));
    let snap_list: Value = state
        .execute_client_control_action(ClientControlAction::SnapshotControl {
            op: "list".to_string(),
            label: None,
            selector: None,
        })
        .unwrap();
    assert!(
        snap_list
            .get("snapshots")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            >= 1
    );
    let snap_restore: Value = state
        .execute_client_control_action(ClientControlAction::SnapshotControl {
            op: "restore".to_string(),
            label: None,
            selector: Some("latest".to_string()),
        })
        .unwrap();
    assert_eq!(snap_restore.get("ok").and_then(Value::as_bool), Some(true));
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SnapshotControl {
                op: "delete".to_string(),
                label: None,
                selector: None,
            })
            .is_err()
    );
    let snap_del: Value = state
        .execute_client_control_action(ClientControlAction::SnapshotControl {
            op: "delete".to_string(),
            label: None,
            selector: Some("latest".to_string()),
        })
        .unwrap();
    assert_eq!(snap_del.get("ok").and_then(Value::as_bool), Some(true));
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SnapshotControl {
                op: "bogus".to_string(),
                label: None,
                selector: None,
            })
            .is_err()
    );
    let _: Value = state
        .execute_client_control_action(ClientControlAction::UpsertModel {
            profile_id: "cc-admin-prof".to_string(),
            name: "Admin Test".to_string(),
            wire_api: Some("openai_chat".to_string()),
            base_url: "http://127.0.0.1:1/v1".to_string(),
            model_id: "gpt-5".to_string(),
            api_key: Some("sk-test".to_string()),
            context_window: Some(128_000),
            request_params: None,
            custom_headers: None,
            set_active: true,
        })
        .unwrap();
    let fetch_res: Value = state
        .execute_client_control_action(ClientControlAction::ModelsAdmin {
            op: "fetch_models".to_string(),
            profile_id: Some("cc-admin-prof".to_string()),
        })
        .unwrap();
    assert_eq!(
        fetch_res.get("started").and_then(Value::as_bool),
        Some(true)
    );
    let test_res: Value = state
        .execute_client_control_action(ClientControlAction::ModelsAdmin {
            op: "test_connection".to_string(),
            profile_id: None,
        })
        .unwrap();
    assert_eq!(test_res.get("started").and_then(Value::as_bool), Some(true));
    assert!(
        state
            .execute_client_control_action(ClientControlAction::ModelsAdmin {
                op: "fetch_models".to_string(),
                profile_id: Some("nonexistent-prof".to_string()),
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::ModelsAdmin {
                op: "bogus".to_string(),
                profile_id: None,
            })
            .is_err()
    );
    let pin_res: Value = state
        .execute_client_control_action(ClientControlAction::ExtensionsControl {
            op: "pin_sidebar".to_string(),
            id: Some("view.memory".to_string()),
            scope: None,
            url: None,
            content: None,
        })
        .unwrap();
    assert!(
        pin_res
            .get("result")
            .and_then(Value::as_array)
            .is_some_and(|arr: &Vec<Value>| arr
                .iter()
                .any(|v: &Value| v.as_str() == Some("view.memory")))
    );
    let unpin_res: Value = state
        .execute_client_control_action(ClientControlAction::ExtensionsControl {
            op: "unpin_sidebar".to_string(),
            id: Some("view.memory".to_string()),
            scope: None,
            url: None,
            content: None,
        })
        .unwrap();
    assert!(
        unpin_res
            .get("result")
            .and_then(Value::as_array)
            .is_some_and(|arr: &Vec<Value>| arr.is_empty())
    );
    let ext_manifest: &str = r#"{"id":"ext.cc.uninstall","name":"Ext CC","version":"0.1.0","description":"Demo","category":"custom","commands":[],"tools":[],"views":[]}"#;
    let _: Value = state
        .execute_client_control_action(ClientControlAction::ImportPluginJson {
            manifest_json: ext_manifest.to_string(),
        })
        .unwrap();
    let uninstall_res: Value = state
        .execute_client_control_action(ClientControlAction::ExtensionsControl {
            op: "uninstall_plugin".to_string(),
            id: Some("ext.cc.uninstall".to_string()),
            scope: None,
            url: None,
            content: None,
        })
        .unwrap();
    assert_eq!(
        uninstall_res
            .pointer("/result/removed")
            .and_then(Value::as_bool),
        Some(true)
    );
    let install_skill_res: Value = state
        .execute_client_control_action(ClientControlAction::ExtensionsControl {
            op: "install_skill".to_string(),
            id: Some("cc-audit-skill".to_string()),
            scope: Some("workspace".to_string()),
            url: None,
            content: Some(
                "---\nname: cc-audit-skill\ndescription: Audit helper\n---\n# Audit\n".to_string(),
            ),
        })
        .unwrap();
    assert_eq!(
        install_skill_res.get("ok").and_then(Value::as_bool),
        Some(true)
    );
    assert!(ws.join(".agents/skills/cc-audit-skill/SKILL.md").is_file());
    let uninstall_skill_res: Value = state
        .execute_client_control_action(ClientControlAction::ExtensionsControl {
            op: "uninstall_skill".to_string(),
            id: Some("cc-audit-skill".to_string()),
            scope: Some("workspace".to_string()),
            url: None,
            content: None,
        })
        .unwrap();
    assert_eq!(
        uninstall_skill_res
            .pointer("/result/removed")
            .and_then(Value::as_bool),
        Some(true)
    );
    assert!(!ws.join(".agents/skills/cc-audit-skill").exists());
    assert!(
        state
            .execute_client_control_action(ClientControlAction::ExtensionsControl {
                op: "install_skill".to_string(),
                id: None,
                scope: Some("bad-scope".to_string()),
                url: None,
                content: Some("# x".to_string()),
            })
            .is_err()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::ExtensionsControl {
                op: "install_skill".to_string(),
                id: None,
                scope: None,
                url: None,
                content: None,
            })
            .is_err()
    );
    let voice_del_absent: Value = state
        .execute_client_control_action(ClientControlAction::VoiceCallControl {
            op: "delete_model".to_string(),
            thread_id: None,
            audio_route: None,
            endpointing_mode: None,
            model_id: Some(VOICE_MODEL_ID_WHISPER_TINY.to_string()),
        })
        .unwrap();
    assert_eq!(
        voice_del_absent
            .pointer("/result/removed")
            .and_then(Value::as_bool),
        Some(false)
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::VoiceCallControl {
                op: "install_model".to_string(),
                thread_id: None,
                audio_route: None,
                endpointing_mode: None,
                model_id: Some("nonexistent-voice-model".to_string()),
            })
            .is_err()
    );
    let cam_res: Value = state
        .execute_client_control_action(ClientControlAction::VoiceCallControl {
            op: "toggle_camera".to_string(),
            thread_id: None,
            audio_route: None,
            endpointing_mode: None,
            model_id: None,
        })
        .unwrap();
    assert_eq!(cam_res.get("ok").and_then(Value::as_bool), Some(true));
    let scr_res: Value = state
        .execute_client_control_action(ClientControlAction::VoiceCallControl {
            op: "toggle_screen_share".to_string(),
            thread_id: None,
            audio_route: None,
            endpointing_mode: None,
            model_id: None,
        })
        .unwrap();
    assert_eq!(scr_res.get("ok").and_then(Value::as_bool), Some(true));
    if state.get_camera_active().get_untracked() {
        let _: bool = state.toggle_camera();
    }
    if state.get_screen_share_active().get_untracked() {
        let _: bool = state.toggle_screen_share();
    }
    assert!(
        state
            .execute_client_control_action(ClientControlAction::PeerA2aControl {
                op: "pair_uri".to_string(),
                bind_addr: None,
                token: None,
                peer_id: None,
                peer_name: None,
                peer_url: None,
                uri: Some("not-a-valid-uri".to_string()),
            })
            .is_err()
    );
    let paired_pc: PairedPcProfile = PairedPcProfile::new(
        "pc-cc-1".to_string(),
        "Studio Mac".to_string(),
        "http://127.0.0.1:47899".to_string(),
        "tok".to_string(),
        "ws".to_string(),
        "gpt-5".to_string(),
    );
    let _: bool = state.get_paired_pcs().set(vec![paired_pc]);
    let remote_thread: Value = state
        .execute_client_control_action(ClientControlAction::CreateThread {
            title: Some("Remote Session".to_string()),
            initial_message: None,
            execution_target: Some("remote:pc-cc-1".to_string()),
        })
        .unwrap();
    assert!(
        remote_thread
            .get("execution_target")
            .and_then(Value::as_str)
            .is_some_and(|s: &str| s.contains("pc-cc-1"))
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::CreateThread {
                title: None,
                initial_message: None,
                execution_target: Some("remote:missing-pc".to_string()),
            })
            .is_err()
    );
    let local_thread: Value = state
        .execute_client_control_action(ClientControlAction::CreateThread {
            title: Some("Local Session".to_string()),
            initial_message: None,
            execution_target: Some("local".to_string()),
        })
        .unwrap();
    assert!(
        local_thread
            .get("execution_target")
            .and_then(Value::as_str)
            .is_some_and(|s: &str| s.contains("Local"))
    );
    let remove_pc_res: Value = state
        .execute_client_control_action(ClientControlAction::PeerA2aControl {
            op: "remove_peer".to_string(),
            bind_addr: None,
            token: None,
            peer_id: Some("pc-cc-1".to_string()),
            peer_name: None,
            peer_url: None,
            uri: None,
        })
        .unwrap();
    assert_eq!(
        remove_pc_res
            .pointer("/result/removed")
            .and_then(Value::as_bool),
        Some(true)
    );
    let att_file: PathBuf = ws.join("cc_attach.txt");
    fs::write(&att_file, "attached via client_session_control\n").unwrap();
    let attach_res: Value = state
        .execute_client_control_action(ClientControlAction::SessionControl {
            op: "attach_file".to_string(),
            thread_id: None,
            max_subagents: None,
            message_id: None,
            path: Some(att_file.to_string_lossy().into_owned()),
        })
        .unwrap();
    assert_eq!(
        attach_res
            .pointer("/result/attachments")
            .and_then(Value::as_u64),
        Some(1)
    );
    let retry_res: Value = state
        .execute_client_control_action(ClientControlAction::SessionControl {
            op: "retry".to_string(),
            thread_id: None,
            max_subagents: None,
            message_id: None,
            path: None,
        })
        .unwrap();
    assert_eq!(retry_res.get("ok").and_then(Value::as_bool), Some(true));
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SessionControl {
                op: "regenerate".to_string(),
                thread_id: None,
                max_subagents: None,
                message_id: None,
                path: None,
            })
            .is_err()
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Regen target".to_string(),
        Vec::new(),
    );
    let regen_res: Value = state
        .execute_client_control_action(ClientControlAction::SessionControl {
            op: "regenerate".to_string(),
            thread_id: None,
            max_subagents: None,
            message_id: None,
            path: None,
        })
        .unwrap();
    assert_eq!(regen_res.get("ok").and_then(Value::as_bool), Some(true));
    let mut patch: ClientPreferencesPatch = ClientPreferencesPatch::default();
    let _: &mut ClientPreferencesPatch = patch
        .set_reduced_motion(Some(true))
        .set_send_dispatch_mode(Some(SendDispatchMode::Interrupt))
        .set_default_left_pane_open(Some(false))
        .set_default_right_pane_open(Some(true))
        .set_allowed_workspace_roots(Some(vec![ws.to_string_lossy().into_owned()]))
        .set_sandbox_require_os_isolation(Some(true))
        .set_hot_update_url(Some("http://127.0.0.1:9988/".to_string()))
        .set_hot_update_project(Some("euv-agent".to_string()))
        .set_hot_update_channel(Some("canary".to_string()));
    let _: Value = state
        .execute_client_control_action(ClientControlAction::UpdatePreferences(patch))
        .unwrap();
    let updated_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    assert!(updated_prefs.get_reduced_motion());
    assert_eq!(
        updated_prefs.get_send_dispatch_mode(),
        SendDispatchMode::Interrupt
    );
    assert!(!updated_prefs.get_default_left_pane_open());
    assert!(updated_prefs.get_default_right_pane_open());
    assert_eq!(updated_prefs.get_allowed_workspace_roots().len(), 1);
    assert!(updated_prefs.get_sandbox_require_os_isolation());
    assert_eq!(updated_prefs.get_hot_update_url(), "http://127.0.0.1:9988");
    assert_eq!(updated_prefs.get_hot_update_channel(), "canary");
    assert_eq!(
        state.get_hot_update_url_input().get_untracked(),
        "http://127.0.0.1:9988"
    );
    state.disconnect_hot_updates();
    state.apply_signal_health_probe_result(
        "http://127.0.0.1:1",
        Err("connection refused".to_string()),
    );
    assert!(state.get_signal_last_health().get_untracked().is_none());
    assert!(
        state
            .get_signal_status_notice()
            .get_untracked()
            .contains("Signaling health error:")
    );
    assert!(state.probe_signal_health_async("ftp://invalid").is_err());
    let (tx_sk, rx_sk): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx_sk.send(VoiceAsyncEvent::SkillInstallFinished {
            url: "https://example.com/SKILL.md".to_string(),
            scope: SkillInstallScope::WorkspaceDotAgents,
            outcome: Err("404".to_string()),
        });
    {
        let AgentClientState {
            pending_voice_rxs, ..
        } = &state;
        pending_voice_rxs.borrow_mut().push(rx_sk);
    }
    let _: bool = state.poll_voice_events();
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}
