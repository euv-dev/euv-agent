use super::*;

#[test]
fn remote_pair_claim_chat_stream_cancel_and_pc_file_write_e2e() {
    let pc_ws: PathBuf = make_temp_dir("bridge-pair-pc");
    let pc_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        pc_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let exec_engine: AgentRuntimeEngine = pc_engine.clone();
    let executor: RemoteChatExecutor = Arc::new(
        move |req: &RemoteChatStreamRequest,
              cancel_flag: &AtomicBool,
              on_event: &mut dyn FnMut(LlmStreamEvent)|
              -> Result<LlmAgentTurnResult, String> {
            let prompt: String = req
                .get_messages()
                .last()
                .map(|msg: &LlmChatMessage| msg.get_content().clone())
                .unwrap_or_default();
            if prompt.contains("wait-cancel") {
                on_event(LlmStreamEvent::ReasoningDelta(
                    "waiting for cancel".to_string(),
                ));
                for _ in 0..500 {
                    if cancel_flag.load(Ordering::Acquire) {
                        return Err(ERR_REMOTE_CHAT_CANCELLED.to_string());
                    }
                    sleep(Duration::from_millis(10));
                }
                return Err("cancel test timed out".to_string());
            }
            on_event(LlmStreamEvent::ReasoningDelta(
                "Inspecting PC workspace".to_string(),
            ));
            let call_start: AgentCallRecord = AgentCallRecord::new(
                "call-write-1".to_string(),
                AgentCallCategory::ToolCall,
                "builtin".to_string(),
                "write_file".to_string(),
                "{\"path\":\"remote_created.txt\"}".to_string(),
                AgentCallStatus::Running,
            );
            on_event(LlmStreamEvent::CallStarted(call_start));
            let write_resp: AgentRpcResponse =
                exec_engine.dispatch_rpc(AgentRpcRequest::WriteFile {
                    path: "remote_created.txt".to_string(),
                    content: "written on PC via remote chat stream\n".to_string(),
                    origin_device: "mobile-client".to_string(),
                });
            let wrote_ok: bool = matches!(write_resp, AgentRpcResponse::FileWriteResult(_));
            assert!(wrote_ok);
            let mut call_done: AgentCallRecord = AgentCallRecord::new(
                "call-write-1".to_string(),
                AgentCallCategory::ToolCall,
                "builtin".to_string(),
                "write_file".to_string(),
                "{\"path\":\"remote_created.txt\"}".to_string(),
                AgentCallStatus::Succeeded,
            );
            let _: &mut AgentCallRecord =
                call_done.set_output_text("wrote remote_created.txt".to_string());
            on_event(LlmStreamEvent::CallFinished(call_done.clone()));
            on_event(LlmStreamEvent::Delta("Created ".to_string()));
            on_event(LlmStreamEvent::Delta(
                "remote_created.txt on PC.".to_string(),
            ));
            let mut result: LlmAgentTurnResult = LlmAgentTurnResult::new(
                "Created remote_created.txt on PC.".to_string(),
                "gpt-5.4".to_string(),
                1,
                15,
                64,
                24,
            );
            let _: &mut LlmAgentTurnResult = result.set_workspace_mutated(true);
            let _: &mut LlmAgentTurnResult = result.set_call_records(vec![call_done]);
            Ok(result)
        },
    );
    let mut server: PeerBridgeServer = PeerBridgeServer::start_with_chat_executor(
        "127.0.0.1:0",
        "pair-secret-token".to_string(),
        pc_engine,
        "gpt-5.4".to_string(),
        executor,
    )
    .unwrap();
    let bad_client: PeerBridgeClient =
        PeerBridgeClient::new(server.endpoint_url(), "bad-token".to_string());
    assert!(bad_client.claim_pairing().is_err());
    assert!(bad_client.cancel_remote_chat("t-1").is_err());
    let dummy_cancel: AtomicBool = AtomicBool::new(false);
    let dummy_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
        "t-bad".to_string(),
        vec![LlmChatMessage::new(LlmMessageRole::User, "hi".to_string())],
        PermissionMode::Yolo,
        None,
        TaskCharter::default(),
        10,
        80,
    );
    assert!(
        bad_client
            .stream_remote_chat(&dummy_req, &dummy_cancel, |_evt: LlmStreamEvent| {})
            .is_err()
    );
    let client: PeerBridgeClient =
        PeerBridgeClient::new(server.endpoint_url(), "pair-secret-token".to_string());
    let claimed: RemotePairClaimResponse = client.claim_pairing().unwrap();
    assert_eq!(claimed.get_active_model_label(), "gpt-5.4");
    assert_eq!(claimed.get_protocol_version(), PAIR_PROTOCOL_VERSION_LABEL);
    assert_eq!(
        claimed.get_workspace_root(),
        &pc_ws.to_string_lossy().to_string()
    );
    let stream_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
        "thread-remote-1".to_string(),
        vec![LlmChatMessage::new(
            LlmMessageRole::User,
            "Write remote_created.txt".to_string(),
        )],
        PermissionMode::Yolo,
        None,
        TaskCharter::new("Remote file write".to_string()),
        12,
        85,
    );
    let mut seen_reasoning: Vec<String> = Vec::new();
    let mut seen_deltas: Vec<String> = Vec::new();
    let mut seen_started: usize = 0;
    let mut seen_finished: usize = 0;
    let turn_out: LlmAgentTurnResult = client
        .stream_remote_chat(
            &stream_req,
            &dummy_cancel,
            |evt: LlmStreamEvent| match evt {
                LlmStreamEvent::ReasoningDelta(txt) => seen_reasoning.push(txt),
                LlmStreamEvent::Delta(txt) => seen_deltas.push(txt),
                LlmStreamEvent::CallStarted(_) => seen_started += 1,
                LlmStreamEvent::CallFinished(_) => seen_finished += 1,
                _ => {}
            },
        )
        .unwrap();
    assert_eq!(seen_reasoning, vec!["Inspecting PC workspace".to_string()]);
    assert_eq!(seen_deltas.concat(), "Created remote_created.txt on PC.");
    assert_eq!(seen_started, 1);
    assert_eq!(seen_finished, 1);
    assert!(turn_out.get_workspace_mutated());
    assert_eq!(
        turn_out.get_assistant_markdown(),
        "Created remote_created.txt on PC."
    );
    let disk_text: String = fs::read_to_string(pc_ws.join("remote_created.txt")).unwrap();
    assert!(disk_text.contains("written on PC via remote chat stream"));
    let first_event_seen: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let first_event_clone: Arc<AtomicBool> = first_event_seen.clone();
    let cancel_client: PeerBridgeClient = client.clone();
    let cancel_worker: JoinHandle<Result<LlmAgentTurnResult, String>> = spawn(move || {
        let local_cancel: AtomicBool = AtomicBool::new(false);
        let wait_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
            "thread-cancel-1".to_string(),
            vec![LlmChatMessage::new(
                LlmMessageRole::User,
                "wait-cancel".to_string(),
            )],
            PermissionMode::Yolo,
            None,
            TaskCharter::default(),
            5,
            80,
        );
        cancel_client.stream_remote_chat(&wait_req, &local_cancel, |_evt: LlmStreamEvent| {
            first_event_clone.store(true, Ordering::Release);
        })
    });
    for _ in 0..200 {
        if first_event_seen.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    assert!(first_event_seen.load(Ordering::Acquire));
    client.cancel_remote_chat("thread-cancel-1").unwrap();
    let cancel_outcome: Result<LlmAgentTurnResult, String> = cancel_worker.join().unwrap();
    assert!(cancel_outcome.is_err());
    let rpc_write: AgentRpcResponse = client
        .call(&AgentRpcRequest::WriteFile {
            path: "rpc_compat.txt".to_string(),
            content: "direct rpc ok\n".to_string(),
            origin_device: "mobile-client".to_string(),
        })
        .unwrap();
    assert!(matches!(rpc_write, AgentRpcResponse::FileWriteResult(_)));
    assert_eq!(
        fs::read_to_string(pc_ws.join("rpc_compat.txt")).unwrap(),
        "direct rpc ok\n"
    );
    server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&pc_ws);
}

#[test]
fn bridge_serves_authenticated_config_export_remote_approvals_and_remote_state() {
    let pc_ws: PathBuf = make_temp_dir("bridge-config-isolation");
    let pc_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        pc_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mut server: PeerBridgeServer = PeerBridgeServer::start(
        "127.0.0.1:0",
        "sync-token-42".to_string(),
        pc_engine.clone(),
    )
    .unwrap();
    server.set_active_model_label("claude-sonnet-4".to_string());
    let client: PeerBridgeClient =
        PeerBridgeClient::new(server.endpoint_url(), "sync-token-42".to_string());
    assert!(client.fetch_config_export().is_err());
    server.set_config_exporter(Arc::new(|| Err("temporary export error".to_string())));
    assert!(client.fetch_config_export().is_err());
    let mut expected_env: FullConfigTransferEnvelope = FullConfigTransferEnvelope::default();
    let _: &mut FullConfigTransferEnvelope = expected_env
        .set_source_device("Host Mac Studio".to_string())
        .set_exported_at(1_733_800_000)
        .set_permission_mode(PermissionMode::AutoSafe);
    let env_for_srv: FullConfigTransferEnvelope = expected_env.clone();
    server.set_config_exporter(Arc::new(move || Ok(env_for_srv.clone())));
    let bad_client: PeerBridgeClient =
        PeerBridgeClient::new(server.endpoint_url(), "wrong-token".to_string());
    assert!(bad_client.fetch_config_export().is_err());
    assert!(bad_client.fetch_remote_state().is_err());
    let bad_resolve: RemoteApprovalResolveRequest =
        RemoteApprovalResolveRequest::new("apr-bad".to_string(), true, false);
    assert!(bad_client.resolve_remote_approval(&bad_resolve).is_err());
    let exported: FullConfigTransferEnvelope = client.fetch_config_export().unwrap();
    assert_eq!(exported.get_source_device(), "Host Mac Studio");
    assert_eq!(exported.get_exported_at(), 1_733_800_000);
    assert_eq!(exported.get_permission_mode(), PermissionMode::AutoSafe);
    let state_before: RemoteHostStateSnapshot = client.fetch_remote_state().unwrap();
    assert_eq!(state_before.get_active_model_label(), "claude-sonnet-4");
    assert_eq!(
        state_before.get_permission_mode(),
        PermissionMode::AskAlways
    );
    let bad_json_url: String = format!(
        "{}{}",
        server.endpoint_url(),
        PAIR_APPROVALS_RESOLVE_HTTP_PATH
    );
    let raw_http: HttpClient = HttpClient::builder().timeout(3_000).build();
    let mut raw_req: RequestBuilder = raw_http.post(&bad_json_url);
    let _: &mut RequestBuilder = raw_req
        .header("authorization", "Bearer sync-token-42")
        .body(b"{not-valid-json".to_vec());
    let raw_resp: HttpResponse = raw_req.send().unwrap();
    assert_eq!(raw_resp.get_status_code(), 400);
    let gated_write: AgentRpcResponse = pc_engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: "isolated_remote.txt".to_string(),
        content: "remote approved\n".to_string(),
        origin_device: "controller-mobile".to_string(),
    });
    let approval_id: String = match gated_write {
        AgentRpcResponse::FileWriteResult(outcome) => {
            outcome.pending_approval_id().unwrap().to_string()
        }
        other => panic!("expected FileWriteResult, got {other:?}"),
    };
    assert!(!approval_id.is_empty());
    let resolve_req: RemoteApprovalResolveRequest =
        RemoteApprovalResolveRequest::new(approval_id, true, true);
    let resolved: AgentRpcResponse = client.resolve_remote_approval(&resolve_req).unwrap();
    assert!(matches!(resolved, AgentRpcResponse::FileWriteResult(_)));
    let written: String = fs::read_to_string(pc_ws.join("isolated_remote.txt")).unwrap();
    assert_eq!(written, "remote approved\n");
    let state_after: RemoteHostStateSnapshot = client.fetch_remote_state().unwrap();
    assert_eq!(state_after.get_permission_mode(), PermissionMode::Yolo);
    let closed_url: String = server.endpoint_url();
    server.stop();
    let dead_client: PeerBridgeClient =
        PeerBridgeClient::new(closed_url, "sync-token-42".to_string());
    assert!(dead_client.fetch_config_export().is_err());
    assert!(dead_client.fetch_remote_state().is_err());
    assert!(dead_client.resolve_remote_approval(&bad_resolve).is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&pc_ws);
}
