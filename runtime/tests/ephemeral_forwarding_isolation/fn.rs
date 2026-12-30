use super::*;

fn collect_all_files_recursively(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if path.is_dir() {
            collect_all_files_recursively(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

fn build_canary_ephemeral_payload() -> EphemeralModelForwardPayload {
    let mut payload: EphemeralModelForwardPayload = EphemeralModelForwardPayload::new(
        ProviderWireApi::OpenAiChat,
        "https://ephemeral-gateway.example.invalid/v1".to_string(),
        "sk-canary-ephemeral-9f3a7c".to_string(),
        "canary-ephemeral-model".to_string(),
        128_000,
    );
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> =
        headers.insert("X-Canary-Auth".to_string(), "secret-val-42".to_string());
    let _: Option<String> = headers.insert("X-Trace-Id".to_string(), "trace-public-9".to_string());
    let _: &mut EphemeralModelForwardPayload = payload.set_custom_headers(headers);
    payload
}

fn build_ephemeral_stream_req(
    bridge_token: &str,
    payload: &EphemeralModelForwardPayload,
    tid: &str,
    prompt: &str,
    lease: &str,
    nonce_seed: u8,
) -> RemoteChatStreamRequest {
    let env: EncryptedEphemeralModelEnvelope = EncryptedEphemeralModelEnvelope::encrypt_for_remote(
        bridge_token,
        tid,
        lease.to_string(),
        120,
        [nonce_seed; 12],
        payload,
    )
    .unwrap();
    let mut req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
        tid.to_string(),
        vec![LlmChatMessage::new(
            LlmMessageRole::User,
            prompt.to_string(),
        )],
        PermissionMode::Yolo,
        None,
        TaskCharter::default(),
        10,
        80,
    );
    let _: &mut RemoteChatStreamRequest =
        req.set_model_selection(RemoteChatModelSelection::EphemeralForwarded { envelope: env });
    req
}

#[test]
fn ephemeral_forwarding_isolates_ram_scrubs_errors_survives_cancel_panic_revoke_and_ttl() {
    let pc_ws: PathBuf = make_temp_dir("ephemeral-isolation-ws");
    let pc_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        pc_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let bridge_token: &str = "ephemeral-bridge-token-99";
    let observed_ephemeral: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let observed_ephemeral_exec: Arc<AtomicBool> = observed_ephemeral.clone();
    let observed_remote_prof: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let observed_remote_prof_exec: Arc<AtomicBool> = observed_remote_prof.clone();
    let executor: RemoteChatExecutor = Arc::new(
        move |req: RemoteChatStreamRequest,
              resolved_model: Option<ResolvedRemoteChatModel>,
              cancel_flag: Arc<AtomicBool>,
              mut emit: Box<dyn FnMut(RemoteStreamEvent) -> bool + Send>| {
            let prompt: String = req
                .get_messages()
                .last()
                .map(|m: &LlmChatMessage| m.get_content().clone())
                .unwrap_or_default();
            if prompt == "trigger-panic" {
                panic!("executor panic with sk-canary-ephemeral-9f3a7c and secret-val-42");
            }
            if prompt == "trigger-error" {
                let _: bool = emit(RemoteStreamEvent::Completed(Box::new(Err(
                    "upstream rejected sk-canary-ephemeral-9f3a7c header secret-val-42".to_string(),
                ))));
                return;
            }
            if prompt == "trigger-cancel" {
                let _: bool = emit(RemoteStreamEvent::ReasoningDelta(
                    "holding lease for cancel".to_string(),
                ));
                for _ in 0..300 {
                    if cancel_flag.load(Ordering::Acquire) {
                        let _: bool = emit(RemoteStreamEvent::Completed(Box::new(Err(
                            ERR_REMOTE_CHAT_CANCELLED.to_string(),
                        ))));
                        return;
                    }
                    sleep(Duration::from_millis(10));
                }
                let _: bool = emit(RemoteStreamEvent::Completed(Box::new(Err(
                    "cancel wait timed out".to_string(),
                ))));
                return;
            }
            if let Some(model) = resolved_model {
                if model.get_is_ephemeral() {
                    let prof: &ModelProviderProfile = model.get_profile();
                    if prof.get_id().starts_with(EPHEMERAL_PROFILE_ID_PREFIX)
                        && prof.get_api_key() == "sk-canary-ephemeral-9f3a7c"
                        && prof
                            .get_custom_headers()
                            .get("X-Canary-Auth")
                            .map(String::as_str)
                            == Some("secret-val-42")
                    {
                        observed_ephemeral_exec.store(true, Ordering::Release);
                    }
                } else if model.get_profile().get_id() == "host-prof-1" {
                    observed_remote_prof_exec.store(true, Ordering::Release);
                }
            }
            let _: bool = emit(RemoteStreamEvent::Delta("ok".to_string()));
            let result: LlmAgentTurnResult = LlmAgentTurnResult::new(
                "ok".to_string(),
                "canary-ephemeral-model".to_string(),
                0,
                5,
                10,
                5,
            );
            let _: bool = emit(RemoteStreamEvent::Completed(Box::new(Ok(result))));
        },
    );
    let mut server: PeerBridgeServer = PeerBridgeServer::start_with_chat_executor(
        "127.0.0.1:0",
        bridge_token.to_string(),
        pc_engine,
        "Host Default".to_string(),
        executor,
    )
    .unwrap();
    let host_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "host-prof-1".to_string(),
        "Host Prof 1".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk-host-only-key".to_string(),
        "gpt-5.4".to_string(),
    );
    server.set_remote_model_catalog("host-prof-1".to_string(), vec![host_profile]);
    server.set_config_exporter(Arc::new(|| Ok(FullConfigTransferEnvelope::default())));
    let client: PeerBridgeClient =
        PeerBridgeClient::new(server.endpoint_url(), bridge_token.to_string());
    let payload: EphemeralModelForwardPayload = build_canary_ephemeral_payload();
    let cancel_false: AtomicBool = AtomicBool::new(false);
    let ok_req: RemoteChatStreamRequest =
        build_ephemeral_stream_req(bridge_token, &payload, "t-ok", "run-ok", "lease-ok", 1);
    let ok_res: LlmAgentTurnResult = client
        .stream_remote_chat(&ok_req, &cancel_false, |_ev: LlmStreamEvent| {})
        .unwrap();
    assert_eq!(ok_res.get_assistant_markdown(), "ok");
    assert!(observed_ephemeral.load(Ordering::Acquire));
    assert_eq!(server.ephemeral_lease_count(), 0);
    let err_req: RemoteChatStreamRequest = build_ephemeral_stream_req(
        bridge_token,
        &payload,
        "t-err",
        "trigger-error",
        "lease-err",
        2,
    );
    let scrubbed_err: String = client
        .stream_remote_chat(&err_req, &cancel_false, |_ev: LlmStreamEvent| {})
        .unwrap_err();
    assert!(!scrubbed_err.contains("sk-canary-ephemeral-9f3a7c"));
    assert!(!scrubbed_err.contains("secret-val-42"));
    assert!(scrubbed_err.contains(SECRET_REDACTED_PLACEHOLDER));
    assert_eq!(server.ephemeral_lease_count(), 0);
    let panic_req: RemoteChatStreamRequest = build_ephemeral_stream_req(
        bridge_token,
        &payload,
        "t-panic",
        "trigger-panic",
        "lease-panic",
        3,
    );
    let panic_err: String = client
        .stream_remote_chat(&panic_req, &cancel_false, |_ev: LlmStreamEvent| {})
        .unwrap_err();
    assert!(!panic_err.contains("sk-canary-ephemeral-9f3a7c"));
    assert!(!panic_err.contains("secret-val-42"));
    assert_eq!(server.ephemeral_lease_count(), 0);
    let cancel_started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let cancel_started_clone: Arc<AtomicBool> = cancel_started.clone();
    let cancel_client: PeerBridgeClient = client.clone();
    let cancel_req: RemoteChatStreamRequest = build_ephemeral_stream_req(
        bridge_token,
        &payload,
        "t-cancel",
        "trigger-cancel",
        "lease-cancel",
        4,
    );
    let cancel_worker: JoinHandle<Result<LlmAgentTurnResult, String>> = spawn(move || {
        let local_cancel: AtomicBool = AtomicBool::new(false);
        cancel_client.stream_remote_chat(&cancel_req, &local_cancel, |_ev: LlmStreamEvent| {
            cancel_started_clone.store(true, Ordering::Release);
        })
    });
    for _ in 0..200 {
        if cancel_started.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(cancel_started.load(Ordering::Acquire));
    assert_eq!(server.ephemeral_lease_count(), 1);
    client.cancel_remote_chat("t-cancel").unwrap();
    let cancel_out: Result<LlmAgentTurnResult, String> = cancel_worker.join().unwrap();
    assert!(cancel_out.is_err());
    assert_eq!(server.ephemeral_lease_count(), 0);
    server.ephemeral_vault.insert_with_duration(
        "lease-manual-revoke".to_string(),
        build_canary_ephemeral_payload(),
        Duration::from_secs(120),
    );
    assert_eq!(server.ephemeral_lease_count(), 1);
    assert!(
        client
            .revoke_ephemeral_model("lease-manual-revoke")
            .unwrap()
    );
    assert!(
        !client
            .revoke_ephemeral_model("lease-manual-revoke")
            .unwrap()
    );
    assert_eq!(server.ephemeral_lease_count(), 0);
    server.ephemeral_vault.insert_with_duration(
        "lease-ttl-short".to_string(),
        build_canary_ephemeral_payload(),
        Duration::from_millis(30),
    );
    assert_eq!(server.ephemeral_lease_count(), 1);
    sleep(Duration::from_millis(50));
    let _: RemoteHostStateSnapshot = client.fetch_remote_state().unwrap();
    assert_eq!(server.ephemeral_lease_count(), 0);
    let mut remote_prof_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
        "t-remote-prof".to_string(),
        vec![LlmChatMessage::new(
            LlmMessageRole::User,
            "use-host".to_string(),
        )],
        PermissionMode::Yolo,
        None,
        TaskCharter::default(),
        10,
        80,
    );
    let _: &mut RemoteChatStreamRequest =
        remote_prof_req.set_model_selection(RemoteChatModelSelection::RemoteProfile {
            profile_id: "host-prof-1".to_string(),
        });
    let _: LlmAgentTurnResult = client
        .stream_remote_chat(&remote_prof_req, &cancel_false, |_ev: LlmStreamEvent| {})
        .unwrap();
    assert!(observed_remote_prof.load(Ordering::Acquire));
    let mut missing_prof_req: RemoteChatStreamRequest = remote_prof_req;
    let _: &mut RemoteChatStreamRequest =
        missing_prof_req.set_model_selection(RemoteChatModelSelection::RemoteProfile {
            profile_id: "nonexistent-prof".to_string(),
        });
    let missing_err: String = client
        .stream_remote_chat(&missing_prof_req, &cancel_false, |_ev: LlmStreamEvent| {})
        .unwrap_err();
    assert!(missing_err.contains("404"));
    let models_json: String =
        to_string(&client.fetch_remote_models(None).unwrap().unwrap()).unwrap();
    let state_json: String = to_string(&client.fetch_remote_state().unwrap()).unwrap();
    let claim_json: String = to_string(&client.claim_pairing().unwrap()).unwrap();
    let export_json: String = to_string(&client.fetch_config_export().unwrap()).unwrap();
    for endpoint_json in [&models_json, &state_json, &claim_json, &export_json] {
        assert!(!endpoint_json.contains("sk-canary-ephemeral-9f3a7c"));
        assert!(!endpoint_json.contains("secret-val-42"));
        assert!(!endpoint_json.contains(EPHEMERAL_PROFILE_ID_PREFIX));
    }
    let mut disk_files: Vec<PathBuf> = Vec::new();
    collect_all_files_recursively(&pc_ws, &mut disk_files);
    for file_path in disk_files.iter() {
        let bytes: Vec<u8> = fs::read(file_path).unwrap_or_default();
        let text: Cow<'_, str> = String::from_utf8_lossy(&bytes);
        assert!(!text.contains("sk-canary-ephemeral-9f3a7c"));
        assert!(!text.contains("secret-val-42"));
    }
    server.ephemeral_vault.insert_with_duration(
        "lease-stop-clear".to_string(),
        build_canary_ephemeral_payload(),
        Duration::from_secs(120),
    );
    assert_eq!(server.ephemeral_lease_count(), 1);
    server.stop();
    assert_eq!(server.ephemeral_lease_count(), 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&pc_ws);
}

#[test]
fn ephemeral_forwarding_rejects_unauthenticated_bridge_server() {
    let pc_ws: PathBuf = make_temp_dir("ephemeral-no-auth");
    let pc_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        pc_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let executor: RemoteChatExecutor = Arc::new(
        |_req: RemoteChatStreamRequest,
         _model: Option<ResolvedRemoteChatModel>,
         _cancel: Arc<AtomicBool>,
         mut emit: Box<dyn FnMut(RemoteStreamEvent) -> bool + Send>| {
            let _: bool = emit(RemoteStreamEvent::Completed(Box::new(Err(
                "should not execute".to_string(),
            ))));
        },
    );
    let mut open_server: PeerBridgeServer = PeerBridgeServer::start_with_chat_executor(
        "127.0.0.1:0",
        String::new(),
        pc_engine,
        "Open".to_string(),
        executor,
    )
    .unwrap();
    let payload: EphemeralModelForwardPayload = build_canary_ephemeral_payload();
    let env: EncryptedEphemeralModelEnvelope = EncryptedEphemeralModelEnvelope::encrypt_for_remote(
        "some-token",
        "t-open",
        "lease-open".to_string(),
        120,
        [7_u8; 12],
        &payload,
    )
    .unwrap();
    let mut req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
        "t-open".to_string(),
        vec![LlmChatMessage::new(LlmMessageRole::User, "hi".to_string())],
        PermissionMode::Yolo,
        None,
        TaskCharter::default(),
        5,
        80,
    );
    let _: &mut RemoteChatStreamRequest =
        req.set_model_selection(RemoteChatModelSelection::EphemeralForwarded { envelope: env });
    let client: PeerBridgeClient = PeerBridgeClient::new(open_server.endpoint_url(), String::new());
    let cancel: AtomicBool = AtomicBool::new(false);
    let err: String = client
        .stream_remote_chat(&req, &cancel, |_ev: LlmStreamEvent| {})
        .unwrap_err();
    assert!(err.contains("403"));
    assert!(err.contains("Ephemeral model forwarding requires bridge token authentication"));
    assert_eq!(open_server.ephemeral_lease_count(), 0);
    open_server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&pc_ws);
}

#[test]
fn config_store_redacts_sensitive_custom_headers_and_a2a_store_enforces_0600() {
    let dir: PathBuf = make_temp_dir("security-headers-and-a2a-0600");
    let config_path: PathBuf = dir.join(CLIENT_CONFIG_FILE_NAME);
    let mut profile: ModelProviderProfile = ModelProviderProfile::new(
        "gw-prod".to_string(),
        "Gateway Prod".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://gw.example.com/v1".to_string(),
        "sk-gw-main-key".to_string(),
        "gpt-5".to_string(),
    );
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = headers.insert(
        "Authorization".to_string(),
        "Bearer sk-header-auth-secret".to_string(),
    );
    let _: Option<String> = headers.insert("X-API-Key".to_string(), "hdr-apikey-val-9".to_string());
    let _: Option<String> =
        headers.insert("X-Trace-Id".to_string(), "trace-keep-plain".to_string());
    let _: &mut ModelProviderProfile = profile.set_custom_headers(headers);
    let mut models: ModelConfigStore = ModelConfigStore::default();
    models.upsert_profile(profile, true).unwrap();
    let mut bundle: ClientConfigBundle = ClientConfigBundle::default();
    let _: &mut ClientConfigBundle = bundle.set_models(models);
    let (_saved, vault): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&config_path, &bundle).unwrap();
    let raw_cfg: String = fs::read_to_string(&config_path).unwrap();
    assert!(!raw_cfg.contains("sk-header-auth-secret"));
    assert!(!raw_cfg.contains("hdr-apikey-val-9"));
    assert!(raw_cfg.contains("trace-keep-plain"));
    assert!(raw_cfg.contains("{secret:model.gw-prod.header.authorization}"));
    assert!(raw_cfg.contains("{secret:model.gw-prod.header.x-api-key}"));
    assert_eq!(
        vault.get_secret("model.gw-prod.header.authorization"),
        Some("Bearer sk-header-auth-secret")
    );
    assert_eq!(
        vault.get_secret("model.gw-prod.header.x-api-key"),
        Some("hdr-apikey-val-9")
    );
    let a2a_path: PathBuf = dir.join(A2A_PEERS_FILE_NAME);
    let a2a_store: A2aPeerStore = A2aPeerStore::default();
    save_a2a_peer_store(&a2a_path, &a2a_store).unwrap();
    assert!(a2a_path.is_file());
    #[cfg(unix)]
    {
        let mode: u32 = fs::metadata(&a2a_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn secret_scrubber_redacts_subagent_finished_and_nested_subagent_events() {
    let secret: &str = "sk-canary-nested-stream-777";
    let scrubber: SecretScrubber = SecretScrubber {
        secrets: vec![secret.to_string()],
    };
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "run_command".to_string(),
        format!("{{\"token\":\"{secret}\"}}"),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec.set_output_text(format!("leaked output: {secret}"));
    let mut sub_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "sub-agent-1".to_string(),
        "worker".to_string(),
        "auditor".to_string(),
        format!("brief containing {secret}"),
        1,
    );
    let _: &mut SubagentLifecycleEvent = sub_ev
        .set_succeeded(true)
        .set_output_markdown(format!("summary {secret}"))
        .set_full_output_markdown(format!("full details {secret}"))
        .set_reasoning_content(format!("thinking {secret}"))
        .set_call_records(vec![call_rec.clone()]);
    let mut ev_sub_done: RemoteStreamEvent = RemoteStreamEvent::SubagentFinished(sub_ev);
    let mut ev_nested: RemoteStreamEvent = RemoteStreamEvent::SubagentEvent {
        agent_id: "sub-agent-1".to_string(),
        event: Box::new(RemoteStreamEvent::Delta(format!("delta {secret}"))),
    };
    let mut ev_call_done: RemoteStreamEvent = RemoteStreamEvent::CallFinished(call_rec);
    scrubber.scrub_remote_stream_event(&mut ev_sub_done);
    scrubber.scrub_remote_stream_event(&mut ev_nested);
    scrubber.scrub_remote_stream_event(&mut ev_call_done);
    let j_sub: String = to_string(&ev_sub_done).unwrap();
    let j_nested: String = to_string(&ev_nested).unwrap();
    let j_call: String = to_string(&ev_call_done).unwrap();
    for serialized in [&j_sub, &j_nested, &j_call] {
        assert!(!serialized.contains(secret));
        assert!(serialized.contains("[REDACTED]"));
    }
    let mut msg_with_tool: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, format!("reply {secret}"));
    let _: &mut LlmChatMessage = msg_with_tool
        .set_reasoning_content(format!("reason {secret}"))
        .set_tool_calls(vec![LlmToolCall::new(
            "tc-1".to_string(),
            "run_command".to_string(),
            format!("{{\"secret\":\"{secret}\"}}"),
        )]);
    let mut ev_checkpoint: RemoteStreamEvent =
        RemoteStreamEvent::TurnCheckpoint(vec![msg_with_tool.clone()]);
    scrubber.scrub_remote_stream_event(&mut ev_checkpoint);
    let j_cp: String = to_string(&ev_checkpoint).unwrap();
    assert!(!j_cp.contains(secret));
    assert!(j_cp.contains("[REDACTED]"));
    let mut turn_ok: LlmAgentTurnResult = LlmAgentTurnResult::default();
    let _: &mut LlmAgentTurnResult = turn_ok
        .set_assistant_markdown(format!("md {secret}"))
        .set_reasoning_content(format!("rsn {secret}"))
        .set_call_records(vec![AgentCallRecord::new(
            "c-scrub".to_string(),
            AgentCallCategory::ToolCall,
            "builtin".to_string(),
            "read_file".to_string(),
            format!("{{\"k\":\"{secret}\"}}"),
            AgentCallStatus::Succeeded,
        )])
        .set_suspended_convo(vec![msg_with_tool]);
    let mut ev_completed_ok: RemoteStreamEvent =
        RemoteStreamEvent::Completed(Box::new(Ok(turn_ok)));
    scrubber.scrub_remote_stream_event(&mut ev_completed_ok);
    let j_ok: String = to_string(&ev_completed_ok).unwrap();
    assert!(!j_ok.contains(secret));
    let mut ev_completed_err: RemoteStreamEvent =
        RemoteStreamEvent::Completed(Box::new(Err(format!("failed with {secret}"))));
    scrubber.scrub_remote_stream_event(&mut ev_completed_err);
    let j_err: String = to_string(&ev_completed_err).unwrap();
    assert!(!j_err.contains(secret));
    let mut ev_charter: RemoteStreamEvent =
        RemoteStreamEvent::CharterUpdated(TaskCharter::default());
    scrubber.scrub_remote_stream_event(&mut ev_charter);
}
