use super::*;

struct ModelPickerTempDirGuard {
    dir: PathBuf,
}

impl Drop for ModelPickerTempDirGuard {
    fn drop(&mut self) {
        let _: Result<(), io::Error> = fs::remove_dir_all(&self.dir);
    }
}

struct PeerBridgeServerDropGuard {
    server: Option<PeerBridgeServer>,
}

impl Drop for PeerBridgeServerDropGuard {
    fn drop(&mut self) {
        if let Some(mut srv) = self.server.take() {
            srv.stop();
        }
    }
}

struct MockPeerServerGuard {
    stop_flag: Arc<AtomicBool>,
    addr: SocketAddr,
    handle: Option<JoinHandle<()>>,
}

impl Drop for MockPeerServerGuard {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        let _: Result<TcpStream, io::Error> = TcpStream::connect(self.addr);
        if let Some(join) = self.handle.take() {
            let _: Result<(), Box<dyn Any + Send>> = join.join();
        }
    }
}

fn is_picker_node_visible(tree: &SceneTree, nid: NodeId) -> bool {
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

fn collect_visible_picker_texts(app: &App) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut texts: Vec<String> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !is_picker_node_visible(tree, nid) {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind() {
                    texts.push(txt.clone());
                }
                if let Some(a11y) = node.a11y_props_ref() {
                    let lbl: &str = a11y.get_label().as_str();
                    if !lbl.is_empty() {
                        texts.push(lbl.to_string());
                    }
                }
            }
            texts
        },
        Vec::new(),
    )
}

fn read_http_request_raw(stream: &mut TcpStream) -> Option<(String, String, Vec<u8>)> {
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_length: usize = 0;
    loop {
        let n: usize = match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => count,
            Err(_) => return None,
        };
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = buf.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            let end_idx: usize = pos + 4;
            header_end = Some(end_idx);
            let head_str: String = String::from_utf8_lossy(&buf[..pos]).into_owned();
            for line in head_str.lines().skip(1) {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_length = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end_idx) = header_end
            && buf.len() >= end_idx + content_length
        {
            break;
        }
    }
    let end_idx: usize = header_end?;
    let head_str: String = String::from_utf8_lossy(&buf[..end_idx.saturating_sub(4)]).into_owned();
    let first_line: &str = head_str.lines().next()?;
    let mut parts: SplitWhitespace<'_> = first_line.split_whitespace();
    let method: String = parts.next()?.to_string();
    let path: String = parts.next()?.to_string();
    let body_end: usize = (end_idx + content_length).min(buf.len());
    let body: Vec<u8> = buf[end_idx..body_end].to_vec();
    Some((method, path, body))
}

fn build_mock_remote_catalog_entries(version: u64) -> Vec<RemoteModelCatalogEntry> {
    let mut entries: Vec<RemoteModelCatalogEntry> = vec![
        RemoteModelCatalogEntry::new(
            "remote-prof-primary".to_string(),
            "Remote Host Primary".to_string(),
            "gpt-5.4-remote".to_string(),
            ProviderWireApi::OpenAiResponses,
            256_000,
            true,
            true,
        ),
        RemoteModelCatalogEntry::new(
            "remote-prof-claude".to_string(),
            "Claude Remote Studio".to_string(),
            "claude-opus-4-1".to_string(),
            ProviderWireApi::AnthropicMessages,
            200_000,
            false,
            true,
        ),
    ];
    if version >= 2 {
        entries.push(RemoteModelCatalogEntry::new(
            "remote-prof-o3".to_string(),
            "Remote Fast Reasoner".to_string(),
            "o3-mini-remote".to_string(),
            ProviderWireApi::OpenAiChat,
            128_000,
            false,
            true,
        ));
    }
    entries
}

#[test]
fn composer_model_picker_renders_categorized_remote_vs_local_and_local_only_modes() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let client_ws: PathBuf = make_app_temp_dir("picker-client-ws");
    let client_home: PathBuf = make_app_temp_dir("picker-client-home");
    let host_ws: PathBuf = make_app_temp_dir("picker-host-ws");
    seed_sample_workspace(&client_ws);
    seed_sample_workspace(&host_ws);
    let _cws_guard: ModelPickerTempDirGuard = ModelPickerTempDirGuard {
        dir: client_ws.clone(),
    };
    let _chome_guard: ModelPickerTempDirGuard = ModelPickerTempDirGuard {
        dir: client_home.clone(),
    };
    let _hws_guard: ModelPickerTempDirGuard = ModelPickerTempDirGuard {
        dir: host_ws.clone(),
    };
    let host_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        host_ws,
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let bridge_token: &str = "picker-bridge-token-441";
    let executor: RemoteChatExecutor = Arc::new(
        move |_req: RemoteChatStreamRequest,
              _resolved: Option<ResolvedRemoteChatModel>,
              _cancel: Arc<AtomicBool>,
              mut emit: Box<dyn FnMut(RemoteStreamEvent) -> bool + Send>| {
            let res: LlmAgentTurnResult =
                LlmAgentTurnResult::new("ok".to_string(), "gpt-5.4-remote".to_string(), 0, 4, 8, 4);
            let _: bool = emit(RemoteStreamEvent::Completed(Box::new(Ok(res))));
        },
    );
    let server: PeerBridgeServer = PeerBridgeServer::start_with_chat_executor(
        "127.0.0.1:0",
        bridge_token.to_string(),
        host_engine,
        "gpt-5.4-remote".to_string(),
        executor,
    )
    .expect("start loopback peer bridge server");
    let host_prof_1: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "remote-prof-primary".to_string(),
        "Remote Host Primary".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://remote-host.example.invalid/v1".to_string(),
        "sk-remote-host-secret-never-sent".to_string(),
        "gpt-5.4-remote".to_string(),
    );
    let host_prof_2: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "remote-prof-claude".to_string(),
        "Claude Remote Studio".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://remote-host.example.invalid/anthropic".to_string(),
        "sk-remote-host-secret-2".to_string(),
        "claude-opus-4-1".to_string(),
    );
    server.set_remote_model_catalog(
        "remote-prof-primary".to_string(),
        vec![host_prof_1, host_prof_2],
    );
    let endpoint_url: String = server.endpoint_url();
    let _srv_guard: PeerBridgeServerDropGuard = PeerBridgeServerDropGuard {
        server: Some(server),
    };
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        client_ws,
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(client_home))
            .expect("create headless client app");
    state.set_ui_locale(AppLocale::En);
    let local_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "local-dev-prof".to_string(),
        "Local Dev Model".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://local-client.example.invalid/v1".to_string(),
        "sk-local-client-secret-777".to_string(),
        "local-qwen-32b".to_string(),
    );
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    let _: &mut ModelConfigStore = store
        .set_profiles(vec![local_prof])
        .set_active_profile_id("local-dev-prof".to_string());
    let _: bool = state.get_model_store().set(store);
    let _: bool = state.select_thread_model_profile("local-dev-prof");
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let local_texts: Vec<String> = collect_visible_picker_texts(&app);
    let local_joined: String = local_texts.join("\n");
    let local_cat_lbl: &str = t(AppLocale::En, I18N_KEY_MODEL_PICKER_CAT_LOCAL_EPHEMERAL);
    let ephemeral_badge_lbl: &str = t(AppLocale::En, I18N_KEY_MODEL_PICKER_BADGE_EPHEMERAL);
    let refresh_lbl: &str = t(AppLocale::En, I18N_KEY_MODEL_PICKER_REFRESH);
    assert!(local_joined.contains("Local Dev Model"));
    assert!(!local_joined.contains("Remote Agent Models"));
    assert!(!local_joined.contains(local_cat_lbl));
    assert!(!local_joined.contains(ephemeral_badge_lbl));
    assert!(!local_joined.contains("Claude Remote Studio"));
    let _: bool = state.get_composer_model_picker_open().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let pair_payload: PeerPairingPayload = PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        "pc-studio-alpha".to_string(),
        "Studio Workstation".to_string(),
        endpoint_url,
        bridge_token.to_string(),
        "picker-host-ws".to_string(),
    );
    let paired: PairedPcProfile = state
        .pair_pc_from_uri(&pair_payload.to_pairing_uri())
        .expect("pair with loopback PeerBridgeServer via POST /api/v1/pair/claim");
    let cached_after_claim: Vec<RemoteModelCatalogEntry> =
        state.cached_remote_models_for_peer(paired.get_id().as_str());
    assert_eq!(cached_after_claim.len(), 2);
    let cached_json: String = to_string(&cached_after_claim).unwrap_or_default();
    assert!(!cached_json.contains("sk-remote-host-secret"));
    let _: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: paired.get_id().clone(),
        pc_name: paired.get_name().clone(),
    });
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let remote_texts: Vec<String> = collect_visible_picker_texts(&app);
    let remote_joined: String = remote_texts.join("\n");
    let expected_remote_cat: String = t_replace(
        AppLocale::En,
        I18N_KEY_MODEL_PICKER_CAT_REMOTE,
        &[(I18N_PH_NAME, paired.get_name().as_str())],
    );
    let host_active_lbl: &str = t(AppLocale::En, I18N_KEY_MODEL_PICKER_BADGE_HOST_ACTIVE);
    assert!(remote_joined.contains(&expected_remote_cat));
    assert!(remote_joined.contains(local_cat_lbl));
    assert!(remote_joined.contains("Remote Host Primary"));
    assert!(remote_joined.contains("Claude Remote Studio"));
    assert!(remote_joined.contains(host_active_lbl));
    assert!(remote_joined.contains("Local Dev Model"));
    assert!(remote_joined.contains(ephemeral_badge_lbl));
    assert!(remote_joined.contains(refresh_lbl));
    let _: bool = state
        .get_model_picker_search_query()
        .set("Claude".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let filtered_joined: String = collect_visible_picker_texts(&app).join("\n");
    assert!(filtered_joined.contains("Claude Remote Studio"));
    assert!(!filtered_joined.contains("Local Dev Model"));
    let _: bool = state.get_model_picker_search_query().set(String::new());
    let _: bool = state.select_thread_model_profile("local-dev-prof");
    let _: FrameStats = settle_app_animations(&mut app);
    let privacy_note: &str = t(AppLocale::En, I18N_KEY_MODEL_PICKER_PRIVACY_NOTE);
    let after_local_pick: String = collect_visible_picker_texts(&app).join("\n");
    assert!(after_local_pick.contains(privacy_note));
    let _: bool = state.get_composer_model_picker_open().set(false);
    let _: String = state.create_new_thread_with_target(ThreadExecutionTarget::Local);
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let back_local_joined: String = collect_visible_picker_texts(&app).join("\n");
    assert!(back_local_joined.contains("Local Dev Model"));
    assert!(!back_local_joined.contains(&expected_remote_cat));
    assert!(!back_local_joined.contains(local_cat_lbl));
    assert!(!back_local_joined.contains(ephemeral_badge_lbl));
}

#[test]
fn remote_model_cache_ttl_refresh_and_wire_selection_remote_vs_ephemeral() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let client_ws: PathBuf = make_app_temp_dir("picker-wire-ws");
    let client_home: PathBuf = make_app_temp_dir("picker-wire-home");
    seed_sample_workspace(&client_ws);
    let _ws_guard: ModelPickerTempDirGuard = ModelPickerTempDirGuard {
        dir: client_ws.clone(),
    };
    let _home_guard: ModelPickerTempDirGuard = ModelPickerTempDirGuard {
        dir: client_home.clone(),
    };
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind mock peer listener");
    let addr: SocketAddr = listener.local_addr().expect("mock peer local addr");
    let stop_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_bg: Arc<AtomicBool> = Arc::clone(&stop_flag);
    let claim_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let claim_hits_bg: Arc<AtomicU64> = Arc::clone(&claim_hits);
    let models_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let models_hits_bg: Arc<AtomicU64> = Arc::clone(&models_hits);
    let revoke_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let revoke_hits_bg: Arc<AtomicU64> = Arc::clone(&revoke_hits);
    let catalog_version: Arc<AtomicU64> = Arc::new(AtomicU64::new(1));
    let catalog_version_bg: Arc<AtomicU64> = Arc::clone(&catalog_version);
    let captured_streams: Arc<Mutex<Vec<(String, RemoteChatStreamRequest)>>> =
        Arc::new(Mutex::new(Vec::new()));
    let captured_streams_bg: Arc<Mutex<Vec<(String, RemoteChatStreamRequest)>>> =
        Arc::clone(&captured_streams);
    let server_handle: JoinHandle<()> = spawn(move || {
        for incoming in listener.incoming() {
            if stop_bg.load(Ordering::Acquire) {
                break;
            }
            let Ok(mut stream) = incoming else {
                continue;
            };
            let Some((method, path, body)) = read_http_request_raw(&mut stream) else {
                continue;
            };
            let ver: u64 = catalog_version_bg.load(Ordering::Acquire);
            if method == "POST" && path == PAIR_CLAIM_HTTP_PATH {
                let _: u64 = claim_hits_bg.fetch_add(1, Ordering::AcqRel);
                let mut claim: RemotePairClaimResponse = RemotePairClaimResponse::new(
                    "pc-mock-ttl".to_string(),
                    "Mock Counting PC".to_string(),
                    "mock-ws".to_string(),
                    "/tmp/mock-ws".to_string(),
                    "gpt-5.4-remote".to_string(),
                    PAIR_PROTOCOL_VERSION_LABEL.to_string(),
                );
                let _: &mut RemotePairClaimResponse = claim
                    .set_remote_models(build_mock_remote_catalog_entries(ver))
                    .set_remote_model_catalog_version(ver)
                    .set_active_profile_id("remote-prof-primary".to_string());
                let json_body: String = to_string(&claim).unwrap_or_default();
                let resp: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json_body}",
                    json_body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            } else if method == "GET" && path.starts_with(PAIR_MODELS_HTTP_PATH) {
                let _: u64 = models_hits_bg.fetch_add(1, Ordering::AcqRel);
                let catalog: RemoteModelCatalogResponse = RemoteModelCatalogResponse::new(
                    ver,
                    "remote-prof-primary".to_string(),
                    build_mock_remote_catalog_entries(ver),
                    1_735_000_000_000,
                );
                let json_body: String = to_string(&catalog).unwrap_or_default();
                let resp: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nETag: \"{ver}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json_body}",
                    json_body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            } else if method == "POST" && path == PAIR_CHAT_STREAM_HTTP_PATH {
                let raw_body: String = String::from_utf8_lossy(&body).into_owned();
                if let Ok(parsed_req) = from_str::<RemoteChatStreamRequest>(&raw_body)
                    && let Ok(mut guard) = captured_streams_bg.lock()
                {
                    guard.push((raw_body, parsed_req));
                }
                let delta_json: String =
                    to_string(&RemoteStreamEvent::Delta("wire-ok".to_string())).unwrap_or_default();
                let turn_res: LlmAgentTurnResult = LlmAgentTurnResult::new(
                    "wire-ok".to_string(),
                    "mock-model".to_string(),
                    0,
                    5,
                    10,
                    5,
                );
                let done_json: String =
                    to_string(&RemoteStreamEvent::Completed(Box::new(Ok(turn_res))))
                        .unwrap_or_default();
                let sse: String = format!("data: {delta_json}\n\ndata: {done_json}\n\n");
                let resp: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n{sse}"
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            } else if method == "POST" && path == PAIR_EPHEMERAL_REVOKE_HTTP_PATH {
                let _: u64 = revoke_hits_bg.fetch_add(1, Ordering::AcqRel);
                let revoke_resp: RemoteEphemeralRevokeResponse =
                    RemoteEphemeralRevokeResponse::new(true);
                let json_body: String = to_string(&revoke_resp).unwrap_or_default();
                let resp: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json_body}",
                    json_body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            } else {
                let resp: &str =
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            }
        }
    });
    let _srv_guard: MockPeerServerGuard = MockPeerServerGuard {
        stop_flag,
        addr,
        handle: Some(server_handle),
    };
    let state: AgentClientState = AgentClientState::initialize(
        client_ws,
        Some(client_home),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut local_secret_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "local-secret-prof".to_string(),
        "Local Secret Model".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://local-secret-gateway.example.invalid/v1".to_string(),
        "sk-local-secret-wire-canary-8811".to_string(),
        "local-qwen-32b".to_string(),
    );
    let mut custom_headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = custom_headers.insert(
        "X-Local-Secret".to_string(),
        "header-secret-9922".to_string(),
    );
    let _: &mut ModelProviderProfile = local_secret_prof.set_custom_headers(custom_headers);
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    let _: &mut ModelConfigStore = store
        .set_profiles(vec![local_secret_prof])
        .set_active_profile_id("local-secret-prof".to_string());
    let _: bool = state.get_model_store().set(store);
    let bridge_token: &str = "counting-bridge-token-777";
    let pair_payload: PeerPairingPayload = PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        "pc-mock-ttl".to_string(),
        "Mock Counting PC".to_string(),
        format!("http://{addr}"),
        bridge_token.to_string(),
        "mock-ws".to_string(),
    );
    let paired: PairedPcProfile = state
        .pair_pc_from_uri(&pair_payload.to_pairing_uri())
        .expect("pair with counting mock peer server");
    let pc_id: String = paired.get_id().clone();
    assert_eq!(claim_hits.load(Ordering::Acquire), 1);
    assert_eq!(models_hits.load(Ordering::Acquire), 0);
    assert_eq!(state.cached_remote_models_for_peer(&pc_id).len(), 2);
    let remote_tid: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: pc_id.clone(),
        pc_name: paired.get_name().clone(),
    });
    state.refresh_remote_models_for_peer(&pc_id, false);
    state.refresh_remote_models_for_peer(&pc_id, false);
    sleep(Duration::from_millis(40));
    let _: bool = state.poll_remote_async_rpcs();
    assert_eq!(models_hits.load(Ordering::Acquire), 0);
    assert!(!state.get_remote_model_catalog_loading().get_untracked());
    catalog_version.store(2, Ordering::Release);
    state.refresh_remote_models_for_peer(&pc_id, true);
    let deadline_refresh: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline_refresh {
        let _: bool = state.poll_remote_async_rpcs();
        if !state.get_remote_model_catalog_loading().get_untracked()
            && state.cached_remote_models_for_peer(&pc_id).len() == 3
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(models_hits.load(Ordering::Acquire), 1);
    let refreshed: Vec<RemoteModelCatalogEntry> = state.cached_remote_models_for_peer(&pc_id);
    assert_eq!(refreshed.len(), 3);
    assert!(
        refreshed
            .iter()
            .any(|e: &RemoteModelCatalogEntry| e.get_profile_id() == "remote-prof-o3")
    );
    state.refresh_remote_models_for_peer(&pc_id, false);
    sleep(Duration::from_millis(30));
    let _: bool = state.poll_remote_async_rpcs();
    assert_eq!(models_hits.load(Ordering::Acquire), 1);
    state.invalidate_remote_models_for_peer(&pc_id);
    assert!(state.cached_remote_models_for_peer(&pc_id).is_empty());
    state.refresh_remote_models_for_peer(&pc_id, false);
    let deadline_inval: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline_inval {
        let _: bool = state.poll_remote_async_rpcs();
        if !state.get_remote_model_catalog_loading().get_untracked()
            && state.cached_remote_models_for_peer(&pc_id).len() == 3
        {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(models_hits.load(Ordering::Acquire), 2);
    assert!(state.select_thread_remote_model(&pc_id, "remote-prof-o3"));
    state.submit_user_input("run remote profile turn");
    let deadline_turn_1: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline_turn_1 {
        let _: bool = state.poll_pending_llm_turn();
        let _: bool = state.poll_remote_async_rpcs();
        if !state.get_composer_streaming().get_untracked() {
            let count_now: usize = captured_streams
                .lock()
                .map(|g: MutexGuard<'_, Vec<(String, RemoteChatStreamRequest)>>| g.len())
                .unwrap_or(0);
            if count_now >= 1 {
                break;
            }
        }
        sleep(Duration::from_millis(15));
    }
    assert!(state.select_thread_model_profile("local-secret-prof"));
    state.submit_user_input("run ephemeral forwarded turn");
    let deadline_turn_2: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline_turn_2 {
        let _: bool = state.poll_pending_llm_turn();
        let _: bool = state.poll_remote_async_rpcs();
        if !state.get_composer_streaming().get_untracked() {
            let count_now: usize = captured_streams
                .lock()
                .map(|g: MutexGuard<'_, Vec<(String, RemoteChatStreamRequest)>>| g.len())
                .unwrap_or(0);
            if count_now >= 2 {
                break;
            }
        }
        sleep(Duration::from_millis(15));
    }
    let captured_guard: MutexGuard<'_, Vec<(String, RemoteChatStreamRequest)>> =
        captured_streams.lock().expect("lock captured streams");
    assert_eq!(captured_guard.len(), 2);
    let (raw_remote, req_remote): &(String, RemoteChatStreamRequest) = &captured_guard[0];
    assert_eq!(
        req_remote.get_model_selection(),
        &RemoteChatModelSelection::RemoteProfile {
            profile_id: "remote-prof-o3".to_string(),
        }
    );
    assert!(!raw_remote.contains("sk-local-secret-wire-canary-8811"));
    assert!(!raw_remote.contains("header-secret-9922"));
    assert!(!raw_remote.contains("local-secret-prof"));
    let (raw_ephemeral, req_ephemeral): &(String, RemoteChatStreamRequest) = &captured_guard[1];
    assert!(!raw_ephemeral.contains("sk-local-secret-wire-canary-8811"));
    assert!(!raw_ephemeral.contains("header-secret-9922"));
    let envelope: &EncryptedEphemeralModelEnvelope = match req_ephemeral.get_model_selection() {
        RemoteChatModelSelection::EphemeralForwarded { envelope } => envelope,
        other => panic!("expected EphemeralForwarded selection, got: {other:?}"),
    };
    let decrypted: EphemeralModelForwardPayload = envelope
        .decrypt_from_remote(bridge_token, &remote_tid)
        .expect("decrypt ephemeral envelope with bridge token and thread id");
    assert_eq!(decrypted.get_api_key(), "sk-local-secret-wire-canary-8811");
    assert_eq!(decrypted.get_model_id(), "local-qwen-32b");
    assert_eq!(
        decrypted
            .get_custom_headers()
            .get("X-Local-Secret")
            .map(String::as_str),
        Some("header-secret-9922")
    );
    drop(captured_guard);
    state.revoke_active_ephemeral_lease();
    let deadline_revoke: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline_revoke {
        let _: bool = state.poll_remote_async_rpcs();
        if revoke_hits.load(Ordering::Acquire) >= 1 {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(revoke_hits.load(Ordering::Acquire) >= 1);
}

#[test]
fn model_picker_renders_loading_error_empty_no_match_and_active_lease_revoke_ui() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let client_ws: PathBuf = make_app_temp_dir("picker-states-ws");
    let client_home: PathBuf = make_app_temp_dir("picker-states-home");
    seed_sample_workspace(&client_ws);
    let _ws_guard: ModelPickerTempDirGuard = ModelPickerTempDirGuard {
        dir: client_ws.clone(),
    };
    let _home_guard: ModelPickerTempDirGuard = ModelPickerTempDirGuard {
        dir: client_home.clone(),
    };
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        900,
        client_ws,
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(client_home))
            .expect("create headless app");
    state.set_ui_locale(AppLocale::En);
    let _: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: "pc-offline-test".to_string(),
        pc_name: "Offline Studio".to_string(),
    });
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: bool = state.get_remote_model_catalog_loading().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let syncing_txt: String = collect_visible_picker_texts(&app).join("\n");
    assert!(syncing_txt.contains(t(AppLocale::En, I18N_KEY_MODEL_PICKER_SYNCING)));
    let _: bool = state.get_remote_model_catalog_loading().set(false);
    let _: bool = state
        .get_remote_model_catalog_error()
        .set("connection refused".to_string());
    let _: bool = state.get_remote_model_catalog_entries().set(Vec::new());
    let _: FrameStats = settle_app_animations(&mut app);
    let offline_txt: String = collect_visible_picker_texts(&app).join("\n");
    assert!(offline_txt.contains(t(AppLocale::En, I18N_KEY_CHAT_REMOTE_OFFLINE)));
    assert!(offline_txt.contains(t(AppLocale::En, I18N_KEY_MODEL_PICKER_REMOTE_EMPTY)));
    let _: bool = state.get_remote_model_catalog_error().set(String::new());
    let _: bool = state
        .get_remote_model_catalog_entries()
        .set(build_mock_remote_catalog_entries(1));
    let _: bool = state
        .get_model_picker_search_query()
        .set("zzz-no-model-match".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let no_match_txt: String = collect_visible_picker_texts(&app).join("\n");
    assert!(no_match_txt.contains(t(AppLocale::En, I18N_KEY_MODEL_PICKER_NO_MATCH)));
    let _: bool = state.get_model_picker_search_query().set(String::new());
    let _: bool = state.get_active_ephemeral_lease().set(Some((
        "pc-offline-test".to_string(),
        "eph-ui-99".to_string(),
    )));
    let _: FrameStats = settle_app_animations(&mut app);
    let lease_txt: String = collect_visible_picker_texts(&app).join("\n");
    assert!(lease_txt.contains(t(AppLocale::En, I18N_KEY_MODEL_PICKER_REVOKE_LEASE)));
    let mut empty_store: ModelConfigStore = state.get_model_store().get_untracked();
    let _: &mut ModelConfigStore = empty_store.set_profiles(Vec::new());
    let _: bool = state.get_model_store().set(empty_store);
    let _: FrameStats = settle_app_animations(&mut app);
    let empty_local_txt: String = collect_visible_picker_texts(&app).join("\n");
    assert!(empty_local_txt.contains(t(AppLocale::En, I18N_KEY_MODELS_EMPTY_TITLE)));
    let _: bool = state.get_composer_model_picker_open().set(false);
    let _: String = state.create_new_thread_with_target(ThreadExecutionTarget::Local);
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let empty_local_only: String = collect_visible_picker_texts(&app).join("\n");
    assert!(empty_local_only.contains(t(AppLocale::En, I18N_KEY_MODELS_EMPTY_TITLE)));
}
