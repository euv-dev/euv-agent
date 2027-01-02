use super::*;

struct PrivacyTempDirGuard {
    dir: PathBuf,
}

impl Drop for PrivacyTempDirGuard {
    fn drop(&mut self) {
        let _: Result<(), io::Error> = fs::remove_dir_all(&self.dir);
    }
}

struct MockUpstreamLlmGuard {
    stop_flag: Arc<AtomicBool>,
    release_flag: Arc<AtomicBool>,
    addr: SocketAddr,
    handle: Option<JoinHandle<()>>,
}

impl Drop for MockUpstreamLlmGuard {
    fn drop(&mut self) {
        self.release_flag.store(true, Ordering::Release);
        self.stop_flag.store(true, Ordering::Release);
        let _: Result<TcpStream, io::Error> = TcpStream::connect(self.addr);
        if let Some(join) = self.handle.take() {
            let _: Result<(), Box<dyn Any + Send>> = join.join();
        }
    }
}

struct HostBridgeCleanupGuard {
    state: AgentClientState,
}

impl Drop for HostBridgeCleanupGuard {
    fn drop(&mut self) {
        self.state.stop_local_peer_host();
    }
}

fn collect_all_scene_strings(app: &App) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && !txt.is_empty()
                {
                    out.push(txt.clone());
                }
                if let Some(a11y) = node.a11y_props_ref() {
                    let lbl: &str = a11y.get_label().as_str();
                    if !lbl.is_empty() {
                        out.push(lbl.to_string());
                    }
                    let hint: &str = a11y.get_hint().as_str();
                    if !hint.is_empty() {
                        out.push(hint.to_string());
                    }
                }
            }
            out
        },
        Vec::new(),
    )
}

fn assert_no_canary_in_text(context_label: &str, haystack: &str, canaries: &[&str]) {
    for needle in canaries.iter() {
        assert!(
            !haystack.contains(*needle),
            "ephemeral privacy violation in {context_label}: leaked `{needle}`"
        );
    }
}

fn audit_host_workspace_root_views(
    phase: &str,
    host_app: &mut App,
    host_state: &AgentClientState,
    canaries: &[&str],
) {
    let _: bool = host_state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(host_app);
    let picker_dump: String = collect_all_scene_strings(host_app).join("\n");
    assert_no_canary_in_text(&format!("{phase}:composer_picker"), &picker_dump, canaries);
    let _: bool = host_state.get_composer_model_picker_open().set(false);
    let _: FrameStats = settle_app_animations(host_app);
    host_state.open_models_settings();
    let _: FrameStats = settle_app_animations(host_app);
    let models_dump: String = collect_all_scene_strings(host_app).join("\n");
    assert_no_canary_in_text(&format!("{phase}:models_page"), &models_dump, canaries);
    host_state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(host_app);
    let settings_dump: String = collect_all_scene_strings(host_app).join("\n");
    assert_no_canary_in_text(&format!("{phase}:settings_page"), &settings_dump, canaries);
    host_state.dismiss_all_overlays();
    host_state.push_overlay(OverlayLayer::ExportModal);
    let _: FrameStats = settle_app_animations(host_app);
    let export_dump: String = collect_all_scene_strings(host_app).join("\n");
    assert_no_canary_in_text(&format!("{phase}:export_modal"), &export_dump, canaries);
    host_state.dismiss_all_overlays();
    let _: FrameStats = settle_app_animations(host_app);
    let history_dump: String = collect_all_scene_strings(host_app).join("\n");
    assert_no_canary_in_text(&format!("{phase}:history_root"), &history_dump, canaries);
    let model_store_json: String =
        to_string(&host_state.get_model_store().get_untracked()).unwrap_or_default();
    assert_no_canary_in_text(
        &format!("{phase}:host_model_store"),
        &model_store_json,
        canaries,
    );
    let threads_dump: String = format!("{:?}", host_state.get_threads().get_untracked());
    assert_no_canary_in_text(&format!("{phase}:host_threads"), &threads_dump, canaries);
    let logs_dump: String = format!("{:?}", host_state.get_log_entries().get_untracked());
    assert_no_canary_in_text(&format!("{phase}:host_logs"), &logs_dump, canaries);
}

fn collect_files_recursively(root: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if path.is_dir() {
            collect_files_recursively(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

fn read_http_request_with_headers(stream: &mut TcpStream) -> Option<(String, Vec<u8>)> {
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
    let headers: String = String::from_utf8_lossy(&buf[..end_idx.saturating_sub(4)]).into_owned();
    let body_end: usize = (end_idx + content_length).min(buf.len());
    let body: Vec<u8> = buf[end_idx..body_end].to_vec();
    Some((headers, body))
}

#[test]
fn host_ui_and_disk_never_leak_ephemeral_forwarded_model_or_canary_secrets_during_or_after_turn() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let canary_api_key: &str = "sk-canary-ephemeral-9f3a7c";
    let canary_header_name: &str = "X-Canary-Auth";
    let canary_header_val: &str = "secret-val-42";
    let canary_profile_id: &str = "local-canary-prof-9f3a7c";
    let canary_profile_name: &str = "Canary Forwarded Private Profile";
    let canary_model_id: &str = "canary-ephemeral-llm-99";
    let canaries: [&str; 6] = [
        canary_api_key,
        canary_header_name,
        canary_header_val,
        canary_profile_id,
        canary_profile_name,
        canary_model_id,
    ];
    let host_ws: PathBuf = make_app_temp_dir("ephemeral-privacy-host-ws");
    let host_home: PathBuf = make_app_temp_dir("ephemeral-privacy-host-home");
    seed_sample_workspace(&host_ws);
    let _hws_guard: PrivacyTempDirGuard = PrivacyTempDirGuard {
        dir: host_ws.clone(),
    };
    let _hhome_guard: PrivacyTempDirGuard = PrivacyTempDirGuard {
        dir: host_home.clone(),
    };
    let llm_listener: TcpListener =
        TcpListener::bind("127.0.0.1:0").expect("bind mock upstream llm listener");
    let llm_addr: SocketAddr = llm_listener.local_addr().expect("mock upstream llm addr");
    let upstream_reached: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let upstream_reached_bg: Arc<AtomicBool> = Arc::clone(&upstream_reached);
    let upstream_verified_auth: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let upstream_verified_auth_bg: Arc<AtomicBool> = Arc::clone(&upstream_verified_auth);
    let release_upstream: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release_upstream_bg: Arc<AtomicBool> = Arc::clone(&release_upstream);
    let stop_upstream: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_upstream_bg: Arc<AtomicBool> = Arc::clone(&stop_upstream);
    let upstream_handle: JoinHandle<()> = spawn(move || {
        for incoming in llm_listener.incoming() {
            if stop_upstream_bg.load(Ordering::Acquire) {
                break;
            }
            let Ok(mut stream) = incoming else {
                continue;
            };
            let Some((headers, body)) = read_http_request_with_headers(&mut stream) else {
                continue;
            };
            let body_str: String = String::from_utf8_lossy(&body).into_owned();
            let headers_lower: String = headers.to_ascii_lowercase();
            let has_bearer: bool = headers.contains(canary_api_key);
            let has_custom_hdr: bool =
                headers_lower.contains("x-canary-auth") && headers.contains(canary_header_val);
            let has_model: bool = body_str.contains(canary_model_id);
            if has_bearer && has_custom_hdr && has_model {
                upstream_verified_auth_bg.store(true, Ordering::Release);
            }
            upstream_reached_bg.store(true, Ordering::Release);
            let wait_deadline: Instant = Instant::now() + Duration::from_secs(10);
            while !release_upstream_bg.load(Ordering::Acquire) && Instant::now() < wait_deadline {
                sleep(Duration::from_millis(10));
            }
            let sse_body: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"Ephemeral turn completed safely.\"}}]}\n\ndata: [DONE]\n\n";
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse_body}",
                sse_body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
            break;
        }
    });
    let _llm_guard: MockUpstreamLlmGuard = MockUpstreamLlmGuard {
        stop_flag: stop_upstream,
        release_flag: Arc::clone(&release_upstream),
        addr: llm_addr,
        handle: Some(upstream_handle),
    };
    let host_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        host_ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut host_app, host_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(host_spec, Some(host_home.clone()))
            .expect("create host AgentWorkspaceRoot app");
    let _bridge_cleanup: HostBridgeCleanupGuard = HostBridgeCleanupGuard {
        state: host_state.clone(),
    };
    host_state.set_ui_locale(AppLocale::En);
    let host_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "host-primary-prof".to_string(),
        "Host Primary Model".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://host-only.example.invalid/v1".to_string(),
        "sk-host-only-credential".to_string(),
        "host-gpt-4o".to_string(),
    );
    let mut host_store: ModelConfigStore = host_state.get_model_store().get_untracked();
    let _: &mut ModelConfigStore = host_store
        .set_profiles(vec![host_profile])
        .set_active_profile_id("host-primary-prof".to_string());
    let _: bool = host_state.get_model_store().set(host_store);
    let _: bool = host_state.select_thread_model_profile("host-primary-prof");
    let _: FrameStats = settle_app_animations(&mut host_app);
    let bridge_token: &str = "ephemeral-privacy-bridge-tok-55";
    let host_endpoint: String = host_state
        .start_local_peer_host("127.0.0.1:0", bridge_token.to_string())
        .expect("start host peer bridge server");
    let mut client_local_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        canary_profile_id.to_string(),
        canary_profile_name.to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{llm_addr}/v1"),
        canary_api_key.to_string(),
        canary_model_id.to_string(),
    );
    let mut canary_headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = canary_headers.insert(
        canary_header_name.to_string(),
        canary_header_val.to_string(),
    );
    let _: &mut ModelProviderProfile = client_local_prof.set_custom_headers(canary_headers);
    let remote_tid: String = "client-thread-privacy-1".to_string();
    let mut forward_payload: EphemeralModelForwardPayload =
        EphemeralModelForwardPayload::from_profile(&client_local_prof);
    let envelope: EncryptedEphemeralModelEnvelope =
        EncryptedEphemeralModelEnvelope::encrypt_for_remote(
            bridge_token,
            &remote_tid,
            "eph-lease-privacy-1".to_string(),
            120,
            [7_u8; 12],
            &forward_payload,
        )
        .expect("seal ephemeral envelope");
    forward_payload.zeroize_in_place();
    let mut stream_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
        remote_tid.clone(),
        vec![LlmChatMessage::new(
            LlmMessageRole::User,
            "Confirm ephemeral isolation on host".to_string(),
        )],
        PermissionMode::AutoSafe,
        None,
        TaskCharter::default(),
        10,
        80,
    );
    let _: &mut RemoteChatStreamRequest =
        stream_req.set_model_selection(RemoteChatModelSelection::EphemeralForwarded { envelope });
    let client_endpoint: String = host_endpoint.clone();
    let client_token: String = bridge_token.to_string();
    let client_turn_handle: JoinHandle<Result<LlmAgentTurnResult, String>> = spawn(move || {
        let client: PeerBridgeClient = PeerBridgeClient::new(client_endpoint, client_token);
        let cancel: AtomicBool = AtomicBool::new(false);
        client.stream_remote_chat(&stream_req, &cancel, |_ev: LlmStreamEvent| {})
    });
    let reach_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while !upstream_reached.load(Ordering::Acquire) && Instant::now() < reach_deadline {
        sleep(Duration::from_millis(10));
    }
    assert!(
        upstream_reached.load(Ordering::Acquire),
        "host bridge must invoke upstream LLM with forwarded ephemeral credentials"
    );
    assert!(
        upstream_verified_auth.load(Ordering::Acquire),
        "upstream LLM must receive canary bearer token, canary header, and canary model id"
    );
    let mid_turn_lease_count: usize = host_state
        .bridge_host
        .borrow()
        .as_ref()
        .map(PeerBridgeServer::ephemeral_lease_count)
        .unwrap_or(0);
    assert_eq!(mid_turn_lease_count, 1);
    audit_host_workspace_root_views("during_turn", &mut host_app, &host_state, &canaries);
    release_upstream.store(true, Ordering::Release);
    let turn_outcome: Result<LlmAgentTurnResult, String> = client_turn_handle
        .join()
        .expect("join client remote turn thread");
    let turn_res: LlmAgentTurnResult = turn_outcome.expect("remote ephemeral turn succeeds");
    assert!(
        turn_res
            .get_assistant_markdown()
            .contains("Ephemeral turn completed safely.")
    );
    let lease_clear_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < lease_clear_deadline {
        let live_leases: usize = host_state
            .bridge_host
            .borrow()
            .as_ref()
            .map(PeerBridgeServer::ephemeral_lease_count)
            .unwrap_or(0);
        if live_leases == 0 {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    let post_turn_lease_count: usize = host_state
        .bridge_host
        .borrow()
        .as_ref()
        .map(PeerBridgeServer::ephemeral_lease_count)
        .unwrap_or(usize::MAX);
    assert_eq!(post_turn_lease_count, 0);
    let mirror_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < mirror_deadline {
        if host_state.poll_remote_mirrored_turns() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let expected_mirror_tid: String = format!("{REMOTE_MIRROR_THREAD_ID_PREFIX}{remote_tid}");
    let has_mirror: bool = host_state
        .get_threads()
        .get_untracked()
        .iter()
        .any(|th: &AgentConversationThread| th.get_id().as_str() == expected_mirror_tid.as_str());
    assert!(
        has_mirror,
        "host must mirror completed remote turn in History"
    );
    host_state.select_thread(&expected_mirror_tid);
    let _: FrameStats = settle_app_animations(&mut host_app);
    let mirror_scene: String = collect_all_scene_strings(&host_app).join("\n");
    assert!(mirror_scene.contains("Ephemeral turn completed safely."));
    let usage_events: Vec<SessionUsageEvent> = host_state.analytics_store().events_snapshot();
    assert!(
        usage_events
            .iter()
            .any(|ev: &SessionUsageEvent| ev.get_model_id() == EPHEMERAL_FORWARDED_MODEL_LABEL)
    );
    for ev in usage_events.iter() {
        assert_no_canary_in_text("analytics_usage_model", ev.get_model_id(), &canaries);
    }
    let bridge_probe: PeerBridgeClient =
        PeerBridgeClient::new(host_endpoint, bridge_token.to_string());
    let host_catalog: RemoteModelCatalogResponse = bridge_probe
        .fetch_remote_models(None)
        .expect("fetch host model catalog")
        .expect("host model catalog present");
    let host_catalog_json: String = to_string(&host_catalog).unwrap_or_default();
    assert_no_canary_in_text("host_catalog_http", &host_catalog_json, &canaries);
    audit_host_workspace_root_views("after_turn", &mut host_app, &host_state, &canaries);
    let (md_export, _): (PathBuf, RedactionStats) = host_state
        .export_active_thread_with_notice(ExportFormat::Markdown)
        .expect("export host mirrored thread markdown");
    let (json_export, _): (PathBuf, RedactionStats) = host_state
        .export_active_thread_with_notice(ExportFormat::Json)
        .expect("export host mirrored thread json");
    let md_text: String = fs::read_to_string(&md_export).expect("read exported markdown");
    let json_text: String = fs::read_to_string(&json_export).expect("read exported json");
    assert_no_canary_in_text("exported_markdown", &md_text, &canaries);
    assert_no_canary_in_text("exported_json", &json_text, &canaries);
    host_state.persist_unified_client_config();
    host_state.persist_threads_store_sync();
    let host_data_dir: PathBuf = host_state.active_persistent_data_dir();
    let mut disk_files: Vec<PathBuf> = Vec::new();
    collect_files_recursively(&host_home, &mut disk_files);
    collect_files_recursively(&host_data_dir, &mut disk_files);
    collect_files_recursively(&host_ws, &mut disk_files);
    if let Some(env_agent_home) = env::var_os(ENV_VAR_EUV_AGENT_HOME) {
        let env_path: PathBuf = PathBuf::from(env_agent_home);
        if env_path.is_dir() {
            collect_files_recursively(&env_path, &mut disk_files);
        }
    }
    assert!(
        !disk_files.is_empty(),
        "host persistence tree must contain files to verify zero disk leaks"
    );
    for file_path in disk_files.iter() {
        let raw_bytes: Vec<u8> = match fs::read(file_path) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        let lossy: String = String::from_utf8_lossy(&raw_bytes).into_owned();
        assert_no_canary_in_text(
            &format!("disk_file:{}", file_path.display()),
            &lossy,
            &canaries,
        );
    }
}
