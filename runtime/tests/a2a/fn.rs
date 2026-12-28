use super::*;

#[test]
fn a2a_server_and_client_end_to_end_discovery_send_stream_get_cancel_and_auth() {
    let ws: PathBuf = make_temp_dir("a2a_e2e");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::Linux,
        PermissionMode::Yolo,
    );
    let card: A2aAgentCard = A2aServerHandle::build_local_agent_card(
        &engine,
        "",
        Some("Loopback Test Agent"),
        Some("Handles A2A loopback tasks"),
    );
    let executor: A2aTaskExecutor = Arc::new(|task_id: &str, _ctx_id: &str, text: &str| {
        Ok(format!("handled[{task_id}]: {text}"))
    });
    let mut server: A2aServerHandle = A2aServerHandle::start_server(
        "127.0.0.1:0",
        card,
        Some("secret-a2a-token".to_string()),
        executor,
    )
    .expect("start local A2A server");
    let base_url: String = server.base_url();
    let discovered: A2aAgentCard =
        A2aServerHandle::discover_agent_card(&base_url, None).expect("discover public agent card");
    assert_eq!(discovered.get_name(), "Loopback Test Agent");
    assert!(discovered.get_capabilities().get_streaming());
    assert!(discovered.get_url().ends_with("/a2a"));
    let unauth_peer: A2aPeerProfile = A2aPeerProfile::create(
        "bad-auth".to_string(),
        "Bad Auth".to_string(),
        discovered.get_url().clone(),
        "wrong-token".to_string(),
    );
    let unauth_err: String = send_a2a_message(&unauth_peer, "hello", None, None)
        .expect_err("wrong bearer token must fail with 401");
    assert!(unauth_err.contains("401"));
    let mut authed_peer: A2aPeerProfile = A2aPeerProfile::create(
        "local".to_string(),
        "Loopback".to_string(),
        base_url.clone(),
        "secret-a2a-token".to_string(),
    );
    let _: &mut A2aPeerProfile = authed_peer.set_card(Some(discovered));
    let sent_task: A2aTask =
        send_a2a_message(&authed_peer, "compute summary", Some("task-sync-1"), None)
            .expect("message/send succeeds");
    assert_eq!(sent_task.get_id(), "task-sync-1");
    assert_eq!(sent_task.get_status().get_state(), A2aTaskState::Completed);
    assert_eq!(
        sent_task.primary_output_text(),
        "handled[task-sync-1]: compute summary"
    );
    let fetched: A2aTask = get_a2a_task(&authed_peer, "task-sync-1").expect("tasks/get succeeds");
    assert_eq!(fetched.get_id(), "task-sync-1");
    assert_eq!(fetched.get_status().get_state(), A2aTaskState::Completed);
    let mut seen_events: Vec<A2aStreamEvent> = Vec::new();
    let streamed_task: A2aTask = A2aServerHandle::stream_message(
        &authed_peer,
        "stream build report",
        Some("task-sse-1"),
        Some("ctx-sse-1"),
        |ev: &A2aStreamEvent| {
            seen_events.push(ev.clone());
        },
    )
    .expect("message/stream SSE succeeds");
    assert_eq!(streamed_task.get_id(), "task-sse-1");
    assert_eq!(streamed_task.get_context_id(), "ctx-sse-1");
    assert_eq!(
        streamed_task.get_status().get_state(),
        A2aTaskState::Completed
    );
    assert_eq!(
        streamed_task.primary_output_text(),
        "handled[task-sse-1]: stream build report"
    );
    assert!(seen_events.len() >= 3);
    assert!(seen_events.iter().any(|ev: &A2aStreamEvent| matches!(
        ev,
        A2aStreamEvent::StatusUpdate {
            is_final: false,
            ..
        }
    )));
    assert!(seen_events.iter().any(|ev: &A2aStreamEvent| matches!(
        ev,
        A2aStreamEvent::ArtifactUpdate {
            last_chunk: true,
            ..
        }
    )));
    assert!(seen_events.iter().any(|ev: &A2aStreamEvent| matches!(
        ev,
        A2aStreamEvent::StatusUpdate { is_final: true, .. }
    )));
    let cancel_done_err: String = cancel_a2a_task(&authed_peer, "task-sync-1")
        .expect_err("completed task cannot be canceled");
    assert!(cancel_done_err.contains("-32002"));
    let working_task: A2aTask = A2aTask::create(
        "task-live-cancel".to_string(),
        "ctx-cancel".to_string(),
        A2aTaskStatus::create(
            A2aTaskState::Working,
            None,
            A2aServerHandle::current_timestamp(),
        ),
        Vec::new(),
        Vec::new(),
    );
    server.task_store().upsert_task(working_task);
    let canceled: A2aTask =
        cancel_a2a_task(&authed_peer, "task-live-cancel").expect("tasks/cancel active task");
    assert_eq!(canceled.get_status().get_state(), A2aTaskState::Canceled);
    let missing_err: String =
        get_a2a_task(&authed_peer, "nonexistent-task").expect_err("unknown task returns -32001");
    assert!(missing_err.contains("-32001"));
    server.stop();
}

#[test]
fn a2a_peer_registry_persistence_and_llm_tools_execution() {
    let dir: PathBuf = make_temp_dir("a2a_tools");
    let reg_path: PathBuf = dir.join("a2a_peers.json");
    let registry: A2aPeerRegistry = A2aPeerRegistry::open(reg_path.clone());
    let executor: A2aTaskExecutor =
        Arc::new(|_tid: &str, _cid: &str, text: &str| Ok(format!("remote-ok:{text}")));
    let card: A2aAgentCard = A2aAgentCard::build(
        "Remote Helper".to_string(),
        "Helper agent".to_string(),
        String::new(),
        vec![A2aAgentSkill::new(
            "code-audit".to_string(),
            "Code Audit".to_string(),
            "Audits code".to_string(),
        )],
    );
    let mut server: A2aServerHandle =
        A2aServerHandle::start_server("127.0.0.1:0", card, None, executor)
            .expect("start open A2A server");
    let disc_args: Value = serde_json::json!({
        "url": server.base_url(),
        "save_name": "helper-peer"
    });
    let disc_raw: String = execute_a2a_tool_call(&registry, TOOL_A2A_DISCOVER_AGENT, &disc_args);
    let disc_json: Value = from_str::<Value>(&disc_raw).expect("parse discover output");
    assert_eq!(
        disc_json.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        disc_json.get("saved").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    let reloaded: A2aPeerRegistry = A2aPeerRegistry::open(reg_path);
    assert_eq!(reloaded.list_peers().len(), 1);
    let list_raw: String =
        execute_a2a_tool_call(&reloaded, TOOL_A2A_LIST_PEERS, &serde_json::json!({}));
    let list_json: Value = from_str::<Value>(&list_raw).expect("parse list output");
    assert_eq!(
        list_json.get("count").and_then(|v: &Value| v.as_u64()),
        Some(1)
    );
    let send_raw: String = execute_a2a_tool_call(
        &reloaded,
        TOOL_A2A_SEND_TASK,
        &serde_json::json!({
            "peer": "helper-peer",
            "message": "ping from llm",
            "stream": true
        }),
    );
    let send_json: Value = from_str::<Value>(&send_raw).expect("parse send output");
    assert_eq!(
        send_json.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        send_json.get("output").and_then(|v: &Value| v.as_str()),
        Some("remote-ok:ping from llm")
    );
    assert!(
        send_json
            .get("events_count")
            .and_then(|v: &Value| v.as_u64())
            .unwrap_or(0)
            >= 3
    );
    let task_id: String = send_json
        .get("task_id")
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let get_raw: String = execute_a2a_tool_call(
        &reloaded,
        TOOL_A2A_GET_TASK,
        &serde_json::json!({
            "peer": "helper-peer",
            "task_id": task_id
        }),
    );
    let get_json: Value = from_str::<Value>(&get_raw).expect("parse get output");
    assert_eq!(
        get_json.get("state").and_then(|v: &Value| v.as_str()),
        Some("completed")
    );
    server.stop();
}

#[test]
fn a2a_server_rejects_invalid_jsonrpc_requests_cleanly() {
    let card: A2aAgentCard = A2aAgentCard::build(
        "Error Test Agent".to_string(),
        "Tests JSON-RPC errors".to_string(),
        String::new(),
        Vec::new(),
    );
    let executor: A2aTaskExecutor =
        Arc::new(|_tid: &str, _cid: &str, text: &str| Ok(text.to_string()));
    let mut server: A2aServerHandle =
        A2aServerHandle::start_server("127.0.0.1:0", card, None, executor).expect("start server");
    let client: HttpClient = HttpClient::builder().build();
    let mut bad_json_req: RequestBuilder = client.post(server.endpoint_url());
    let _: &mut RequestBuilder = bad_json_req.header("Content-Type", "application/json");
    let _: &mut RequestBuilder = bad_json_req.body(b"{not valid json".to_vec());
    let bad_resp: HttpResponse = bad_json_req.send().expect("send malformed json");
    let parsed_bad: A2aJsonRpcResponse =
        from_str::<A2aJsonRpcResponse>(&bad_resp.text()).expect("decode parse error");
    assert_eq!(
        parsed_bad
            .try_get_error()
            .map(|e: &A2aJsonRpcError| e.get_code()),
        Some(A2A_RPC_ERR_PARSE)
    );
    let mut unknown_method_req: RequestBuilder = client.post(server.endpoint_url());
    let _: &mut RequestBuilder = unknown_method_req.header("Content-Type", "application/json");
    let _: &mut RequestBuilder = unknown_method_req
        .body(br#"{"jsonrpc":"2.0","id":"req-9","method":"unknown/op","params":{}}"#.to_vec());
    let unknown_resp: HttpResponse = unknown_method_req.send().expect("send unknown method");
    let parsed_unknown: A2aJsonRpcResponse =
        from_str::<A2aJsonRpcResponse>(&unknown_resp.text()).expect("decode method error");
    assert_eq!(
        parsed_unknown
            .try_get_error()
            .map(|e: &A2aJsonRpcError| e.get_code()),
        Some(A2A_RPC_ERR_METHOD_NOT_FOUND)
    );
    server.stop();
}

#[test]
fn a2a_tools_integrate_with_coordination_filter_call_trace_and_runtime_dispatcher() {
    let ws: PathBuf = make_temp_dir("a2a_llm_dispatch");
    let engine: AgentRuntimeEngine =
        AgentRuntimeEngine::create(ws, None, DevicePlatform::Linux, PermissionMode::Yolo);
    assert_eq!(
        classify_tool_domain(TOOL_A2A_SEND_TASK, &[]),
        ToolDomain::A2a
    );
    let (cat, src, name): (AgentCallCategory, String, String) =
        classify_agent_call(TOOL_A2A_SEND_TASK, "{}", &[]);
    assert_eq!(cat, AgentCallCategory::ToolCall);
    assert_eq!(src, CALL_SOURCE_A2A);
    assert_eq!(name, TOOL_A2A_SEND_TASK);
    let all_schemas: Vec<Value> = build_agent_tool_schemas_with_coordination(&[]);
    let filtered_base: ToolFilterOutcome = filter_tools_for_turn(
        &all_schemas,
        AgentCoordinationRole::Builder,
        "请调用远程agent处理任务",
        &[],
        &[],
    );
    assert!(
        !filtered_base
            .get_active_domains()
            .contains(&ToolDomain::A2a)
    );
    let filtered_expanded: ToolFilterOutcome = filter_tools_for_turn(
        &all_schemas,
        AgentCoordinationRole::Builder,
        "请调用远程agent处理任务",
        &[ToolDomain::A2a],
        &[],
    );
    assert!(
        filtered_expanded
            .get_active_domains()
            .contains(&ToolDomain::A2a)
    );
    let base_len: usize = filtered_base.get_tools().len();
    assert_eq!(
        &filtered_expanded.get_tools()[..base_len],
        filtered_base.get_tools().as_slice()
    );
    let has_send_tool: bool = filtered_expanded.get_tools().iter().any(|s: &Value| {
        s.pointer("/function/name").and_then(|v: &Value| v.as_str()) == Some(TOOL_A2A_SEND_TASK)
    });
    assert!(has_send_tool);
    let card: A2aAgentCard =
        A2aServerHandle::build_local_agent_card(&engine, "", Some("E2E Peer"), None);
    let executor: A2aTaskExecutor = A2aServerHandle::build_default_executor(engine.clone());
    let mut server: A2aServerHandle =
        A2aServerHandle::start_server("127.0.0.1:0", card, None, executor).expect("start server");
    let send_call: LlmToolCall = LlmToolCall::new(
        "call-a2a-1".to_string(),
        TOOL_A2A_SEND_TASK.to_string(),
        serde_json::json!({
            "peer": server.endpoint_url(),
            "message": "check workspace"
        })
        .to_string(),
    );
    let (tool_out, mutated, approval): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &send_call);
    assert!(!mutated);
    assert!(approval.is_none());
    let parsed: Value = from_str::<Value>(&tool_out).expect("parse tool output");
    assert_eq!(
        parsed.get("ok").and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert!(
        parsed
            .get("output")
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .contains("check workspace")
    );
    server.stop();
}

#[test]
fn a2a_server_handles_non_ascii_authorization_header_without_panicking() {
    let card: A2aAgentCard = A2aAgentCard::build(
        "Utf8 Auth Agent".to_string(),
        "Tests UTF-8 auth header handling".to_string(),
        String::new(),
        Vec::new(),
    );
    let executor: A2aTaskExecutor =
        Arc::new(|_tid: &str, _cid: &str, text: &str| Ok(text.to_string()));
    let mut server: A2aServerHandle = A2aServerHandle::start_server(
        "127.0.0.1:0",
        card,
        Some("secret-token".to_string()),
        executor,
    )
    .expect("start authed server");
    let client: HttpClient = HttpClient::builder().build();
    let mut req: RequestBuilder = client.post(server.endpoint_url());
    let _: &mut RequestBuilder = req.header("Content-Type", "application/json");
    let _: &mut RequestBuilder = req.header("Authorization", "认证令牌测试token");
    let _: &mut RequestBuilder = req.body(
        br#"{"jsonrpc":"2.0","id":"req-utf8","method":"tasks/get","params":{"id":"x"}}"#.to_vec(),
    );
    let resp: HttpResponse = req
        .send()
        .expect("utf8 auth header must not drop connection");
    assert_eq!(resp.get_status_code(), 401);
    server.stop();
}
