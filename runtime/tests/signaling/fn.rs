use super::*;

#[test]
fn signaling_ws_accept_key_matches_rfc6455_test_vector() {
    let accept: String = SignalMeshClient::compute_ws_accept_key("dGhlIHNhbXBsZSBub25jZQ==");
    assert_eq!(accept, "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
}

#[test]
fn signaling_store_saves_loads_and_sets_owner_permissions() {
    let dir: PathBuf = make_temp_dir("signal_store_rt");
    let store_path: PathBuf = dir.join(SIGNAL_NETWORKS_FILE_NAME);
    let mut store: SignalNetworkStore = SignalNetworkStore::default();
    let mut prof: SavedSignalNetworkProfile = SavedSignalNetworkProfile::default();
    let _: &mut SavedSignalNetworkProfile = prof
        .set_network_id("net-123".to_string())
        .set_network_name("Mesh One".to_string())
        .set_server_url("https://devhub.vip".to_string())
        .set_topology_mode(SignalTopologyMode::Mesh)
        .set_node_id("node-1".to_string())
        .set_node_secret("sec-abc".to_string())
        .set_role(SignalNodeRole::Hub)
        .set_device_id("dev-1".to_string())
        .set_last_join_code("ABCD-EF23".to_string());
    store.upsert_network(prof);
    SignalMeshClient::save_signal_networks(&store_path, &store).unwrap();
    let loaded: SignalNetworkStore = SignalMeshClient::load_signal_networks(&store_path);
    assert_eq!(loaded, store);
    #[cfg(unix)]
    {
        let mode: u32 = fs::metadata(&store_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
fn read_masked_client_ws_frame(stream: &mut TcpStream) -> Option<(u8, Vec<u8>)> {
    let mut head: [u8; 2] = [0u8; 2];
    stream.read_exact(&mut head).ok()?;
    let opcode: u8 = head[0] & 0x0F;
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
    Some((opcode, payload))
}

#[cfg(not(target_arch = "wasm32"))]
fn write_unmasked_server_ws_frame(stream: &mut TcpStream, opcode: u8, payload: &[u8]) {
    let mut frame: Vec<u8> = Vec::with_capacity(payload.len() + 10);
    frame.push(0x80 | (opcode & 0x0F));
    if payload.len() < 126 {
        frame.push(payload.len() as u8);
    } else if payload.len() <= usize::from(u16::MAX) {
        frame.push(126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        frame.push(127);
        frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(payload);
    stream.write_all(&frame).unwrap();
    stream.flush().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn signaling_mesh_session_runs_live_ws_create_ping_pong_relay_and_topology() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let pong_received: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let pong_flag: Arc<AtomicBool> = Arc::clone(&pong_received);
    let server_thread: JoinHandle<()> = spawn(move || {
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
        let (op1, payload1): (u8, Vec<u8>) = read_masked_client_ws_frame(&mut stream).unwrap();
        assert_eq!(op1, 0x1);
        let first_msg: SignalClientMessage = from_slice(&payload1).unwrap();
        assert!(matches!(
            first_msg,
            SignalClientMessage::CreateNetwork { .. }
        ));
        let mut topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
        let mut node: SignalNodeInfo = SignalNodeInfo::default();
        let mut meta: SignalNodeMetadata = SignalNodeMetadata::default();
        let _: &mut SignalNodeMetadata = meta
            .set_device_id("dev-hub".to_string())
            .set_device_name("Hub Mac".to_string());
        let _: &mut SignalNodeInfo = node
            .set_node_id("node-hub".to_string())
            .set_role(SignalNodeRole::Hub)
            .set_online(true)
            .set_metadata(meta);
        let _: &mut SignalTopologySnapshot = topo
            .set_network_id("net-live".to_string())
            .set_network_name(Some("Live Cluster".to_string()))
            .set_topology_mode(SignalTopologyMode::HubSpoke)
            .set_epoch(1)
            .set_max_nodes(16)
            .set_hub_node_id("node-hub".to_string())
            .set_nodes(vec![node]);
        let invite: SignalInviteInfo = SignalInviteInfo::new(
            "inv-1".to_string(),
            "ABCD-EF23".to_string(),
            "join-sec-256".to_string(),
            Vec::new(),
            16,
            16,
            9_999_999_999_000,
        );
        let created: SignalServerMessage = SignalServerMessage::NetworkCreated {
            network_id: "net-live".to_string(),
            node_id: "node-hub".to_string(),
            node_secret: "hub-secret-256".to_string(),
            role: SignalNodeRole::Hub,
            invite,
            topology: topo,
        };
        let created_bytes: Vec<u8> = to_vec(&created).unwrap();
        write_unmasked_server_ws_frame(&mut stream, 0x1, &created_bytes);
        write_unmasked_server_ws_frame(&mut stream, 0x9, b"hb");
        let mut saw_relay: bool = false;
        let mut saw_pong: bool = false;
        for _ in 0..8 {
            let Some((op, bytes)) = read_masked_client_ws_frame(&mut stream) else {
                break;
            };
            if op == 0xA && bytes == b"hb" {
                saw_pong = true;
                pong_flag.store(true, Ordering::Release);
            } else if op == 0x1 {
                let msg: SignalClientMessage = from_slice(&bytes).unwrap();
                if let SignalClientMessage::Relay { payload, .. } = msg {
                    saw_relay = true;
                    let echoed: SignalServerMessage = SignalServerMessage::Relay {
                        network_id: "net-live".to_string(),
                        epoch: 1,
                        seq: 2,
                        scope: SignalRouteScope::Broadcast,
                        from_node_id: "node-worker".to_string(),
                        from_role: SignalNodeRole::Worker,
                        from_device_id: "dev-worker".to_string(),
                        to_node_id: "node-hub".to_string(),
                        server_ts_ms: 1_700_000_000_000,
                        ttl: 3,
                        hop_path: vec!["node-worker".to_string()],
                        msg_id: Some("msg-echo".to_string()),
                        correlation_id: None,
                        encoding: Some("json".to_string()),
                        payload,
                    };
                    let echoed_bytes: Vec<u8> = to_vec(&echoed).unwrap();
                    write_unmasked_server_ws_frame(&mut stream, 0x1, &echoed_bytes);
                }
            }
            if saw_relay && saw_pong {
                break;
            }
        }
        assert!(saw_relay);
        assert!(saw_pong);
        let _: Option<(u8, Vec<u8>)> = read_masked_client_ws_frame(&mut stream);
    });
    let base_url: String = format!("http://{addr}");
    let create_cmd: SignalClientMessage = SignalClientMessage::CreateNetwork {
        network_name: Some("Live Cluster".to_string()),
        topology_mode: SignalTopologyMode::HubSpoke,
        max_nodes: Some(16),
        role: Some(SignalNodeRole::Hub),
        invite_max_uses: Some(16),
        invite_ttl_secs: Some(600),
        allowed_roles: Vec::new(),
        device_id: "dev-hub".to_string(),
        device_name: "Hub Mac".to_string(),
        platform: Some("macOS".to_string()),
        workspace_name: Some("euv-agent".to_string()),
        protocol_version: Some(SIGNAL_PROTOCOL_VERSION.to_string()),
        public_key: None,
        capabilities: vec!["chat".to_string()],
        direct_endpoints: Vec::new(),
    };
    let mut session: SignalMeshSession =
        SignalMeshSession::connect(base_url, create_cmd, None).unwrap();
    let mut connected: bool = false;
    for _ in 0..80 {
        for ev in session.poll_events() {
            if matches!(ev, SignalClientEvent::Connected { .. }) {
                connected = true;
            }
        }
        if connected {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert!(connected);
    let snap: SignalSessionSnapshot = session.snapshot();
    assert_eq!(snap.get_network_id(), "net-live");
    assert_eq!(snap.get_node_id(), "node-hub");
    assert_eq!(snap.get_last_join_code(), "ABCD-EF23");
    assert!(session.send_message(SignalClientMessage::Relay {
        network_id: "net-live".to_string(),
        scope: SignalRouteScope::Broadcast,
        to_node_id: None,
        to_node_ids: Vec::new(),
        target_role: None,
        msg_id: Some("msg-1".to_string()),
        correlation_id: None,
        ttl: Some(4),
        hop_path: Vec::new(),
        encoding: Some("json".to_string()),
        payload: json!({"text":"hello cluster"}),
    }));
    let mut got_relay: bool = false;
    for _ in 0..80 {
        for ev in session.poll_events() {
            if let SignalClientEvent::RelayReceived { payload, .. } = ev
                && payload.get("text").and_then(|v: &Value| v.as_str()) == Some("hello cluster")
            {
                got_relay = true;
            }
        }
        if got_relay && pong_received.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert!(got_relay);
    assert!(pong_received.load(Ordering::Acquire));
    session.stop();
    server_thread.join().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn signaling_session_flushes_leave_before_ws_close_and_stops_promptly_on_stalled_dial() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let saw_leave_before_close: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let leave_flag: Arc<AtomicBool> = Arc::clone(&saw_leave_before_close);
    let server_thread: JoinHandle<()> = spawn(move || {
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
        let _: Option<(u8, Vec<u8>)> = read_masked_client_ws_frame(&mut stream);
        let created: SignalServerMessage = SignalServerMessage::NetworkJoined {
            network_id: "net-flush".to_string(),
            node_id: "node-flush".to_string(),
            node_secret: "sec-flush".to_string(),
            role: SignalNodeRole::Agent,
            topology: SignalTopologySnapshot::default(),
        };
        let created_bytes: Vec<u8> = to_vec(&created).unwrap();
        write_unmasked_server_ws_frame(&mut stream, 0x1, &created_bytes);
        let mut saw_leave: bool = false;
        for _ in 0..8 {
            let Some((op, bytes)) = read_masked_client_ws_frame(&mut stream) else {
                break;
            };
            if op == 0x1
                && let Ok(SignalClientMessage::Leave { network_id, .. }) =
                    from_slice::<SignalClientMessage>(&bytes)
                && network_id == "net-flush"
            {
                saw_leave = true;
            } else if op == 0x8 {
                leave_flag.store(saw_leave, Ordering::Release);
                break;
            }
        }
    });
    let base_url: String = format!("http://{addr}");
    let join_cmd: SignalClientMessage = SignalClientMessage::JoinNetwork {
        join_code: Some("ABCD-EF23".to_string()),
        network_id: None,
        join_secret: None,
        role: Some(SignalNodeRole::Agent),
        device_id: "dev-flush".to_string(),
        device_name: "Flush Node".to_string(),
        platform: Some("macos".to_string()),
        workspace_name: None,
        protocol_version: Some(SIGNAL_PROTOCOL_VERSION.to_string()),
        public_key: None,
        capabilities: Vec::new(),
        direct_endpoints: Vec::new(),
    };
    let mut session: SignalMeshSession =
        SignalMeshSession::connect(base_url, join_cmd, None).unwrap();
    let mut connected: bool = false;
    for _ in 0..80 {
        if session
            .poll_events()
            .iter()
            .any(|ev: &SignalClientEvent| matches!(ev, SignalClientEvent::Connected { .. }))
        {
            connected = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(connected);
    assert!(session.send_message(SignalClientMessage::Leave {
        network_id: "net-flush".to_string(),
        reason: None,
    }));
    session.stop();
    server_thread.join().unwrap();
    assert!(saw_leave_before_close.load(Ordering::Acquire));

    let stall_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let stall_addr: SocketAddr = stall_listener.local_addr().unwrap();
    let release_stall: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release_clone: Arc<AtomicBool> = Arc::clone(&release_stall);
    let stall_server: JoinHandle<()> = spawn(move || {
        let Ok((stream, _)) = stall_listener.accept() else {
            return;
        };
        while !release_clone.load(Ordering::Acquire) {
            sleep(Duration::from_millis(10));
        }
        drop(stream);
    });
    let stall_url: String = format!("http://{stall_addr}");
    let stall_cmd: SignalClientMessage = SignalClientMessage::QueryTopology {
        network_id: "net-stall".to_string(),
    };
    let mut stalled_session: SignalMeshSession =
        SignalMeshSession::connect(stall_url, stall_cmd, None).unwrap();
    sleep(Duration::from_millis(25));
    let stop_started: Instant = Instant::now();
    stalled_session.stop();
    let stop_elapsed_ms: u128 = stop_started.elapsed().as_millis();
    assert!(stop_elapsed_ms < 1_000);
    release_stall.store(true, Ordering::Release);
    stall_server.join().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn client_update_preferences_schema_exposes_keep_ratio_max_tool_calls_and_max_subagents() {
    let schemas: Vec<Value> = build_client_control_tool_schemas();
    let pref_schema: &Value = schemas
        .iter()
        .find(|item: &&Value| {
            item.get("function")
                .and_then(|f: &Value| f.get("name"))
                .and_then(|n: &Value| n.as_str())
                == Some(TOOL_CLIENT_UPDATE_PREFERENCES)
        })
        .unwrap();
    let props: &Map<String, Value> = pref_schema
        .get("function")
        .and_then(|f: &Value| f.get("parameters"))
        .and_then(|p: &Value| p.get("properties"))
        .and_then(|m: &Value| m.as_object())
        .unwrap();
    assert!(!props.contains_key("auto_compact_keep_recent_turns"));
    assert!(props.contains_key(JKEY_AUTO_COMPACT_KEEP_RATIO_PCT));
    assert!(props.contains_key(JKEY_MAX_TOOL_CALLS));
    assert!(props.contains_key(JKEY_MAX_SUBAGENTS));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn signaling_http_endpoints_ws_url_parser_and_codec_error_paths() {
    assert_eq!(base64_std_encode(b""), "");
    assert_eq!(base64_std_encode(b"a"), "YQ==");
    assert_eq!(base64_std_encode(b"ab"), "YWI=");
    assert_eq!(base64_std_encode(b"abc"), "YWJj");

    let tls_parsed: ParsedWsUrl = parse_ws_url("wss://devhub.vip/api/signal/v1/ws").unwrap();
    assert!(tls_parsed.is_tls);
    assert_eq!(tls_parsed.host, "devhub.vip");
    assert_eq!(tls_parsed.port, 443);
    assert_eq!(tls_parsed.path, "/api/signal/v1/ws");

    let plain_default: ParsedWsUrl = parse_ws_url("ws://localhost").unwrap();
    assert!(!plain_default.is_tls);
    assert_eq!(plain_default.host, "localhost");
    assert_eq!(plain_default.port, 80);
    assert_eq!(plain_default.path, "/");

    let ipv6_port: ParsedWsUrl = parse_ws_url("ws://[::1]:9123/ws").unwrap();
    assert_eq!(ipv6_port.host, "::1");
    assert_eq!(ipv6_port.port, 9123);
    let ipv6_default: ParsedWsUrl = parse_ws_url("wss://[::1]/ws").unwrap();
    assert!(ipv6_default.is_tls);
    assert_eq!(ipv6_default.port, 443);

    assert!(parse_ws_url("http://wrong").is_err());
    assert!(parse_ws_url("ws://[::1").is_err());
    assert!(parse_ws_url("ws://[::1]:notaport/ws").is_err());
    assert!(parse_ws_url("ws://[::1]trailing/ws").is_err());
    assert!(parse_ws_url("ws://host:notaport/ws").is_err());
    assert!(parse_ws_url("ws://:8080/ws").is_err());

    let dir_err: PathBuf = make_temp_dir("signal_store_dir_err");
    let store: SignalNetworkStore = SignalNetworkStore::default();
    assert!(SignalMeshClient::save_signal_networks(&dir_err, &store).is_err());
    let _: io::Result<()> = fs::remove_dir_all(&dir_err);

    let http_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let http_addr: SocketAddr = http_listener.local_addr().unwrap();
    let http_thread: JoinHandle<()> = spawn(move || {
        for idx in 0..6usize {
            let Ok((mut stream, _)) = http_listener.accept() else {
                break;
            };
            let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(3)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let _: io::Result<usize> = stream.read(&mut buf);
            let (status, body): (&str, String) = match idx {
                0 => (
                    "200 OK",
                    r#"{"status":"ok","protocol":"euv-signal/v2","active_networks":1,"active_nodes":2,"online_nodes":2,"ws_path":"/api/signal/v1/ws","max_frame_bytes":65536,"max_nodes_per_network":16}"#.to_string(),
                ),
                1 => {
                    let mut resp: CreateSignalNetworkResponse = CreateSignalNetworkResponse::default();
                    let _: &mut CreateSignalNetworkResponse = resp
                        .set_network_id("net-http-1".to_string())
                        .set_node_id("node-http-1".to_string())
                        .set_node_secret("sec-http-1".to_string())
                        .set_role(SignalNodeRole::Hub)
                        .set_invite(SignalInviteInfo::new(
                            "inv-h1".to_string(),
                            "ABCD-EF23".to_string(),
                            "join-h1".to_string(),
                            Vec::new(),
                            8,
                            8,
                            9_999_999_999_000,
                        ));
                    ("200 OK", serde_json::to_string(&resp).unwrap())
                }
                2 => {
                    let mut resp: JoinSignalNetworkResponse = JoinSignalNetworkResponse::default();
                    let _: &mut JoinSignalNetworkResponse = resp
                        .set_network_id("net-http-1".to_string())
                        .set_node_id("node-http-2".to_string())
                        .set_node_secret("sec-http-2".to_string())
                        .set_role(SignalNodeRole::Agent);
                    ("200 OK", serde_json::to_string(&resp).unwrap())
                }
                3 => {
                    let topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
                    ("200 OK", serde_json::to_string(&topo).unwrap())
                }
                4 => ("200 OK", r#"{"deleted":true}"#.to_string()),
                _ => ("500 Internal Server Error", r#"{"error":"boom"}"#.to_string()),
            };
            let raw: String = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: io::Result<()> = stream.write_all(raw.as_bytes());
            let _: io::Result<()> = stream.flush();
        }
    });
    let base_http: String = format!("http://{http_addr}");
    let health: SignalHealthResponse = SignalMeshClient::fetch_health(&base_http).unwrap();
    assert_eq!(health.get_status(), "ok");
    let create_req: CreateSignalNetworkRequest = CreateSignalNetworkRequest::default();
    let created: CreateSignalNetworkResponse =
        SignalMeshClient::create_network_http(&base_http, &create_req).unwrap();
    assert_eq!(created.get_network_id(), "net-http-1");
    let join_req: JoinSignalNetworkRequest = JoinSignalNetworkRequest::default();
    let joined: JoinSignalNetworkResponse =
        SignalMeshClient::join_network_http(&base_http, &join_req).unwrap();
    assert_eq!(joined.get_node_id(), "node-http-2");
    let topo_http: SignalTopologySnapshot =
        SignalMeshClient::fetch_topology_http(&base_http, "net-http-1", "sec-http-1").unwrap();
    assert_eq!(topo_http.get_epoch(), 0);
    let del_url: String = format!("{base_http}/api/signal/v1/networks/net-http-1");
    let del_bytes: Vec<u8> =
        send_signal_http_request("DELETE", &del_url, Some("sec-http-1"), None).unwrap();
    assert!(!del_bytes.is_empty());
    assert!(SignalMeshClient::fetch_health(&base_http).is_err());
    http_thread.join().unwrap();

    let closed_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let closed_addr: SocketAddr = closed_listener.local_addr().unwrap();
    drop(closed_listener);
    assert!(dial_ws_stream(&format!("ws://{closed_addr}/ws")).is_err());
    assert!(dial_ws_stream("ws://invalid.host.example.invalid:9999/ws").is_err());

    let err_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let err_addr: SocketAddr = err_listener.local_addr().unwrap();
    let err_server: JoinHandle<()> = spawn(move || {
        for case_idx in 0..4usize {
            let Ok((mut stream, _)) = err_listener.accept() else {
                break;
            };
            let mut req_buf: [u8; 512] = [0u8; 512];
            let _: io::Result<usize> = stream.read(&mut req_buf);
            match case_idx {
                0 => {
                    let _: io::Result<()> =
                        stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                }
                1 => {
                    let _: io::Result<()> = stream.write_all(
                        b"HTTP/1.1 101 Switching Protocols\r\nSec-WebSocket-Accept: wrong\r\n\r\n",
                    );
                }
                2 => {}
                _ => {
                    let giant: Vec<u8> = vec![b'A'; 17_000];
                    let _: io::Result<()> = stream.write_all(&giant);
                }
            }
            let _: io::Result<()> = stream.flush();
        }
    });
    for _ in 0..4usize {
        assert!(dial_ws_stream(&format!("ws://{err_addr}/ws")).is_err());
    }
    err_server.join().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn signaling_ws_worker_handles_all_server_messages_fragmented_masked_and_close_frames() {
    fn write_custom_server_frame(
        stream: &mut TcpStream,
        fin: bool,
        opcode: u8,
        masked: bool,
        payload: &[u8],
    ) {
        let mut frame: Vec<u8> = Vec::with_capacity(payload.len() + 14);
        frame.push((if fin { 0x80 } else { 0x00 }) | (opcode & 0x0F));
        let mask_bit: u8 = if masked { 0x80 } else { 0x00 };
        if payload.len() < 126 {
            frame.push(mask_bit | (payload.len() as u8));
        } else {
            frame.push(mask_bit | 126);
            frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        }
        if masked {
            let key: [u8; 4] = [0x11, 0x22, 0x33, 0x44];
            frame.extend_from_slice(&key);
            for (idx, b) in payload.iter().copied().enumerate() {
                frame.push(b ^ key[idx % 4]);
            }
        } else {
            frame.extend_from_slice(payload);
        }
        stream.write_all(&frame).unwrap();
        stream.flush().unwrap();
    }
    fn handshake_ws(listener: &TcpListener) -> TcpStream {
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
    let server: JoinHandle<()> = spawn(move || {
        let mut s1: TcpStream = handshake_ws(&listener);
        let _: Option<(u8, Vec<u8>)> = read_masked_client_ws_frame(&mut s1);
        let topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
        let auth_bytes: Vec<u8> = to_vec(&SignalServerMessage::Authenticated {
            network_id: "net-all".to_string(),
            node_id: "node-all".to_string(),
            role: SignalNodeRole::Hub,
            topology: topo.clone(),
        })
        .unwrap();
        write_custom_server_frame(&mut s1, true, 0x1, true, &auth_bytes);
        let topo_bytes: Vec<u8> = to_vec(&SignalServerMessage::TopologySnapshot {
            topology: topo.clone(),
        })
        .unwrap();
        let mid: usize = topo_bytes.len() / 2;
        write_custom_server_frame(&mut s1, false, 0x1, false, &topo_bytes[..mid]);
        write_custom_server_frame(&mut s1, true, 0x0, false, &topo_bytes[mid..]);
        let joined_bytes: Vec<u8> = to_vec(&SignalServerMessage::NodeJoined {
            network_id: "net-all".to_string(),
            epoch: 2,
            node: SignalNodeInfo::default(),
        })
        .unwrap();
        write_custom_server_frame(&mut s1, true, 0x1, false, &joined_bytes);
        let left_bytes: Vec<u8> = to_vec(&SignalServerMessage::NodeLeft {
            network_id: "net-all".to_string(),
            epoch: 3,
            node_id: "node-other".to_string(),
            role: SignalNodeRole::Worker,
            device_id: "dev-other".to_string(),
            reason: "left".to_string(),
        })
        .unwrap();
        write_custom_server_frame(&mut s1, true, 0x1, false, &left_bytes);
        let inv_bytes: Vec<u8> = to_vec(&SignalServerMessage::InviteCreated {
            network_id: "net-all".to_string(),
            invite: SignalInviteInfo::new(
                "inv-a".to_string(),
                "WXYZ-2345".to_string(),
                "sec-a".to_string(),
                Vec::new(),
                4,
                4,
                9_999_999_999_000,
            ),
        })
        .unwrap();
        write_custom_server_frame(&mut s1, true, 0x1, false, &inv_bytes);
        let err_bytes: Vec<u8> = to_vec(&SignalServerMessage::Error {
            code: "bad_req".to_string(),
            message: "test error".to_string(),
            network_id: Some("net-all".to_string()),
        })
        .unwrap();
        write_custom_server_frame(&mut s1, true, 0x1, false, &err_bytes);
        let pong_msg: Vec<u8> = to_vec(&SignalServerMessage::Pong {
            ts: Some(1234),
            server_ts_ms: 1235,
        })
        .unwrap();
        write_custom_server_frame(&mut s1, true, 0x1, false, &pong_msg);
        write_custom_server_frame(&mut s1, true, 0xA, false, b"ok");
        write_custom_server_frame(&mut s1, true, 0x2, false, b"ignored-binary");
        let closed_bytes: Vec<u8> = to_vec(&SignalServerMessage::NetworkClosed {
            network_id: "net-all".to_string(),
            reason: "done".to_string(),
        })
        .unwrap();
        write_custom_server_frame(&mut s1, true, 0x1, false, &closed_bytes);
        let _: Option<(u8, Vec<u8>)> = read_masked_client_ws_frame(&mut s1);
        write_custom_server_frame(&mut s1, true, 0x8, false, &[]);
        let _: Option<(u8, Vec<u8>)> = read_masked_client_ws_frame(&mut s1);
        drop(s1);

        let mut s2: TcpStream = handshake_ws(&listener);
        let _: Option<(u8, Vec<u8>)> = read_masked_client_ws_frame(&mut s2);
        drop(s2);
    });
    let base_url: String = format!("http://{addr}");
    let auth_cmd: SignalClientMessage = SignalClientMessage::Auth {
        network_id: "net-all".to_string(),
        node_id: "node-all".to_string(),
        secret: "saved-sec-256".to_string(),
        device_id: "dev-all".to_string(),
        public_key: None,
        capabilities: None,
        direct_endpoints: None,
    };
    let mut sess1: SignalMeshSession = SignalMeshSession::connect(
        base_url.clone(),
        auth_cmd.clone(),
        Some("saved-sec-256".to_string()),
    )
    .unwrap();
    let long_payload: String = "x".repeat(200);
    assert!(sess1.send_message(SignalClientMessage::Relay {
        network_id: "net-all".to_string(),
        scope: SignalRouteScope::Broadcast,
        to_node_id: None,
        to_node_ids: Vec::new(),
        target_role: None,
        msg_id: Some("big-1".to_string()),
        correlation_id: None,
        ttl: Some(2),
        hop_path: Vec::new(),
        encoding: None,
        payload: json!({"text": long_payload}),
    }));
    let mut saw_connected: bool = false;
    let mut saw_topo: bool = false;
    let mut saw_joined: bool = false;
    let mut saw_left: bool = false;
    let mut saw_invite: bool = false;
    let mut saw_error: bool = false;
    let mut saw_closed: bool = false;
    let mut saw_disconnected: bool = false;
    for _ in 0..100 {
        for ev in sess1.poll_events() {
            match ev {
                SignalClientEvent::Connected { node_secret, .. } => {
                    assert_eq!(node_secret, "saved-sec-256");
                    saw_connected = true;
                }
                SignalClientEvent::TopologyUpdated(_) => saw_topo = true,
                SignalClientEvent::NodeJoined { .. } => saw_joined = true,
                SignalClientEvent::NodeLeft { .. } => saw_left = true,
                SignalClientEvent::InviteCreated(_) => saw_invite = true,
                SignalClientEvent::Error { .. } => saw_error = true,
                SignalClientEvent::NetworkClosed { .. } => saw_closed = true,
                SignalClientEvent::Disconnected(_) => saw_disconnected = true,
                SignalClientEvent::NodePresenceChanged { .. }
                | SignalClientEvent::NodeUpdated { .. }
                | SignalClientEvent::RelayReceived { .. } => {}
            }
        }
        if saw_disconnected {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(saw_connected);
    assert!(saw_topo);
    assert!(saw_joined);
    assert!(saw_left);
    assert!(saw_invite);
    assert!(saw_error);
    assert!(saw_closed);
    assert!(saw_disconnected);
    sess1.stop();

    let mut sess2: SignalMeshSession =
        SignalMeshSession::connect(base_url, auth_cmd, None).unwrap();
    let mut saw_eof_disc: bool = false;
    for _ in 0..80 {
        if sess2
            .poll_events()
            .iter()
            .any(|ev: &SignalClientEvent| matches!(ev, SignalClientEvent::Disconnected(_)))
        {
            saw_eof_disc = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(saw_eof_disc);
    sess2.stop();
    server.join().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn signaling_close_frame_decodes_rfc6455_reason_presence_updates_and_stop_returns_immediately() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let server: JoinHandle<()> = spawn(move || {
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
        let _: Option<(u8, Vec<u8>)> = read_masked_client_ws_frame(&mut stream);
        let mut peer_node: SignalNodeInfo = SignalNodeInfo::default();
        let mut peer_meta: SignalNodeMetadata = SignalNodeMetadata::default();
        let _: &mut SignalNodeMetadata = peer_meta
            .set_device_id("dev-peer-1".to_string())
            .set_device_name("Peer Node".to_string());
        let _: &mut SignalNodeInfo = peer_node
            .set_node_id("node-peer-1".to_string())
            .set_role(SignalNodeRole::Worker)
            .set_online(false)
            .set_metadata(peer_meta);
        let mut topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
        let _: &mut SignalTopologySnapshot = topo
            .set_network_id("net-close".to_string())
            .set_topology_mode(SignalTopologyMode::Mesh)
            .set_epoch(1)
            .set_nodes(vec![peer_node]);
        let authed: SignalServerMessage = SignalServerMessage::Authenticated {
            network_id: "net-close".to_string(),
            node_id: "node-self".to_string(),
            role: SignalNodeRole::Hub,
            topology: topo,
        };
        write_unmasked_server_ws_frame(&mut stream, 0x1, &to_vec(&authed).unwrap());
        let online_msg: SignalServerMessage = SignalServerMessage::NodeOnline {
            network_id: "net-close".to_string(),
            epoch: 2,
            node_id: "node-peer-1".to_string(),
            role: SignalNodeRole::Worker,
            device_id: "dev-peer-1".to_string(),
        };
        write_unmasked_server_ws_frame(&mut stream, 0x1, &to_vec(&online_msg).unwrap());
        let mut close_payload: Vec<u8> = Vec::new();
        close_payload.extend_from_slice(&1008u16.to_be_bytes());
        close_payload.extend_from_slice(b"policy_node_evicted");
        write_unmasked_server_ws_frame(&mut stream, 0x8, &close_payload);
    });
    let auth_cmd: SignalClientMessage = SignalClientMessage::Auth {
        network_id: "net-close".to_string(),
        node_id: "node-self".to_string(),
        secret: "sec-1".to_string(),
        device_id: "dev-self".to_string(),
        public_key: None,
        capabilities: None,
        direct_endpoints: None,
    };
    let mut sess: SignalMeshSession = SignalMeshSession::connect(
        format!("http://{addr}"),
        auth_cmd,
        Some("sec-1".to_string()),
    )
    .unwrap();
    let mut disc_reason: Option<String> = None;
    let mut saw_online: bool = false;
    for _ in 0..100 {
        for ev in sess.poll_events() {
            if let SignalClientEvent::Disconnected(reason) = ev {
                disc_reason = Some(reason);
            }
        }
        if let Some(topo) = sess.snapshot().try_get_topology().as_ref()
            && topo
                .find_node("node-peer-1")
                .is_some_and(|n: &SignalNodeInfo| n.get_online())
        {
            saw_online = true;
        }
        if disc_reason.is_some() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(saw_online, "NodeOnline must flip peer online in snapshot");
    let reason_str: String = disc_reason.expect("must receive Disconnected event");
    assert!(
        reason_str.contains("1008") && reason_str.contains("policy_node_evicted"),
        "expected RFC 6455 close code & reason, got `{reason_str}`"
    );
    sess.stop();
    server.join().unwrap();

    let stall_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let stall_addr: SocketAddr = stall_listener.local_addr().unwrap();
    let release_stall: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release_clone: Arc<AtomicBool> = Arc::clone(&release_stall);
    let stall_server: JoinHandle<()> = spawn(move || {
        let Ok((stream, _)) = stall_listener.accept() else {
            return;
        };
        while !release_clone.load(Ordering::Acquire) {
            sleep(Duration::from_millis(10));
        }
        drop(stream);
    });
    let mut stalled: SignalMeshSession = SignalMeshSession::connect(
        format!("http://{stall_addr}"),
        SignalClientMessage::QueryTopology {
            network_id: "net-stall-fast".to_string(),
        },
        None,
    )
    .unwrap();
    sleep(Duration::from_millis(20));
    let stop_started: Instant = Instant::now();
    stalled.stop();
    let elapsed_ms: u128 = stop_started.elapsed().as_millis();
    assert!(
        elapsed_ms < 50,
        "SignalMeshSession::stop must not sleep 120ms on caller thread; took {elapsed_ms}ms"
    );
    release_stall.store(true, Ordering::Release);
    stall_server.join().unwrap();

    let mut init_topo: SignalTopologySnapshot = SignalTopologySnapshot::default();
    let mut existing_node: SignalNodeInfo = SignalNodeInfo::default();
    let _: &mut SignalNodeInfo = existing_node
        .set_node_id("node-a".to_string())
        .set_role(SignalNodeRole::Agent)
        .set_online(false);
    let _: &mut SignalTopologySnapshot = init_topo
        .set_network_id("net-unit".to_string())
        .set_epoch(1)
        .set_nodes(vec![existing_node]);
    let mut snap: SignalSessionSnapshot = SignalSessionSnapshot::default();
    let _: &mut SignalSessionSnapshot = snap.set_topology(Some(init_topo));
    let shared_state: Arc<Mutex<SignalSessionSnapshot>> = Arc::new(Mutex::new(snap));
    let (ev_tx, ev_rx): (Sender<SignalClientEvent>, Receiver<SignalClientEvent>) = channel();
    handle_inbound_signal_message(
        &shared_state,
        &ev_tx,
        SignalServerMessage::NodeReconnected {
            network_id: "net-unit".to_string(),
            epoch: 2,
            node_id: "node-a".to_string(),
            role: SignalNodeRole::Worker,
            device_id: "dev-a".to_string(),
        },
    );
    handle_inbound_signal_message(
        &shared_state,
        &ev_tx,
        SignalServerMessage::NodeOffline {
            network_id: "net-unit".to_string(),
            epoch: 3,
            node_id: "node-a".to_string(),
            role: SignalNodeRole::Worker,
            device_id: "dev-a".to_string(),
            grace_secs: 0,
        },
    );
    let mut updated_existing: SignalNodeInfo = SignalNodeInfo::default();
    let _: &mut SignalNodeInfo = updated_existing
        .set_node_id("node-a".to_string())
        .set_role(SignalNodeRole::Hub)
        .set_online(true);
    handle_inbound_signal_message(
        &shared_state,
        &ev_tx,
        SignalServerMessage::NodeUpdated {
            network_id: "net-unit".to_string(),
            epoch: 4,
            node: updated_existing,
        },
    );
    let mut brand_new: SignalNodeInfo = SignalNodeInfo::default();
    let _: &mut SignalNodeInfo = brand_new
        .set_node_id("node-b".to_string())
        .set_role(SignalNodeRole::Agent)
        .set_online(true);
    handle_inbound_signal_message(
        &shared_state,
        &ev_tx,
        SignalServerMessage::NodeUpdated {
            network_id: "net-unit".to_string(),
            epoch: 5,
            node: brand_new,
        },
    );
    handle_inbound_signal_message(
        &shared_state,
        &ev_tx,
        SignalServerMessage::Pong {
            ts: Some(123),
            server_ts_ms: 456,
        },
    );
    let mut received: Vec<SignalClientEvent> = Vec::new();
    while let Ok(ev) = ev_rx.try_recv() {
        received.push(ev);
    }
    assert_eq!(received.len(), 4);
    let guard: MutexGuard<'_, SignalSessionSnapshot> = shared_state.lock().unwrap();
    let topo_after: &SignalTopologySnapshot = guard.try_get_topology().as_ref().unwrap();
    assert_eq!(topo_after.get_epoch(), 5);
    assert_eq!(topo_after.get_nodes().len(), 2);
    assert_eq!(
        topo_after.find_node("node-a").unwrap().get_role(),
        SignalNodeRole::Hub
    );
    assert!(topo_after.find_node("node-b").is_some());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn signaling_ws_rx_buffer_cursor_and_compaction_preserve_frame_boundaries() {
    let mut rx: WsRxBuffer = WsRxBuffer::from_vec(vec![1u8, 2, 3, 4, 5]);
    assert_eq!(rx.len(), 5);
    assert!(!rx.is_empty());
    assert_eq!(rx.unread(), &[1, 2, 3, 4, 5]);
    rx.consume(2);
    assert_eq!(rx.unread(), &[3, 4, 5]);
    rx.consume(3);
    assert!(rx.is_empty());
    let big: Vec<u8> = (0..10_000usize).map(|i: usize| (i & 0xFF) as u8).collect();
    rx.extend_from_slice(&big);
    assert_eq!(rx.len(), 10_000);
    rx.consume(5_100);
    assert_eq!(rx.len(), 4_900);
    assert_eq!(rx.unread()[0], (5_100usize & 0xFF) as u8);
    assert_eq!(rx.unread()[4_899], (9_999usize & 0xFF) as u8);
    rx.extend_from_slice(&[0xAA, 0xBB]);
    assert_eq!(rx.len(), 4_902);
    assert_eq!(&rx.unread()[4_900..], &[0xAA, 0xBB]);
}
