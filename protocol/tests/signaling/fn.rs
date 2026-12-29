use super::*;

#[test]
fn signal_v2_wire_dtos_match_commerce_suite_schema_roundtrip() {
    let modes: [(SignalTopologyMode, &str); 4] = [
        (SignalTopologyMode::Direct, "\"direct\""),
        (SignalTopologyMode::HubSpoke, "\"hub_spoke\""),
        (SignalTopologyMode::Mesh, "\"mesh\""),
        (SignalTopologyMode::Hybrid, "\"hybrid\""),
    ];
    for (mode, expected) in modes {
        let encoded: String = serde_json::to_string(&mode).unwrap();
        assert_eq!(encoded, expected);
        let decoded: SignalTopologyMode = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, mode);
    }
    let roles: [(SignalNodeRole, &str); 5] = [
        (SignalNodeRole::Hub, "\"hub\""),
        (SignalNodeRole::Agent, "\"agent\""),
        (SignalNodeRole::Worker, "\"worker\""),
        (SignalNodeRole::Controller, "\"controller\""),
        (SignalNodeRole::Relay, "\"relay\""),
    ];
    for (role, expected) in roles {
        let encoded: String = serde_json::to_string(&role).unwrap();
        assert_eq!(encoded, expected);
        let decoded: SignalNodeRole = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, role);
    }
    let create_msg: SignalClientMessage = SignalClientMessage::CreateNetwork {
        network_name: Some("Alpha Mesh".to_string()),
        topology_mode: SignalTopologyMode::HubSpoke,
        max_nodes: Some(16),
        role: Some(SignalNodeRole::Hub),
        invite_max_uses: Some(10),
        invite_ttl_secs: Some(600),
        allowed_roles: vec![SignalNodeRole::Agent, SignalNodeRole::Worker],
        device_id: "dev-hub-1".to_string(),
        device_name: "Mac Studio".to_string(),
        platform: Some("macOS".to_string()),
        workspace_name: Some("euv".to_string()),
        protocol_version: Some(SIGNAL_PROTOCOL_VERSION.to_string()),
        public_key: None,
        capabilities: vec!["chat".to_string(), "tools".to_string()],
        direct_endpoints: vec!["http://192.168.1.10:47890".to_string()],
    };
    let wire_json: String = serde_json::to_string(&create_msg).unwrap();
    assert!(wire_json.contains("\"type\":\"create_network\""));
    assert!(wire_json.contains("\"topology_mode\":\"hub_spoke\""));
    let back: SignalClientMessage = serde_json::from_str(&wire_json).unwrap();
    assert_eq!(back, create_msg);
    let relay_msg: SignalClientMessage = SignalClientMessage::Relay {
        network_id: "net-1".to_string(),
        scope: SignalRouteScope::Role,
        to_node_id: None,
        to_node_ids: Vec::new(),
        target_role: Some(SignalNodeRole::Worker),
        msg_id: Some("m-1".to_string()),
        correlation_id: Some("c-1".to_string()),
        ttl: Some(4),
        hop_path: Vec::new(),
        encoding: Some("json".to_string()),
        payload: json!({"kind":"task","prompt":"run checks"}),
    };
    let relay_wire: String = serde_json::to_string(&relay_msg).unwrap();
    assert!(relay_wire.contains("\"type\":\"relay\""));
    assert!(relay_wire.contains("\"scope\":\"role\""));
    let relay_back: SignalClientMessage = serde_json::from_str(&relay_wire).unwrap();
    assert_eq!(relay_back, relay_msg);
}

#[test]
fn signal_invite_qr_uri_join_code_ws_url_and_unified_scanner_dispatch() {
    assert_eq!(
        SignalInviteQrPayload::normalize_join_code(" abcd ef23 "),
        Some("ABCD-EF23".to_string())
    );
    assert_eq!(
        SignalInviteQrPayload::normalize_join_code("o1li0000"),
        Some("0111-0000".to_string())
    );
    assert_eq!(SignalInviteQrPayload::normalize_join_code("short"), None);
    assert_eq!(
        SignalInviteQrPayload::normalize_join_code("UUUU-UUUU"),
        None
    );
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url("https://devhub.vip/", SIGNAL_WS_PATH).unwrap(),
        "wss://devhub.vip/api/signal/v1/ws"
    );
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url("http://127.0.0.1:8080", SIGNAL_WS_PATH).unwrap(),
        "ws://127.0.0.1:8080/api/signal/v1/ws"
    );
    assert!(SignalInviteQrPayload::http_to_ws_url("ftp://bad.host", SIGNAL_WS_PATH).is_err());
    let mut invite: SignalInviteQrPayload = SignalInviteQrPayload::default();
    let _: &mut SignalInviteQrPayload = invite
        .set_server_url("https://devhub.vip".to_string())
        .set_join_code("ABCD-EF23".to_string())
        .set_network_id("0123456789abcdef0123456789abcdef".to_string())
        .set_join_secret("secret-hex-256".to_string())
        .set_topology_mode(SignalTopologyMode::Mesh)
        .set_network_name("Cluster One".to_string());
    let uri: String = invite.to_signal_uri();
    assert!(uri.starts_with(UNIFIED_QR_SIGNAL_PREFIX));
    let parsed: EuvAgentQrProtocol = PeerPairingPayload::parse_qr_protocol(&uri).unwrap();
    match parsed {
        EuvAgentQrProtocol::DistributedSignalInvite(decoded) => {
            assert_eq!(decoded.get_server_url(), "https://devhub.vip");
            assert_eq!(decoded.get_join_code(), "ABCD-EF23");
            assert_eq!(decoded.get_network_id(), "0123456789abcdef0123456789abcdef");
            assert_eq!(decoded.get_join_secret(), "secret-hex-256");
            assert_eq!(decoded.get_topology_mode(), SignalTopologyMode::Mesh);
            assert_eq!(decoded.get_network_name(), "Cluster One");
        }
        other => panic!("expected DistributedSignalInvite, got {other:?}"),
    }
    let code_only: EuvAgentQrProtocol = PeerPairingPayload::parse_qr_protocol("9K3M-7P2Q").unwrap();
    match code_only {
        EuvAgentQrProtocol::DistributedSignalInvite(decoded) => {
            assert!(decoded.get_server_url().is_empty());
            assert_eq!(decoded.get_join_code(), "9K3M-7P2Q");
        }
        other => panic!("expected code-only DistributedSignalInvite, got {other:?}"),
    }
    let bare_from_uri: SignalInviteQrPayload =
        SignalInviteQrPayload::from_signal_uri("9K3M-7P2Q").unwrap();
    assert!(bare_from_uri.get_server_url().is_empty());
    assert_eq!(bare_from_uri.get_join_code(), "9K3M-7P2Q");
    let net_secret_uri: &str = "euv-agent://signal?v=2&srv=https%3A%2F%2Fcustom.signal.example&net=net-secret-1&sec=hex-secret-256";
    let net_secret_decoded: SignalInviteQrPayload =
        SignalInviteQrPayload::from_signal_uri(net_secret_uri).unwrap();
    assert_eq!(
        net_secret_decoded.get_server_url(),
        "https://custom.signal.example"
    );
    assert!(net_secret_decoded.get_join_code().is_empty());
    assert_eq!(net_secret_decoded.get_network_id(), "net-secret-1");
    assert_eq!(net_secret_decoded.get_join_secret(), "hex-secret-256");
}

#[test]
fn signal_store_topology_helpers_preferences_and_client_control_action() {
    let mut store: SignalNetworkStore = SignalNetworkStore::default();
    let mut profile: SavedSignalNetworkProfile = SavedSignalNetworkProfile::default();
    let _: &mut SavedSignalNetworkProfile = profile
        .set_network_id("net-a".to_string())
        .set_network_name("Dev Mesh".to_string())
        .set_server_url("https://devhub.vip".to_string())
        .set_topology_mode(SignalTopologyMode::Hybrid)
        .set_node_id("node-1".to_string())
        .set_node_secret("sec-1".to_string())
        .set_role(SignalNodeRole::Hub);
    store.upsert_network(profile.clone());
    assert_eq!(store.get_networks().len(), 1);
    assert_eq!(
        store
            .find_network("net-a")
            .map(|p: &SavedSignalNetworkProfile| p.get_node_id().as_str()),
        Some("node-1")
    );
    assert!(store.remove_network("net-a"));
    assert!(store.get_networks().is_empty());
    let prefs: UserPreferences = UserPreferences::default();
    assert_eq!(
        prefs.get_signaling_server_url(),
        DEFAULT_SIGNALING_SERVER_URL
    );
    assert!(prefs.get_hot_update_url().is_empty());
    let mut custom: UserPreferences = prefs.clone();
    let _: &mut UserPreferences = custom
        .set_signaling_server_url(" https://devhub.vip/ ".to_string())
        .set_hot_update_url(" http://127.0.0.1:8787/ ".to_string());
    let clean: UserPreferences = custom.sanitized();
    assert_eq!(clean.get_signaling_server_url(), "https://devhub.vip");
    assert_eq!(clean.get_hot_update_url(), "http://127.0.0.1:8787");
    let action: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_SIGNAL_MESH,
        r#"{"op":"create","topology_mode":"mesh","network_name":"Lab","role":"hub","max_nodes":12}"#,
    )
    .unwrap();
    match action {
        ClientControlAction::SignalMeshControl {
            op,
            topology_mode,
            network_name,
            role,
            max_nodes,
            ..
        } => {
            assert_eq!(op, "create");
            assert_eq!(topology_mode.as_deref(), Some("mesh"));
            assert_eq!(network_name.as_deref(), Some("Lab"));
            assert_eq!(role.as_deref(), Some("hub"));
            assert_eq!(max_nodes, Some(12));
        }
        other => panic!("expected SignalMeshControl, got {other:?}"),
    }
}

#[test]
fn signal_enum_tokens_indices_uri_edge_cases_and_store_update() {
    let modes: [(SignalTopologyMode, usize, &str); 4] = [
        (SignalTopologyMode::Direct, 0, "direct"),
        (SignalTopologyMode::HubSpoke, 1, "hub_spoke"),
        (SignalTopologyMode::Mesh, 2, "mesh"),
        (SignalTopologyMode::Hybrid, 3, "hybrid"),
    ];
    for (mode, idx, tok) in modes {
        assert_eq!(mode.as_str(), tok);
        assert_eq!(mode.to_index(), idx);
        assert_eq!(SignalTopologyMode::from_index(idx), mode);
        assert_eq!(SignalTopologyMode::from_token(tok), Some(mode));
    }
    assert_eq!(
        SignalTopologyMode::from_token("HUB-SPOKE"),
        Some(SignalTopologyMode::HubSpoke)
    );
    assert_eq!(SignalTopologyMode::from_token("unknown"), None);
    assert_eq!(SignalTopologyMode::from_index(99), SignalTopologyMode::Mesh);

    let roles: [(SignalNodeRole, usize, &str); 5] = [
        (SignalNodeRole::Hub, 0, "hub"),
        (SignalNodeRole::Agent, 1, "agent"),
        (SignalNodeRole::Worker, 2, "worker"),
        (SignalNodeRole::Controller, 3, "controller"),
        (SignalNodeRole::Relay, 4, "relay"),
    ];
    for (role, idx, tok) in roles {
        assert_eq!(role.as_str(), tok);
        assert_eq!(role.to_index(), idx);
        assert_eq!(SignalNodeRole::from_index(idx), role);
        assert_eq!(SignalNodeRole::from_token(tok), Some(role));
    }
    assert_eq!(SignalNodeRole::from_token("unknown"), None);
    assert_eq!(SignalNodeRole::from_index(99), SignalNodeRole::Agent);

    let scopes: [(SignalRouteScope, &str); 5] = [
        (SignalRouteScope::Unicast, "unicast"),
        (SignalRouteScope::Multicast, "multicast"),
        (SignalRouteScope::Broadcast, "broadcast"),
        (SignalRouteScope::Hub, "hub"),
        (SignalRouteScope::Role, "role"),
    ];
    for (scope, tok) in scopes {
        assert_eq!(scope.as_str(), tok);
        assert_eq!(SignalRouteScope::from_token(tok), Some(scope));
    }
    assert_eq!(SignalRouteScope::from_token("unknown"), None);

    let mut topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
    let n1: SignalNodeInfo = SignalNodeInfo::new(
        "n1".to_string(),
        SignalNodeRole::Hub,
        true,
        SignalNodeMetadata::default(),
        1,
        1,
    );
    let n2: SignalNodeInfo = SignalNodeInfo::new(
        "n2".to_string(),
        SignalNodeRole::Worker,
        true,
        SignalNodeMetadata::default(),
        1,
        1,
    );
    let n3: SignalNodeInfo = SignalNodeInfo::new(
        "n3".to_string(),
        SignalNodeRole::Worker,
        false,
        SignalNodeMetadata::default(),
        1,
        1,
    );
    let _: &mut SignalTopologySnapshot = topo.set_nodes(vec![n1, n2, n3]);
    assert_eq!(topo.online_node_count(), 2);
    assert!(topo.find_node("n2").is_some());
    assert!(topo.find_node("missing").is_none());
    let online_workers: Vec<&SignalNodeInfo> = topo.online_nodes_with_role(SignalNodeRole::Worker);
    assert_eq!(online_workers.len(), 1);
    assert_eq!(online_workers[0].get_node_id(), "n2");

    assert_eq!(
        SignalInviteQrPayload::normalize_join_code("ABCD_EF23"),
        Some("ABCD-EF23".to_string())
    );
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url("wss://devhub.vip", "").unwrap(),
        "wss://devhub.vip"
    );
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url("ws://127.0.0.1:8080", "api/ws").unwrap(),
        "ws://127.0.0.1:8080/api/ws"
    );
    assert!(SignalInviteQrPayload::http_to_ws_url("https://", SIGNAL_WS_PATH).is_err());

    let mut zero_ver_invite: SignalInviteQrPayload = SignalInviteQrPayload::default();
    let _: &mut SignalInviteQrPayload = zero_ver_invite
        .set_version(0)
        .set_server_url(String::new())
        .set_join_code("ABCD-EF23".to_string())
        .set_suggested_role(Some(SignalNodeRole::Worker));
    let encoded_uri: String = zero_ver_invite.to_signal_uri();
    assert!(encoded_uri.contains("v=2"));
    assert!(encoded_uri.contains("role=worker"));
    let decoded_role: SignalInviteQrPayload =
        SignalInviteQrPayload::from_signal_uri(&encoded_uri).unwrap();
    assert_eq!(
        decoded_role.get_suggested_role(),
        Some(SignalNodeRole::Worker)
    );

    assert!(SignalInviteQrPayload::from_signal_uri("").is_err());
    assert!(SignalInviteQrPayload::from_signal_uri("https://devhub.vip").is_err());
    assert!(SignalInviteQrPayload::from_signal_uri("euv-agent://signal").is_err());
    assert!(SignalInviteQrPayload::from_signal_uri("euv-agent://signal?").is_err());
    assert!(SignalInviteQrPayload::from_signal_uri("euv-agent://signal?broken_pair").is_err());
    assert!(
        SignalInviteQrPayload::from_signal_uri("euv-agent://signal?v=abc&code=ABCD-EF23").is_err()
    );
    assert!(
        SignalInviteQrPayload::from_signal_uri("euv-agent://signal?v=9&code=ABCD-EF23").is_err()
    );
    assert!(SignalInviteQrPayload::from_signal_uri("euv-agent://signal?v=2&srv=").is_err());
    let extra_uri: &str =
        "euv-agent://signal?v=2&&srv=&code=ABCD-EF23&mode=unknown&role=controller&extra=1";
    let extra_parsed: SignalInviteQrPayload =
        SignalInviteQrPayload::from_signal_uri(extra_uri).unwrap();
    assert_eq!(extra_parsed.get_server_url(), DEFAULT_SIGNALING_SERVER_URL);
    assert_eq!(
        extra_parsed.get_suggested_role(),
        Some(SignalNodeRole::Controller)
    );
    assert!(SignalInviteQrPayload::from_signal_uri("euv-agent://signal?v=2&code=bad").is_err());

    let mut store: SignalNetworkStore = SignalNetworkStore::default();
    let mut prof1: SavedSignalNetworkProfile = SavedSignalNetworkProfile::default();
    let _: &mut SavedSignalNetworkProfile = prof1
        .set_network_id("net-u".to_string())
        .set_node_id("node-old".to_string());
    store.upsert_network(prof1);
    let mut prof2: SavedSignalNetworkProfile = SavedSignalNetworkProfile::default();
    let _: &mut SavedSignalNetworkProfile = prof2
        .set_network_id("net-u".to_string())
        .set_node_id("node-new".to_string());
    store.upsert_network(prof2);
    assert_eq!(store.get_networks().len(), 1);
    assert_eq!(
        store.find_network("net-u").unwrap().get_node_id(),
        "node-new"
    );
    assert!(!store.remove_network("nonexistent"));

    let mut dirty_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = dirty_prefs
        .set_signaling_server_url(String::new())
        .set_hot_update_url("http://bad\0url".to_string())
        .set_hot_update_project(String::new())
        .set_hot_update_channel("chan\0bad".to_string());
    let cleaned_prefs: UserPreferences = dirty_prefs.sanitized();
    assert_eq!(
        cleaned_prefs.get_signaling_server_url(),
        DEFAULT_SIGNALING_SERVER_URL
    );
    assert!(cleaned_prefs.get_hot_update_url().is_empty());
    assert_eq!(
        cleaned_prefs.get_hot_update_project(),
        DEFAULT_HOT_UPDATE_PROJECT
    );
    assert_eq!(
        cleaned_prefs.get_hot_update_channel(),
        DEFAULT_HOT_UPDATE_CHANNEL
    );

    let mut nul_sig_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = nul_sig_prefs
        .set_signaling_server_url("https://bad\0host".to_string())
        .set_hot_update_project("proj\0bad".to_string())
        .set_hot_update_channel(String::new());
    let cleaned_nul: UserPreferences = nul_sig_prefs.sanitized();
    assert_eq!(
        cleaned_nul.get_signaling_server_url(),
        DEFAULT_SIGNALING_SERVER_URL
    );
    assert_eq!(
        cleaned_nul.get_hot_update_project(),
        DEFAULT_HOT_UPDATE_PROJECT
    );
    assert_eq!(
        cleaned_nul.get_hot_update_channel(),
        DEFAULT_HOT_UPDATE_CHANNEL
    );

    assert!(ClientControlAction::from_tool_call(TOOL_CLIENT_SIGNAL_MESH, "{}").is_err());
}

#[test]
fn convert_http_to_ws_url_does_not_duplicate_existing_ws_path() {
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url(
            "https://devhub.vip/api/signal/v1/ws",
            SIGNAL_WS_PATH
        )
        .unwrap(),
        "wss://devhub.vip/api/signal/v1/ws"
    );
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url(
            "https://devhub.vip/api/signal/v1/ws/",
            SIGNAL_WS_PATH
        )
        .unwrap(),
        "wss://devhub.vip/api/signal/v1/ws"
    );
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url("wss://devhub.vip/api/signal/v1/ws", SIGNAL_WS_PATH)
            .unwrap(),
        "wss://devhub.vip/api/signal/v1/ws"
    );
    assert_eq!(
        SignalInviteQrPayload::http_to_ws_url(
            "http://127.0.0.1:8080/api/signal/v1/ws",
            SIGNAL_WS_PATH
        )
        .unwrap(),
        "ws://127.0.0.1:8080/api/signal/v1/ws"
    );
}
