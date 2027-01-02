use super::*;

fn spawn_mock_llm_server(responses: Vec<&'static str>) -> (String, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let handle: JoinHandle<()> = spawn(move || {
        for body in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: String = drain_http_request(&mut stream);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (addr, handle)
}

#[test]
fn model_config_persists_imports_codex_and_opencode_and_runs_real_agent_tool_loop() {
    let root: PathBuf = make_temp_dir("llm-agent");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "pub fn answer() -> u32 { 42 }\n").unwrap();
    let cfg_path: PathBuf = root.join(".euv-agent/models.json");
    let mut store: ModelConfigStore = ModelConfigStore::default();
    let custom: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "my-custom".to_string(),
        "My Custom Gateway".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "sk-test".to_string(),
        "my-model".to_string(),
    );
    store.upsert_profile(custom, true).unwrap();
    ProviderStepResponse::save_model_config_store(&cfg_path, &store).unwrap();
    let reloaded: ModelConfigStore = load_model_config_store(&cfg_path);
    assert_eq!(reloaded.get_profiles().len(), 1);
    assert_eq!(
        reloaded.active_profile().unwrap().get_model_id(),
        "my-model"
    );
    let fake_home: PathBuf = root.join("home");
    fs::create_dir_all(fake_home.join(".codex")).unwrap();
    fs::write(
        fake_home.join(".codex/config.toml"),
        "model = \"gpt-5-codex\"\n[model_providers.myrelay]\nname = \"My Relay\"\nbase_url = \"https://relay.example.com/v1\"\nenv_key = \"RELAY_KEY\"\nwire_api = \"responses\"\n",
    )
    .unwrap();
    fs::create_dir_all(fake_home.join(".config/opencode")).unwrap();
    fs::write(
        fake_home.join(".config/opencode/opencode.json"),
        "{\"provider\":{\"oc\":{\"name\":\"OC\",\"npm\":\"@ai-sdk/openai-compatible\",\"options\":{\"baseURL\":\"https://oc.example.com/v1\",\"apiKey\":\"{env:OC_KEY}\"},\"models\":{\"oc-coder\":{}}}}}",
    )
    .unwrap();
    let imported: Vec<ModelProviderProfile> =
        ProviderStepResponse::import_external_agent_model_configs(&fake_home);
    assert_eq!(imported.len(), 2);
    let mock_models: &str = "{\"data\":[{\"id\":\"deepseek-chat\"},{\"id\":\"custom-coder\"}]}";
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"call_1\",\"type\":\"function\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"src/lib.rs\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":100,\"completion_tokens\":20}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Found `answer() -> 42` in `src/lib.rs`.\\n```openui\\nroot = Alert(\\\"Verified\\\", \\\"Read src/lib.rs via tool\\\", \\\"success\\\")\\n```\"}}],\"usage\":{\"prompt_tokens\":150,\"completion_tokens\":40}}";
    let (mock_url, srv_handle): (String, JoinHandle<()>) =
        spawn_mock_llm_server(vec![mock_models, mock_step_1, mock_step_2]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-openai".to_string(),
        "Mock OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-mock".to_string(),
        "custom-coder".to_string(),
    );
    let probe: ModelConnectionTestResult = ProviderStepResponse::test_provider_connection(&profile);
    assert!(probe.get_ok());
    assert_eq!(probe.get_discovered_models(), 2);
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let turn: LlmAgentTurnResult = run_agent_turn(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read src/lib.rs".to_string(),
        )],
    )
    .unwrap();
    assert_eq!(turn.get_tool_calls_executed(), 1);
    assert_eq!(turn.get_prompt_tokens(), 250);
    assert_eq!(turn.get_completion_tokens(), 60);
    assert!(turn.get_assistant_markdown().contains("answer() -> 42"));
    assert_eq!(turn.get_trace_spans().len(), 3);
    let parsed_ui: ParsedAiResponse =
        DynamicUiBlock::parse_ai_response_segments(turn.get_assistant_markdown());
    assert_eq!(parsed_ui.get_ui_block_count(), 1);
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn plugin_tool_schemas_custom_persona_and_registry_dispatch_integrate_cleanly() {
    let root: PathBuf = make_temp_dir("llm-plugin-tools");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let default_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, None);
    assert_eq!(default_sys.len(), 2);
    assert_eq!(default_sys[0].get_role(), LlmMessageRole::System);
    assert_eq!(default_sys[1].get_role(), LlmMessageRole::System);
    assert!(
        default_sys[0]
            .get_content()
            .starts_with(BUILTIN_AGENT_EXECUTION_PROMPT)
    );
    assert!(
        default_sys[0]
            .get_content()
            .contains(&root.to_string_lossy().to_string())
    );
    assert!(
        default_sys[1]
            .get_content()
            .contains(PermissionMode::AutoSafe.display_label())
    );
    let blank_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, Some("   \n\t "));
    assert_eq!(blank_sys, default_sys);
    let custom_sys: Vec<LlmChatMessage> = ProviderStepResponse::compose_system_context_messages(
        &engine,
        Some("  Reply as a Rust reviewer.  "),
    );
    assert_eq!(custom_sys.len(), 2);
    assert_eq!(custom_sys[0].get_role(), LlmMessageRole::System);
    assert!(
        custom_sys[0]
            .get_content()
            .starts_with(BUILTIN_AGENT_EXECUTION_PROMPT)
    );
    assert!(
        custom_sys[0]
            .get_content()
            .ends_with("Reply as a Rust reviewer.")
    );
    let plan_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    let plan_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&plan_engine, None);
    assert_eq!(plan_sys.len(), 2);
    assert_eq!(plan_sys[0].get_content(), default_sys[0].get_content());
    assert!(
        plan_sys[1]
            .get_content()
            .contains(BUILTIN_PLAN_READONLY_NOTE)
    );
    let custom_tool: PluginToolSpec = PluginToolSpec::new(
        "sample_wave_greet".to_string(),
        "Emit a greeting from the Hello Wave plugin.".to_string(),
        r#"{"type":"object","properties":{"target":{"type":"string"}},"required":["target"]}"#
            .to_string(),
        0,
    );
    let shadow_tool: PluginToolSpec = PluginToolSpec::new(
        TOOL_READ_FILE.to_string(),
        "Attempted duplicate core tool.".to_string(),
        "{}".to_string(),
        0,
    );
    let base_count: usize = build_agent_tool_schemas().len();
    let combined: Vec<Value> = build_agent_tool_schemas_with_plugins(&[custom_tool, shadow_tool]);
    assert_eq!(combined.len(), base_count + 1);
    assert!(combined.iter().any(|item: &Value| {
        item.pointer(JPTR_FUNCTION_NAME)
            .and_then(|v: &Value| v.as_str())
            == Some("sample_wave_greet")
    }));
    let mut registry: PluginRegistry = PluginRegistry::create(
        root.clone(),
        PermissionMode::AutoSafe,
        root.join(".euv-agent/plugins.json"),
        root.join(".euv-agent/plugins"),
        RuntimeExternalToolExecutor::create_shared(engine.clone()),
    );
    let _: DynamicImportOutcome = registry
        .import_sample_plugin(SamplePluginKind::Command, true)
        .unwrap();
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"call_plug_1\",\"type\":\"function\",\"function\":{\"name\":\"sample_wave_greet\",\"arguments\":\"{\\\"target\\\":\\\"team\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":40,\"completion_tokens\":10}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Plugin tool succeeded.\"}}],\"usage\":{\"prompt_tokens\":60,\"completion_tokens\":12}}";
    let (mock_url, srv_handle): (String, JoinHandle<()>) =
        spawn_mock_llm_server(vec![mock_step_1, mock_step_2]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-plugin-openai".to_string(),
        "Mock Plugin OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-mock".to_string(),
        "custom-coder".to_string(),
    );
    let cancel_flag: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = run_agent_turn_streaming_with_registry(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Greet via plugin".to_string(),
        )],
        &mut registry,
        Some("Custom user persona."),
        &cancel_flag,
        |_: LlmStreamEvent| {},
    )
    .unwrap();
    assert_eq!(turn.get_tool_calls_executed(), 1);
    assert!(
        turn.get_assistant_markdown()
            .contains("Plugin tool succeeded.")
    );
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

fn read_http_request_body(stream: &mut TcpStream) -> String {
    let mut raw: Vec<u8> = Vec::new();
    let mut chunk: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;
    loop {
        let n: usize = match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        raw.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            let end_idx: usize = pos + 4;
            header_end = Some(end_idx);
            let header_str: String = String::from_utf8_lossy(&raw[..end_idx]).to_string();
            for line in header_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end_idx) = header_end
            && raw.len() >= end_idx.saturating_add(content_len)
        {
            break;
        }
    }
    if let Some(end_idx) = header_end {
        String::from_utf8_lossy(&raw[end_idx..]).to_string()
    } else {
        String::from_utf8_lossy(&raw).to_string()
    }
}

fn spawn_recording_mock_llm_server(
    responses: Vec<&'static str>,
) -> (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let recorded: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));
    let recorded_bg: Arc<RwLock<Vec<String>>> = Arc::clone(&recorded);
    let handle: JoinHandle<()> = spawn(move || {
        for body in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let req_body: String = read_http_request_body(&mut stream);
            recorded_bg.blocking_write().push(req_body);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (addr, recorded, handle)
}

#[test]
fn tool_call_requiring_approval_pauses_immediately_with_clean_suspended_convo() {
    let root: PathBuf = make_temp_dir("llm-approval-pause");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"call_cmd_1\",\"type\":\"function\",\"function\":{\"name\":\"run_command\",\"arguments\":\"{\\\"command\\\":\\\"echo hello_approval\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":30,\"completion_tokens\":10}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Output verified: hello_approval\"}}],\"usage\":{\"prompt_tokens\":60,\"completion_tokens\":15}}";
    let (mock_url, recorded, srv_handle): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_recording_mock_llm_server(vec![mock_step_1, mock_step_2]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-approval".to_string(),
        "Mock Approval".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-mock".to_string(),
        "step-5".to_string(),
    );
    let cancel_flag: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_plugins(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Run echo hello_approval".to_string(),
        )],
        (&[], Some("Be concise.")),
        &cancel_flag,
        |_: LlmStreamEvent| {},
        |_: &PluginToolCallRequest| None,
    )
    .unwrap();
    assert_eq!(recorded.blocking_read().len(), 1);
    let first_req: Value = from_str(&recorded.blocking_read()[0]).unwrap();
    let first_tools: &[Value] = first_req
        .get(JKEY_TOOLS)
        .and_then(|v: &Value| v.as_array())
        .unwrap();
    assert!(first_tools.iter().any(|tool: &Value| {
        tool.pointer(JPTR_FUNCTION_NAME)
            .and_then(|v: &Value| v.as_str())
            == Some(TOOL_RUN_COMMAND)
    }));
    let first_system_msgs: Vec<&Value> = first_req
        .get(JKEY_MESSAGES)
        .and_then(|v: &Value| v.as_array())
        .unwrap()
        .iter()
        .filter(|m: &&Value| m.get(JKEY_ROLE).and_then(|v: &Value| v.as_str()) == Some(JVAL_SYSTEM))
        .collect();
    assert!((1..=2).contains(&first_system_msgs.len()));
    let first_system_content: &str = first_system_msgs[0]
        .get(JKEY_CONTENT)
        .and_then(|v: &Value| v.as_str())
        .unwrap();
    let combined_system_content: String = first_system_msgs
        .iter()
        .filter_map(|m: &&Value| m.get(JKEY_CONTENT).and_then(|v: &Value| v.as_str()))
        .collect::<Vec<&str>>()
        .join("\n\n");
    assert!(first_system_content.starts_with(BUILTIN_AGENT_EXECUTION_PROMPT));
    assert!(combined_system_content.contains("Be concise."));
    assert!(combined_system_content.contains(PermissionMode::AskAlways.display_label()));
    assert_eq!(turn.get_tool_calls_executed(), 0);
    assert_eq!(turn.get_pending_approvals().len(), 1);
    let apr: &LlmPendingApproval = &turn.get_pending_approvals()[0];
    assert_eq!(apr.get_tool_call_id(), "call_cmd_1");
    assert_eq!(apr.get_tool_name(), TOOL_RUN_COMMAND);
    assert_eq!(apr.get_command_or_path(), "echo hello_approval");
    assert!(!apr.get_approval_id().is_empty());
    let suspended: &[LlmChatMessage] = turn.get_suspended_convo();
    assert_eq!(suspended.len(), 2);
    assert_eq!(suspended[0].get_role(), LlmMessageRole::User);
    assert_eq!(suspended[1].get_role(), LlmMessageRole::Assistant);
    assert_eq!(suspended[1].get_tool_calls().len(), 1);
    assert_eq!(suspended[1].get_tool_calls()[0].get_call_id(), "call_cmd_1");
    assert!(
        suspended
            .iter()
            .all(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::System)
    );
    assert!(
        suspended
            .iter()
            .all(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::Tool)
    );
    let approval_spans: &[DynamicTraceSpan] = turn.get_trace_spans();
    assert_eq!(approval_spans.len(), 2);
    assert_eq!(approval_spans[0].get_name(), "llm.step.1 (step-5)");
    assert_eq!(approval_spans[0].get_tone(), DynamicTone::Primary);
    assert_eq!(
        approval_spans[1].get_name(),
        "tool.run_command (awaiting approval)"
    );
    assert_eq!(approval_spans[1].get_tone(), DynamicTone::Warning);
    let approval_records: &[AgentCallRecord] = turn.get_call_records();
    assert_eq!(approval_records.len(), 1);
    assert_eq!(approval_records[0].get_name(), TOOL_RUN_COMMAND);
    assert_eq!(
        approval_records[0].get_status(),
        AgentCallStatus::AwaitingApproval
    );
    let rpc_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
        approval_id: apr.get_approval_id().clone(),
        approve: true,
        switch_to_yolo: false,
    });
    let outcome: CommandExecutionOutcome = match rpc_resp {
        AgentRpcResponse::CommandResult(res) => res,
        other => panic!("expected CommandResult after ResolveApproval, got {other:?}"),
    };
    assert_eq!(outcome.get_exit_code(), 0);
    assert_eq!(outcome.get_stdout().trim(), "hello_approval");
    let tool_json: String = ProviderStepResponse::format_command_outcome_tool_json(&outcome);
    let mut resumed_convo: Vec<LlmChatMessage> = suspended.to_vec();
    let mut tool_msg: LlmChatMessage = LlmChatMessage::new(LlmMessageRole::Tool, tool_json);
    tool_msg.set_tool_call_id(apr.get_tool_call_id().clone());
    tool_msg.set_tool_name(apr.get_tool_name().clone());
    resumed_convo.push(tool_msg);
    let resumed_turn: LlmAgentTurnResult =
        ProviderStepResponse::run_agent_turn_streaming_with_plugins(
            &engine,
            &profile,
            &resumed_convo,
            (&[], Some("Be concise.")),
            &cancel_flag,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        )
        .unwrap();
    assert!(
        resumed_turn
            .get_assistant_markdown()
            .contains("hello_approval")
    );
    assert!(resumed_turn.get_pending_approvals().is_empty());
    let reqs: Vec<String> = recorded.blocking_read().clone();
    assert_eq!(reqs.len(), 2);
    let req1: Value = from_str::<Value>(&reqs[0]).unwrap();
    let req2: Value = from_str::<Value>(&reqs[1]).unwrap();
    assert_eq!(
        to_string(req2.get(JKEY_TOOLS).unwrap()).unwrap(),
        to_string(req1.get(JKEY_TOOLS).unwrap()).unwrap()
    );
    let msgs2: &[Value] = req2.get("messages").unwrap().as_array().unwrap();
    let system_msgs2: Vec<&Value> = msgs2
        .iter()
        .filter(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) == Some("system"))
        .collect();
    assert!((1..=2).contains(&system_msgs2.len()));
    assert_eq!(system_msgs2[0], &msgs2[0]);
    let merged_system_content: String = system_msgs2
        .iter()
        .filter_map(|m: &&Value| m.get(JKEY_CONTENT).and_then(|v: &Value| v.as_str()))
        .collect::<Vec<&str>>()
        .join("\n\n");
    assert!(merged_system_content.starts_with(BUILTIN_AGENT_EXECUTION_PROMPT));
    assert!(merged_system_content.contains("Be concise."));
    assert!(merged_system_content.contains(PermissionMode::AskAlways.display_label()));
    let tool_entry: &Value = msgs2
        .iter()
        .find(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) == Some("tool"))
        .unwrap();
    assert_eq!(
        tool_entry
            .get("tool_call_id")
            .and_then(|v: &Value| v.as_str()),
        Some("call_cmd_1")
    );
    let tool_content: Value =
        from_str::<Value>(tool_entry.get("content").unwrap().as_str().unwrap()).unwrap();
    assert_eq!(
        tool_content.get("verdict").and_then(|v: &Value| v.as_str()),
        Some("allow")
    );
    assert_eq!(
        tool_content
            .get("exit_code")
            .and_then(|v: &Value| v.as_i64()),
        Some(0)
    );
    assert_eq!(
        tool_content
            .get("stdout")
            .and_then(|v: &Value| v.as_str())
            .map(|s: &str| s.trim()),
        Some("hello_approval")
    );
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn resumed_tool_conversation_serializes_cleanly_across_all_four_wire_apis() {
    let cmd_outcome: CommandExecutionOutcome = CommandExecutionOutcome::new(
        "date '+%Y-%m-%d %H:%M:%S %Z'".to_string(),
        "/workspace".to_string(),
        0,
        "2026-12-07 12:53:30 CST\n".to_string(),
        String::new(),
        5,
        PermissionVerdict::Allow,
    );
    let cmd_json: String = ProviderStepResponse::format_command_outcome_tool_json(&cmd_outcome);
    let mut assistant_msg: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
    assistant_msg.set_tool_calls(vec![
        LlmToolCall::new(
            "call_1".to_string(),
            TOOL_RUN_COMMAND.to_string(),
            r#"{"command":"date '+%Y-%m-%d %H:%M:%S %Z'"}"#.to_string(),
        ),
        LlmToolCall::new(
            "call_2".to_string(),
            TOOL_READ_FILE.to_string(),
            r#"{"path":"src/lib.rs"}"#.to_string(),
        ),
    ]);
    let mut tool_msg_1: LlmChatMessage = LlmChatMessage::new(LlmMessageRole::Tool, cmd_json);
    tool_msg_1.set_tool_call_id("call_1".to_string());
    tool_msg_1.set_tool_name(TOOL_RUN_COMMAND.to_string());
    let mut tool_msg_2: LlmChatMessage = LlmChatMessage::new(
        LlmMessageRole::Tool,
        r#"{"content":"pub fn ok() {}"}"#.to_string(),
    );
    tool_msg_2.set_tool_call_id("call_2".to_string());
    tool_msg_2.set_tool_name(TOOL_READ_FILE.to_string());
    let convo: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "Be precise.".to_string()),
        LlmChatMessage::new(
            LlmMessageRole::User,
            "Check date and read src/lib.rs".to_string(),
        ),
        assistant_msg,
        tool_msg_1,
        tool_msg_2,
    ];
    let tools: Vec<Value> = build_agent_tool_schemas();
    let openai_chat: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai".to_string(),
        "OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "sk-1".to_string(),
        "step-5".to_string(),
    );
    let (chat_url, chat_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&openai_chat, &convo, &tools, false);
    assert!(chat_url.ends_with("/chat/completions"));
    let chat_msgs: &[Value] = chat_body.get("messages").unwrap().as_array().unwrap();
    assert_eq!(chat_msgs.len(), 5);
    assert_eq!(
        chat_msgs[2]
            .get("tool_calls")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        chat_msgs[3]
            .get("tool_call_id")
            .and_then(|v: &Value| v.as_str()),
        Some("call_1")
    );
    assert!(
        chat_msgs[3]
            .get("content")
            .and_then(|v: &Value| v.as_str())
            .unwrap()
            .contains("2026-12-07 12:53:30 CST")
    );
    let openai_resp: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-resp".to_string(),
        "OpenAI Responses".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.example.com/v1".to_string(),
        "sk-2".to_string(),
        "gpt-5".to_string(),
    );
    let (resp_url, resp_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&openai_resp, &convo, &tools, false);
    assert!(resp_url.ends_with("/responses"));
    assert_eq!(
        resp_body
            .get("instructions")
            .and_then(|v: &Value| v.as_str()),
        Some("Be precise.")
    );
    let resp_input: &[Value] = resp_body.get("input").unwrap().as_array().unwrap();
    assert_eq!(resp_input.len(), 5);
    assert_eq!(
        resp_input[1].get("type").and_then(|v: &Value| v.as_str()),
        Some("function_call")
    );
    assert_eq!(
        resp_input[3].get("type").and_then(|v: &Value| v.as_str()),
        Some("function_call_output")
    );
    assert_eq!(
        resp_input[3]
            .get("call_id")
            .and_then(|v: &Value| v.as_str()),
        Some("call_1")
    );
    assert!(
        resp_input[3]
            .get("output")
            .and_then(|v: &Value| v.as_str())
            .unwrap()
            .contains("2026-12-07 12:53:30 CST")
    );
    let anthropic: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "anth".to_string(),
        "Anthropic".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant".to_string(),
        "claude-sonnet-4".to_string(),
    );
    let (anth_url, anth_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&anthropic, &convo, &tools, false);
    assert!(anth_url.ends_with("/v1/messages"));
    let anth_sys_blocks: &[Value] = anth_body
        .get("system")
        .and_then(|v: &Value| v.as_array())
        .expect("anthropic system array");
    assert_eq!(anth_sys_blocks.len(), 1);
    assert_eq!(
        anth_sys_blocks[0]
            .get("text")
            .and_then(|v: &Value| v.as_str()),
        Some("Be precise.")
    );
    assert_eq!(
        anth_sys_blocks[0]
            .pointer("/cache_control/type")
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );
    let anth_msgs: &[Value] = anth_body.get("messages").unwrap().as_array().unwrap();
    assert_eq!(anth_msgs.len(), 3);
    assert_eq!(
        anth_msgs[1]
            .get("content")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let anth_tool_results: &[Value] = anth_msgs[2].get("content").unwrap().as_array().unwrap();
    assert_eq!(anth_tool_results.len(), 2);
    assert_eq!(
        anth_tool_results[0]
            .get("tool_use_id")
            .and_then(|v: &Value| v.as_str()),
        Some("call_1")
    );
    assert!(
        anth_tool_results[0]
            .get("content")
            .and_then(|v: &Value| v.as_str())
            .unwrap()
            .contains("2026-12-07 12:53:30 CST")
    );
    let gemini: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "gem".to_string(),
        "Gemini".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        "https://generativelanguage.googleapis.com/v1beta".to_string(),
        "AIza-test".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let (gem_url, gem_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&gemini, &convo, &tools, false);
    assert!(gem_url.contains(":generateContent"));
    let gem_contents: &[Value] = gem_body.get("contents").unwrap().as_array().unwrap();
    assert_eq!(gem_contents.len(), 3);
    let gem_fn_resps: &[Value] = gem_contents[2].get("parts").unwrap().as_array().unwrap();
    assert_eq!(gem_fn_resps.len(), 2);
    assert_eq!(
        gem_fn_resps[0]
            .pointer("/functionResponse/name")
            .and_then(|v: &Value| v.as_str()),
        Some(TOOL_RUN_COMMAND)
    );
    assert_eq!(
        gem_fn_resps[0]
            .pointer("/functionResponse/response/stdout")
            .and_then(|v: &Value| v.as_str()),
        Some("2026-12-07 12:53:30 CST\n")
    );
}

struct FailingSseReader {
    prefix: Vec<u8>,
    offset: usize,
    error_kind: io::ErrorKind,
}

impl Read for FailingSseReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.offset < self.prefix.len() {
            let rem: &[u8] = &self.prefix[self.offset..];
            let take: usize = rem.len().min(buf.len());
            buf[..take].copy_from_slice(&rem[..take]);
            self.offset += take;
            return Ok(take);
        }
        Err(io::Error::new(self.error_kind, "simulated mid-stream drop"))
    }
}

#[test]
fn trace_span_normalization_never_panics_at_high_offset_or_nan() {
    let spans: Vec<DynamicTraceSpan> = build_normalized_trace_spans(
        vec![
            ("llm.step.1".to_string(), 10_000.0, DynamicTone::Primary),
            ("tool.read_file".to_string(), 1.0, DynamicTone::Success),
            ("llm.step.2".to_string(), 0.5, DynamicTone::Primary),
        ],
        10_001.5,
    );
    assert_eq!(spans.len(), 3);
    for span in spans.iter() {
        assert!(span.get_offset_frac() >= 0.0 && span.get_offset_frac() <= 0.98);
        assert!(span.get_width_frac() > 0.0);
        assert!(span.get_offset_frac() + span.get_width_frac() <= 1.0001);
    }
    let extreme: Vec<DynamicTraceSpan> = build_normalized_trace_spans(
        vec![
            ("nan.span".to_string(), f32::NAN, DynamicTone::Warning),
            (
                "inf.span".to_string(),
                f32::INFINITY,
                DynamicTone::Destructive,
            ),
            ("neg.span".to_string(), -50.0, DynamicTone::Neutral),
        ],
        0.0,
    );
    assert_eq!(extreme.len(), 3);
    for span in extreme.iter() {
        assert!(span.get_offset_frac().is_finite());
        assert!(span.get_width_frac().is_finite());
    }
}

#[test]
fn sse_stream_handles_multibyte_chinese_utf8_and_invalid_bytes_without_panic() {
    let mut raw: Vec<u8> = Vec::new();
    raw.extend_from_slice(b": raw-comment \xFF\xFE\x80\n");
    raw.extend_from_slice(
        "data: {\"choices\":[{\"delta\":{\"content\":\"你好\"}}]}\n\n".as_bytes(),
    );
    raw.extend_from_slice(
        b"data: {\"choices\":[{\"delta\":{\"content\":\"\xE4\xB8\x96\xE7\x95\x8C\xFF\"}}]}\n\n",
    );
    raw.extend_from_slice(b"data: [DONE]\n\n");
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut deltas: Vec<String> = Vec::new();
    let (text, calls, _p, _c): (String, Vec<LlmToolCall>, u32, u32) = read_provider_sse_stream(
        ProviderWireApi::OpenAiChat,
        io::Cursor::new(raw.as_slice()),
        &cancel,
        &mut |chunk: &str| deltas.push(chunk.to_string()),
    )
    .unwrap();
    assert!(calls.is_empty());
    assert!(text.contains("你好"));
    assert!(text.contains("世界"));
    assert_eq!(deltas.len(), 2);
}

#[test]
fn sse_stream_handles_sparse_out_of_order_tool_call_indices_and_malformed_json() {
    let payload: &str = concat!(
        "data: {not-valid-json\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":3,\"id\":\"call_3\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_0\",\"function\":{\"name\":\"list_directory\",\"arguments\":\"{}\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":3,\"function\":{\"arguments\":\"\\\"src/lib.rs\\\"}\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":-1,\"id\":\"call_neg\",\"function\":{\"name\":\"search_files\",\"arguments\":\"{\\\"query\\\":\\\"fn\\\"}\"}}]}}]}\n\n",
        "data: [DONE]\n\n"
    );
    let cancel: AtomicBool = AtomicBool::new(false);
    let (_text, calls, _p, _c): (String, Vec<LlmToolCall>, u32, u32) = read_provider_sse_stream(
        ProviderWireApi::OpenAiChat,
        io::Cursor::new(payload.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .unwrap();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].get_call_id(), "call_0");
    assert_eq!(calls[0].get_name(), "list_directory");
    assert_eq!(calls[1].get_call_id(), "call_3");
    assert_eq!(calls[1].get_name(), "read_file");
    assert_eq!(calls[1].get_arguments_json(), "{\"path\":\"src/lib.rs\"}");
    assert_eq!(calls[2].get_call_id(), "call_neg");
    assert_eq!(calls[2].get_name(), "search_files");
}

#[test]
fn sse_stream_handles_truncated_eof_io_drop_and_cancel_flag() {
    let truncated: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"partial ok\"}}]}\n";
    let cancel_false: AtomicBool = AtomicBool::new(false);
    let (ok_text, _calls, _p, _c): (String, Vec<LlmToolCall>, u32, u32) = read_provider_sse_stream(
        ProviderWireApi::OpenAiChat,
        io::Cursor::new(truncated.as_bytes()),
        &cancel_false,
        &mut |_: &str| {},
    )
    .unwrap();
    assert_eq!(ok_text, "partial ok");
    let failing: FailingSseReader = FailingSseReader {
        prefix: b"data: {\"choices\":[{\"delta\":{\"content\":\"before drop\"}}]}\n".to_vec(),
        offset: 0,
        error_kind: io::ErrorKind::UnexpectedEof,
    };
    let mut streamed_before_drop: String = String::new();
    let err_msg: String = read_provider_sse_stream(
        ProviderWireApi::OpenAiChat,
        BufReader::new(failing),
        &cancel_false,
        &mut |chunk: &str| streamed_before_drop.push_str(chunk),
    )
    .unwrap_err();
    assert_eq!(streamed_before_drop, "before drop");
    assert!(err_msg.contains("SSE stream interrupted"));
    let multi_line: &str = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"first\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"second\"}}]}\n\n"
    );
    let cancel_mid: AtomicBool = AtomicBool::new(false);
    let mut seen: Vec<String> = Vec::new();
    let (cancelled_text, _c2, _p2, _o2): (String, Vec<LlmToolCall>, u32, u32) =
        read_provider_sse_stream(
            ProviderWireApi::OpenAiChat,
            io::Cursor::new(multi_line.as_bytes()),
            &cancel_mid,
            &mut |chunk: &str| {
                seen.push(chunk.to_string());
                cancel_mid.store(true, Ordering::Release);
            },
        )
        .unwrap();
    assert_eq!(cancelled_text, "first");
    assert_eq!(seen.len(), 1);
}

#[test]
fn http_request_sse_end_to_end_streams_chinese_deltas_and_tool_calls() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let sse_body: &str = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"正在检查\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"完成！\"}}],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":8}}\n\n",
        "data: [DONE]\n\n"
    );
    let handle: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _: String = read_http_request_body(&mut stream);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse_body}",
                sse_body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let root: PathBuf = make_temp_dir("llm-http-request-sse");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-sse".to_string(),
        "Mock SSE".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{addr}/v1"),
        "sk-sse".to_string(),
        "step-5".to_string(),
    );
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut delta_chunks: Vec<String> = Vec::new();
    let turn: LlmAgentTurnResult = run_agent_turn_streaming(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Test SSE".to_string(),
        )],
        &cancel,
        |ev: LlmStreamEvent| {
            if let LlmStreamEvent::Delta(chunk) = ev {
                delta_chunks.push(chunk);
            }
        },
    )
    .unwrap();
    assert_eq!(turn.get_assistant_markdown(), "正在检查完成！");
    assert_eq!(turn.get_prompt_tokens(), 12);
    assert_eq!(turn.get_completion_tokens(), 8);
    assert_eq!(delta_chunks.len(), 2);
    handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn non_yolo_tool_calls_bubble_pending_approvals_for_command_write_edit_clone_and_plugin_cli() {
    let root: PathBuf = make_temp_dir("llm-non-yolo-bubbles");
    fs::write(root.join("note.txt"), "hello world\n").unwrap();
    let ask_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let cmd_call: LlmToolCall = LlmToolCall::new(
        "c-cmd".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        r#"{"command":"touch a.txt"}"#.to_string(),
    );
    let (_cmd_out, cmd_mut, cmd_apr): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&ask_engine, &cmd_call);
    assert!(!cmd_mut);
    let cmd_pending: LlmPendingApproval = cmd_apr.unwrap();
    assert!(!cmd_pending.get_approval_id().is_empty());
    assert_eq!(cmd_pending.get_tool_call_id(), "c-cmd");
    assert_eq!(cmd_pending.get_tool_name(), TOOL_RUN_COMMAND);
    let write_call: LlmToolCall = LlmToolCall::new(
        "c-write".to_string(),
        TOOL_WRITE_FILE.to_string(),
        r#"{"path":"new.txt","content":"data"}"#.to_string(),
    );
    let (_w_out, w_mut, w_apr): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&ask_engine, &write_call);
    assert!(!w_mut);
    assert!(!w_apr.unwrap().get_approval_id().is_empty());
    let edit_call: LlmToolCall = LlmToolCall::new(
        "c-edit".to_string(),
        TOOL_EDIT_FILE.to_string(),
        r#"{"path":"note.txt","old_text":"world","new_text":"rust"}"#.to_string(),
    );
    let (_e_out, e_mut, e_apr): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&ask_engine, &edit_call);
    assert!(!e_mut);
    let edit_pending: LlmPendingApproval = e_apr.unwrap();
    assert!(!edit_pending.get_approval_id().is_empty());
    assert_eq!(edit_pending.get_tool_name(), TOOL_EDIT_FILE);
    let clone_call: LlmToolCall = LlmToolCall::new(
        "c-clone".to_string(),
        TOOL_GIT_CLONE.to_string(),
        format!(
            r#"{{"url":"{}"}}"#,
            concat!("https:", "/", "/example.com/repo.git")
        ),
    );
    let (_cl_out, cl_mut, cl_apr): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&ask_engine, &clone_call);
    assert!(!cl_mut);
    assert!(!cl_apr.unwrap().get_approval_id().is_empty());
    let cli_executor: RuntimeExternalToolExecutor =
        RuntimeExternalToolExecutor::new(ask_engine.clone());
    let mutating_cli: DynamicToolTransport = DynamicToolTransport::Cli {
        program: "touch".to_string(),
        args_template: vec!["plugin_gated.txt".to_string()],
        cwd_relative: String::new(),
        timeout_ms: 5000,
        read_only: false,
    };
    let plugin_call: LlmToolCall = LlmToolCall::new(
        "c-plug".to_string(),
        "community_touch".to_string(),
        "{}".to_string(),
    );
    let (_p_out, p_mut, p_apr): (String, bool, Option<LlmPendingApproval>) =
        execute_agent_tool_call_with_plugin(
            &ask_engine,
            &plugin_call,
            &mut |req: &PluginToolCallRequest| {
                cli_executor
                    .execute_transport(
                        "community.cli",
                        req.get_tool_name(),
                        &mutating_cli,
                        req.get_arguments_json(),
                        &root,
                        PermissionMode::AskAlways,
                    )
                    .ok()
            },
        );
    assert!(!p_mut);
    let plug_pending: LlmPendingApproval = p_apr.unwrap();
    assert!(!plug_pending.get_approval_id().is_empty());
    assert_eq!(plug_pending.get_tool_call_id(), "c-plug");
    assert_eq!(plug_pending.get_tool_name(), "community_touch");
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn client_control_tool_schemas_and_end_to_end_turn_dispatch_theme_schedule_and_takeover() {
    let schemas: Vec<Value> = build_agent_tool_schemas();
    let names: Vec<String> = schemas
        .iter()
        .filter_map(|item: &Value| {
            item.pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .map(str::to_string)
        })
        .collect();
    assert!(names.contains(&TOOL_EDIT_FILE.to_string()));
    assert!(names.contains(&TOOL_CLIENT_SET_THEME.to_string()));
    assert!(names.contains(&TOOL_CLIENT_SCHEDULE_CREATE.to_string()));
    assert!(names.contains(&TOOL_CLIENT_TAKEOVER_THREAD.to_string()));
    assert!(names.contains(&TOOL_CLIENT_VOICE_CONFIG.to_string()));
    let sched_desc: &str = schemas
        .iter()
        .find(|item: &&Value| {
            item.pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                == Some(TOOL_CLIENT_SCHEDULE_CREATE)
        })
        .and_then(|item: &Value| {
            item.pointer("/function/description")
                .and_then(|v: &Value| v.as_str())
        })
        .unwrap();
    assert!(sched_desc.contains("crontab"));
    assert!(sched_desc.contains("launchctl"));
    let run_cmd_desc: &str = schemas
        .iter()
        .find(|item: &&Value| {
            item.pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                == Some(TOOL_RUN_COMMAND)
        })
        .and_then(|item: &Value| {
            item.pointer("/function/description")
                .and_then(|v: &Value| v.as_str())
        })
        .unwrap();
    assert!(run_cmd_desc.contains(TOOL_CLIENT_SCHEDULE_CREATE));
    let root: PathBuf = make_temp_dir("llm-client-control-turn");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"cc_1\",\"type\":\"function\",\"function\":{\"name\":\"client_set_theme\",\"arguments\":\"{\\\"scheme\\\":\\\"catppuccin\\\",\\\"mode\\\":\\\"dark\\\"}\"}},{\"id\":\"cc_2\",\"type\":\"function\",\"function\":{\"name\":\"client_schedule_create\",\"arguments\":\"{\\\"name\\\":\\\"Nightly Check\\\",\\\"prompt\\\":\\\"Run status check\\\",\\\"interval_secs\\\":3600}\"}},{\"id\":\"cc_3\",\"type\":\"function\",\"function\":{\"name\":\"client_takeover_thread\",\"arguments\":\"{\\\"thread_id\\\":\\\"thread-7\\\",\\\"handoff_message\\\":\\\"Continuing here\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":80,\"completion_tokens\":30}}";
    let step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Theme switched, internal schedule armed, and thread-7 taken over.\"}}],\"usage\":{\"prompt_tokens\":120,\"completion_tokens\":20}}";
    let (mock_url, srv_handle): (String, JoinHandle<()>) =
        spawn_mock_llm_server(vec![step_1, step_2]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-cc".to_string(),
        "Mock Client Control".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-cc".to_string(),
        "mock-coder".to_string(),
    );
    let recorded_actions: Arc<RwLock<Vec<ClientControlAction>>> = Arc::new(RwLock::new(Vec::new()));
    let recorded_bg: Arc<RwLock<Vec<ClientControlAction>>> = Arc::clone(&recorded_actions);
    let handler: ClientControlHandler = Arc::new(
        move |action: ClientControlAction| -> Result<Value, String> {
            let tool: &'static str = action.tool_name();
            recorded_bg.blocking_write().push(action);
            Ok(Value::String(format!("applied:{tool}")))
        },
    );
    let cancel_flag: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = run_agent_turn_streaming_with_client_control(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Switch theme, add schedule, take over thread-7".to_string(),
        )],
        (&[], None, Some(&handler)),
        &cancel_flag,
        |_: LlmStreamEvent| {},
        |_: &PluginToolCallRequest| None,
    )
    .unwrap();
    assert_eq!(turn.get_tool_calls_executed(), 3);
    assert!(
        turn.get_assistant_markdown()
            .contains("thread-7 taken over")
    );
    let actions: Vec<ClientControlAction> = recorded_actions.blocking_read().clone();
    assert_eq!(actions.len(), 3);
    assert_eq!(
        actions[0],
        ClientControlAction::SetTheme {
            scheme: Some("catppuccin".to_string()),
            mode: Some("dark".to_string()),
        }
    );
    assert_eq!(
        actions[1],
        ClientControlAction::ScheduleCreate {
            name: "Nightly Check".to_string(),
            prompt: "Run status check".to_string(),
            interval_secs: 3600,
            enabled: true,
        }
    );
    assert_eq!(
        actions[2],
        ClientControlAction::TakeoverThread {
            thread_id: "thread-7".to_string(),
            handoff_message: Some("Continuing here".to_string()),
            switch_view: true,
        }
    );
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn tool_call_reliability_upgrades_repair_json_edit_file_budget_loop_guard_inline_and_retry() {
    let (repaired_fenced, _): (Value, String) = ProviderStepResponse::repair_tool_call_arguments(
        TOOL_READ_FILE,
        "```json\n{\"file_path\": \"src/lib.rs\",}\n```",
    );
    assert_eq!(
        repaired_fenced
            .get(JKEY_PATH)
            .and_then(|v: &Value| v.as_str()),
        Some("src/lib.rs")
    );
    let (repaired_double, _): (Value, String) = ProviderStepResponse::repair_tool_call_arguments(
        TOOL_RUN_COMMAND,
        r#""{\"cmd\":\"cargo test\"}""#,
    );
    assert_eq!(
        repaired_double
            .get(JKEY_COMMAND)
            .and_then(|v: &Value| v.as_str()),
        Some("cargo test")
    );
    let (repaired_unclosed, _): (Value, String) = ProviderStepResponse::repair_tool_call_arguments(
        TOOL_EDIT_FILE,
        "{\"filepath\":\"a.rs\",\"old_str\":\"line1\nline2\",\"new_str\":\"line3\"",
    );
    assert_eq!(
        repaired_unclosed
            .get(JKEY_PATH)
            .and_then(|v: &Value| v.as_str()),
        Some("a.rs")
    );
    assert_eq!(
        repaired_unclosed
            .get(JKEY_OLD_TEXT)
            .and_then(|v: &Value| v.as_str()),
        Some("line1\nline2")
    );
    assert_eq!(
        repaired_unclosed
            .get(JKEY_NEW_TEXT)
            .and_then(|v: &Value| v.as_str()),
        Some("line3")
    );
    let (repaired_voice, _): (Value, String) = ProviderStepResponse::repair_tool_call_arguments(
        TOOL_CLIENT_VOICE_SPEAK,
        r#"{"text":"你好"}"#,
    );
    assert_eq!(
        repaired_voice
            .get(JKEY_TEXT)
            .and_then(|v: &Value| v.as_str()),
        Some("你好")
    );
    let root: PathBuf = make_temp_dir("llm-edit-file-upgrade");
    fs::write(
        root.join("app.rs"),
        "fn alpha() -> u32 { 1 }\nfn beta() -> u32 { 1 }\n",
    )
    .unwrap();
    let yolo_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let missing_call: LlmToolCall = LlmToolCall::new(
        "ed-miss".to_string(),
        TOOL_EDIT_FILE.to_string(),
        r#"{"path":"app.rs","old_text":"fn alpha() -> u32 { 999 }","new_text":"fn alpha() -> u32 { 2 }"}"#.to_string(),
    );
    let (miss_out, miss_mut, miss_apr): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&yolo_engine, &missing_call);
    assert!(!miss_mut);
    assert!(miss_apr.is_none());
    assert!(miss_out.contains("Nearby lines"));
    assert!(miss_out.contains("read_file"));
    let ambig_call: LlmToolCall = LlmToolCall::new(
        "ed-ambig".to_string(),
        TOOL_EDIT_FILE.to_string(),
        r#"{"path":"app.rs","old_text":"-> u32 { 1 }","new_text":"-> u32 { 2 }"}"#.to_string(),
    );
    let (ambig_out, ambig_mut, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&yolo_engine, &ambig_call);
    assert!(!ambig_mut);
    assert!(ambig_out.contains("matched 2 locations"));
    assert!(ambig_out.contains("replace_all"));
    let exact_call: LlmToolCall = LlmToolCall::new(
        "ed-ok".to_string(),
        TOOL_EDIT_FILE.to_string(),
        r#"{"path":"app.rs","old_text":"fn alpha() -> u32 { 1 }","new_text":"fn alpha() -> u32 { 42 }"}"#.to_string(),
    );
    let (ok_out, ok_mut, ok_apr): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&yolo_engine, &exact_call);
    assert!(ok_mut);
    assert!(ok_apr.is_none());
    assert!(ok_out.contains("\"replacements\":1"));
    assert!(
        fs::read_to_string(root.join("app.rs"))
            .unwrap()
            .contains("42")
    );
    let big_output: String = format!("HEAD_MARKER_{}_TAIL_MARKER", "中".repeat(400));
    let budgeted: String = ProviderStepResponse::budget_tool_output(&big_output, 100);
    assert!(budgeted.starts_with("HEAD_MARKER_"));
    assert!(budgeted.ends_with("_TAIL_MARKER"));
    assert!(budgeted.contains("[truncated"));
    let mut guard: ToolCallLoopGuard = ToolCallLoopGuard::default();
    assert!(
        guard
            .record_outcome(TOOL_READ_FILE, r#"{"path":"missing.rs"}"#, true)
            .is_none()
    );
    let hint: Option<String> =
        guard.record_outcome(TOOL_READ_FILE, r#"{"path":"missing.rs"}"#, true);
    assert!(hint.unwrap().contains("failed 2 times"));
    assert!(
        guard
            .record_outcome(TOOL_READ_FILE, r#"{"path":"missing.rs"}"#, false)
            .is_none()
    );
    let inline_raw: &str = "Checking file now.\n<tool_call>{\"name\":\"read_file\",\"arguments\":{\"path\":\"app.rs\"}}</tool_call>";
    let (cleaned_prose, inline_calls): (String, Vec<LlmToolCall>) =
        extract_inline_tool_calls_from_text(inline_raw);
    assert_eq!(cleaned_prose, "Checking file now.");
    assert_eq!(inline_calls.len(), 1);
    assert_eq!(inline_calls[0].get_name(), TOOL_READ_FILE);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let retry_addr: String = format!("http://{}", listener.local_addr().unwrap());
    let retry_srv: JoinHandle<()> = spawn(move || {
        let scripted: [(&str, &str); 4] = [
            ("503 Service Unavailable", r#"{"error":"overloaded"}"#),
            ("429 Too Many Requests", r#"{"error":"rate_limited"}"#),
            (
                "200 OK",
                r#"{"choices":[{"message":{"role":"assistant","content":"<tool_call>{\"name\":\"read_file\",\"arguments\":{\"file_path\":\"app.rs\"}}</tool_call>"}}],"usage":{"prompt_tokens":20,"completion_tokens":10}}"#,
            ),
            (
                "200 OK",
                r#"{"choices":[{"message":{"role":"assistant","content":"Recovered after retry and inline tool call."}}],"usage":{"prompt_tokens":40,"completion_tokens":15}}"#,
            ),
        ];
        for (status_line, body) in scripted.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: String = read_http_request_body(&mut stream);
            let resp: String = format!(
                "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let retry_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-retry".to_string(),
        "Mock Retry".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{retry_addr}/v1"),
        "sk-retry".to_string(),
        "qwen-local".to_string(),
    );
    let cancel: AtomicBool = AtomicBool::new(false);
    let retry_turn: LlmAgentTurnResult = run_agent_turn_streaming_with_client_control(
        &yolo_engine,
        &retry_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read app.rs".to_string(),
        )],
        (&[], None, None),
        &cancel,
        |_: LlmStreamEvent| {},
        |_: &PluginToolCallRequest| None,
    )
    .unwrap();
    assert_eq!(retry_turn.get_tool_calls_executed(), 1);
    assert!(
        retry_turn
            .get_assistant_markdown()
            .contains("Recovered after retry and inline tool call.")
    );
    retry_srv.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn classify_and_stream_agent_calls_emit_live_mcp_tool_client_and_skill_records() {
    let mut mcp_spec: PluginToolSpec = PluginToolSpec::new(
        "search_issues".to_string(),
        "Search remote issues via MCP".to_string(),
        "{}".to_string(),
        0,
    );
    mcp_spec.set_transport(Some(DynamicToolTransport::McpBridge {
        server_name: "github".to_string(),
        mcp_transport: MCP_TRANSPORT_HTTP.to_string(),
        command_or_url: "http://127.0.0.1:9/mcp".to_string(),
        args: Vec::new(),
        env_keys: Vec::new(),
    }));
    let plugin_tools: Vec<PluginToolSpec> = vec![mcp_spec];
    let (cat_mcp, src_mcp, name_mcp): (AgentCallCategory, String, String) =
        classify_agent_call("search_issues", r#"{"q":"euv"}"#, &plugin_tools);
    assert_eq!(cat_mcp, AgentCallCategory::McpCall);
    assert_eq!(src_mcp, "github");
    assert_eq!(name_mcp, "search_issues");
    let (cat_pref, src_pref, name_pref): (AgentCallCategory, String, String) =
        classify_agent_call("mcp__blender__get_scene", "{}", &[]);
    assert_eq!(cat_pref, AgentCallCategory::McpCall);
    assert_eq!(src_pref, "blender");
    assert_eq!(name_pref, "get_scene");
    let (cat_tool, src_tool, name_tool): (AgentCallCategory, String, String) =
        classify_agent_call(TOOL_READ_FILE, r#"{"path":"README.md"}"#, &plugin_tools);
    assert_eq!(cat_tool, AgentCallCategory::ToolCall);
    assert_eq!(src_tool, CALL_SOURCE_BUILTIN);
    assert_eq!(name_tool, TOOL_READ_FILE);
    let (cat_cc, src_cc, name_cc): (AgentCallCategory, String, String) =
        classify_agent_call(TOOL_CLIENT_LIST_THREADS, "{}", &plugin_tools);
    assert_eq!(cat_cc, AgentCallCategory::ClientControl);
    assert_eq!(src_cc, CALL_SOURCE_CLIENT);
    assert_eq!(name_cc, TOOL_CLIENT_LIST_THREADS);
    let (cat_sk, src_sk, name_sk): (AgentCallCategory, String, String) = classify_agent_call(
        TOOL_LOAD_SKILL,
        r#"{"skill_id":"rust-audit"}"#,
        &plugin_tools,
    );
    assert_eq!(cat_sk, AgentCallCategory::SkillLoad);
    assert_eq!(src_sk, CALL_SOURCE_SKILL);
    assert_eq!(name_sk, "rust-audit");
    let root: PathBuf = make_temp_dir("call-trace-stream");
    fs::write(root.join("README.md"), "# Trace Demo\n").unwrap();
    let skill_dir: PathBuf = root.join(".agents").join("skills").join("rust-audit");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: rust-audit\ndescription: Audit Rust style\n---\n# Rust Audit\n",
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mock_addr: String = format!("http://{}", listener.local_addr().unwrap());
    let srv: JoinHandle<()> = spawn(move || {
        let scripted: [&str; 2] = [
            r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c-read","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"README.md\"}"}},{"id":"c-mcp","type":"function","function":{"name":"search_issues","arguments":"{\"q\":\"trace\"}"}},{"id":"c-cc","type":"function","function":{"name":"client_list_threads","arguments":"{}"}},{"id":"c-skill","type":"function","function":{"name":"load_skill","arguments":"{\"skill_id\":\"rust-audit\"}"}}]}}],"usage":{"prompt_tokens":30,"completion_tokens":20}}"#,
            r#"{"choices":[{"message":{"role":"assistant","content":"All 4 categorized calls completed."}}],"usage":{"prompt_tokens":60,"completion_tokens":12}}"#,
        ];
        for body in scripted.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: String = read_http_request_body(&mut stream);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-trace".to_string(),
        "Mock Trace".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_addr}/v1"),
        "sk-trace".to_string(),
        "trace-model".to_string(),
    );
    let cc_handler: ClientControlHandler =
        Arc::new(|_action: ClientControlAction| Ok(Value::String("threads-ok".to_string())));
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut started_ids: Vec<String> = Vec::new();
    let mut finished_ids: Vec<String> = Vec::new();
    let turn: LlmAgentTurnResult = run_agent_turn_streaming_with_client_control(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Run all categories".to_string(),
        )],
        (&plugin_tools, None, Some(&cc_handler)),
        &cancel,
        |ev: LlmStreamEvent| match ev {
            LlmStreamEvent::CallStarted(rec) => started_ids.push(rec.get_id().clone()),
            LlmStreamEvent::CallFinished(rec) => finished_ids.push(rec.get_id().clone()),
            _ => {}
        },
        |req: &PluginToolCallRequest| {
            if req.get_tool_name() == "search_issues" {
                Some(PluginToolCallResult::new(
                    true,
                    r#"{"issues":[{"id":101}]}"#.to_string(),
                ))
            } else {
                None
            }
        },
    )
    .unwrap();
    srv.join().unwrap();
    assert_eq!(started_ids, vec!["c-read", "c-mcp", "c-cc", "c-skill"]);
    assert_eq!(finished_ids, vec!["c-read", "c-mcp", "c-cc", "c-skill"]);
    let recs: &Vec<AgentCallRecord> = turn.get_call_records();
    assert_eq!(recs.len(), 4);
    assert_eq!(recs[0].get_category(), AgentCallCategory::ToolCall);
    assert_eq!(recs[0].get_source_label(), CALL_SOURCE_BUILTIN);
    assert_eq!(recs[0].get_status(), AgentCallStatus::Succeeded);
    assert!(recs[0].get_output_text().contains("Trace Demo"));
    assert_eq!(recs[1].get_category(), AgentCallCategory::McpCall);
    assert_eq!(recs[1].get_source_label(), "github");
    assert_eq!(recs[1].get_status(), AgentCallStatus::Succeeded);
    assert!(recs[1].get_output_text().contains("101"));
    assert_eq!(recs[2].get_category(), AgentCallCategory::ClientControl);
    assert_eq!(recs[2].get_source_label(), CALL_SOURCE_CLIENT);
    assert_eq!(recs[2].get_status(), AgentCallStatus::Succeeded);
    assert!(recs[2].get_output_text().contains("threads-ok"));
    assert_eq!(recs[3].get_category(), AgentCallCategory::SkillLoad);
    assert_eq!(recs[3].get_source_label(), CALL_SOURCE_SKILL);
    assert_eq!(recs[3].get_name(), "rust-audit");
    assert_eq!(recs[3].get_status(), AgentCallStatus::Succeeded);
    assert!(!recs[3].get_timestamp().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn step_limit_premature_narration_detector_and_auto_continuation_guard_recover_stalled_turns() {
    assert_eq!(MAX_AGENT_TOOL_STEPS, 1_024_000);
    let empty_charter: TaskCharter = TaskCharter::default();
    assert!(looks_like_premature_plan_narration(
        "好的，我先来查看一下文件…",
        0,
        &empty_charter
    ));
    assert!(looks_like_premature_plan_narration(
        "接下来我将修改 runtime/src/llm/fn.rs",
        0,
        &empty_charter
    ));
    assert!(looks_like_premature_plan_narration(
        "Let me inspect the codebase first.",
        0,
        &empty_charter
    ));
    assert!(looks_like_premature_plan_narration(
        "I will now run the build:",
        0,
        &empty_charter
    ));
    assert!(!looks_like_premature_plan_narration(
        "你好！有什么可以帮你？",
        0,
        &empty_charter
    ));
    assert!(!looks_like_premature_plan_narration(
        "2 + 2 = 4",
        0,
        &empty_charter
    ));
    assert!(!looks_like_premature_plan_narration(
        "已完成修改，全部测试通过。",
        2,
        &empty_charter
    ));
    assert!(!looks_like_premature_plan_narration(
        "Should I overwrite config.json?",
        0,
        &empty_charter
    ));
    assert!(!looks_like_premature_plan_narration(
        "正在检查完成！",
        0,
        &empty_charter
    ));
    let mut milestone_charter: TaskCharter = TaskCharter::new("Ship feature".to_string());
    let _: bool = milestone_charter.upsert_milestone(
        "m-1",
        "Run verification",
        MilestoneStatus::InProgress,
        "main",
        "",
    );
    assert!(milestone_charter.has_incomplete_milestones());
    assert!(looks_like_premature_plan_narration(
        "接下来我将运行测试验证：",
        1,
        &milestone_charter
    ));
    let root: PathBuf = make_temp_dir("llm-auto-continue");
    fs::write(root.join("README.md"), "# Auto Continue Demo\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let step_1: &str = r#"{"choices":[{"message":{"role":"assistant","content":"好的，我先来查看一下 README.md…"},"finish_reason":"stop"}],"usage":{"prompt_tokens":30,"completion_tokens":10}}"#;
    let step_2: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c_cont_1","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"README.md\"}"}}]},"finish_reason":"tool_calls"}],"usage":{"prompt_tokens":50,"completion_tokens":15}}"#;
    let step_3: &str = r#"{"choices":[{"message":{"role":"assistant","content":"已完成检查：README.md 标题为 Auto Continue Demo。"},"finish_reason":"stop"}],"usage":{"prompt_tokens":80,"completion_tokens":18}}"#;
    let (mock_url, recorded, srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_recording_mock_llm_server(vec![step_1, step_2, step_3]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-cont".to_string(),
        "Mock Cont".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-cont".to_string(),
        "mock-coder".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "帮我看看 README.md 写了什么".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 10, 75),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    srv.join().unwrap();
    assert_eq!(recorded.blocking_read().len(), 3);
    assert_eq!(turn.get_tool_calls_executed(), 1);
    assert!(turn.get_assistant_markdown().contains("Auto Continue Demo"));
    let trunc_1: &str = r#"{"choices":[{"message":{"role":"assistant","content":""},"finish_reason":"stop"}],"usage":{"prompt_tokens":20,"completion_tokens":0}}"#;
    let trunc_2: &str = r#"{"choices":[{"message":{"role":"assistant","content":"Part 1 of answer"},"finish_reason":"length"}],"usage":{"prompt_tokens":30,"completion_tokens":20}}"#;
    let trunc_3: &str = r#"{"choices":[{"message":{"role":"assistant","content":"Part 2 complete."},"finish_reason":"stop"}],"usage":{"prompt_tokens":45,"completion_tokens":10}}"#;
    let (trunc_url, trunc_rec, trunc_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_recording_mock_llm_server(vec![trunc_1, trunc_2, trunc_3]);
    let trunc_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-trunc".to_string(),
        "Mock Trunc".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{trunc_url}/v1"),
        "sk-trunc".to_string(),
        "mock-coder".to_string(),
    );
    let mut charter2: TaskCharter = TaskCharter::default();
    let turn2: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &trunc_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Explain summary".to_string(),
        )],
        (&[], None, None),
        (&mut charter2, &bb, AgentCoordinationRole::Builder, 10, 75),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    trunc_srv.join().unwrap();
    assert_eq!(trunc_rec.blocking_read().len(), 3);
    assert!(turn2.get_assistant_markdown().contains("Part 1 of answer"));
    assert!(turn2.get_assistant_markdown().contains("Part 2 complete."));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn sse_detailed_handles_missing_index_repeated_id_split_name_reasoning_and_max_tokens_across_apis()
{
    let cancel: AtomicBool = AtomicBool::new(false);
    let openai_sse: &str = concat!(
        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"thinking step...\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"call_dup\",\"function\":{\"name\":\"read_\",\"arguments\":\"{\\\"path\\\":\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"call_dup\",\"function\":{\"name\":\"file\",\"arguments\":\"\\\"a.rs\\\"}\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"call_obj\",\"function\":{\"name\":\"write_file\",\"arguments\":{\"path\":\"b.rs\",\"content\":\"hi\"}}}]},\"finish_reason\":\"length\"}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"call_obj\",\"function\":{\"name\":\"write_file\"}}]}}]}\n\n",
        "data: [DONE]\n\n"
    );
    let oai_resp: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::OpenAiChat,
        io::Cursor::new(openai_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .unwrap();
    assert!(oai_resp.get_had_reasoning());
    assert!(oai_resp.get_was_truncated());
    assert_eq!(oai_resp.get_finish_reason(), FINISH_REASON_LENGTH);
    assert_eq!(oai_resp.get_tool_calls().len(), 2);
    assert_eq!(oai_resp.get_tool_calls()[0].get_call_id(), "call_dup");
    assert_eq!(oai_resp.get_tool_calls()[0].get_name(), "read_file");
    assert_eq!(
        oai_resp.get_tool_calls()[0].get_arguments_json(),
        "{\"path\":\"a.rs\"}"
    );
    assert_eq!(oai_resp.get_tool_calls()[1].get_call_id(), "call_obj");
    assert_eq!(oai_resp.get_tool_calls()[1].get_name(), "write_file");
    assert!(
        oai_resp.get_tool_calls()[1]
            .get_arguments_json()
            .contains("\"b.rs\"")
    );
    let anth_sse: &str = concat!(
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":55}}}\n\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"edit_file\",\"input\":{}}}\n\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"path\\\":\\\"lib.rs\\\"}\"}}\n\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"max_tokens\"},\"usage\":{\"output_tokens\":99}}\n\n"
    );
    let anth_resp: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::AnthropicMessages,
        io::Cursor::new(anth_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .unwrap();
    assert!(anth_resp.get_was_truncated());
    assert_eq!(anth_resp.get_finish_reason(), FINISH_REASON_MAX_TOKENS);
    assert_eq!(anth_resp.get_prompt_tokens(), 55);
    assert_eq!(anth_resp.get_completion_tokens(), 99);
    assert_eq!(anth_resp.get_tool_calls().len(), 1);
    assert_eq!(anth_resp.get_tool_calls()[0].get_name(), "edit_file");
    let gem_sse: &str = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"name\":\"read_file\",\"args\":{\"path\":\"a.rs\"}}}]}}]}\n\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"name\":\"read_file\",\"args\":{\"path\":\"b.rs\"}}}]},\"finishReason\":\"MAX_TOKENS\"}]}\n\n"
    );
    let gem_resp: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::GeminiGenerateContent,
        io::Cursor::new(gem_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .unwrap();
    assert!(gem_resp.get_was_truncated());
    assert_eq!(gem_resp.get_tool_calls().len(), 2);
    assert_ne!(
        gem_resp.get_tool_calls()[0].get_call_id(),
        gem_resp.get_tool_calls()[1].get_call_id()
    );
    let resp_sse: &str = concat!(
        "data: {\"type\":\"response.output_text.delta\",\"delta\":\"partial\"}\n\n",
        "data: {\"type\":\"response.incomplete\",\"response\":{\"status\":\"incomplete\",\"incomplete_details\":{\"reason\":\"max_output_tokens\"},\"output\":[],\"usage\":{\"input_tokens\":10,\"output_tokens\":20}}}\n\n"
    );
    let resp_out: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::OpenAiResponses,
        io::Cursor::new(resp_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .unwrap();
    assert!(resp_out.get_was_truncated());
    assert_eq!(resp_out.get_text(), "partial");
}

#[test]
fn multi_tool_partial_approval_suspended_convo_preserves_every_tool_call_id_cleanly() {
    let root: PathBuf = make_temp_dir("llm-multi-tool-approval");
    fs::write(root.join("info.txt"), "hello info\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mock_step_1: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c_read","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"info.txt\"}"}},{"id":"c_write","type":"function","function":{"name":"write_file","arguments":"{\"path\":\"out.txt\",\"content\":\"done\"}"}},{"id":"c_cmd","type":"function","function":{"name":"run_command","arguments":"{\"command\":\"echo hi\"}"}}]}}],"usage":{"prompt_tokens":40,"completion_tokens":20}}"#;
    let (mock_url, srv): (String, JoinHandle<()>) = spawn_mock_llm_server(vec![mock_step_1]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-multi".to_string(),
        "Mock Multi".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-multi".to_string(),
        "mock-coder".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read info.txt, write out.txt, and echo hi".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 10, 75),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    srv.join().unwrap();
    assert_eq!(turn.get_tool_calls_executed(), 1);
    assert_eq!(turn.get_pending_approvals().len(), 1);
    assert_eq!(
        turn.get_pending_approvals()[0].get_tool_call_id(),
        "c_write"
    );
    let mut resumed: Vec<LlmChatMessage> = turn.get_suspended_convo().clone();
    assert!(
        resumed
            .iter()
            .all(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::System)
    );
    let mut cmd_tool: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"verdict":"allow"}"#.to_string());
    cmd_tool.set_tool_call_id("c_cmd".to_string());
    cmd_tool.set_tool_name(TOOL_RUN_COMMAND.to_string());
    resumed.push(cmd_tool);
    let mut write_tool: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"verdict":"allow"}"#.to_string());
    write_tool.set_tool_call_id("c_write".to_string());
    write_tool.set_tool_name(TOOL_WRITE_FILE.to_string());
    resumed.push(write_tool);
    ProviderStepResponse::ensure_complete_trailing_tool_results(&mut resumed);
    let trailing_ids: Vec<String> = resumed
        .iter()
        .filter(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::Tool)
        .map(|m: &LlmChatMessage| m.get_tool_call_id().clone())
        .collect();
    assert_eq!(trailing_ids, vec!["c_read", "c_write", "c_cmd"]);
    let mut partial: Vec<LlmChatMessage> = turn.get_suspended_convo().clone();
    ProviderStepResponse::ensure_complete_trailing_tool_results(&mut partial);
    let repaired_ids: Vec<String> = partial
        .iter()
        .filter(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::Tool)
        .map(|m: &LlmChatMessage| m.get_tool_call_id().clone())
        .collect();
    assert_eq!(repaired_ids, vec!["c_read", "c_write", "c_cmd"]);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

fn spawn_recording_sse_mock_server(
    sse_bodies: Vec<&'static str>,
) -> (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let recorded: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));
    let recorded_bg: Arc<RwLock<Vec<String>>> = Arc::clone(&recorded);
    let handle: JoinHandle<()> = spawn(move || {
        for body in sse_bodies.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut req_buf: Vec<u8> = Vec::new();
            let mut tmp: [u8; 4096] = [0_u8; 4096];
            let mut header_end: Option<usize> = None;
            let mut content_len: usize = 0;
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                req_buf.extend_from_slice(&tmp[..n]);
                if header_end.is_none()
                    && let Some(pos) = req_buf.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
                {
                    let end: usize = pos + 4;
                    header_end = Some(end);
                    let hdr_str: String = String::from_utf8_lossy(&req_buf[..end]).to_string();
                    for line in hdr_str.lines() {
                        if let Some((k, v)) = line.split_once(':')
                            && k.trim().eq_ignore_ascii_case("content-length")
                        {
                            content_len = v.trim().parse::<usize>().unwrap_or(0);
                        }
                    }
                }
                if let Some(end) = header_end
                    && req_buf.len() >= end.saturating_add(content_len)
                {
                    break;
                }
            }
            let body_slice: &[u8] = match header_end {
                Some(end) => &req_buf[end..],
                None => &req_buf[..],
            };
            recorded_bg
                .blocking_write()
                .push(String::from_utf8_lossy(body_slice).to_string());
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (addr, recorded, handle)
}

#[test]
fn anthropic_sse_thinking_signature_cache_tokens_echo_and_consecutive_role_merge() {
    let cancel: AtomicBool = AtomicBool::new(false);
    let sse: &str = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":1,\"cache_creation_input_tokens\":400,\"cache_read_input_tokens\":1600}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"First check \"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"Cargo.toml.\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig_part1_\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"part2\"}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"redacted_thinking\",\"data\":\"enc_blob_99\"}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"text_delta\",\"text\":\"Reading file now.\"}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":3,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_step5_1\",\"name\":\"read_file\",\"input\":{}}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":3,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"path\\\":\\\"./Cargo.toml\\\"}\"}}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":88}}\n\n"
    );
    let mut visible_chunks: Vec<String> = Vec::new();
    let mut reasoning_chunks: Vec<String> = Vec::new();
    let resp: ProviderStepResponse = read_provider_sse_stream_with_reasoning(
        ProviderWireApi::AnthropicMessages,
        io::Cursor::new(sse.as_bytes()),
        &cancel,
        &mut |c: &str| visible_chunks.push(c.to_string()),
        &mut |r: &str| reasoning_chunks.push(r.to_string()),
    )
    .unwrap();
    assert!(resp.get_had_reasoning());
    assert_eq!(resp.get_prompt_tokens(), 2001);
    assert_eq!(resp.get_completion_tokens(), 88);
    assert_eq!(visible_chunks.concat(), "Reading file now.");
    assert_eq!(reasoning_chunks.concat(), "First check Cargo.toml.");
    assert_eq!(resp.get_reasoning_text(), "First check Cargo.toml.");
    assert_eq!(resp.get_thinking_blocks().len(), 2);
    assert_eq!(
        resp.get_thinking_blocks()[0].get_kind(),
        THINKING_BLOCK_KIND_THINKING
    );
    assert_eq!(
        resp.get_thinking_blocks()[0].get_signature(),
        "sig_part1_part2"
    );
    assert_eq!(
        resp.get_thinking_blocks()[1].get_kind(),
        THINKING_BLOCK_KIND_REDACTED
    );
    assert_eq!(resp.get_thinking_blocks()[1].get_data(), "enc_blob_99");
    let mut assistant_step: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, resp.get_text().clone());
    assistant_step.set_tool_calls(resp.get_tool_calls().clone());
    assistant_step.set_thinking_blocks(resp.get_thinking_blocks().clone());
    let mut tool_res: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"ok":true}"#.to_string());
    tool_res.set_tool_call_id("toolu_step5_1".to_string());
    tool_res.set_tool_name("read_file".to_string());
    let convo: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "System rules".to_string()),
        LlmChatMessage::new(LlmMessageRole::User, "First user part".to_string()),
        LlmChatMessage::new(
            LlmMessageRole::User,
            "Second adjacent user part".to_string(),
        ),
        LlmChatMessage::new(LlmMessageRole::Assistant, String::new()),
        LlmChatMessage::new(LlmMessageRole::Assistant, "Preface".to_string()),
        assistant_step,
        tool_res,
        LlmChatMessage::new(LlmMessageRole::User, "Followup note".to_string()),
    ];
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "step5".to_string(),
        "Step-5".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.stepfun.com/anthropic".to_string(),
        "sk-step".to_string(),
        "step-5".to_string(),
    );
    let (_, body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&profile, &convo, &[], true);
    let msgs: &Vec<Value> = body.get(JKEY_MESSAGES).unwrap().as_array().unwrap();
    assert_eq!(msgs.len(), 3);
    assert_eq!(
        msgs[0].get(JKEY_ROLE).and_then(|v: &Value| v.as_str()),
        Some("user")
    );
    let u0_blocks: &Vec<Value> = msgs[0].get(JKEY_CONTENT).unwrap().as_array().unwrap();
    assert_eq!(u0_blocks.len(), 2);
    assert_eq!(
        msgs[1].get(JKEY_ROLE).and_then(|v: &Value| v.as_str()),
        Some("assistant")
    );
    let a1_blocks: &Vec<Value> = msgs[1].get(JKEY_CONTENT).unwrap().as_array().unwrap();
    assert_eq!(a1_blocks.len(), 5);
    assert_eq!(
        a1_blocks[1].get(JKEY_TYPE).and_then(|v: &Value| v.as_str()),
        Some("thinking")
    );
    assert_eq!(
        a1_blocks[1]
            .get(JKEY_SIGNATURE)
            .and_then(|v: &Value| v.as_str()),
        Some("sig_part1_part2")
    );
    assert_eq!(
        a1_blocks[2].get(JKEY_TYPE).and_then(|v: &Value| v.as_str()),
        Some("redacted_thinking")
    );
    assert_eq!(
        a1_blocks[2].get(JKEY_DATA).and_then(|v: &Value| v.as_str()),
        Some("enc_blob_99")
    );
    assert_eq!(
        a1_blocks[3].get(JKEY_TYPE).and_then(|v: &Value| v.as_str()),
        Some("text")
    );
    assert_eq!(
        a1_blocks[4].get(JKEY_TYPE).and_then(|v: &Value| v.as_str()),
        Some("tool_use")
    );
    assert_eq!(
        msgs[2].get(JKEY_ROLE).and_then(|v: &Value| v.as_str()),
        Some("user")
    );
    let u2_blocks: &Vec<Value> = msgs[2].get(JKEY_CONTENT).unwrap().as_array().unwrap();
    assert_eq!(u2_blocks.len(), 2);
    assert_eq!(
        u2_blocks[0].get(JKEY_TYPE).and_then(|v: &Value| v.as_str()),
        Some("tool_result")
    );
    assert_eq!(
        u2_blocks[1].get(JKEY_TYPE).and_then(|v: &Value| v.as_str()),
        Some("text")
    );
}

#[test]
fn openai_chat_reasoning_content_and_streaming_think_tag_splitter_arbitrary_boundaries() {
    let cancel: AtomicBool = AtomicBool::new(false);
    let sse: &str = concat!(
        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"Pre-think. \"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"<t\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"hink>Plan step 1\\n\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"Plan step 2</th\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"ink>\\n\\nFinal \"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"answer < 5\"}}]}\n\n",
        "data: [DONE]\n\n"
    );
    let mut visible: String = String::new();
    let mut reasoning: String = String::new();
    let resp: ProviderStepResponse = read_provider_sse_stream_with_reasoning(
        ProviderWireApi::OpenAiChat,
        io::Cursor::new(sse.as_bytes()),
        &cancel,
        &mut |c: &str| visible.push_str(c),
        &mut |r: &str| reasoning.push_str(r),
    )
    .unwrap();
    assert!(resp.get_had_reasoning());
    assert_eq!(visible, "Final answer < 5");
    assert_eq!(resp.get_text(), "Final answer < 5");
    assert!(!visible.contains("<think>"));
    assert!(!visible.contains("</think>"));
    assert_eq!(reasoning, "Pre-think. Plan step 1\nPlan step 2");
    assert_eq!(
        resp.get_reasoning_text(),
        "Pre-think. Plan step 1\nPlan step 2"
    );
    let resp_sse: &str = concat!(
        "data: {\"type\":\"response.reasoning_summary_text.delta\",\"delta\":\"Summary part 1 \"}\n\n",
        "data: {\"type\":\"response.reasoning_summary_text.delta\",\"delta\":\"part 2\"}\n\n",
        "data: {\"type\":\"response.output_text.delta\",\"delta\":\"Delivered reply.\"}\n\n",
        "data: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\",\"output\":[],\"usage\":{\"input_tokens\":12,\"output_tokens\":8}}}\n\n"
    );
    let mut resp_vis: String = String::new();
    let mut resp_reason: String = String::new();
    let resp_out: ProviderStepResponse = read_provider_sse_stream_with_reasoning(
        ProviderWireApi::OpenAiResponses,
        io::Cursor::new(resp_sse.as_bytes()),
        &cancel,
        &mut |c: &str| resp_vis.push_str(c),
        &mut |r: &str| resp_reason.push_str(r),
    )
    .unwrap();
    assert!(resp_out.get_had_reasoning());
    assert_eq!(resp_vis, "Delivered reply.");
    assert_eq!(resp_reason, "Summary part 1 part 2");
    assert_eq!(resp_out.get_reasoning_text(), "Summary part 1 part 2");
}

#[test]
fn gemini_thought_part_separation_and_thought_signature_roundtrip() {
    let cancel: AtomicBool = AtomicBool::new(false);
    let gem_sse: &str = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"thought\":true,\"text\":\"Checking file layout...\"}]}}]}\n\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Visible summary\"},{\"functionCall\":{\"name\":\"read_file\",\"args\":{\"path\":\"Cargo.toml\"}},\"thoughtSignature\":\"gem-thought-sig-42\"}]}}]}\n\n"
    );
    let mut visible: String = String::new();
    let mut reasoning: String = String::new();
    let resp: ProviderStepResponse = read_provider_sse_stream_with_reasoning(
        ProviderWireApi::GeminiGenerateContent,
        io::Cursor::new(gem_sse.as_bytes()),
        &cancel,
        &mut |c: &str| visible.push_str(c),
        &mut |r: &str| reasoning.push_str(r),
    )
    .unwrap();
    assert!(resp.get_had_reasoning());
    assert_eq!(reasoning, "Checking file layout...");
    assert_eq!(resp.get_reasoning_text(), "Checking file layout...");
    assert_eq!(visible, "Visible summary");
    assert_eq!(resp.get_text(), "Visible summary");
    assert_eq!(resp.get_tool_calls().len(), 1);
    assert_eq!(
        resp.get_tool_calls()[0].get_thought_signature(),
        "gem-thought-sig-42"
    );
    let mut model_msg: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, resp.get_text().clone());
    model_msg.set_tool_calls(resp.get_tool_calls().clone());
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "gem-3".to_string(),
        "Gemini 3".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        "https://generativelanguage.googleapis.com/v1beta".to_string(),
        "gk".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let (_, payload): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &profile,
        &[
            LlmChatMessage::new(LlmMessageRole::User, "Read Cargo.toml".to_string()),
            model_msg,
        ],
        &[],
        true,
    );
    let model_parts: &Vec<Value> = payload["contents"][1]["parts"].as_array().unwrap();
    assert_eq!(
        model_parts[1]
            .get(JKEY_THOUGHT_SIGNATURE)
            .and_then(|v: &Value| v.as_str()),
        Some("gem-thought-sig-42")
    );
}

#[test]
fn thinking_only_step_auto_continues_and_delivers_final_answer_with_live_reasoning_events() {
    let root: PathBuf = make_temp_dir("llm-anthropic-thinking-e2e");
    fs::write(root.join("note.txt"), "STEP5_DELIVERY_OK\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let step_1_thinking_only: &str = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":10,\"cache_read_input_tokens\":500}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"Thinking before acting.\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig_step1\"}}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":20}}\n\n"
    );
    let step_2_tool_use: &str = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":20,\"cache_read_input_tokens\":600}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"Read ./note.txt now.\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig_step2\"}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_note\",\"name\":\"read_file\",\"input\":{}}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"path\\\":\\\"./note.txt\\\"}\"}}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":30}}\n\n"
    );
    let step_3_final: &str = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":30,\"cache_read_input_tokens\":700}}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"Verified note.txt content.\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig_step3\"}}\n\n",
        "event: content_block_start\n",
        "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Completed: note.txt contains STEP5_DELIVERY_OK.\"}}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":25}}\n\n"
    );
    let (mock_url, recorded, srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_recording_sse_mock_server(vec![step_1_thinking_only, step_2_tool_use, step_3_final]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "step5-e2e".to_string(),
        "Step-5 E2E".to_string(),
        ProviderWireApi::AnthropicMessages,
        mock_url,
        "sk-step5".to_string(),
        "step-5".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut streamed_reasoning: String = String::new();
    let mut streamed_deltas: String = String::new();
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read ./note.txt and report its content.".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 5, 75),
        (
            &cancel,
            |ev: LlmStreamEvent| match ev {
                LlmStreamEvent::ReasoningDelta(r) => streamed_reasoning.push_str(&r),
                LlmStreamEvent::Delta(d) => streamed_deltas.push_str(&d),
                _ => {}
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    srv.join().unwrap();
    assert_eq!(MAX_PREMATURE_STOP_RETRIES, 3);
    let reqs: Vec<String> = recorded.blocking_read().clone();
    assert_eq!(reqs.len(), 3);
    assert!(reqs[1].contains(MSG_CONTINUE_THINKING_ONLY_PROMPT));
    let req3_json: Value = from_str(&reqs[2]).unwrap();
    let req3_msgs: &Vec<Value> = req3_json.get(JKEY_MESSAGES).unwrap().as_array().unwrap();
    let req3_assistant_blocks: &Vec<Value> =
        req3_msgs[1].get(JKEY_CONTENT).unwrap().as_array().unwrap();
    assert_eq!(
        req3_assistant_blocks[0]
            .get(JKEY_TYPE)
            .and_then(|v: &Value| v.as_str()),
        Some("thinking")
    );
    assert_eq!(
        req3_assistant_blocks[0]
            .get(JKEY_SIGNATURE)
            .and_then(|v: &Value| v.as_str()),
        Some("sig_step2")
    );
    assert_eq!(
        req3_assistant_blocks[1]
            .get(JKEY_TYPE)
            .and_then(|v: &Value| v.as_str()),
        Some("tool_use")
    );
    assert_eq!(turn.get_tool_calls_executed(), 1);
    assert!(turn.get_prompt_tokens() >= 1860);
    assert_eq!(
        turn.get_assistant_markdown(),
        "Completed: note.txt contains STEP5_DELIVERY_OK."
    );
    assert_eq!(
        streamed_deltas,
        "Completed: note.txt contains STEP5_DELIVERY_OK."
    );
    assert!(streamed_reasoning.contains("Thinking before acting."));
    assert!(streamed_reasoning.contains("Read ./note.txt now."));
    assert!(streamed_reasoning.contains("Verified note.txt content."));
    assert!(
        turn.get_reasoning_content()
            .contains("Verified note.txt content.")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn wave9_mid_turn_compaction_at_five_messages_and_http_400_overflow_auto_recovery() {
    let root: PathBuf = make_temp_dir("wave9-compact-400");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let big_chunk: String = "context payload diagnostics alpha beta gamma delta ".repeat(110);
    let history_five: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::User, format!("Turn 1: {big_chunk}")),
        LlmChatMessage::new(LlmMessageRole::Assistant, format!("Reply 1: {big_chunk}")),
        LlmChatMessage::new(LlmMessageRole::User, format!("Turn 2: {big_chunk}")),
        LlmChatMessage::new(LlmMessageRole::Assistant, format!("Reply 2: {big_chunk}")),
        LlmChatMessage::new(LlmMessageRole::User, "Summarize our progress.".to_string()),
    ];
    assert_eq!(history_five.len(), 5);
    assert!(estimate_messages_tokens(&history_five) > 2500);
    let step_ok: &str = r#"{"choices":[{"message":{"role":"assistant","content":"Compacted five-message turn succeeded."},"finish_reason":"stop"}],"usage":{"prompt_tokens":420,"completion_tokens":14}}"#;
    let (mid_url, mid_rec, mid_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_recording_mock_llm_server(vec![step_ok]);
    let mut mid_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "wave9-mid5".to_string(),
        "Wave9 Mid5".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mid_url}/v1"),
        "sk-wave9-mid5".to_string(),
        "mock-compact".to_string(),
    );
    let _: &mut ModelProviderProfile = mid_profile.set_context_window(4096);
    let mut charter_mid: TaskCharter = TaskCharter::default();
    let bb_mid: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel_mid: AtomicBool = AtomicBool::new(false);
    let mid_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &mid_profile,
        &history_five,
        (&[], None, None),
        (
            &mut charter_mid,
            &bb_mid,
            AgentCoordinationRole::Builder,
            5,
            50,
        ),
        (
            &cancel_mid,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    mid_srv.join().unwrap();
    assert_eq!(mid_rec.blocking_read().len(), 1);
    assert!(charter_mid.get_compaction_count() >= 1);
    assert!(
        mid_turn
            .get_coordination_metrics()
            .get_compaction_tokens_saved()
            > 0
    );
    assert!(
        mid_turn
            .get_assistant_markdown()
            .contains("Compacted five-message turn succeeded.")
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let rec_400: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));
    let rec_400_srv: Arc<RwLock<Vec<String>>> = Arc::clone(&rec_400);
    let srv_400: JoinHandle<()> = spawn(move || {
        let scripted: [(&str, &str); 2] = [
            (
                "400 Bad Request",
                r#"{"error":{"message":"This model's maximum context length exceeded (prompt is too long).","type":"invalid_request_error"}}"#,
            ),
            (
                "200 OK",
                r#"{"choices":[{"message":{"role":"assistant","content":"Recovered cleanly after HTTP 400 compaction."},"finish_reason":"stop"}],"usage":{"prompt_tokens":310,"completion_tokens":16}}"#,
            ),
        ];
        for (status_line, body) in scripted.into_iter() {
            if let Ok((mut stream, _)) = listener.accept() {
                let body_str: String = read_http_request_body(&mut stream);
                rec_400_srv.blocking_write().push(body_str);
                let resp: String = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _: io::Result<()> = stream.write_all(resp.as_bytes());
                let _: io::Result<()> = stream.flush();
            }
        }
    });
    let mut profile_400: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "wave9-400".to_string(),
        "Wave9 400".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-wave9-400".to_string(),
        "mock-400".to_string(),
    );
    let _: &mut ModelProviderProfile = profile_400.set_context_window(128_000);
    let mut charter_400: TaskCharter = TaskCharter::default();
    let bb_400: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel_400: AtomicBool = AtomicBool::new(false);
    let turn_400: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile_400,
        &history_five,
        (&[], None, None),
        (
            &mut charter_400,
            &bb_400,
            AgentCoordinationRole::Builder,
            5,
            85,
        ),
        (
            &cancel_400,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    srv_400.join().unwrap();
    let recorded_400: Vec<String> = rec_400.blocking_read().clone();
    assert_eq!(recorded_400.len(), 2);
    assert!(recorded_400[1].len() < recorded_400[0].len());
    assert!(charter_400.get_compaction_count() >= 1);
    assert!(
        turn_400
            .get_coordination_metrics()
            .get_compaction_tokens_saved()
            > 0
    );
    assert_eq!(
        turn_400.get_assistant_markdown(),
        "Recovered cleanly after HTTP 400 compaction."
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

fn count_cache_control_markers(val: &Value) -> usize {
    match val {
        Value::Object(map) => {
            let self_hit: usize = usize::from(map.contains_key(JKEY_CACHE_CONTROL));
            let nested: usize = map.values().map(count_cache_control_markers).sum();
            self_hit.saturating_add(nested)
        }
        Value::Array(items) => items.iter().map(count_cache_control_markers).sum(),
        _ => 0,
    }
}

#[test]
fn anthropic_payload_emits_exact_three_point_ephemeral_cache_control_and_openai_prompt_cache_key() {
    let anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "anth-kv".to_string(),
        "Anthropic KV".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant".to_string(),
        "claude-sonnet-4-5".to_string(),
    );
    let tools: Vec<Value> = build_agent_tool_schemas();
    let mut asst_1: LlmChatMessage = LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
    asst_1.set_tool_calls(vec![LlmToolCall::new(
        "call_kv_1".to_string(),
        TOOL_READ_FILE.to_string(),
        r#"{"path":"Cargo.toml"}"#.to_string(),
    )]);
    let mut tool_1: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"ok":true,"step":1}"#.to_string());
    tool_1.set_tool_call_id("call_kv_1".to_string());
    tool_1.set_tool_name(TOOL_READ_FILE.to_string());
    let mut asst_2: LlmChatMessage = LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
    asst_2.set_tool_calls(vec![LlmToolCall::new(
        "call_kv_2".to_string(),
        TOOL_LIST_DIRECTORY.to_string(),
        r#"{"path":"src"}"#.to_string(),
    )]);
    let mut tool_2: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"ok":true,"step":2}"#.to_string());
    tool_2.set_tool_call_id("call_kv_2".to_string());
    tool_2.set_tool_name(TOOL_LIST_DIRECTORY.to_string());
    let convo: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "Static KV contract.".to_string()),
        LlmChatMessage::new(LlmMessageRole::User, "Inspect workspace.".to_string()),
        asst_1,
        tool_1,
        asst_2,
        tool_2,
    ];
    let (_, anth_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&anth_profile, &convo, &tools, true);
    assert_eq!(count_cache_control_markers(&anth_body), 4);
    let sys_blocks: &[Value] = anth_body
        .get(JKEY_SYSTEM)
        .and_then(|v: &Value| v.as_array())
        .expect("system array");
    assert_eq!(sys_blocks.len(), 1);
    assert_eq!(
        sys_blocks[0]
            .pointer("/cache_control/type")
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );
    let anth_tools: &[Value] = anth_body
        .get(JKEY_TOOLS)
        .and_then(|v: &Value| v.as_array())
        .expect("tools array");
    assert!(anth_tools.len() >= 2);
    assert!(anth_tools[0].get(JKEY_CACHE_CONTROL).is_none());
    assert_eq!(
        anth_tools
            .last()
            .expect("last tool")
            .pointer("/cache_control/type")
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );
    let anth_msgs: &[Value] = anth_body
        .get(JKEY_MESSAGES)
        .and_then(|v: &Value| v.as_array())
        .expect("messages array");
    assert_eq!(anth_msgs.len(), 5);
    let penultimate_blocks: &[Value] = anth_msgs[2]
        .get(JKEY_CONTENT)
        .and_then(|v: &Value| v.as_array())
        .expect("penultimate tool_result blocks");
    assert_eq!(
        penultimate_blocks
            .last()
            .expect("last block")
            .pointer("/cache_control/type")
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );
    let tail_blocks: &[Value] = anth_msgs[4]
        .get(JKEY_CONTENT)
        .and_then(|v: &Value| v.as_array())
        .expect("tail tool_result blocks");
    assert_eq!(
        tail_blocks
            .last()
            .expect("tail last block")
            .pointer("/cache_control/type")
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );
    let openai_chat: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-chat".to_string(),
        "OpenAI Chat".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    let openai_resp: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-resp".to_string(),
        "OpenAI Resp".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    let (_, chat_step1): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &openai_chat,
        &convo[..2],
        &tools,
        true,
    );
    let (_, chat_step3): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&openai_chat, &convo, &tools, true);
    let (_, resp_step3): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&openai_resp, &convo, &tools, true);
    let key1: &str = chat_step1
        .get(JKEY_PROMPT_CACHE_KEY)
        .and_then(|v: &Value| v.as_str())
        .expect("prompt_cache_key on step 1");
    let key3: &str = chat_step3
        .get(JKEY_PROMPT_CACHE_KEY)
        .and_then(|v: &Value| v.as_str())
        .expect("prompt_cache_key on step 3");
    let resp_key3: &str = resp_step3
        .get(JKEY_PROMPT_CACHE_KEY)
        .and_then(|v: &Value| v.as_str())
        .expect("prompt_cache_key on responses");
    assert!(key1.starts_with(PROMPT_CACHE_KEY_PREFIX));
    assert_eq!(key1, key3);
    assert_eq!(key3, resp_key3);
    let other_thread: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(
            LlmMessageRole::System,
            "Different workspace KV contract.".to_string(),
        ),
        LlmChatMessage::new(LlmMessageRole::User, "Different thread prompt.".to_string()),
    ];
    let (_, other_body): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &openai_chat,
        &other_thread,
        &tools,
        true,
    );
    assert_ne!(
        other_body
            .get(JKEY_PROMPT_CACHE_KEY)
            .and_then(|v: &Value| v.as_str()),
        Some(key1)
    );
}

#[test]
fn six_step_tool_loop_under_normal_budget_keeps_preseeded_tools_and_prefix_byte_identical() {
    let root: PathBuf = make_temp_dir("kv-cache-6-step");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "pub fn a() -> u32 { 1 }\n").unwrap();
    fs::write(root.join("src/b.rs"), "pub fn b() -> u32 { 2 }\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let step_1: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c1","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"src/a.rs\"}"}}]}}],"usage":{"prompt_tokens":1000,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":0}}}"#;
    let step_2: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c2","type":"function","function":{"name":"update_task_charter","arguments":"{\"current_focus\":\"切换深色主题并配置定时任务检查\"}"}}]}}],"usage":{"prompt_tokens":1200,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":950}}}"#;
    let step_3: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c3","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"src/b.rs\"}"}}]}}],"usage":{"prompt_tokens":1400,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":1150}}}"#;
    let step_4: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c4","type":"function","function":{"name":"expand_toolset","arguments":"{\"domains\":\"schedule\"}"}}]}}],"usage":{"prompt_tokens":1600,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":1350}}}"#;
    let step_5: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c5","type":"function","function":{"name":"list_directory","arguments":"{\"path\":\"src\"}"}}]}}],"usage":{"prompt_tokens":1800,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":1550}}}"#;
    let step_6: &str = r#"{"choices":[{"message":{"role":"assistant","content":"Completed 6-step KV-cache verified turn."}}],"usage":{"prompt_tokens":2000,"completion_tokens":30,"prompt_tokens_details":{"cached_tokens":1800}}}"#;
    let (mock_url, recorded, srv_handle): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_recording_mock_llm_server(vec![step_1, step_2, step_3, step_4, step_5, step_6]);
    let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "kv-6-step".to_string(),
        "KV 6 Step".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-kv".to_string(),
        "gpt-5".to_string(),
    );
    let _: &mut ModelProviderProfile = profile.set_context_window(128_000);
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read src/a.rs and src/b.rs in a 6-step loop.".to_string(),
        )],
        (&[], Some("Static custom persona."), None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 10, 75),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("6-step coordinated turn");
    srv_handle.join().unwrap();
    let raw_reqs: Vec<String> = recorded.blocking_read().clone();
    assert_eq!(raw_reqs.len(), 6);
    let reqs: Vec<Value> = raw_reqs
        .iter()
        .map(|s: &String| from_str::<Value>(s).expect("valid request json"))
        .collect();
    let base_tools: &[Value] = reqs[0]
        .get(JKEY_TOOLS)
        .and_then(|v: &Value| v.as_array())
        .expect("step 0 tools");
    let base_tools_json: String = to_string(base_tools).unwrap();
    for core_tool in [TOOL_TOOL_SEARCH, TOOL_MCP_INVOKE] {
        assert!(base_tools.iter().any(|tool: &Value| {
            tool.pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                == Some(core_tool)
        }));
    }
    for deferred_tool in [TOOL_CLIENT_SCHEDULE_CREATE, TOOL_A2A_DISCOVER_AGENT] {
        assert!(!base_tools.iter().any(|tool: &Value| {
            tool.pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                == Some(deferred_tool)
        }));
    }
    for req_item in reqs.iter().skip(1) {
        let cur_tools: &[Value] = req_item
            .get(JKEY_TOOLS)
            .and_then(|v: &Value| v.as_array())
            .expect("step tools");
        assert_eq!(to_string(cur_tools).unwrap(), base_tools_json);
    }
    let base_sys: String = to_string(&reqs[0]["messages"][0]).unwrap();
    for step_i in 1..reqs.len() {
        assert_eq!(to_string(&reqs[step_i]["messages"][0]).unwrap(), base_sys);
        let prev_msgs: &[Value] = reqs[step_i - 1]["messages"].as_array().unwrap();
        let cur_msgs: &[Value] = reqs[step_i]["messages"].as_array().unwrap();
        assert!(cur_msgs.len() > prev_msgs.len());
        assert_eq!(
            to_string(&cur_msgs[..prev_msgs.len()]).unwrap(),
            to_string(prev_msgs).unwrap()
        );
    }
    let metrics: &CoordinationMetrics = turn.get_coordination_metrics();
    assert!(metrics.get_schema_tokens_saved() > 0);
    assert!(metrics.get_active_tool_count() < metrics.get_total_tool_count());
    assert_eq!(metrics.get_folded_tokens_saved(), 0);
    assert_eq!(metrics.get_total_prompt_tokens(), 9000);
    assert_eq!(metrics.get_cache_read_tokens(), 6800);
    assert_eq!(metrics.cache_hit_rate_pct(), 75);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn all_four_wire_apis_parse_cache_read_and_creation_tokens_and_compute_hit_rate() {
    let cancel: AtomicBool = AtomicBool::new(false);
    let anth_sse: &str = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":200,\"cache_creation_input_tokens\":400,\"cache_read_input_tokens\":1400,\"output_tokens\":10}}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":25}}\n\n"
    );
    let anth_res: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::AnthropicMessages,
        io::BufReader::new(anth_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .expect("anthropic sse");
    assert_eq!(anth_res.get_prompt_tokens(), 2000);
    assert_eq!(anth_res.get_cache_read_tokens(), 1400);
    assert_eq!(anth_res.get_cache_creation_tokens(), 400);
    let oai_chat_sse: &str = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":1000,\"completion_tokens\":12,\"prompt_tokens_details\":{\"cached_tokens\":800}}}\n\n",
        "data: [DONE]\n\n"
    );
    let oai_chat_res: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::OpenAiChat,
        io::BufReader::new(oai_chat_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .expect("openai chat sse");
    assert_eq!(oai_chat_res.get_prompt_tokens(), 1000);
    assert_eq!(oai_chat_res.get_cache_read_tokens(), 800);
    let oai_resp_sse: &str = concat!(
        "data: {\"type\":\"response.output_text.delta\",\"delta\":\"done\"}\n\n",
        "data: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"content\":[{\"type\":\"output_text\",\"text\":\"done\"}]}],\"usage\":{\"input_tokens\":500,\"output_tokens\":15,\"input_tokens_details\":{\"cached_tokens\":350}}}}\n\n"
    );
    let oai_resp_res: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::OpenAiResponses,
        io::BufReader::new(oai_resp_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .expect("openai responses sse");
    assert_eq!(oai_resp_res.get_prompt_tokens(), 500);
    assert_eq!(oai_resp_res.get_cache_read_tokens(), 350);
    let gem_sse: &str = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"gem\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":1200,\"candidatesTokenCount\":30,\"cachedContentTokenCount\":900}}\n\n";
    let gem_res: ProviderStepResponse = read_provider_sse_stream_detailed(
        ProviderWireApi::GeminiGenerateContent,
        io::BufReader::new(gem_sse.as_bytes()),
        &cancel,
        &mut |_: &str| {},
    )
    .expect("gemini sse");
    assert_eq!(gem_res.get_prompt_tokens(), 1200);
    assert_eq!(gem_res.get_cache_read_tokens(), 900);
    let mut metrics: CoordinationMetrics = CoordinationMetrics::default();
    assert_eq!(metrics.cache_hit_rate_pct(), 0);
    let mut delta_a: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = delta_a
        .set_cache_read_tokens(anth_res.get_cache_read_tokens())
        .set_cache_creation_tokens(anth_res.get_cache_creation_tokens())
        .set_total_prompt_tokens(u64::from(anth_res.get_prompt_tokens()));
    metrics.merge_turn_delta(&delta_a);
    assert_eq!(metrics.cache_hit_rate_pct(), 70);
    let mut delta_b: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = delta_b
        .set_cache_read_tokens(oai_chat_res.get_cache_read_tokens())
        .set_total_prompt_tokens(u64::from(oai_chat_res.get_prompt_tokens()));
    metrics.merge_turn_delta(&delta_b);
    assert_eq!(metrics.get_cache_read_tokens(), 2200);
    assert_eq!(metrics.get_cache_creation_tokens(), 400);
    assert_eq!(metrics.get_total_prompt_tokens(), 3000);
    assert_eq!(metrics.cache_hit_rate_pct(), 73);
}

#[test]
fn render_euv_ui_tool_parses_webview_and_live_euv_app_and_emits_dynamic_ui_mounted_live() {
    let root: PathBuf = make_temp_dir("render-euv-ui-live");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    let all_tools: Vec<Value> = build_agent_tool_schemas_with_coordination(&[]);
    let ro_filter: ToolFilterOutcome = filter_tools_for_turn(
        &all_tools,
        AgentCoordinationRole::PlanReadOnly,
        "Open https://example.com",
        &[],
        &[],
    );
    assert!(ro_filter.get_tools().iter().any(|t: &Value| {
        t.pointer(JPTR_FUNCTION_NAME)
            .and_then(|v: &Value| v.as_str())
            == Some(TOOL_RENDER_EUV_UI)
    }));
    let webview_args: String = serde_json::json!({
        "openui": "title = \"Example Live WebView\"\nroot = WebView(\"https://example.com\", \"Example Live WebView\", 420, true)"
    })
    .to_string();
    let app_args: String = serde_json::json!({
        "openui": "title = \"Reactive Counter\"\nstate = { count: 1 }\nroot = Column([Heading(\"Count: {{state.count}}\", 2), Button(\"+1\", @Increment(\"count\", 1), \"primary\")])"
    })
    .to_string();
    let step_1: String = serde_json::json!({
        "choices": [{
            "message": {
                "role": "assistant",
                "content": "",
                "tool_calls": [
                    {
                        "id": "call_ui_1",
                        "type": "function",
                        "function": { "name": TOOL_RENDER_EUV_UI, "arguments": webview_args }
                    },
                    {
                        "id": "call_ui_2",
                        "type": "function",
                        "function": { "name": TOOL_RENDER_EUV_UI, "arguments": app_args }
                    }
                ]
            }
        }],
        "usage": { "prompt_tokens": 300, "completion_tokens": 50 }
    })
    .to_string();
    let step_2: String = serde_json::json!({
        "choices": [{
            "message": {
                "role": "assistant",
                "content": "Mounted live WebView and reactive counter app."
            }
        }],
        "usage": { "prompt_tokens": 420, "completion_tokens": 20 }
    })
    .to_string();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let srv_handle: JoinHandle<()> = spawn(move || {
        for body in [step_1, step_2].into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: String = read_http_request_body(&mut stream);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "ui-mock".to_string(),
        "UI Mock".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{addr}/v1"),
        "sk-ui".to_string(),
        "gpt-5".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut mounted_events: Vec<DynamicUiBlock> = Vec::new();
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Open https://example.com in webview and build a counter.".to_string(),
        )],
        (&[], None, None),
        (
            &mut charter,
            &bb,
            AgentCoordinationRole::PlanReadOnly,
            10,
            75,
        ),
        (
            &cancel,
            |ev: LlmStreamEvent| {
                if let LlmStreamEvent::DynamicUiMounted(block) = ev {
                    mounted_events.push(block);
                }
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("render_euv_ui coordinated turn");
    srv_handle.join().unwrap();
    assert_eq!(mounted_events.len(), 2);
    assert_eq!(turn.get_dynamic_blocks().len(), 2);
    assert_eq!(
        DynamicUiBlock::find_auto_open_webview(&mounted_events[0]),
        Some((
            "https://example.com".to_string(),
            "Example Live WebView".to_string()
        ))
    );
    assert!(matches!(
        &mounted_events[1],
        DynamicUiBlock::LiveEuvApp { title, .. } if title == "Reactive Counter"
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn multimodal_attachments_serialize_across_all_four_wire_apis_and_dynamic_http_get_fetches_loopback()
 {
    let mut user_msg: LlmChatMessage = LlmChatMessage::new(
        LlmMessageRole::User,
        "Describe this screenshot.".to_string(),
    );
    user_msg.set_attachments(vec![
        LlmMediaAttachment::new(
            "image/png".to_string(),
            "shot.png".to_string(),
            "iVBORw0KGgo=".to_string(),
            String::new(),
        ),
        LlmMediaAttachment::new(
            "text/plain".to_string(),
            "notes.txt".to_string(),
            String::new(),
            "important log line".to_string(),
        ),
    ]);
    let msgs: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "Vision assistant.".to_string()),
        user_msg,
    ];
    let oai_chat: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "o1".to_string(),
        "O1".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk".to_string(),
        "gpt-5".to_string(),
    );
    let (_, chat_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&oai_chat, &msgs, &[], false);
    let chat_parts: &[Value] = chat_body["messages"][1]["content"].as_array().unwrap();
    assert_eq!(chat_parts.len(), 2);
    assert!(
        chat_parts[0]["text"]
            .as_str()
            .unwrap()
            .contains("important log line")
    );
    assert_eq!(
        chat_parts[1]
            .pointer("/image_url/url")
            .and_then(|v: &Value| v.as_str()),
        Some("data:image/png;base64,iVBORw0KGgo=")
    );
    let oai_resp: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "o2".to_string(),
        "O2".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk".to_string(),
        "gpt-5".to_string(),
    );
    let (_, resp_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&oai_resp, &msgs, &[], false);
    let resp_parts: &[Value] = resp_body["input"][0]["content"].as_array().unwrap();
    assert_eq!(resp_parts[0]["type"].as_str(), Some(JVAL_INPUT_TEXT));
    assert_eq!(resp_parts[1]["type"].as_str(), Some(JVAL_INPUT_IMAGE));
    assert_eq!(
        resp_parts[1]["image_url"].as_str(),
        Some("data:image/png;base64,iVBORw0KGgo=")
    );
    let anth: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "a1".to_string(),
        "A1".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk".to_string(),
        "claude-sonnet-4-5".to_string(),
    );
    let (_, anth_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&anth, &msgs, &[], false);
    let anth_parts: &[Value] = anth_body["messages"][0]["content"].as_array().unwrap();
    assert_eq!(anth_parts[0]["type"].as_str(), Some(JVAL_IMAGE));
    assert_eq!(
        anth_parts[0]
            .pointer("/source/media_type")
            .and_then(|v: &Value| v.as_str()),
        Some("image/png")
    );
    assert_eq!(
        anth_parts[0]
            .pointer("/source/data")
            .and_then(|v: &Value| v.as_str()),
        Some("iVBORw0KGgo=")
    );
    let gem: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "g1".to_string(),
        "G1".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        "https://generativelanguage.googleapis.com/v1beta".to_string(),
        "gk".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let (_, gem_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&gem, &msgs, &[], false);
    let gem_parts: &[Value] = gem_body["contents"][0]["parts"].as_array().unwrap();
    assert_eq!(
        gem_parts[1]
            .pointer("/inlineData/mimeType")
            .and_then(|v: &Value| v.as_str()),
        Some("image/png")
    );
    assert_eq!(
        gem_parts[1]
            .pointer("/inlineData/data")
            .and_then(|v: &Value| v.as_str()),
        Some("iVBORw0KGgo=")
    );
    assert!(ProviderStepResponse::fetch_dynamic_ui_http_get("file:///etc/passwd").is_err());
    let (http_url, srv): (String, JoinHandle<()>) =
        spawn_mock_llm_server(vec![r#"{"status":"live","value":42}"#]);
    let fetched: String =
        ProviderStepResponse::fetch_dynamic_ui_http_get(&format!("{http_url}/data"))
            .expect("http get");
    srv.join().unwrap();
    assert_eq!(fetched, r#"{"status":"live","value":42}"#);
}

#[test]
fn prompt_cache_99_immutable_block0_and_stable_cache_key_across_vision_permission_and_skill_toggles()
 {
    let root: PathBuf = make_temp_dir("prompt-cache-99-block0");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-kv".to_string(),
        "OpenAI KV".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    let base_sys: Vec<LlmChatMessage> = ProviderStepResponse::compose_system_context_messages(
        &engine,
        Some("Be exact and deterministic."),
    );
    let base_block0: String = base_sys[0].get_content().clone();
    let mut base_convo: Vec<LlmChatMessage> = base_sys.clone();
    base_convo.push(LlmChatMessage::new(
        LlmMessageRole::User,
        "Audit prompt cache stability.".to_string(),
    ));
    let base_key: String = derive_prompt_cache_key(&profile, &base_convo);
    assert!(!base_key.is_empty());

    engine.set_screen_share_enabled(true);
    engine.set_camera_enabled(true);
    let _: CameraFacing = engine.flip_camera_facing();
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::PlanReadOnly,
    });
    let toggled_sys: Vec<LlmChatMessage> = ProviderStepResponse::compose_system_context_messages(
        &engine,
        Some("Be exact and deterministic."),
    );
    assert!(toggled_sys.len() >= 2);
    assert_eq!(toggled_sys[0].get_content(), &base_block0);
    assert!(!toggled_sys[0].get_content().contains("Live Screen Share"));
    assert!(
        !toggled_sys[0]
            .get_content()
            .contains(BUILTIN_PLAN_READONLY_NOTE)
    );
    assert!(toggled_sys[1].get_content().contains("Live Screen Share"));
    assert!(toggled_sys[1].get_content().contains("facing: back"));
    assert!(
        toggled_sys[1]
            .get_content()
            .contains(BUILTIN_PLAN_READONLY_NOTE)
    );

    let mut toggled_convo: Vec<LlmChatMessage> = toggled_sys;
    toggled_convo.push(LlmChatMessage::new(
        LlmMessageRole::User,
        "Audit prompt cache stability.".to_string(),
    ));
    let toggled_key: String = derive_prompt_cache_key(&profile, &toggled_convo);
    assert_eq!(toggled_key, base_key);
}

#[test]
fn prompt_cache_99_anthropic_four_breakpoint_rolling_cache_and_separate_volatile_system_block() {
    let anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "anth-4bp".to_string(),
        "Anthropic 4BP".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant".to_string(),
        "claude-sonnet-4-5".to_string(),
    );
    let tools: Vec<Value> = build_agent_tool_schemas();
    let mut asst_1: LlmChatMessage = LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
    asst_1.set_tool_calls(vec![LlmToolCall::new(
        "call_r1".to_string(),
        TOOL_READ_FILE.to_string(),
        r#"{"path":"Cargo.toml"}"#.to_string(),
    )]);
    let mut tool_1: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"ok":true,"step":1}"#.to_string());
    tool_1.set_tool_call_id("call_r1".to_string());
    tool_1.set_tool_name(TOOL_READ_FILE.to_string());
    let mut asst_2: LlmChatMessage = LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
    asst_2.set_tool_calls(vec![LlmToolCall::new(
        "call_r2".to_string(),
        TOOL_LIST_DIRECTORY.to_string(),
        r#"{"path":"src"}"#.to_string(),
    )]);
    let mut tool_2: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"ok":true,"step":2}"#.to_string());
    tool_2.set_tool_call_id("call_r2".to_string());
    tool_2.set_tool_name(TOOL_LIST_DIRECTORY.to_string());

    let convo_step2: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "Immutable Block 0".to_string()),
        LlmChatMessage::new(
            LlmMessageRole::System,
            "Volatile runtime notice: screen off".to_string(),
        ),
        LlmChatMessage::new(LlmMessageRole::User, "Run tool loop.".to_string()),
        asst_1,
        tool_1,
        asst_2,
        tool_2,
    ];
    let (_, body_a): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &anth_profile,
        &convo_step2,
        &tools,
        true,
    );
    assert_eq!(count_cache_control_markers(&body_a), 4);
    let sys_blocks_a: &[Value] = body_a
        .get(JKEY_SYSTEM)
        .and_then(|v: &Value| v.as_array())
        .expect("system blocks");
    assert_eq!(sys_blocks_a.len(), 2);
    assert_eq!(
        sys_blocks_a[0]
            .get(JKEY_TEXT)
            .and_then(|v: &Value| v.as_str()),
        Some("Immutable Block 0")
    );
    assert!(sys_blocks_a[0].get(JKEY_CACHE_CONTROL).is_none());
    assert_eq!(
        sys_blocks_a[1]
            .pointer("/cache_control/type")
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );

    let msgs_a: &[Value] = body_a
        .get(JKEY_MESSAGES)
        .and_then(|v: &Value| v.as_array())
        .expect("messages");
    assert_eq!(msgs_a.len(), 5);
    assert_eq!(
        msgs_a[2]
            .get(JKEY_CONTENT)
            .and_then(|v: &Value| v.as_array())
            .and_then(|arr: &Vec<Value>| arr.last())
            .and_then(|blk: &Value| blk.pointer("/cache_control/type"))
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );
    assert_eq!(
        msgs_a[4]
            .get(JKEY_CONTENT)
            .and_then(|v: &Value| v.as_array())
            .and_then(|arr: &Vec<Value>| arr.last())
            .and_then(|blk: &Value| blk.pointer("/cache_control/type"))
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );

    let mut convo_volatile_changed: Vec<LlmChatMessage> = convo_step2;
    let _: &mut LlmChatMessage = convo_volatile_changed[1]
        .set_content("Volatile runtime notice: screen ON, camera front".to_string());
    let (_, body_b): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &anth_profile,
        &convo_volatile_changed,
        &tools,
        true,
    );
    let sys_blocks_b: &[Value] = body_b
        .get(JKEY_SYSTEM)
        .and_then(|v: &Value| v.as_array())
        .expect("system blocks b");
    assert_eq!(sys_blocks_a[0], sys_blocks_b[0]);
    assert_eq!(body_a.get(JKEY_TOOLS), body_b.get(JKEY_TOOLS));
}

#[test]
fn prompt_cache_99_deterministic_canonical_tool_schema_ordering() {
    let plugin_z: PluginToolSpec = PluginToolSpec::new(
        "zeta_plugin_tool".to_string(),
        "Zeta tool".to_string(),
        "{}".to_string(),
        0,
    );
    let plugin_a: PluginToolSpec = PluginToolSpec::new(
        "alpha_plugin_tool".to_string(),
        "Alpha tool".to_string(),
        "{}".to_string(),
        0,
    );
    let schemas_1: Vec<Value> =
        build_agent_tool_schemas_with_coordination(&[plugin_z.clone(), plugin_a.clone()]);
    let schemas_2: Vec<Value> = build_agent_tool_schemas_with_coordination(&[plugin_a, plugin_z]);
    assert_eq!(schemas_1, schemas_2);
    let names: Vec<String> = schemas_1
        .iter()
        .filter_map(|v: &Value| {
            v.pointer(JPTR_FUNCTION_NAME)
                .and_then(|n: &Value| n.as_str())
                .map(str::to_string)
        })
        .collect();
    let mut sorted_names: Vec<String> = names.clone();
    sorted_names.sort();
    assert_eq!(names, sorted_names);
}

#[test]
fn prompt_cache_99_telemetry_hit_rate_across_anthropic_openai_deepseek_and_gemini() {
    let anth_json: Value = json!({
        "content": [{"type": "text", "text": "ok"}],
        "stop_reason": "end_turn",
        "usage": {
            "input_tokens": 100,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 9900,
            "output_tokens": 40
        }
    });
    let anth_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::AnthropicMessages,
        &anth_json,
    );
    assert_eq!(anth_resp.get_prompt_tokens(), 10_000);
    assert_eq!(anth_resp.get_cache_read_tokens(), 9_900);
    assert_eq!(anth_resp.get_cache_creation_tokens(), 0);

    let oai_json: Value = json!({
        "choices": [{"message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
        "usage": {
            "prompt_tokens": 10000,
            "completion_tokens": 50,
            "prompt_tokens_details": {"cached_tokens": 9900}
        }
    });
    let oai_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiChat,
        &oai_json,
    );
    assert_eq!(oai_resp.get_prompt_tokens(), 10_000);
    assert_eq!(oai_resp.get_cache_read_tokens(), 9_900);

    let deepseek_json: Value = json!({
        "choices": [{"message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
        "usage": {
            "prompt_tokens": 10000,
            "completion_tokens": 60,
            "prompt_cache_hit_tokens": 9900,
            "prompt_cache_miss_tokens": 100
        }
    });
    let ds_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiChat,
        &deepseek_json,
    );
    assert_eq!(ds_resp.get_prompt_tokens(), 10_000);
    assert_eq!(ds_resp.get_cache_read_tokens(), 9_900);

    let ds_sse: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}],\"usage\":{\"prompt_tokens\":10000,\"completion_tokens\":20,\"prompt_cache_hit_tokens\":9900}}\n\ndata: [DONE]\n\n";
    let mut ds_parser: ProviderSseStreamParser =
        ProviderSseStreamParser::new(ProviderWireApi::OpenAiChat);
    ds_parser.push_bytes(ds_sse.as_bytes(), &mut |_: bool, _: &str| {});
    let ds_stream_resp: ProviderStepResponse = ds_parser.finish(&mut |_: bool, _: &str| {});
    assert_eq!(ds_stream_resp.get_cache_read_tokens(), 9_900);

    let gem_json: Value = json!({
        "candidates": [{"content": {"parts": [{"text": "ok"}]}, "finishReason": "STOP"}],
        "usageMetadata": {
            "promptTokenCount": 10000,
            "candidatesTokenCount": 30,
            "cachedContentTokenCount": 9900
        }
    });
    let gem_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::GeminiGenerateContent,
        &gem_json,
    );
    assert_eq!(gem_resp.get_prompt_tokens(), 10_000);
    assert_eq!(gem_resp.get_cache_read_tokens(), 9_900);

    let mut ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = ev
        .set_timestamp_epoch_secs(1_735_000_000)
        .set_model_id("claude-sonnet-4-5".to_string())
        .set_provider_name("Anthropic".to_string())
        .set_prompt_tokens(u64::from(anth_resp.get_prompt_tokens()))
        .set_completion_tokens(u64::from(anth_resp.get_completion_tokens()))
        .set_total_tokens(
            u64::from(anth_resp.get_prompt_tokens()) + u64::from(anth_resp.get_completion_tokens()),
        )
        .set_cache_read_tokens(anth_resp.get_cache_read_tokens())
        .set_cache_creation_tokens(anth_resp.get_cache_creation_tokens())
        .set_success(true);
    let snap: AnalyticsDashboardSnapshot =
        aggregate_session_usage(&[ev], AnalyticsGranularity::Day, 1_735_000_100, None, 0);
    assert!((snap.get_cache_hit_rate_pct() - 99.0).abs() < 0.01);
}

#[test]
fn server_authoritative_cache_usage_parses_deepseek_proxy_and_sse_accurately() {
    let deepseek_json: Value = json!({
        "choices": [{"message": {"content": "ok"}, "finish_reason": "stop"}],
        "usage": {
            "prompt_tokens": 0,
            "completion_tokens": 12,
            "prompt_cache_hit_tokens": 800,
            "prompt_cache_miss_tokens": 200
        }
    });
    let ds_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiChat,
        &deepseek_json,
    );
    assert_eq!(ds_resp.get_prompt_tokens(), 1000);
    assert_eq!(ds_resp.get_cache_read_tokens(), 800);

    let proxy_json: Value = json!({
        "choices": [{"message": {"content": "ok"}, "finish_reason": "stop"}],
        "usage": {
            "prompt_tokens": 500,
            "completion_tokens": 10,
            "cache_read_input_tokens": 350,
            "cache_creation_input_tokens": 50
        }
    });
    let proxy_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiChat,
        &proxy_json,
    );
    assert_eq!(proxy_resp.get_prompt_tokens(), 500);
    assert_eq!(proxy_resp.get_cache_read_tokens(), 350);
    assert_eq!(proxy_resp.get_cache_creation_tokens(), 50);

    let responses_json: Value = json!({
        "status": "completed",
        "output_text": "done",
        "usage": {
            "input_tokens": 2000,
            "output_tokens": 40,
            "input_tokens_details": {
                "cached_tokens": 1500,
                "cache_creation_tokens": 100
            }
        }
    });
    let resp_api: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiResponses,
        &responses_json,
    );
    assert_eq!(resp_api.get_prompt_tokens(), 2000);
    assert_eq!(resp_api.get_cache_read_tokens(), 1500);
    assert_eq!(resp_api.get_cache_creation_tokens(), 100);

    let mut sse_parser: ProviderSseStreamParser =
        ProviderSseStreamParser::new(ProviderWireApi::AnthropicMessages);
    fn noop_delta(_: bool, _: &str) {}
    let mut noop: fn(bool, &str) = noop_delta;
    sse_parser.push_bytes(
        b"data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":100,\"cache_creation_input_tokens\":200,\"cache_read_input_tokens\":700}}}\n\n",
        &mut noop,
    );
    sse_parser.push_bytes(
        b"data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":25,\"cache_read_input_tokens\":750}}\n\n",
        &mut noop,
    );
    let sse_res: ProviderStepResponse = sse_parser.finish(&mut noop);
    assert_eq!(sse_res.get_cache_read_tokens(), 750);
    assert_eq!(sse_res.get_cache_creation_tokens(), 200);
    assert_eq!(sse_res.get_prompt_tokens(), 1050);
}

#[test]
fn static_system_env_block_populates_os_arch_shell_and_stays_cache_stable() {
    let root: PathBuf = make_temp_dir("sys-env-block");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let env_block: String = build_static_system_environment_block(&engine);
    assert!(env_block.contains(SYS_ENV_BLOCK_HEADER));
    assert!(env_block.contains(env::consts::OS));
    assert!(env_block.contains(env::consts::ARCH));
    assert!(env_block.contains("Default shell:"));
    assert!(env_block.contains("Path separator:"));
    assert!(env_block.contains("Workspace root:"));
    let win_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::Windows,
        PermissionMode::AutoSafe,
    );
    let win_env_block: String = build_static_system_environment_block(&win_engine);
    assert!(win_env_block.contains("powershell / cmd"));
    let ios_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::Ios,
        PermissionMode::AutoSafe,
    );
    let ios_env_block: String = build_static_system_environment_block(&ios_engine);
    assert!(ios_env_block.contains("sandboxed"));
    let sys_before: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, None);
    assert!(sys_before[0].get_content().contains(&env_block));

    engine.set_screen_share_enabled(true);
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::Yolo,
    });
    let sys_after: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_messages(&engine, None);
    assert_eq!(sys_before[0].get_content(), sys_after[0].get_content());

    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-env-kv".to_string(),
        "OpenAI Env KV".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    let mut convo_clean: Vec<LlmChatMessage> = sys_before.clone();
    convo_clean.push(LlmChatMessage::new(
        LlmMessageRole::User,
        "Run workspace tests.".to_string(),
    ));
    let mut convo_vision: Vec<LlmChatMessage> = sys_after;
    convo_vision.push(LlmChatMessage::new(
        LlmMessageRole::User,
        format!("Run workspace tests.\n\n{LIVE_SCREEN_SHARE_USER_HINT}"),
    ));
    assert_eq!(
        derive_prompt_cache_key(&profile, &convo_clean),
        derive_prompt_cache_key(&profile, &convo_vision),
    );

    let gw_json: Value = json!({
        "choices": [{"message": {"content": "ok"}, "finish_reason": "stop"}],
        "usage": {
            "prompt_tokens": 1200,
            "completion_tokens": 20,
            "prompt_tokens_details": {
                "cache_read_tokens": 960
            }
        }
    });
    let gw_resp: ProviderStepResponse = ProviderStepResponse::parse_provider_response_detailed(
        ProviderWireApi::OpenAiChat,
        &gw_json,
    );
    assert_eq!(gw_resp.get_prompt_tokens(), 1200);
    assert_eq!(gw_resp.get_cache_read_tokens(), 960);

    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn multi_step_turn_tracks_final_step_context_size_separately_from_cumulative_prompt_tokens() {
    let root: PathBuf = make_temp_dir("kv-last-step-ctx");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "pub fn a() -> u32 { 1 }\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let step_1: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c1","type":"function","function":{"name":"read_file","arguments":"{\"path\":\"src/a.rs\"}"}}]}}],"usage":{"prompt_tokens":10000,"completion_tokens":40,"prompt_tokens_details":{"cached_tokens":0}}}"#;
    let step_2: &str = r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c2","type":"function","function":{"name":"list_directory","arguments":"{\"path\":\"src\"}"}}]}}],"usage":{"prompt_tokens":11000,"completion_tokens":35,"prompt_tokens_details":{"cached_tokens":9800}}}"#;
    let step_3: &str = r#"{"choices":[{"message":{"role":"assistant","content":"Done inspecting src."}}],"usage":{"prompt_tokens":11500,"completion_tokens":50,"prompt_tokens_details":{"cached_tokens":10800}}}"#;
    let (mock_url, recorded, handle): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_recording_mock_llm_server(vec![step_1, step_2, step_3]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-last-step".to_string(),
        "OpenAI Last Step".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    let history: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "Inspect src/a.rs and list src.".to_string(),
    )];
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &history,
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Coordinator, 0, 80),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("coordinated turn");
    handle.join().expect("mock server");
    let raw_reqs: Vec<String> = recorded.blocking_read().clone();
    assert_eq!(raw_reqs.len(), 3);
    let req0: Value = from_str::<Value>(&raw_reqs[0]).expect("req 0");
    let req1: Value = from_str::<Value>(&raw_reqs[1]).expect("req 1");
    let req2: Value = from_str::<Value>(&raw_reqs[2]).expect("req 2");
    assert_eq!(req0.get(JKEY_TOOLS), req1.get(JKEY_TOOLS));
    assert_eq!(req1.get(JKEY_TOOLS), req2.get(JKEY_TOOLS));
    assert_eq!(
        req0.get(JKEY_PROMPT_CACHE_KEY),
        req2.get(JKEY_PROMPT_CACHE_KEY)
    );
    assert_eq!(turn.get_prompt_tokens(), 32_500);
    assert_eq!(turn.get_last_step_prompt_tokens(), 11_500);
    assert_eq!(turn.get_last_step_completion_tokens(), 50);
    assert_eq!(turn.get_cache_read_tokens(), 20_600);
    assert!(turn.get_coordination_metrics().cache_hit_rate_pct() >= 63);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn live_http11_chunked_sse_transport_streams_tokens_before_eof_and_handles_redirects() {
    let parsed_v4: ParsedStreamUrl =
        parse_stream_http_url("http://127.0.0.1:8080/v1/chat/completions?foo=1")
            .expect("parse http url");
    assert!(!parsed_v4.is_https);
    assert_eq!(parsed_v4.host, "127.0.0.1");
    assert_eq!(parsed_v4.port, 8080);
    assert_eq!(parsed_v4.host_header, "127.0.0.1:8080");
    assert_eq!(parsed_v4.path_and_query, "/v1/chat/completions?foo=1");
    let parsed_v6: ParsedStreamUrl =
        parse_stream_http_url("https://[::1]/v1/messages").expect("parse ipv6 https");
    assert!(parsed_v6.is_https);
    assert_eq!(parsed_v6.host, "::1");
    assert_eq!(parsed_v6.port, 443);
    assert_eq!(parsed_v6.host_header, "[::1]");
    assert!(parse_stream_http_url("ftp://example.com/x").is_err());

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind live sse mock");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let chunk1_seen: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let chunk1_seen_srv: Arc<AtomicBool> = Arc::clone(&chunk1_seen);
    let srv_handle: JoinHandle<()> = spawn(move || {
        let (mut stream, _): (TcpStream, SocketAddr) = listener.accept().expect("accept");
        let _: String = drain_http_request(&mut stream);
        let head: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n";
        stream.write_all(head.as_bytes()).expect("write head");
        let sse1: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello \"}}]}\n\n";
        let frame1: String = format!("{:x}\r\n{sse1}\r\n", sse1.len());
        stream.write_all(frame1.as_bytes()).expect("write chunk 1");
        stream.flush().expect("flush chunk 1");
        let wait_start: Instant = Instant::now();
        while !chunk1_seen_srv.load(Ordering::Acquire)
            && wait_start.elapsed() < Duration::from_secs(3)
        {
            sleep(Duration::from_millis(10));
        }
        let sse2: &str =
            "data: {\"choices\":[{\"delta\":{\"content\":\"live!\"}}]}\n\ndata: [DONE]\n\n";
        let frame2: String = format!("{:x}\r\n{sse2}\r\n0\r\n\r\n", sse2.len());
        stream.write_all(frame2.as_bytes()).expect("write chunk 2");
        stream.flush().expect("flush chunk 2");
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "live-sse".to_string(),
        "Live SSE".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-live".to_string(),
        "gpt-5".to_string(),
    );
    let client: HttpClient = build_llm_http_client(10);
    let cancel: AtomicBool = AtomicBool::new(false);
    let msgs: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "Say hello live".to_string(),
    )];
    let mut received: Vec<String> = Vec::new();
    let step: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-live",
        &msgs,
        &[],
        (true, &cancel),
        &mut |is_reasoning: bool, slice: &str| {
            if !is_reasoning {
                received.push(slice.to_string());
                if slice.contains("Hello ") {
                    chunk1_seen.store(true, Ordering::Release);
                }
            }
        },
    )
    .expect("live streaming call");
    srv_handle.join().expect("join server");
    assert!(
        chunk1_seen.load(Ordering::Acquire),
        "chunk 1 must arrive live before server transmits chunk 2"
    );
    assert_eq!(received.concat(), "Hello live!");
    assert_eq!(step.get_text(), "Hello live!");

    let json_listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind json mock");
    let json_addr: SocketAddr = json_listener.local_addr().expect("json addr");
    let json_srv: JoinHandle<()> = spawn(move || {
        for req_idx in 0..3_usize {
            let (mut s, _): (TcpStream, SocketAddr) = json_listener.accept().expect("accept");
            let _: String = drain_http_request(&mut s);
            let resp: String = match req_idx {
                0 => "HTTP/1.1 307 Temporary Redirect\r\nLocation: /v1/final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                1 => {
                    let body: &str = r#"{"choices":[{"message":{"role":"assistant","content":"json-fallback-ok"}}]}"#;
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                }
                _ => {
                    let body: &str = r#"{"error":{"message":"rate limited"}}"#;
                    format!(
                        "HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                }
            };
            s.write_all(resp.as_bytes()).expect("write resp");
            s.flush().expect("flush resp");
        }
    });
    let json_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "live-json".to_string(),
        "Live JSON".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{json_addr}/v1"),
        "sk-live".to_string(),
        "gpt-5".to_string(),
    );
    let mut fallback_chunks: Vec<String> = Vec::new();
    let fb_step: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &json_profile,
        "sk-live",
        &msgs,
        &[],
        (true, &cancel),
        &mut |_: bool, slice: &str| {
            fallback_chunks.push(slice.to_string());
        },
    )
    .expect("redirect + json fallback");
    assert_eq!(fb_step.get_text(), "json-fallback-ok");
    assert_eq!(fallback_chunks.concat(), "json-fallback-ok");
    let err_res: Result<ProviderStepResponse, String> = call_provider_once_streaming_dispatch(
        &client,
        &json_profile,
        "sk-live",
        &msgs,
        &[],
        (true, &cancel),
        &mut |_: bool, _: &str| {},
    );
    assert!(err_res.is_err());
    assert!(err_res.unwrap_err().contains("429"));
    json_srv.join().expect("join json srv");
}

#[test]
fn prompt_cache_key_and_prefixes_remain_invariant_across_compact_and_thinking_effort() {
    let mut oai_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-cache".to_string(),
        "OpenAI Cache".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    let pre_compact: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(
            LlmMessageRole::System,
            "Immutable static system prefix".to_string(),
        ),
        LlmChatMessage::new(LlmMessageRole::System, "Dynamic skills: A".to_string()),
        LlmChatMessage::new(LlmMessageRole::User, "Original first turn".to_string()),
    ];
    let post_compact: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(
            LlmMessageRole::System,
            "Immutable static system prefix".to_string(),
        ),
        LlmChatMessage::new(LlmMessageRole::System, "Dynamic skills: B".to_string()),
        LlmChatMessage::new(
            LlmMessageRole::User,
            "[Compacted Summary] Archived 12 turns.".to_string(),
        ),
    ];
    let key_before: String = derive_prompt_cache_key(&oai_profile, &pre_compact);
    let key_after_compact: String = derive_prompt_cache_key(&oai_profile, &post_compact);
    assert_eq!(key_before, key_after_compact);
    let _: Option<Value> = oai_profile
        .get_mut_request_params()
        .insert("reasoning_effort".to_string(), json!("high"));
    let key_high_effort: String = derive_prompt_cache_key(&oai_profile, &post_compact);
    assert_eq!(key_before, key_high_effort);

    let (_, oai_body_a): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&oai_profile, &pre_compact, &[], true);
    let (_, oai_body_b): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &oai_profile,
        &post_compact,
        &[],
        true,
    );
    assert_eq!(
        oai_body_a.pointer("/messages/0"),
        oai_body_b.pointer("/messages/0"),
        "leading static system message must remain byte-identical across dynamic context and /compact"
    );

    let mut anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "anth-cache".to_string(),
        "Anthropic Cache".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant".to_string(),
        "claude-sonnet-4".to_string(),
    );
    let _: Option<Value> = anth_profile
        .get_mut_request_params()
        .insert("max_tokens".to_string(), json!(16_384));
    let _: Option<Value> = anth_profile.get_mut_request_params().insert(
        "thinking".to_string(),
        json!({"type": "enabled", "budget_tokens": 12_288}),
    );
    let (_, anth_body): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &anth_profile,
        &post_compact,
        &[],
        true,
    );
    assert_eq!(
        anth_body
            .pointer("/system/1/cache_control/type")
            .and_then(Value::as_str),
        Some(JVAL_EPHEMERAL)
    );
    assert_eq!(
        anth_body.pointer("/thinking/type").and_then(Value::as_str),
        Some("enabled")
    );
    assert_eq!(
        anth_body
            .pointer("/thinking/budget_tokens")
            .and_then(Value::as_u64),
        Some(12_288)
    );

    let mut resp_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "resp-cache".to_string(),
        "Responses Cache".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-test".to_string(),
        "o3".to_string(),
    );
    let _: Option<Value> = resp_profile
        .get_mut_request_params()
        .insert("reasoning.effort".to_string(), json!("medium"));
    let (_, resp_body): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &resp_profile,
        &post_compact,
        &[],
        true,
    );
    assert_eq!(
        resp_body
            .pointer("/reasoning/effort")
            .and_then(Value::as_str),
        Some("medium")
    );
}

#[test]
fn live_stream_url_parser_chunked_reader_and_cancel_edge_cases() {
    let parsed_def_https: ParsedStreamUrl =
        parse_stream_http_url("https://api.example.com").expect("https default port");
    assert!(parsed_def_https.is_https);
    assert_eq!(parsed_def_https.port, 443);
    assert_eq!(parsed_def_https.host_header, "api.example.com");
    assert_eq!(parsed_def_https.path_and_query, "/");

    let parsed_query: ParsedStreamUrl =
        parse_stream_http_url("http://127.0.0.1?foo=1").expect("query only");
    assert!(!parsed_query.is_https);
    assert_eq!(parsed_query.port, 80);
    assert_eq!(parsed_query.path_and_query, "/?foo=1");

    let parsed_v6_def: ParsedStreamUrl =
        parse_stream_http_url("https://[::1]/v1").expect("ipv6 default port");
    assert_eq!(parsed_v6_def.host_header, "[::1]");
    assert_eq!(parsed_v6_def.port, 443);

    assert!(parse_stream_http_url("ftp://example.com").is_err());
    assert!(parse_stream_http_url("http:///only-path").is_err());
    assert!(parse_stream_http_url("http://[::1").is_err());
    assert!(parse_stream_http_url("http://[::1]:bad/v1").is_err());
    assert!(parse_stream_http_url("http://example.com:bad/v1").is_err());
    assert!(parse_stream_http_url("http://:8080/v1").is_err());

    let chunked_data: &[u8] = b"5;ext=1\r\nHello\r\n0\r\nX-Trailer: 1\r\n\r\n";
    let mut reader: HttpChunkedReader<io::Cursor<&[u8]>> =
        HttpChunkedReader::new(io::Cursor::new(chunked_data));
    let mut decoded: String = String::new();
    let _: usize = reader.read_to_string(&mut decoded).expect("decode chunked");
    assert_eq!(decoded, "Hello");
    let mut zero_buf: [u8; 4] = [0_u8; 4];
    assert_eq!(reader.read(&mut zero_buf).expect("eof read"), 0);

    let mut bad_hex: HttpChunkedReader<io::Cursor<&[u8]>> =
        HttpChunkedReader::new(io::Cursor::new(b"ZZZZ\r\nabc\r\n".as_slice()));
    let mut scratch: Vec<u8> = Vec::new();
    assert!(bad_hex.read_to_end(&mut scratch).is_err());

    let mut eof_chunk: HttpChunkedReader<io::Cursor<&[u8]>> =
        HttpChunkedReader::new(io::Cursor::new(b"".as_slice()));
    assert_eq!(eof_chunk.read(&mut zero_buf).expect("empty eof"), 0);

    let cancel_now: AtomicBool = AtomicBool::new(true);
    let mut cancel_reader: CancelAwareStreamReader<'_, io::Cursor<&[u8]>> =
        CancelAwareStreamReader {
            inner: io::Cursor::new(b"abc".as_slice()),
            cancel_flag: &cancel_now,
            idle_timeout: Duration::from_secs(1),
        };
    assert_eq!(cancel_reader.read(&mut zero_buf).expect("cancelled"), 0);

    let cancel_flag: AtomicBool = AtomicBool::new(false);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind relative redirect");
    let addr: SocketAddr = listener.local_addr().expect("addr");
    let srv: JoinHandle<()> = spawn(move || {
        for idx in 0..2_usize {
            let (mut s, _): (TcpStream, SocketAddr) = listener.accept().expect("accept");
            let _: String = drain_http_request(&mut s);
            let resp: &str = if idx == 0 {
                "HTTP/1.1 302 Found\r\nLocation: next/step\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            } else {
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"rel-ok\"}}]}\n\n"
            };
            s.write_all(resp.as_bytes()).expect("write");
            s.flush().expect("flush");
        }
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "rel-redir".to_string(),
        "Rel Redir".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-rel".to_string(),
        "gpt-5".to_string(),
    );
    let client: HttpClient = build_llm_http_client(5);
    let msgs: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "ping".to_string(),
    )];
    let res: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-rel",
        &msgs,
        &[],
        (true, &cancel_flag),
        &mut |_: bool, _: &str| {},
    )
    .expect("relative redirect + non-chunked sse");
    assert_eq!(res.get_text(), "rel-ok");
    srv.join().expect("join rel srv");

    let cancelled_res: Result<ProviderStepResponse, String> = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-rel",
        &msgs,
        &[],
        (true, &cancel_now),
        &mut |_: bool, _: &str| {},
    );
    assert!(cancelled_res.is_err());
}

#[test]
fn live_stream_http_edge_cases_and_non_stream_fallback_paths() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind edge srv");
    let addr: SocketAddr = listener.local_addr().expect("edge addr");
    let json_with_reasoning: &str =
        r#"{"choices":[{"message":{"reasoning_content":"step-1","content":"final-ok"}}]}"#;
    let chunked_json_body: String = format!(
        "{:x}\r\n{}\r\n0\r\n\r\n",
        json_with_reasoning.len(),
        json_with_reasoning
    );
    let plain_sse_body: &str =
        "data: {\"choices\":[{\"delta\":{\"content\":\"sniff-sse\"}}]}\n\ndata: [DONE]\n\n";
    let redirect_target: String = format!("http://{addr}/v1/loop");
    let responses: Vec<String> = vec![
        format!(
            "HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{chunked_json_body}"
        ),
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n{plain_sse_body}"
        ),
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 3\r\nConnection: close\r\n\r\n   ".to_string(),
        "HTTP/1.1 500 Internal Server Error\r\nContent-Type: text/plain\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\nboom\r\n0\r\n\r\n".to_string(),
        String::new(),
        "NOTHTTP\r\n\r\n".to_string(),
        format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {redirect_target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {redirect_target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {redirect_target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {redirect_target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {redirect_target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {redirect_target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json_with_reasoning}",
            json_with_reasoning.len()
        ),
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{plain_sse_body}",
            plain_sse_body.len()
        ),
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{plain_sse_body}",
            plain_sse_body.len()
        ),
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 3\r\nConnection: close\r\n\r\n   ".to_string(),
    ];
    let srv: JoinHandle<()> = spawn(move || {
        for raw_resp in responses {
            let (mut stream, _): (TcpStream, SocketAddr) = listener.accept().expect("accept edge");
            let _: String = drain_http_request(&mut stream);
            if !raw_resp.is_empty() {
                let _: io::Result<()> = stream.write_all(raw_resp.as_bytes());
                let _: io::Result<()> = stream.flush();
            }
        }
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "edge-http".to_string(),
        "Edge HTTP".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-edge".to_string(),
        "gpt-5".to_string(),
    );
    let client: HttpClient = build_llm_http_client(5);
    let msgs: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "edge".to_string(),
    )];
    let cancel: AtomicBool = AtomicBool::new(false);

    let mut seen_reasoning: Vec<String> = Vec::new();
    let mut seen_text: Vec<String> = Vec::new();
    let r_chunked: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-edge",
        &msgs,
        &[],
        (true, &cancel),
        &mut |is_r: bool, s: &str| {
            if is_r {
                seen_reasoning.push(s.to_string());
            } else {
                seen_text.push(s.to_string());
            }
        },
    )
    .expect("100 continue + chunked json");
    assert_eq!(r_chunked.get_text(), "final-ok");
    assert_eq!(seen_reasoning, vec!["step-1".to_string()]);
    assert_eq!(seen_text, vec!["final-ok".to_string()]);

    let r_sniff: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-edge",
        &msgs,
        &[],
        (true, &cancel),
        &mut |_: bool, _: &str| {},
    )
    .expect("plain sse sniff");
    assert_eq!(r_sniff.get_text(), "sniff-sse");

    assert!(
        call_provider_once_streaming_dispatch(
            &client,
            &profile,
            "sk-edge",
            &msgs,
            &[],
            (true, &cancel),
            &mut |_: bool, _: &str| {},
        )
        .is_err()
    );
    assert!(
        call_provider_once_streaming_dispatch(
            &client,
            &profile,
            "sk-edge",
            &msgs,
            &[],
            (true, &cancel),
            &mut |_: bool, _: &str| {},
        )
        .is_err()
    );
    let r_chunked_err: String = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-edge",
        &msgs,
        &[],
        (true, &cancel),
        &mut |_: bool, _: &str| {},
    )
    .expect_err("chunked 500");
    assert!(r_chunked_err.contains("boom"));
    assert!(
        call_provider_once_streaming_dispatch(
            &client,
            &profile,
            "sk-edge",
            &msgs,
            &[],
            (true, &cancel),
            &mut |_: bool, _: &str| {},
        )
        .is_err()
    );
    assert!(
        call_provider_once_streaming_dispatch(
            &client,
            &profile,
            "sk-edge",
            &msgs,
            &[],
            (true, &cancel),
            &mut |_: bool, _: &str| {},
        )
        .is_err()
    );
    let r_redir_loop: Result<ProviderStepResponse, String> = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-edge",
        &msgs,
        &[],
        (true, &cancel),
        &mut |_: bool, _: &str| {},
    );
    assert!(r_redir_loop.is_err());

    let mut non_stream_r: Vec<String> = Vec::new();
    let mut non_stream_t: Vec<String> = Vec::new();
    let r_ns_json: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-edge",
        &msgs,
        &[],
        (false, &cancel),
        &mut |is_r: bool, s: &str| {
            if is_r {
                non_stream_r.push(s.to_string());
            } else {
                non_stream_t.push(s.to_string());
            }
        },
    )
    .expect("non-stream json");
    assert_eq!(r_ns_json.get_text(), "final-ok");
    assert_eq!(non_stream_r, vec!["step-1".to_string()]);
    assert_eq!(non_stream_t, vec!["final-ok".to_string()]);

    let r_ns_sse: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-edge",
        &msgs,
        &[],
        (false, &cancel),
        &mut |_: bool, _: &str| {},
    )
    .expect("non-stream sse content-type");
    assert_eq!(r_ns_sse.get_text(), "sniff-sse");

    let r_ns_sniff: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-edge",
        &msgs,
        &[],
        (false, &cancel),
        &mut |_: bool, _: &str| {},
    )
    .expect("non-stream sse sniff");
    assert_eq!(r_ns_sniff.get_text(), "sniff-sse");

    assert!(
        call_provider_once_streaming_dispatch(
            &client,
            &profile,
            "sk-edge",
            &msgs,
            &[],
            (false, &cancel),
            &mut |_: bool, _: &str| {},
        )
        .is_err()
    );
    assert!(
        call_provider_once_streaming_dispatch(
            &client,
            &profile,
            "sk-edge",
            &msgs,
            &[],
            (false, &cancel),
            &mut |_: bool, _: &str| {},
        )
        .is_err()
    );
    srv.join().expect("join edge srv");
}

fn spawn_status_recording_mock_server(
    responses: Vec<(u16, String)>,
) -> (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let recorded: Arc<RwLock<Vec<String>>> = Arc::new(RwLock::new(Vec::new()));
    let recorded_bg: Arc<RwLock<Vec<String>>> = Arc::clone(&recorded);
    let handle: JoinHandle<()> = spawn(move || {
        for (status, body) in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let req_body: String = read_http_request_body(&mut stream);
            recorded_bg.blocking_write().push(req_body);
            let reason: &str = match status {
                200 => "OK",
                400 => "Bad Request",
                401 => "Unauthorized",
                _ => "Error",
            };
            let resp: String = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (addr, recorded, handle)
}

#[test]
fn round9_p0_1_frozen_snapshot_freeze_after_first_response_and_four_wire_apis() {
    let root: PathBuf = make_temp_dir("r9-p01-root");
    let home: PathBuf = make_temp_dir("r9-p01-home");
    let alpha_dir: PathBuf = root.join(".agents/skills/alpha-skill");
    fs::create_dir_all(&alpha_dir).unwrap();
    fs::write(
        alpha_dir.join("SKILL.md"),
        "---\nname: alpha-skill\ndescription: Alpha v1 desc\n---\nAlpha body v1",
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let ok_turn: String = json!({
        "choices": [{"message": {"role": "assistant", "content": "Frozen OK"}}],
        "usage": {"prompt_tokens": 120, "completion_tokens": 15}
    })
    .to_string();
    let (mock_url, recorded, srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                401,
                json!({"error": {"message": "invalid api key"}}).to_string(),
            ),
            (200, ok_turn.clone()),
            (200, ok_turn),
        ]);
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r9-oai".to_string(),
        "R9 OAI".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-r9".to_string(),
        "gpt-5".to_string(),
    );
    assert!(
        ProviderStepResponse::derive_prompt_cache_key_for_epoch(&profile, &[], 1, 99).is_empty()
    );
    let plugin_tool: PluginToolSpec = PluginToolSpec::new(
        "demo_ext_tool".to_string(),
        "Demo external plugin tool".to_string(),
        json!({"type": "object", "properties": {}}).to_string(),
        0,
    );
    let cancel: AtomicBool = AtomicBool::new(false);
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let mut charter: TaskCharter = TaskCharter::default();
    let mut failed_events: Vec<FrozenPromptSnapshot> = Vec::new();
    let err_res: Result<LlmAgentTurnResult, String> =
        ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
            &engine,
            &profile,
            &[LlmChatMessage::new(LlmMessageRole::User, "hi".to_string())],
            (slice::from_ref(&plugin_tool), Some("Persona v1"), None),
            (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
            None,
            (
                &cancel,
                |ev: LlmStreamEvent| {
                    if let LlmStreamEvent::PromptEpochRefreshed(snap) = ev {
                        failed_events.push(*snap);
                    }
                },
                |_: &PluginToolCallRequest| None,
            ),
        );
    assert!(err_res.is_err());
    assert!(failed_events.is_empty());
    let beta_dir: PathBuf = root.join(".agents/skills/beta-skill");
    fs::create_dir_all(&beta_dir).unwrap();
    fs::write(
        beta_dir.join("SKILL.md"),
        "---\nname: beta-skill\ndescription: Beta before freeze\n---\nBeta body",
    )
    .unwrap();
    let mut committed_events: Vec<FrozenPromptSnapshot> = Vec::new();
    let turn1: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "turn 1".to_string(),
        )],
        (&[plugin_tool], Some("Persona v1"), None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        None,
        (
            &cancel,
            |ev: LlmStreamEvent| {
                if let LlmStreamEvent::PromptEpochRefreshed(snap) = ev {
                    committed_events.push(*snap);
                }
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("turn 1 succeeds");
    assert_eq!(committed_events.len(), 1);
    assert_eq!(turn1.get_model_request_count(), 1);
    assert_eq!(turn1.get_retry_count(), 0);
    assert_eq!(turn1.get_prompt_epoch(), 1);
    let frozen: FrozenPromptSnapshot = turn1
        .try_get_committed_prompt_snapshot()
        .expect("committed snapshot")
        .clone();
    assert!(!frozen.get_is_pending_freeze());
    assert_eq!(frozen.get_prompt_epoch(), 1);
    assert!(frozen.get_frozen_skill_ids().contains("beta-skill"));
    assert!(
        frozen
            .get_frozen_context_system()
            .contains("Beta before freeze")
    );
    let gamma_dir: PathBuf = root.join(".agents/skills/gamma-skill");
    fs::create_dir_all(&gamma_dir).unwrap();
    fs::write(
        gamma_dir.join("SKILL.md"),
        "---\nname: gamma-skill\ndescription: Gamma after freeze\n---\nGamma body",
    )
    .unwrap();
    let mut turn2_events: usize = 0;
    let turn2: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
        &engine,
        &profile,
        &[
            LlmChatMessage::new(LlmMessageRole::User, "turn 1".to_string()),
            LlmChatMessage::new(LlmMessageRole::Assistant, "Frozen OK".to_string()),
            LlmChatMessage::new(LlmMessageRole::User, "turn 2".to_string()),
        ],
        (&[], Some("Persona v2 mutated"), None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        Some(&frozen),
        (
            &cancel,
            |ev: LlmStreamEvent| {
                if matches!(ev, LlmStreamEvent::PromptEpochRefreshed(_)) {
                    turn2_events += 1;
                }
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("turn 2 succeeds");
    assert_eq!(turn2_events, 0);
    assert_eq!(turn2.get_prompt_epoch(), 1);
    srv.join().unwrap();
    let reqs: Vec<Value> = recorded
        .blocking_read()
        .iter()
        .map(|raw: &String| from_str::<Value>(raw).unwrap())
        .collect();
    assert_eq!(reqs.len(), 3);
    assert_eq!(
        to_string(&reqs[1]["messages"][0]).unwrap(),
        to_string(&reqs[2]["messages"][0]).unwrap()
    );
    assert_eq!(
        to_string(&reqs[1]["messages"][1]).unwrap(),
        to_string(&reqs[2]["messages"][1]).unwrap()
    );
    assert_eq!(
        to_string(&reqs[1]["tools"]).unwrap(),
        to_string(&reqs[2]["tools"]).unwrap()
    );
    assert_eq!(reqs[1]["prompt_cache_key"], reqs[2]["prompt_cache_key"]);
    assert!(!to_string(&reqs[2]).unwrap().contains("gamma-skill"));
    let sys_msgs: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_from_snapshot(&frozen);
    let mut replay_a: Vec<LlmChatMessage> = sys_msgs.clone();
    replay_a.push(LlmChatMessage::new(LlmMessageRole::User, "u1".to_string()));
    let mut replay_b: Vec<LlmChatMessage> = sys_msgs;
    replay_b.push(LlmChatMessage::new(LlmMessageRole::User, "u1".to_string()));
    replay_b.push(LlmChatMessage::new(
        LlmMessageRole::Assistant,
        "a1".to_string(),
    ));
    replay_b.push(LlmChatMessage::new(LlmMessageRole::User, "u2".to_string()));
    let epoch_meta: Option<PromptEpochCacheKeyMeta> =
        Some((frozen.get_prompt_epoch(), frozen.get_prefix_fingerprint()));
    for wire_api in [
        ProviderWireApi::OpenAiChat,
        ProviderWireApi::OpenAiResponses,
        ProviderWireApi::AnthropicMessages,
        ProviderWireApi::GeminiGenerateContent,
    ] {
        let mut wp: ModelProviderProfile = profile.clone();
        let _: &mut ModelProviderProfile = wp.set_wire_api(wire_api);
        let (_, pa): (String, Value) =
            ProviderStepResponse::build_provider_request_payload_with_epoch(
                &wp,
                &replay_a,
                frozen.get_frozen_tool_schemas(),
                true,
                epoch_meta,
            );
        let (_, pb): (String, Value) =
            ProviderStepResponse::build_provider_request_payload_with_epoch(
                &wp,
                &replay_b,
                frozen.get_frozen_tool_schemas(),
                true,
                epoch_meta,
            );
        assert_eq!(
            to_string(&pa["tools"]).unwrap(),
            to_string(&pb["tools"]).unwrap()
        );
        match wire_api {
            ProviderWireApi::OpenAiChat => {
                assert_eq!(pa["messages"][0], pb["messages"][0]);
                assert_eq!(pa["messages"][1], pb["messages"][1]);
                assert_eq!(pa["prompt_cache_key"], pb["prompt_cache_key"]);
            }
            ProviderWireApi::OpenAiResponses => {
                assert_eq!(pa["instructions"], pb["instructions"]);
                assert_eq!(pa["prompt_cache_key"], pb["prompt_cache_key"]);
            }
            ProviderWireApi::AnthropicMessages => {
                assert_eq!(pa["system"], pb["system"]);
                assert_eq!(count_cache_control_markers(&pb), 4);
                let sys_arr: &[Value] = pb["system"].as_array().unwrap();
                assert!(sys_arr[0].get(JKEY_CACHE_CONTROL).is_none());
                assert_eq!(
                    sys_arr
                        .last()
                        .unwrap()
                        .pointer("/cache_control/type")
                        .and_then(Value::as_str),
                    Some(JVAL_EPHEMERAL)
                );
            }
            ProviderWireApi::GeminiGenerateContent => {
                assert_eq!(pa["systemInstruction"], pb["systemInstruction"]);
            }
        }
    }
    let key_e1: String =
        ProviderStepResponse::derive_prompt_cache_key_for_epoch(&profile, &replay_a, 1, 100);
    let key_e2: String =
        ProviderStepResponse::derive_prompt_cache_key_for_epoch(&profile, &replay_a, 2, 100);
    let key_fp: String =
        ProviderStepResponse::derive_prompt_cache_key_for_epoch(&profile, &replay_a, 1, 200);
    assert_ne!(key_e1, key_e2);
    assert_ne!(key_e1, key_fp);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round9_p0_1_inner_http400_compaction_tool_search_mcp_invoke_and_removed_tool() {
    let root: PathBuf = make_temp_dir("r9-p01-400");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let mut many_plugins: Vec<PluginToolSpec> = Vec::with_capacity(70);
    for idx in 0..70_usize {
        many_plugins.push(PluginToolSpec::new(
            format!("mcp_srv_tool_{idx:03}"),
            format!("Deferred external tool number {idx}"),
            json!({"type": "object", "properties": {}}).to_string(),
            0,
        ));
    }
    let big_snap: FrozenPromptSnapshot = ProviderStepResponse::build_frozen_prompt_snapshot(
        &engine,
        &many_plugins,
        None,
        AgentCoordinationRole::Builder,
        (128_000, 1, false, 100),
    );
    assert!(big_snap.get_frozen_tool_schemas().len() < big_snap.get_frozen_catalog_schemas().len());
    assert!(
        big_snap
            .get_frozen_context_system()
            .contains("mcp_srv_tool_000")
    );
    let live_plugin: PluginToolSpec = PluginToolSpec::new(
        "github_list_issues".to_string(),
        "List repository issues".to_string(),
        json!({
            "type": "object",
            "properties": {
                "limit": {"type": "integer"},
                "open": {"type": "boolean"}
            },
            "required": ["limit"]
        })
        .to_string(),
        0,
    );
    let removed_plugin: PluginToolSpec = PluginToolSpec::new(
        "stale_mcp_tool".to_string(),
        "Removed after freeze".to_string(),
        json!({"type": "object", "properties": {}}).to_string(),
        0,
    );
    let frozen_with_two: FrozenPromptSnapshot = ProviderStepResponse::build_frozen_prompt_snapshot(
        &engine,
        &[live_plugin.clone(), removed_plugin],
        None,
        AgentCoordinationRole::Builder,
        (128_000, 1, false, 200),
    );
    let step_tools_call: String = json!({
        "choices": [{
            "message": {
                "role": "assistant",
                "content": "",
                "tool_calls": [
                    {
                        "id": "tc-search",
                        "type": "function",
                        "function": {
                            "name": TOOL_TOOL_SEARCH,
                            "arguments": json!({"query": "github_list_issues", "include_schemas": true}).to_string()
                        }
                    },
                    {
                        "id": "tc-invoke-ok",
                        "type": "function",
                        "function": {
                            "name": TOOL_MCP_INVOKE,
                            "arguments": json!({"tool": "github_list_issues", "arguments": {"limit": "42", "open": "true"}}).to_string()
                        }
                    },
                    {
                        "id": "tc-invoke-rm",
                        "type": "function",
                        "function": {
                            "name": TOOL_MCP_INVOKE,
                            "arguments": json!({"tool": "stale_mcp_tool", "arguments": {}}).to_string()
                        }
                    },
                    {
                        "id": "tc-direct-rm",
                        "type": "function",
                        "function": {
                            "name": "stale_mcp_tool",
                            "arguments": "{}"
                        }
                    }
                ]
            }
        }],
        "usage": {"prompt_tokens": 500, "completion_tokens": 40}
    })
    .to_string();
    let step_done: String = json!({
        "choices": [{"message": {"role": "assistant", "content": "Recovered"}}],
        "usage": {"prompt_tokens": 300, "completion_tokens": 10}
    })
    .to_string();
    let (mock_url, recorded, srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (200, step_tools_call),
            (
                400,
                json!({"error": {"message": "This model's maximum context length exceeded"}})
                    .to_string(),
            ),
            (200, step_done),
        ]);
    let delta_dir: PathBuf = root.join(".agents/skills/delta-skill");
    fs::create_dir_all(&delta_dir).unwrap();
    fs::write(
        delta_dir.join("SKILL.md"),
        "---\nname: delta-skill\ndescription: Delta loaded on 400 compact\n---\nDelta body",
    )
    .unwrap();
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r9-400".to_string(),
        "R9 400".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-r9".to_string(),
        "gpt-5".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let _: bool = charter.init_goal_if_empty("Keep mission anchor across HTTP 400");
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut refreshed_epochs: Vec<u64> = Vec::new();
    let mut coerced_seen: Option<Value> = None;
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
        &engine,
        &profile,
        &[
            LlmChatMessage::new(LlmMessageRole::User, "m1".to_string()),
            LlmChatMessage::new(LlmMessageRole::Assistant, "a1".to_string()),
            LlmChatMessage::new(LlmMessageRole::User, "m2".to_string()),
            LlmChatMessage::new(LlmMessageRole::Assistant, "a2".to_string()),
            LlmChatMessage::new(LlmMessageRole::User, "m3".to_string()),
        ],
        (&[live_plugin], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        Some(&frozen_with_two),
        (
            &cancel,
            |ev: LlmStreamEvent| {
                if let LlmStreamEvent::PromptEpochRefreshed(snap) = ev {
                    refreshed_epochs.push(snap.get_prompt_epoch());
                }
            },
            |req: &PluginToolCallRequest| {
                if req.get_tool_name() == "github_list_issues" {
                    coerced_seen = Some(from_str::<Value>(req.get_arguments_json()).unwrap());
                    Some(PluginToolCallResult::new(
                        true,
                        json!({"ok": true}).to_string(),
                    ))
                } else {
                    None
                }
            },
        ),
    )
    .expect("turn recovers from HTTP 400 overflow");
    srv.join().unwrap();
    let coerced: Value = coerced_seen.expect("live plugin invoked");
    assert_eq!(coerced["limit"], json!(42));
    assert_eq!(coerced["open"], json!(true));
    assert_eq!(refreshed_epochs, vec![2]);
    assert_eq!(turn.get_prompt_epoch(), 2);
    assert!(turn.get_retry_count() >= 1);
    assert!(turn.get_coordination_metrics().get_prompt_refresh_count() >= 1);
    let recs: &[AgentCallRecord] = turn.get_call_records();
    assert!(recs[0].get_output_text().contains("github_list_issues"));
    assert!(
        recs[2]
            .get_output_text()
            .contains(ERR_CODE_TOOL_UNAVAILABLE_PENDING_COMPACT)
    );
    assert!(
        recs[3]
            .get_output_text()
            .contains(ERR_CODE_TOOL_UNAVAILABLE_PENDING_COMPACT)
    );
    let reqs: Vec<Value> = recorded
        .blocking_read()
        .iter()
        .map(|raw: &String| from_str::<Value>(raw).unwrap())
        .collect();
    assert_eq!(reqs.len(), 3);
    assert!(
        !to_string(&reqs[1]["messages"][1])
            .unwrap()
            .contains("delta-skill")
    );
    assert_eq!(
        to_string(&reqs[0]["tools"]).unwrap(),
        to_string(&reqs[1]["tools"]).unwrap()
    );
    assert!(
        to_string(&reqs[2]["messages"][1])
            .unwrap()
            .contains("delta-skill")
    );
    assert_ne!(reqs[0]["prompt_cache_key"], reqs[2]["prompt_cache_key"]);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn round9_p0_1_load_skill_compact_json_without_cross_thread_mutation_and_p0_3_skill_budget() {
    let root: PathBuf = make_temp_dir("r9-p03-root");
    let home: PathBuf = make_temp_dir("r9-p03-home");
    let skill_dir: PathBuf = root.join(".agents/skills/clean-skill");
    let ref_dir: PathBuf = skill_dir.join("references");
    fs::create_dir_all(&ref_dir).unwrap();
    fs::write(ref_dir.join("guide.md"), "Guide content").unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: clean-skill\ndescription: Clean skill summary\n---\nOnly this body",
    )
    .unwrap();
    let other_dir: PathBuf = root.join(".agents/skills/secret-other");
    fs::create_dir_all(&other_dir).unwrap();
    fs::write(
        other_dir.join("SKILL.md"),
        "---\nname: secret-other\ndescription: Must not leak\n---\nUnrelated secret",
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    assert!(engine.progressive_snapshot().get_active_skills().is_empty());
    let call: LlmToolCall = LlmToolCall::new(
        "ls-1".to_string(),
        TOOL_LOAD_SKILL.to_string(),
        json!({"skill_id": "clean-skill"}).to_string(),
    );
    let (raw_out, mutated, apr): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &call);
    assert!(!mutated);
    assert!(apr.is_none());
    let parsed: Value = from_str::<Value>(&raw_out).unwrap();
    assert_eq!(parsed[JKEY_OK], json!(true));
    assert_eq!(parsed[JKEY_SKILL_ID], json!("clean-skill"));
    assert_eq!(parsed[JKEY_BODY_MARKDOWN], json!("Only this body"));
    assert!(parsed[JKEY_RESOURCE_PATHS].is_array());
    assert!(!raw_out.contains("secret-other"));
    assert!(!raw_out.contains("builtin_prompts"));
    assert!(engine.progressive_snapshot().get_active_skills().is_empty());
    let usage_path: PathBuf = home.join(AGENT_CONFIG_DIR_NAME).join(SKILL_USAGE_FILE_NAME);
    let loaded_usage: SkillUsageStore = DotAgentsSkillStore::load_usage_store(&usage_path);
    assert_eq!(
        loaded_usage
            .get_entries()
            .get("clean-skill")
            .map(SkillUsageEntry::get_use_count),
        Some(1)
    );
    let miss_call: LlmToolCall = LlmToolCall::new(
        "ls-miss".to_string(),
        TOOL_LOAD_SKILL.to_string(),
        json!({"skill_id": "nonexistent-skill"}).to_string(),
    );
    let (miss_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &miss_call);
    assert!(miss_out.contains(ERR_CODE_TOOL_UNAVAILABLE_PENDING_COMPACT));
    let _: PathBuf = DotAgentsSkillStore::default_usage_path();
    assert_eq!(
        DotAgentsSkillStore::skill_catalog_token_budget(128_000),
        2_560
    );
    assert_eq!(
        DotAgentsSkillStore::skill_catalog_token_budget(1_000_000),
        5_000
    );
    assert_eq!(DotAgentsSkillStore::skill_catalog_token_budget(0), 0);
    let long_cjk: String = "汉🚀".repeat(800);
    let trunc: String = DotAgentsSkillStore::truncate_utf8_chars(&long_cjk, SKILL_DESC_MAX_CHARS);
    assert_eq!(trunc.chars().count(), SKILL_DESC_MAX_CHARS);
    assert!(DotAgentsSkillStore::truncate_utf8_chars("abc", 0).is_empty());
    assert!(
        DotAgentsSkillStore::format_budgeted_skill_catalog(
            &[],
            &SkillUsageStore::default(),
            0,
            128_000
        )
        .is_empty()
    );
    let now_s: u64 = 1_760_000_000;
    let mut rank_store: SkillUsageStore = SkillUsageStore::default();
    rank_store.record_use("stale-skill", now_s - 180 * 86_400);
    rank_store.record_use("recent-skill", now_s);
    let custom_usage_path: PathBuf = root.join("custom-usage.json");
    DotAgentsSkillStore::save_usage_store(&custom_usage_path, &rank_store).unwrap();
    let mut s_always: SkillMetadata = SkillMetadata::new(
        "z-always".to_string(),
        "z-always".to_string(),
        "Always kept description".to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "a".to_string(),
    );
    let _: &mut SkillMetadata = s_always.set_activation(RuleActivationKind::AlwaysOn);
    let s_recent: SkillMetadata = SkillMetadata::new(
        "recent-skill".to_string(),
        "recent-skill".to_string(),
        "Recent desc".to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "b".to_string(),
    );
    let s_stale: SkillMetadata = SkillMetadata::new(
        "stale-skill".to_string(),
        "stale-skill".to_string(),
        "X".repeat(800),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "c".to_string(),
    );
    let lines: Vec<String> = DotAgentsSkillStore::format_budgeted_skill_catalog(
        &[s_stale, s_recent, s_always],
        &rank_store,
        now_s,
        3_000,
    );
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("- z-always"));
    assert!(lines[0].contains("Always kept description"));
    assert!(lines[1].starts_with("- recent-skill"));
    assert!(lines[2].starts_with("- stale-skill"));
    assert!(!lines[2].contains("XXXX"));
    let prog_clean: ProgressiveContextState = engine.progressive_snapshot();
    assert!(prog_clean.get_builtin_skills().is_empty());
    assert!(prog_clean.get_builtin_prompts().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round9_p0_4_edit_file_over_512k_read_file_ranges_search_count_and_spill() {
    let root: PathBuf = make_temp_dir("r9-p04-root");
    let big_body: String = format!(
        "TOP_MARKER_OLD\n{}\nEND_SENTINEL_600K\n",
        "a".repeat(600 * 1024)
    );
    fs::write(root.join("large.txt"), &big_body).unwrap();
    let huge_bytes: Vec<u8> = vec![b'x'; 17 * 1024 * 1024];
    fs::write(root.join("huge.txt"), &huge_bytes).unwrap();
    let ten_lines: String = (1..=10_usize)
        .map(|n: usize| format!("line-{n}"))
        .collect::<Vec<String>>()
        .join("\n");
    fs::write(root.join("lines.txt"), &ten_lines).unwrap();
    fs::write(root.join("bin.dat"), [0u8, 1, 2, 3]).unwrap();
    let many_hits: String = (1..=55_usize)
        .map(|n: usize| format!("needle_hit_{n}"))
        .collect::<Vec<String>>()
        .join("\n");
    fs::write(root.join("hits.txt"), &many_hits).unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let edit_ok: LlmToolCall = LlmToolCall::new(
        "e1".to_string(),
        TOOL_EDIT_FILE.to_string(),
        json!({"path": "large.txt", "old_text": "TOP_MARKER_OLD", "new_text": "TOP_MARKER_NEW"})
            .to_string(),
    );
    let (_, was_mut, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &edit_ok);
    assert!(was_mut);
    let after_large: String = fs::read_to_string(root.join("large.txt")).unwrap();
    assert!(after_large.starts_with("TOP_MARKER_NEW\n"));
    assert!(after_large.ends_with("END_SENTINEL_600K\n"));
    assert_eq!(after_large.len(), big_body.len());
    let edit_huge: LlmToolCall = LlmToolCall::new(
        "e2".to_string(),
        TOOL_EDIT_FILE.to_string(),
        json!({"path": "huge.txt", "old_text": "x", "new_text": "y"}).to_string(),
    );
    let (huge_out, huge_mut, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &edit_huge);
    assert!(!huge_mut);
    assert!(huge_out.contains("16 MiB"));
    assert_eq!(
        fs::metadata(root.join("huge.txt")).unwrap().len(),
        17 * 1024 * 1024
    );
    let read_slice: LlmToolCall = LlmToolCall::new(
        "r1".to_string(),
        TOOL_READ_FILE.to_string(),
        json!({"path": "lines.txt", "start_line": 3, "end_line": 5}).to_string(),
    );
    let (slice_raw, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &read_slice);
    let slice_val: Value = from_str::<Value>(&slice_raw).unwrap();
    assert_eq!(slice_val[JKEY_CONTENT], json!("line-3\nline-4\nline-5"));
    assert_eq!(slice_val[JKEY_TOTAL_LINES], json!(10));
    assert_eq!(slice_val[JKEY_REMAINING_LINES], json!(5));
    assert_eq!(slice_val[JKEY_TRUNCATED], json!(true));
    let read_past_eof: LlmToolCall = LlmToolCall::new(
        "r2".to_string(),
        TOOL_READ_FILE.to_string(),
        json!({"path": "lines.txt", "start_line": 50}).to_string(),
    );
    let (eof_raw, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &read_past_eof);
    let eof_val: Value = from_str::<Value>(&eof_raw).unwrap();
    assert_eq!(eof_val[JKEY_CONTENT], json!(""));
    assert_eq!(eof_val[JKEY_REMAINING_LINES], json!(0));
    let read_bin: LlmToolCall = LlmToolCall::new(
        "r3".to_string(),
        TOOL_READ_FILE.to_string(),
        json!({"path": "bin.dat", "start_line": 1}).to_string(),
    );
    let (bin_raw, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &read_bin);
    assert!(bin_raw.contains("Binary file"));
    let read_missing: LlmToolCall = LlmToolCall::new(
        "r4".to_string(),
        TOOL_READ_FILE.to_string(),
        json!({"path": "nope.txt", "start_line": 1}).to_string(),
    );
    let (miss_raw, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &read_missing);
    assert!(miss_raw.contains("\"ok\":false"));
    let search_call: LlmToolCall = LlmToolCall::new(
        "s1".to_string(),
        TOOL_SEARCH_FILES.to_string(),
        json!({"query": "needle_hit_"}).to_string(),
    );
    let (search_raw, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &search_call);
    let search_val: Value = from_str::<Value>(&search_raw).unwrap();
    assert_eq!(search_val[JKEY_MATCHES].as_array().unwrap().len(), 40);
    assert_eq!(search_val[JKEY_TOTAL_MATCHES], json!(55));
    assert_eq!(search_val[JKEY_TRUNCATED], json!(true));
    let empty_search: (Vec<String>, usize, bool) =
        WorkspaceTools::search_text_counted(&root, "   ", 10).unwrap();
    assert_eq!(empty_search, (Vec::new(), 0, false));
    let raw_big: String = format!("HEAD_{}_TAIL", "Z".repeat(2_000));
    assert_eq!(
        ProviderStepResponse::budget_tool_output(&raw_big, 0),
        raw_big
    );
    let tiny_budgeted: String = ProviderStepResponse::budget_tool_output(&raw_big, 120);
    assert!(tiny_budgeted.len() <= 240);
    assert!(tiny_budgeted.contains("truncated"));
    assert!(!tiny_budgeted.contains("full_output_path="));
    let budgeted: String = ProviderStepResponse::budget_tool_output(&raw_big, 512);
    let marker: &str = "full_output_path=";
    let start_pos: usize = budgeted.find(marker).expect("spill pointer") + marker.len();
    let rest: &str = &budgeted[start_pos..];
    let spill_str: &str = rest.split(';').next().unwrap().trim();
    let spilled_content: String = fs::read_to_string(spill_str).expect("read spill file");
    assert_eq!(spilled_content, raw_big);
    let _: Result<(), io::Error> = fs::remove_file(spill_str);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn round9_coverage_wrapup_mcp_invoke_pending_freeze_and_edge_helpers() {
    let root: PathBuf = make_temp_dir("r9-cov-root");
    let home: PathBuf = make_temp_dir("r9-cov-home");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let empty_key_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r9-empty-key".to_string(),
        "Empty Key".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:1/v1".to_string(),
        "sk-test".to_string(),
        "gpt-5".to_string(),
    );
    assert!(derive_prompt_cache_key(&empty_key_profile, &[]).is_empty());
    engine.set_screen_share_enabled(true);
    engine.set_camera_enabled(true);
    let _: CameraFacing = engine.set_camera_facing(CameraFacing::Back);
    let blank_plugin: PluginToolSpec = PluginToolSpec::new(
        "   ".to_string(),
        "Blank tool name".to_string(),
        json!({"type": "object", "properties": {}}).to_string(),
        0,
    );
    let prog_snap: ProgressiveContextState = engine.progressive_snapshot();
    let (fp_back, _, _, _): LivePromptStateTuple = snapshot_live_prompt_state(
        &engine,
        &prog_snap,
        slice::from_ref(&blank_plugin),
        Some("   "),
        AgentCoordinationRole::Builder,
    );
    let _: CameraFacing = engine.set_camera_facing(CameraFacing::Front);
    let (fp_front, _, _, _): LivePromptStateTuple = snapshot_live_prompt_state(
        &engine,
        &prog_snap,
        &[],
        None,
        AgentCoordinationRole::Builder,
    );
    assert_ne!(fp_back.get_vision_hash(), fp_front.get_vision_hash());
    engine.set_screen_share_enabled(false);
    engine.set_camera_enabled(false);
    let ghost_tool: PluginToolSpec = PluginToolSpec::new(
        "ghost_plugin_tool".to_string(),
        "Ghost external plugin tool".to_string(),
        json!({"type": "object", "properties": {}}).to_string(),
        0,
    );
    let gem_step_1: String = json!({
        "candidates": [{
            "content": {
                "role": "model",
                "parts": [{
                    "thoughtSignature": "sig-r9-mcp",
                    "functionCall": {
                        "name": TOOL_MCP_INVOKE,
                        "args": {
                            "tool": "ghost_plugin_tool",
                            "arguments": {}
                        }
                    }
                }]
            }
        }],
        "usageMetadata": {"promptTokenCount": 50, "candidatesTokenCount": 10}
    })
    .to_string();
    let gem_step_2: String = json!({
        "candidates": [{
            "content": {
                "role": "model",
                "parts": [{"text": "handled missing plugin"}]
            }
        }],
        "usageMetadata": {"promptTokenCount": 60, "candidatesTokenCount": 5}
    })
    .to_string();
    let (gem_url, gem_reqs, gem_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![(200, gem_step_1), (200, gem_step_2)]);
    let gem_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r9-gem".to_string(),
        "R9 Gemini".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        format!("{gem_url}/v1beta"),
        "sk-gem".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let mut pending_snap: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let _: &mut FrozenPromptSnapshot = pending_snap.set_prompt_epoch(4).set_is_pending_freeze(true);
    let mut gem_charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let gem_turn: LlmAgentTurnResult =
        ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
            &engine,
            &gem_profile,
            &[LlmChatMessage::new(
                LlmMessageRole::User,
                "invoke ghost".to_string(),
            )],
            (slice::from_ref(&ghost_tool), None, None),
            (&mut gem_charter, &bb, AgentCoordinationRole::Builder, 0, 80),
            Some(&pending_snap),
            (
                &cancel,
                |_: LlmStreamEvent| {},
                |_: &PluginToolCallRequest| None,
            ),
        )
        .expect("gemini pending freeze turn");
    gem_srv.join().unwrap();
    assert_eq!(gem_turn.get_prompt_epoch(), 4);
    let gem_recorded: Vec<String> = gem_reqs.blocking_read().clone();
    assert_eq!(gem_recorded.len(), 2);
    assert!(gem_recorded[1].contains(TOOL_ERR_UNAVAILABLE_PENDING_COMPACT));
    let wrap_step_limit: usize = 6;
    let mut wrap_responses: Vec<(u16, String)> = Vec::with_capacity(wrap_step_limit + 1);
    for idx in 0..wrap_step_limit {
        let content_str: &str = if idx == 0 { "step0" } else { "" };
        let reasoning_str: &str = if idx == 0 { "think0" } else { "" };
        let body: String = json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": content_str,
                    "reasoning_content": reasoning_str,
                    "tool_calls": [{
                        "id": format!("wc-{idx}"),
                        "type": "function",
                        "function": {
                            "name": TOOL_TOOL_SEARCH,
                            "arguments": json!({"query": format!("q{idx}")}).to_string()
                        }
                    }]
                }
            }],
            "usage": {"prompt_tokens": 100, "completion_tokens": 10}
        })
        .to_string();
        wrap_responses.push((200, body));
    }
    let wrap_final: String = json!({
        "choices": [{
            "message": {
                "role": "assistant",
                "content": "final wrapup",
                "reasoning_content": "final thought"
            }
        }],
        "usage": {
            "prompt_tokens": 200,
            "completion_tokens": 30,
            "prompt_tokens_details": {"cached_tokens": 150},
            "cache_creation_input_tokens": 12
        }
    })
    .to_string();
    wrap_responses.push((200, wrap_final));
    let (wrap_url, _, wrap_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(wrap_responses);
    let mut wrap_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r9-wrap".to_string(),
        "R9 Wrap".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{wrap_url}/v1"),
        "sk-wrap".to_string(),
        "gpt-5".to_string(),
    );
    let _: &mut ModelProviderProfile = wrap_profile.set_context_window(128_000);
    let mut frozen_empty_cat: FrozenPromptSnapshot =
        ProviderStepResponse::build_frozen_prompt_snapshot(
            &engine,
            &[],
            None,
            AgentCoordinationRole::Builder,
            (128_000, 2, false, 1_700_000_000_000),
        );
    let _: &mut FrozenPromptSnapshot = frozen_empty_cat.set_frozen_catalog_schemas(Vec::new());
    let mut wrap_charter: TaskCharter = TaskCharter::default();
    let mut wrap_limits: SubAgentTurnLimits = SubAgentTurnLimits::default();
    let _: &mut SubAgentTurnLimits = wrap_limits.set_max_tool_rounds(wrap_step_limit);
    let wrap_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_limits(
        &engine,
        &wrap_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "run until wrapup".to_string(),
        )],
        (&[], None, None),
        (
            &mut wrap_charter,
            &bb,
            AgentCoordinationRole::Builder,
            0,
            95,
        ),
        (Some(&frozen_empty_cat), Some(&wrap_limits)),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("wrapup turn");
    wrap_srv.join().unwrap();
    assert!(wrap_turn.get_assistant_markdown().contains("final wrapup"));
    assert!(wrap_turn.get_reasoning_content().contains("final thought"));
    assert_eq!(
        wrap_turn.get_model_request_count(),
        (wrap_step_limit + 1) as u32
    );
    assert!(wrap_turn.get_coordination_metrics().get_cache_read_tokens() >= 150);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round10_async_summarize_transcript_tools_and_subagent_limits() {
    let root: PathBuf = make_temp_dir("r10-llm-root");
    let home: PathBuf = make_temp_dir("r10-llm-home");
    let data_dir: PathBuf = home.join(AGENT_CONFIG_DIR_NAME);
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let (sum_url, _, sum_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"Concise handover summary"}}]})
                    .to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"   "}}]}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"X".repeat(2_000)}}]})
                    .to_string(),
            ),
        ]);
    let sum_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-sum".to_string(),
        "R10 Sum".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{sum_url}/v1"),
        "sk-sum".to_string(),
        "gpt-5-mini".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let _: bool = charter.update_goal("Summarize archived turns");
    let cancel: AtomicBool = AtomicBool::new(false);
    let older: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "Earlier fact XYZ".to_string(),
    )];
    let ok_sum: String = ProviderStepResponse::summarize_compaction_slice(
        &sum_profile,
        &older,
        &charter,
        256,
        &cancel,
    )
    .expect("valid summary");
    assert_eq!(ok_sum, "Concise handover summary");
    assert!(
        ProviderStepResponse::summarize_compaction_slice(
            &sum_profile,
            &older,
            &charter,
            256,
            &cancel
        )
        .is_err()
    );
    let cap_sum: String = ProviderStepResponse::summarize_compaction_slice(
        &sum_profile,
        &older,
        &charter,
        256,
        &cancel,
    )
    .expect("capped summary");
    assert!(cap_sum.ends_with("..."));
    sum_srv.join().unwrap();
    let _: ArchivedTranscriptSegment = SessionSnapshotStore::append_transcript_segment(
        &data_dir,
        "r10-tid",
        "manual",
        vec![ArchivedTranscriptEntry::new(
            0,
            "user".to_string(),
            "user".to_string(),
            String::new(),
            "remember secret_anchor_42".to_string(),
        )],
        500,
    )
    .unwrap();
    let (tr_url, tr_reqs, tr_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"ts1","type":"function","function":{"name":TOOL_TRANSCRIPT_SEARCH,"arguments":"{\"query\":\"secret_anchor_42\"}"}}]}}]}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"tr1","type":"function","function":{"name":TOOL_TRANSCRIPT_READ,"arguments":"{\"segment_id\":\"seg-1\"}"}}]}}]}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"found secret_anchor_42"}}]}).to_string(),
            ),
        ]);
    let tr_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-tr".to_string(),
        "R10 Tr".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{tr_url}/v1"),
        "sk-tr".to_string(),
        "gpt-5".to_string(),
    );
    let mut seed_snap: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let _: &mut FrozenPromptSnapshot = seed_snap
        .set_is_pending_freeze(true)
        .set_transcript_thread_id("r10-tid".to_string());
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let tr_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
        &engine,
        &tr_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "recall anchor".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        Some(&seed_snap),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("transcript retrieval turn");
    tr_srv.join().unwrap();
    assert!(
        tr_turn
            .get_assistant_markdown()
            .contains("secret_anchor_42")
    );
    assert!(tr_reqs.blocking_read()[1].contains("secret_anchor_42"));
    let (lim_url, lim_reqs, lim_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"l1","type":"function","function":{"name":TOOL_LIST_DIRECTORY,"arguments":"{}"}}]}}],"usage":{"prompt_tokens":20,"completion_tokens":10}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"l2","type":"function","function":{"name":TOOL_READ_FILE,"arguments":"{\"path\":\"missing.rs\"}"}}]}}],"usage":{"prompt_tokens":20,"completion_tokens":10}}).to_string(),
            ),
        ]);
    let lim_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-lim".to_string(),
        "R10 Lim".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{lim_url}/v1"),
        "sk-lim".to_string(),
        "gpt-5".to_string(),
    );
    let limits: SubAgentTurnLimits =
        SubAgentTurnLimits::new(vec![TOOL_READ_FILE.to_string()], 2, 10_000, 1);
    let lim_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_limits(
        &engine,
        &lim_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "work".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        (None, Some(&limits)),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("limited turn");
    lim_srv.join().unwrap();
    assert_eq!(lim_turn.get_model_request_count(), 2);
    let lim_req0: Value = from_str::<Value>(&lim_reqs.blocking_read()[0]).unwrap();
    assert_eq!(lim_req0[JKEY_TOOLS].as_array().unwrap().len(), 1);
    assert!(lim_reqs.blocking_read()[1].contains("tool_not_allowed"));
    let (bud_url, _, bud_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![(
            200,
            json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"b1","type":"function","function":{"name":TOOL_READ_FILE,"arguments":"{\"path\":\"x\"}"}}]}}],"usage":{"prompt_tokens":80,"completion_tokens":30}}).to_string(),
        )]);
    let bud_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-bud".to_string(),
        "R10 Bud".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{bud_url}/v1"),
        "sk-bud".to_string(),
        "gpt-5".to_string(),
    );
    let bud_limits: SubAgentTurnLimits = SubAgentTurnLimits::new(Vec::new(), 0, 100, 0);
    let bud_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_limits(
        &engine,
        &bud_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "work".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        (None, Some(&bud_limits)),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("budget turn");
    bud_srv.join().unwrap();
    assert_eq!(bud_turn.get_model_request_count(), 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round10_prompt_cache_prefix_stability_and_non_leading_system_across_four_wire_apis() {
    fn strip_cache_control(val: &Value) -> Value {
        match val {
            Value::Object(map) => {
                let mut out: Map<String, Value> = Map::new();
                for (k, v) in map.iter() {
                    if k != JKEY_CACHE_CONTROL {
                        let _: Option<Value> = out.insert(k.clone(), strip_cache_control(v));
                    }
                }
                Value::Object(out)
            }
            Value::Array(items) => Value::Array(items.iter().map(strip_cache_control).collect()),
            other => other.clone(),
        }
    }
    let root: PathBuf = make_temp_dir("r10-cache-wire");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let mut snap: FrozenPromptSnapshot = ProviderStepResponse::build_frozen_prompt_snapshot(
        &engine,
        &[],
        Some("Stable persona"),
        AgentCoordinationRole::Builder,
        (128_000, 1, false, 1_000),
    );
    let _: &mut FrozenPromptSnapshot = snap.set_transcript_thread_id("thread-alpha".to_string());
    let tools: &[Value] = snap.get_frozen_tool_schemas();
    let epoch_meta: Option<PromptEpochCacheKeyMeta> =
        Some((snap.get_prompt_epoch(), snap.get_prefix_fingerprint()));
    let base_sys: Vec<LlmChatMessage> =
        ProviderStepResponse::compose_system_context_from_snapshot(&snap);
    let mut steps: Vec<Vec<LlmChatMessage>> = Vec::new();
    let mut convo: Vec<LlmChatMessage> = base_sys.clone();
    convo.push(LlmChatMessage::new(
        LlmMessageRole::User,
        "Run 5 tool steps".to_string(),
    ));
    steps.push(convo.clone());
    let scripted_calls: [(&str, &str, &str); 4] = [
        (
            TOOL_TOOL_SEARCH,
            "c1",
            "{ \"limit\": 3, \"query\": \"sched\" }",
        ),
        (
            TOOL_MCP_INVOKE,
            "c2",
            "{ \"tool\": \"demo\", \"arguments\": { \"b\": 2, \"a\": 1 } }",
        ),
        (TOOL_EXPAND_TOOLSET, "c3", "{ \"domains\": \"schedule\" }"),
        (
            TOOL_UPDATE_TASK_CHARTER,
            "c4",
            "{ \"current_focus\": \"verify\", \"goal\": \"ship\" }",
        ),
    ];
    for (tool_name, call_id, raw_args) in scripted_calls.into_iter() {
        let mut assistant: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
        let _: &mut LlmChatMessage = assistant.set_tool_calls(vec![LlmToolCall::new(
            call_id.to_string(),
            tool_name.to_string(),
            raw_args.to_string(),
        )]);
        convo.push(assistant);
        let mut tool_msg: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Tool, "{\"ok\":true}".to_string());
        let _: &mut LlmChatMessage = tool_msg
            .set_tool_call_id(call_id.to_string())
            .set_tool_name(tool_name.to_string());
        convo.push(tool_msg);
        steps.push(convo.clone());
    }
    let mut wrapup: Vec<LlmChatMessage> = convo.clone();
    wrapup.push(LlmChatMessage::new(
        LlmMessageRole::User,
        "Summarize final progress.".to_string(),
    ));
    steps.push(wrapup);
    for wire_api in [
        ProviderWireApi::OpenAiChat,
        ProviderWireApi::OpenAiResponses,
        ProviderWireApi::AnthropicMessages,
        ProviderWireApi::GeminiGenerateContent,
    ] {
        let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
            "r10-w".to_string(),
            "R10 W".to_string(),
            wire_api,
            "https://example.invalid/v1".to_string(),
            "sk-r10".to_string(),
            "gpt-5".to_string(),
        );
        let (list_key, sys_key, block_key): (&str, Option<&str>, &str) = match wire_api {
            ProviderWireApi::OpenAiChat => ("messages", None, "content"),
            ProviderWireApi::OpenAiResponses => ("input", Some("instructions"), "content"),
            ProviderWireApi::AnthropicMessages => ("messages", Some("system"), "content"),
            ProviderWireApi::GeminiGenerateContent => {
                ("contents", Some("systemInstruction"), "parts")
            }
        };
        let mut prev_payload: Option<Value> = None;
        for history in steps.iter() {
            let (_, payload): (String, Value) = build_provider_request_payload_with_scope(
                &profile,
                history,
                tools,
                true,
                epoch_meta,
                Some("thread-alpha"),
            );
            assert!(payload.get("prompt_cache_retention").is_none());
            if let Some(ref prev) = prev_payload {
                assert_eq!(
                    to_string(&prev[JKEY_TOOLS]).unwrap(),
                    to_string(&payload[JKEY_TOOLS]).unwrap()
                );
                if let Some(sk) = sys_key {
                    assert_eq!(
                        to_string(&prev[sk]).unwrap(),
                        to_string(&payload[sk]).unwrap()
                    );
                }
                if matches!(
                    wire_api,
                    ProviderWireApi::OpenAiChat | ProviderWireApi::OpenAiResponses
                ) {
                    assert_eq!(prev[JKEY_PROMPT_CACHE_KEY], payload[JKEY_PROMPT_CACHE_KEY]);
                }
                let prev_list: &[Value] = prev[list_key].as_array().unwrap();
                let curr_list: &[Value] = payload[list_key].as_array().unwrap();
                assert!(curr_list.len() >= prev_list.len());
                if curr_list.len() == prev_list.len() {
                    for idx in 0..prev_list.len().saturating_sub(1) {
                        assert_eq!(
                            to_string(&strip_cache_control(&prev_list[idx])).unwrap(),
                            to_string(&strip_cache_control(&curr_list[idx])).unwrap()
                        );
                    }
                    let prev_blocks: &[Value] =
                        prev_list.last().unwrap()[block_key].as_array().unwrap();
                    let curr_blocks: &[Value] =
                        curr_list.last().unwrap()[block_key].as_array().unwrap();
                    assert!(curr_blocks.len() > prev_blocks.len());
                    for b_idx in 0..prev_blocks.len() {
                        assert_eq!(
                            to_string(&strip_cache_control(&prev_blocks[b_idx])).unwrap(),
                            to_string(&strip_cache_control(&curr_blocks[b_idx])).unwrap()
                        );
                    }
                } else {
                    for idx in 0..prev_list.len() {
                        assert_eq!(
                            to_string(&strip_cache_control(&prev_list[idx])).unwrap(),
                            to_string(&strip_cache_control(&curr_list[idx])).unwrap()
                        );
                    }
                }
            }
            prev_payload = Some(payload);
        }
        let mut with_mid_sys: Vec<LlmChatMessage> = steps[1].clone();
        with_mid_sys.push(LlmChatMessage::new(
            LlmMessageRole::System,
            "Mid-turn directive".to_string(),
        ));
        let (_, base_p): (String, Value) = build_provider_request_payload_with_scope(
            &profile,
            &steps[1],
            tools,
            true,
            epoch_meta,
            Some("thread-alpha"),
        );
        let (_, mid_p): (String, Value) = build_provider_request_payload_with_scope(
            &profile,
            &with_mid_sys,
            tools,
            true,
            epoch_meta,
            Some("thread-alpha"),
        );
        match wire_api {
            ProviderWireApi::OpenAiResponses => {
                assert_eq!(base_p["instructions"], mid_p["instructions"]);
                let last_item: &Value = mid_p["input"].as_array().unwrap().last().unwrap();
                assert_eq!(last_item["role"].as_str(), Some(JVAL_DEVELOPER));
                assert_eq!(last_item["content"].as_str(), Some("Mid-turn directive"));
            }
            ProviderWireApi::AnthropicMessages => {
                assert_eq!(base_p["system"], mid_p["system"]);
                assert!(
                    to_string(&mid_p["messages"])
                        .unwrap()
                        .contains(SYSTEM_NOTE_OPEN_TAG)
                );
            }
            ProviderWireApi::GeminiGenerateContent => {
                assert_eq!(base_p["systemInstruction"], mid_p["systemInstruction"]);
                assert!(
                    to_string(&mid_p["contents"])
                        .unwrap()
                        .contains(SYSTEM_NOTE_OPEN_TAG)
                );
            }
            ProviderWireApi::OpenAiChat => {
                assert_eq!(base_p["messages"][0], mid_p["messages"][0]);
                assert_eq!(base_p["messages"][1], mid_p["messages"][1]);
            }
        }
    }
    let anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-a".to_string(),
        "R10 A".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://example.invalid/v1".to_string(),
        "sk-a".to_string(),
        "claude-sonnet".to_string(),
    );
    let empty_anth_msgs: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "   ".to_string()),
        LlmChatMessage::new(LlmMessageRole::User, "   ".to_string()),
    ];
    let (_, anth_empty): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &anth_profile,
        &empty_anth_msgs,
        &[],
        true,
    );
    assert_eq!(count_cache_control_markers(&anth_empty), 0);
    let key_base: String =
        ProviderStepResponse::derive_prompt_cache_key_for_epoch(&anth_profile, &base_sys, 1, 77);
    let key_empty_tid: String =
        derive_prompt_cache_key_for_epoch_and_thread(&anth_profile, &base_sys, 1, 77, "   ");
    let key_t1: String =
        derive_prompt_cache_key_for_epoch_and_thread(&anth_profile, &base_sys, 1, 77, "t-1");
    let key_t2: String =
        derive_prompt_cache_key_for_epoch_and_thread(&anth_profile, &base_sys, 1, 77, "t-2");
    assert_eq!(key_base, key_empty_tid);
    assert_ne!(key_t1, key_base);
    assert_ne!(key_t1, key_t2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn round10_prompt_cache_key_http_400_and_422_fallback_and_prefix_break_telemetry() {
    assert!(is_prompt_cache_key_rejected_error(
        "Upstream HTTP 400 from `https://x`: Unknown parameter: 'prompt_cache_key'"
    ));
    assert!(is_prompt_cache_key_rejected_error(
        "Upstream HTTP 422 from `https://x`: Extra inputs are not permitted (prompt_cache_key)"
    ));
    assert!(!is_prompt_cache_key_rejected_error(
        "Upstream HTTP 400 from `https://x`: maximum context length exceeded"
    ));
    assert!(!is_prompt_cache_key_rejected_error(
        "Upstream HTTP 401 from `https://x`: invalid prompt_cache_key auth"
    ));
    let root: PathBuf = make_temp_dir("r10-cache-400");
    fs::write(root.join("a.rs"), "fn ok() {}\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let (url_400, reqs_400, srv_400): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                400,
                r#"{"error":{"message":"Unknown parameter: 'prompt_cache_key'"}}"#.to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"r1","type":"function","function":{"name":TOOL_READ_FILE,"arguments":"{ \"path\": \"./a.rs\" }"}}]}}],"usage":{"prompt_tokens":10000,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":0}}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"r2","type":"function","function":{"name":TOOL_EXPAND_TOOLSET,"arguments":"{ \"domains\": \"schedule\" }"}}]}}],"usage":{"prompt_tokens":11000,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":9800}}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"all done"}}],"usage":{"prompt_tokens":12000,"completion_tokens":10,"prompt_tokens_details":{"cached_tokens":2000}}}).to_string(),
            ),
        ]);
    let profile_400: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-400".to_string(),
        "R10 400".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{url_400}/v1"),
        "sk-400".to_string(),
        "gpt-5".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
        &engine,
        &profile_400,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "inspect".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        None,
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("turn succeeds after 400 fallback");
    srv_400.join().unwrap();
    let recorded: Vec<String> = reqs_400.blocking_read().clone();
    assert_eq!(recorded.len(), 4);
    let r0: Value = from_str::<Value>(&recorded[0]).unwrap();
    let r1: Value = from_str::<Value>(&recorded[1]).unwrap();
    let r2: Value = from_str::<Value>(&recorded[2]).unwrap();
    let r3: Value = from_str::<Value>(&recorded[3]).unwrap();
    assert!(r0.get(JKEY_PROMPT_CACHE_KEY).is_some());
    assert!(r1.get(JKEY_PROMPT_CACHE_KEY).is_none());
    assert!(r2.get(JKEY_PROMPT_CACHE_KEY).is_none());
    assert!(r3.get(JKEY_PROMPT_CACHE_KEY).is_none());
    assert!(recorded[3].contains(TOOL_TOOL_SEARCH));
    let m: &CoordinationMetrics = turn.get_coordination_metrics();
    assert_eq!(m.get_tool_calls_repaired(), 0);
    assert_eq!(m.get_cache_read_tokens(), 11_800);
    assert_eq!(m.get_total_prompt_tokens(), 33_000);
    assert_eq!(m.cache_hit_rate_pct(), 35);
    assert_eq!(m.get_cache_prefix_breaks(), 1);
    assert_eq!(
        m.get_cache_wasted_miss_tokens(),
        11_000 - CACHE_PREFIX_BREAK_ALIGN_SLACK_TOKENS - 2_000
    );
    assert_eq!(m.get_cache_local_prefix_breaks(), 0);
    let (url_422, reqs_422, srv_422): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                422,
                r#"{"detail":"Extra inputs are not permitted: prompt_cache_key"}"#.to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"ok 422"}}],"usage":{"prompt_tokens":100,"completion_tokens":5}}).to_string(),
            ),
        ]);
    let profile_422: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-422".to_string(),
        "R10 422".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{url_422}/v1"),
        "sk-422".to_string(),
        "gpt-5".to_string(),
    );
    let _: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
        &engine,
        &profile_422,
        &[LlmChatMessage::new(LlmMessageRole::User, "hi".to_string())],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        None,
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("turn succeeds after 422 fallback");
    srv_422.join().unwrap();
    let rec_422: Vec<String> = reqs_422.blocking_read().clone();
    assert_eq!(rec_422.len(), 2);
    assert!(
        from_str::<Value>(&rec_422[0])
            .unwrap()
            .get(JKEY_PROMPT_CACHE_KEY)
            .is_some()
    );
    assert!(
        from_str::<Value>(&rec_422[1])
            .unwrap()
            .get(JKEY_PROMPT_CACHE_KEY)
            .is_none()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn round10_prompt_cache_zero_breaks_at_ceiling_and_subagent_shares_parent_prefix() {
    let root: PathBuf = make_temp_dir("r10-cache-sub-root");
    let home: PathBuf = make_temp_dir("r10-cache-sub-home");
    fs::write(root.join("lib.rs"), "pub fn v() {}\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let (parent_url, parent_reqs, parent_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"p1","type":"function","function":{"name":TOOL_READ_FILE,"arguments":"{\"path\":\"lib.rs\"}"}}]}}],"usage":{"prompt_tokens":10000,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":0}}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"p2","type":"function","function":{"name":TOOL_LIST_DIRECTORY,"arguments":"{\"path\":\".\"}"}}]}}],"usage":{"prompt_tokens":11000,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":9800}}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"parent done"}}],"usage":{"prompt_tokens":11500,"completion_tokens":15,"prompt_tokens_details":{"cached_tokens":10800}}}).to_string(),
            ),
        ]);
    let parent_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-parent".to_string(),
        "R10 Parent".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{parent_url}/v1"),
        "sk-parent".to_string(),
        "gpt-5".to_string(),
    );
    let mut seed: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let _: &mut FrozenPromptSnapshot = seed
        .set_is_pending_freeze(true)
        .set_transcript_thread_id("thread-parent-1".to_string());
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let parent_turn: LlmAgentTurnResult =
        ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
            &engine,
            &parent_profile,
            &[LlmChatMessage::new(
                LlmMessageRole::User,
                "parent task".to_string(),
            )],
            (&[], None, None),
            (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
            Some(&seed),
            (
                &cancel,
                |_: LlmStreamEvent| {},
                |_: &PluginToolCallRequest| None,
            ),
        )
        .expect("parent turn");
    parent_srv.join().unwrap();
    let pm: &CoordinationMetrics = parent_turn.get_coordination_metrics();
    assert_eq!(pm.get_cache_prefix_breaks(), 0);
    assert_eq!(pm.get_cache_wasted_miss_tokens(), 0);
    assert_eq!(pm.get_cache_local_prefix_breaks(), 0);
    let parent_snap: FrozenPromptSnapshot = parent_turn
        .try_get_committed_prompt_snapshot()
        .expect("committed parent snapshot")
        .clone();
    let parent_req0: Value = from_str::<Value>(&parent_reqs.blocking_read()[0]).unwrap();
    let (child_url, child_reqs, child_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"c1","type":"function","function":{"name":TOOL_WRITE_FILE,"arguments":"{\"path\":\"x.rs\",\"content\":\"no\"}"}}]}}],"usage":{"prompt_tokens":10100,"completion_tokens":20,"prompt_tokens_details":{"cached_tokens":9900}}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"blocked as expected"}}],"usage":{"prompt_tokens":10300,"completion_tokens":15,"prompt_tokens_details":{"cached_tokens":10050}}}).to_string(),
            ),
        ]);
    let child_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-child".to_string(),
        "R10 Child".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{child_url}/v1"),
        "sk-child".to_string(),
        "gpt-5".to_string(),
    );
    let mut child_store: ModelConfigStore = ModelConfigStore::default();
    child_store.upsert_profile(child_profile, true).unwrap();
    let mut sub_profile: SubAgentProfile = SubAgentProfile::new(
        "rev-share".to_string(),
        "Reviewer Share".to_string(),
        "Reviewer".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let _: &mut SubAgentProfile = sub_profile.set_allowed_tools(vec![TOOL_READ_FILE.to_string()]);
    let contract: WorkContract = WorkContract::new(
        "sub-task-1".to_string(),
        "rev-share".to_string(),
        AgentCoordinationRole::Reviewer,
        "Audit lib.rs".to_string(),
    );
    let _report: HandoverReport = AsyncSubAgentScheduler::execute_work_contract_with_snapshot(
        &engine,
        &child_store,
        &sub_profile,
        &contract,
        &bb,
        Some(&parent_snap),
        &cancel,
    )
    .expect("child handover");
    child_srv.join().unwrap();
    let child_raw: Vec<String> = child_reqs.blocking_read().clone();
    assert_eq!(child_raw.len(), 2);
    let child_req0: Value = from_str::<Value>(&child_raw[0]).unwrap();
    assert_eq!(
        to_string(&parent_req0[JKEY_TOOLS]).unwrap(),
        to_string(&child_req0[JKEY_TOOLS]).unwrap()
    );
    assert_eq!(
        to_string(&parent_req0[JKEY_MESSAGES][0]).unwrap(),
        to_string(&child_req0[JKEY_MESSAGES][0]).unwrap()
    );
    assert_eq!(
        to_string(&parent_req0[JKEY_MESSAGES][1]).unwrap(),
        to_string(&child_req0[JKEY_MESSAGES][1]).unwrap()
    );
    assert_eq!(
        parent_req0[JKEY_PROMPT_CACHE_KEY],
        child_req0[JKEY_PROMPT_CACHE_KEY]
    );
    assert_eq!(child_req0[JKEY_MESSAGES].as_array().unwrap().len(), 3);
    assert_eq!(
        child_req0[JKEY_MESSAGES][2]["role"].as_str(),
        Some(JVAL_USER)
    );
    assert!(child_raw[1].contains(ERR_CODE_TOOL_NOT_ALLOWED));
    assert!(!root.join("x.rs").exists());
    let (other_url, other_reqs, other_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![(
            200,
            json!({"choices":[{"message":{"role":"assistant","content":"other"}}],"usage":{"prompt_tokens":100,"completion_tokens":5}}).to_string(),
        )]);
    let other_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-other".to_string(),
        "R10 Other".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{other_url}/v1"),
        "sk-other".to_string(),
        "gpt-5".to_string(),
    );
    let mut seed_other: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let _: &mut FrozenPromptSnapshot = seed_other
        .set_is_pending_freeze(true)
        .set_transcript_thread_id("thread-parent-2".to_string());
    let _: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
        &engine,
        &other_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "other task".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        Some(&seed_other),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("other turn");
    other_srv.join().unwrap();
    let other_req0: Value = from_str::<Value>(&other_reqs.blocking_read()[0]).unwrap();
    assert_ne!(
        parent_req0[JKEY_PROMPT_CACHE_KEY],
        other_req0[JKEY_PROMPT_CACHE_KEY]
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_llm_coverage_repair_wire_tails_compaction_and_subagent_mcp_invoke() {
    let (_, _, rep_empty): (Value, String, bool) =
        repair_tool_call_arguments_tracked(TOOL_READ_FILE, "   ");
    assert!(!rep_empty);
    let (_, _, rep_arr): (Value, String, bool) =
        repair_tool_call_arguments_tracked(TOOL_READ_FILE, "[1, 2, 3]");
    assert!(rep_arr);
    let tail_msgs: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(LlmMessageRole::System, "lead".to_string()),
        LlmChatMessage::new(LlmMessageRole::User, "hi".to_string()),
        LlmChatMessage::new(LlmMessageRole::Assistant, "ok".to_string()),
        LlmChatMessage::new(LlmMessageRole::System, "tail note".to_string()),
        LlmChatMessage::new(LlmMessageRole::System, "   ".to_string()),
        LlmChatMessage::new(LlmMessageRole::User, "   ".to_string()),
    ];
    let resp_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-resp".to_string(),
        "R10 Resp".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.example/v1".to_string(),
        "sk-resp".to_string(),
        "gpt-5".to_string(),
    );
    let (_, resp_payload): (String, Value) =
        build_provider_request_payload(&resp_profile, &tail_msgs, &[], false);
    assert!(resp_payload["input"].is_array());
    let anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-anth".to_string(),
        "R10 Anth".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.example/v1".to_string(),
        "sk-anth".to_string(),
        "claude-sonnet-4-5".to_string(),
    );
    let (_, anth_payload): (String, Value) =
        build_provider_request_payload(&anth_profile, &tail_msgs, &[], false);
    assert!(anth_payload["messages"].is_array());
    let gem_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-gem".to_string(),
        "R10 Gem".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        "https://api.example/v1beta".to_string(),
        "sk-gem".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let (_, gem_payload): (String, Value) =
        build_provider_request_payload(&gem_profile, &tail_msgs, &[], false);
    let gem_contents: &Vec<Value> = gem_payload["contents"].as_array().unwrap();
    assert!(gem_contents.iter().any(|entry: &Value| {
        entry["role"].as_str() == Some(JVAL_USER)
            && to_string(entry).unwrap_or_default().contains("tail note")
    }));
    let root: PathBuf = make_temp_dir("r10-llm-cov-root");
    let home: PathBuf = make_temp_dir("r10-llm-cov-home");
    fs::write(root.join("ok.rs"), "pub fn ok() {}\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let enforce_os: bool = SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced();
    if !enforce_os {
        let mut pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(pol);
    }
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut charter: TaskCharter = TaskCharter::default();
    let _: bool = charter.init_goal_if_empty("Cover compaction and subagent paths");
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let (err_url, _, err_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![(
            400,
            r#"{"error":{"message":"bad summarize request"}}"#.to_string(),
        )]);
    let err_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-sum-err".to_string(),
        "R10 Sum Err".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{err_url}/v1"),
        "sk-err".to_string(),
        "gpt-5".to_string(),
    );
    assert!(
        ProviderStepResponse::summarize_compaction_slice(
            &err_profile,
            &[LlmChatMessage::new(LlmMessageRole::User, "old".to_string())],
            &charter,
            128,
            &cancel,
        )
        .is_err()
    );
    err_srv.join().unwrap();
    let (lim_url, _, lim_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"ok-d0"}}],"usage":{"prompt_tokens":20,"completion_tokens":5}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"ok-d1"}}],"usage":{"prompt_tokens":20,"completion_tokens":5}}).to_string(),
            ),
        ]);
    let lim_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-lim-edge".to_string(),
        "R10 Lim Edge".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{lim_url}/v1"),
        "sk-lim".to_string(),
        "gpt-5".to_string(),
    );
    let mut att_msg: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::User, "check attachment".to_string());
    let _: &mut LlmChatMessage = att_msg.set_attachments(vec![LlmMediaAttachment::new(
        "text/plain".to_string(),
        "note.txt".to_string(),
        "YWJj".to_string(),
        "hello".to_string(),
    )]);
    let limits_d0: SubAgentTurnLimits =
        SubAgentTurnLimits::new(vec![TOOL_READ_FILE.to_string()], 1, 0, 0);
    let res_d0: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_limits(
        &engine,
        &lim_profile,
        &[att_msg],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        (None, Some(&limits_d0)),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("depth 0 allowlist turn");
    assert_eq!(res_d0.get_assistant_markdown(), "ok-d0");
    let limits_d1: SubAgentTurnLimits = SubAgentTurnLimits::new(Vec::new(), 1, 0, 1);
    let res_d1: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_limits(
        &engine,
        &lim_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "depth one".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 0, 80),
        (None, Some(&limits_d1)),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("depth 1 empty allowlist turn");
    assert_eq!(res_d1.get_assistant_markdown(), "ok-d1");
    lim_srv.join().unwrap();
    let mcp_call_resp: String = json!({
        "choices": [{
            "message": {
                "role": "assistant",
                "content": "",
                "tool_calls": [{
                    "id": "mi-deny-1",
                    "type": "function",
                    "function": {
                        "name": TOOL_MCP_INVOKE,
                        "arguments": json!({
                            "tool": TOOL_WRITE_FILE,
                            "arguments": {"path": "blocked.rs", "content": "nope"}
                        }).to_string()
                    }
                }]
            }
        }],
        "usage": {"prompt_tokens": 100, "completion_tokens": 15}
    })
    .to_string();
    let (cmp_url, cmp_reqs, cmp_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                400,
                json!({"error": {"message": "This model's maximum context length exceeded"}})
                    .to_string(),
            ),
            (200, mcp_call_resp),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"all done"}}],"usage":{"prompt_tokens":120,"completion_tokens":10}}).to_string(),
            ),
        ]);
    let cmp_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-cmp".to_string(),
        "R10 Cmp".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{cmp_url}/v1"),
        "sk-cmp".to_string(),
        "gpt-5".to_string(),
    );
    let mut seed: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let _: &mut FrozenPromptSnapshot = seed
        .set_is_pending_freeze(true)
        .set_transcript_thread_id("r10-cov-tid".to_string());
    let mut long_history: Vec<LlmChatMessage> = Vec::with_capacity(10);
    for idx in 0..5_usize {
        long_history.push(LlmChatMessage::new(
            LlmMessageRole::User,
            format!("user turn {idx} {}", "u".repeat(400)),
        ));
        long_history.push(LlmChatMessage::new(
            LlmMessageRole::Assistant,
            format!("assistant turn {idx} {}", "a".repeat(400)),
        ));
    }
    let limits_cmp: SubAgentTurnLimits = SubAgentTurnLimits::new(
        vec![TOOL_READ_FILE.to_string(), TOOL_MCP_INVOKE.to_string()],
        3,
        0,
        1,
    );
    let cmp_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_with_limits(
        &engine,
        &cmp_profile,
        &long_history,
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 98, 80),
        (Some(&seed), Some(&limits_cmp)),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("compaction overflow and mcp_invoke allowlist turn");
    cmp_srv.join().unwrap();
    let cmp_raw: Vec<String> = cmp_reqs.blocking_read().clone();
    assert_eq!(cmp_raw.len(), 3);
    assert!(cmp_raw[2].contains(ERR_CODE_TOOL_NOT_ALLOWED));
    assert!(!root.join("blocked.rs").exists());
    assert_eq!(cmp_turn.get_assistant_markdown(), "all done");
    let (sub_url, _, sub_srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"builder-ok"}}],"usage":{"prompt_tokens":30,"completion_tokens":5}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"reviewer-ro-ok"}}],"usage":{"prompt_tokens":30,"completion_tokens":5}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"reviewer-ww-ok"}}],"usage":{"prompt_tokens":30,"completion_tokens":5}}).to_string(),
            ),
        ]);
    let sub_model: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "r10-sub".to_string(),
        "R10 Sub".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{sub_url}/v1"),
        "sk-sub".to_string(),
        "gpt-5".to_string(),
    );
    let mut sub_store: ModelConfigStore = ModelConfigStore::default();
    sub_store.upsert_profile(sub_model, true).unwrap();
    let b_prof: SubAgentProfile = SubAgentProfile::new(
        "b-nosnap".to_string(),
        "Builder NoSnap".to_string(),
        "Builder".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
    );
    let b_contract: WorkContract = WorkContract::new(
        "t-b".to_string(),
        "b-nosnap".to_string(),
        AgentCoordinationRole::Builder,
        "Build".to_string(),
    );
    let _: HandoverReport = AsyncSubAgentScheduler::execute_work_contract_with_snapshot(
        &engine,
        &sub_store,
        &b_prof,
        &b_contract,
        &bb,
        None,
        &cancel,
    )
    .expect("builder handover");
    let r_prof: SubAgentProfile = SubAgentProfile::new(
        "r-nosnap".to_string(),
        "Reviewer NoSnap".to_string(),
        "Reviewer".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let r_contract: WorkContract = WorkContract::new(
        "t-r".to_string(),
        "r-nosnap".to_string(),
        AgentCoordinationRole::Reviewer,
        "Review".to_string(),
    );
    let ro_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut ro_pol: SandboxPolicy = SandboxPolicy::read_only(root.clone());
    if !enforce_os {
        let _: &mut SandboxPolicy = ro_pol.set_require_os_isolation(false);
    }
    ro_engine.set_sandbox_policy(ro_pol);
    let _: HandoverReport = AsyncSubAgentScheduler::execute_work_contract_with_snapshot(
        &ro_engine,
        &sub_store,
        &r_prof,
        &r_contract,
        &bb,
        None,
        &cancel,
    )
    .expect("reviewer ro handover");
    let mut ww_pol: SandboxPolicy = SandboxPolicy::workspace_write(root.clone());
    if !enforce_os {
        let _: &mut SandboxPolicy = ww_pol.set_require_os_isolation(false);
    }
    ro_engine.set_sandbox_policy(ww_pol);
    let _: HandoverReport = AsyncSubAgentScheduler::execute_work_contract_with_snapshot(
        &ro_engine,
        &sub_store,
        &r_prof,
        &r_contract,
        &bb,
        None,
        &cancel,
    )
    .expect("reviewer ww handover");
    sub_srv.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn provider_step_response_precheck_grounded_context_note_emits_only_for_grounded_facts() {
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    assert!(ProviderStepResponse::precheck_grounded_context_note(&bb, "").is_none());
    assert!(ProviderStepResponse::precheck_grounded_context_note(&bb, "   ").is_none());
    assert!(
        ProviderStepResponse::precheck_grounded_context_note(&bb, "deploy_region is ?").is_none()
    );
    let _: BlackboardFact = bb.publish_fact("deploy_region", "us-west-2", "ops-agent");
    let note: String =
        ProviderStepResponse::precheck_grounded_context_note(&bb, "deploy_region is ?")
            .expect("grounded fact should produce a cited note");
    assert!(note.starts_with("[Grounded Memory]"));
    assert!(note.contains("us-west-2"));
    assert!(note.contains("bps"));
    assert!(note.contains("citations:"));
    let (_, conflict): (BlackboardFact, Option<String>) = bb.publish_fact_guarded(
        "deploy_region".to_string(),
        "eu-central-1".to_string(),
        "ops-agent-2".to_string(),
    );
    assert!(conflict.is_some());
    assert!(
        ProviderStepResponse::precheck_grounded_context_note(&bb, "deploy_region is ?").is_none()
    );
}

#[test]
fn write_all_and_flush_with_cancel_recover_from_wouldblock_interrupted_and_large_payload() {
    struct FlakyStreamWriter {
        captured: Vec<u8>,
        write_calls: usize,
        flush_calls: usize,
        max_chunk: usize,
        flushed: bool,
    }

    impl Write for FlakyStreamWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let Self {
                captured,
                write_calls,
                max_chunk,
                ..
            } = self;
            *write_calls = write_calls.saturating_add(1);
            let call_idx: usize = *write_calls;
            if call_idx <= 2 || call_idx.is_multiple_of(5) {
                return Err(io::Error::new(
                    ErrorKind::WouldBlock,
                    "Resource temporarily unavailable",
                ));
            }
            if call_idx.is_multiple_of(7) {
                return Err(io::Error::new(ErrorKind::Interrupted, "interrupted write"));
            }
            let take: usize = buf.len().min(*max_chunk);
            captured.extend_from_slice(&buf[..take]);
            Ok(take)
        }

        fn flush(&mut self) -> io::Result<()> {
            let Self {
                flush_calls,
                flushed,
                ..
            } = self;
            *flush_calls = flush_calls.saturating_add(1);
            if *flush_calls == 1 {
                return Err(io::Error::new(
                    ErrorKind::WouldBlock,
                    "Resource temporarily unavailable",
                ));
            }
            if *flush_calls == 2 {
                return Err(io::Error::new(ErrorKind::Interrupted, "interrupted flush"));
            }
            *flushed = true;
            Ok(())
        }
    }

    let payload: Vec<u8> = (0..(320 * 1024))
        .map(|idx: usize| ((idx * 31 + 17) % 251) as u8)
        .collect();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut writer: FlakyStreamWriter = FlakyStreamWriter {
        captured: Vec::new(),
        write_calls: 0,
        flush_calls: 0,
        max_chunk: 7_000,
        flushed: false,
    };
    write_all_with_cancel(&mut writer, &payload, &cancel, Duration::from_secs(5))
        .expect("write_all_with_cancel must survive WouldBlock and Interrupted");
    flush_with_cancel(&mut writer, &cancel, Duration::from_secs(5))
        .expect("flush_with_cancel must survive WouldBlock and Interrupted");
    let FlakyStreamWriter {
        captured,
        write_calls,
        flush_calls,
        flushed,
        ..
    } = writer;
    assert_eq!(captured, payload);
    assert!(write_calls > 40);
    assert_eq!(flush_calls, 3);
    assert!(flushed);
}

#[test]
fn write_all_and_flush_with_cancel_abort_promptly_on_cancel_timeout_and_write_zero() {
    struct AlwaysWouldBlockWriter;

    impl Write for AlwaysWouldBlockWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(
                ErrorKind::WouldBlock,
                "Resource temporarily unavailable",
            ))
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::new(
                ErrorKind::WouldBlock,
                "Resource temporarily unavailable",
            ))
        }
    }

    struct WriteZeroWriter;

    impl Write for WriteZeroWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Ok(0)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let cancel_bg: Arc<AtomicBool> = Arc::clone(&cancel);
    let stopper: JoinHandle<()> = spawn(move || {
        sleep(Duration::from_millis(20));
        cancel_bg.store(true, Ordering::Release);
    });
    let mut blocked_writer: AlwaysWouldBlockWriter = AlwaysWouldBlockWriter;
    let started: Instant = Instant::now();
    let cancel_err: io::Error = write_all_with_cancel(
        &mut blocked_writer,
        b"payload",
        &cancel,
        Duration::from_secs(5),
    )
    .expect_err("cancel must interrupt blocked write");
    assert_eq!(cancel_err.kind(), ErrorKind::Interrupted);
    assert!(started.elapsed() < Duration::from_secs(2));
    stopper.join().expect("join stopper");

    let flush_cancel_err: io::Error =
        flush_with_cancel(&mut blocked_writer, &cancel, Duration::from_secs(5))
            .expect_err("cancel must interrupt blocked flush");
    assert_eq!(flush_cancel_err.kind(), ErrorKind::Interrupted);

    let no_cancel: AtomicBool = AtomicBool::new(false);
    let timeout_write_err: io::Error = write_all_with_cancel(
        &mut blocked_writer,
        b"payload",
        &no_cancel,
        Duration::from_millis(35),
    )
    .expect_err("stalled write must time out");
    assert_eq!(timeout_write_err.kind(), ErrorKind::TimedOut);

    let timeout_flush_err: io::Error =
        flush_with_cancel(&mut blocked_writer, &no_cancel, Duration::from_millis(35))
            .expect_err("stalled flush must time out");
    assert_eq!(timeout_flush_err.kind(), ErrorKind::TimedOut);

    let mut zero_writer: WriteZeroWriter = WriteZeroWriter;
    let zero_err: io::Error = write_all_with_cancel(
        &mut zero_writer,
        b"payload",
        &no_cancel,
        Duration::from_secs(1),
    )
    .expect_err("write zero must abort immediately");
    assert_eq!(zero_err.kind(), ErrorKind::WriteZero);
}

#[test]
fn live_stream_post_transmits_large_payload_over_real_loopback_tcp() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind large post srv");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let srv: JoinHandle<usize> = spawn(move || {
        let (mut s, _): (TcpStream, SocketAddr) = listener.accept().expect("accept");
        let _: io::Result<()> = s.set_read_timeout(Some(Duration::from_secs(5)));
        let mut raw: Vec<u8> = Vec::new();
        let mut buf: [u8; 8192] = [0_u8; 8192];
        let mut expected_total: Option<usize> = None;
        loop {
            let n: usize = s.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            if expected_total.is_none()
                && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
            {
                let head_str: String = String::from_utf8_lossy(&raw[..pos]).into_owned();
                let content_len: usize = head_str
                    .lines()
                    .find(|l: &&str| l.to_ascii_lowercase().starts_with("content-length:"))
                    .and_then(|l: &str| l.split_once(':'))
                    .and_then(|(_, v): (&str, &str)| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                expected_total = Some(pos + 4 + content_len);
            }
            if let Some(target) = expected_total
                && raw.len() >= target
            {
                break;
            }
        }
        let resp: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"large-ok\"}}]}\n\n";
        s.write_all(resp.as_bytes()).expect("write sse");
        s.flush().expect("flush sse");
        raw.len()
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "large-post".to_string(),
        "Large Post".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-large".to_string(),
        "gpt-5.4".to_string(),
    );
    let client: HttpClient = build_llm_http_client(10);
    let large_prompt: String = "x".repeat(256 * 1024);
    let msgs: Vec<LlmChatMessage> = vec![LlmChatMessage::new(LlmMessageRole::User, large_prompt)];
    let cancel_flag: AtomicBool = AtomicBool::new(false);
    let res: ProviderStepResponse = call_provider_once_streaming_dispatch(
        &client,
        &profile,
        "sk-large",
        &msgs,
        &[],
        (true, &cancel_flag),
        &mut |_: bool, _: &str| {},
    )
    .expect("large streaming POST must succeed");
    assert_eq!(res.get_text(), "large-ok");
    let received_bytes: usize = srv.join().expect("join large post srv");
    assert!(received_bytes > 256 * 1024);
}

#[cfg(not(target_arch = "wasm32"))]
struct ScriptedCancelWriter<'a> {
    write_events: VecDeque<io::Result<usize>>,
    flush_events: VecDeque<io::Result<()>>,
    cancel_on_wouldblock: Option<&'a AtomicBool>,
    bytes: Vec<u8>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<'a> Write for ScriptedCancelWriter<'a> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.write_events.pop_front() {
            Some(Ok(n)) => {
                let take: usize = n.min(buf.len());
                self.bytes.extend_from_slice(&buf[..take]);
                Ok(take)
            }
            Some(Err(err)) => {
                if err.kind() == ErrorKind::WouldBlock
                    && let Some(flag) = self.cancel_on_wouldblock
                {
                    flag.store(true, Ordering::Release);
                }
                Err(err)
            }
            None => {
                self.bytes.extend_from_slice(buf);
                Ok(buf.len())
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.flush_events.pop_front() {
            Some(Ok(())) => Ok(()),
            Some(Err(err)) => {
                if err.kind() == ErrorKind::WouldBlock
                    && let Some(flag) = self.cancel_on_wouldblock
                {
                    flag.store(true, Ordering::Release);
                }
                Err(err)
            }
            None => Ok(()),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn write_all_and_flush_with_cancel_cover_zero_timeout_wouldblock_cancel_and_fatal_io() {
    let cancel_false: AtomicBool = AtomicBool::new(false);
    let mut zero_writer: ScriptedCancelWriter<'_> = ScriptedCancelWriter {
        write_events: VecDeque::new(),
        flush_events: VecDeque::new(),
        cancel_on_wouldblock: None,
        bytes: Vec::new(),
    };
    write_all_with_cancel(&mut zero_writer, b"ok", &cancel_false, Duration::ZERO)
        .expect("zero timeout clamps to 1ms and succeeds");
    flush_with_cancel(&mut zero_writer, &cancel_false, Duration::ZERO)
        .expect("zero timeout flush clamps to 1ms and succeeds");
    assert_eq!(zero_writer.bytes, b"ok");
    let cancel_on_write: AtomicBool = AtomicBool::new(false);
    let mut wb_cancel_writer: ScriptedCancelWriter<'_> = ScriptedCancelWriter {
        write_events: VecDeque::from([Err(io::Error::new(ErrorKind::WouldBlock, "wb"))]),
        flush_events: VecDeque::new(),
        cancel_on_wouldblock: Some(&cancel_on_write),
        bytes: Vec::new(),
    };
    let wb_write_err: io::Error = write_all_with_cancel(
        &mut wb_cancel_writer,
        b"payload",
        &cancel_on_write,
        Duration::from_millis(50),
    )
    .expect_err("wouldblock followed by cancel must return Interrupted");
    assert_eq!(wb_write_err.kind(), ErrorKind::Interrupted);
    let mut wb_retry_writer: ScriptedCancelWriter<'_> = ScriptedCancelWriter {
        write_events: VecDeque::from([
            Err(io::Error::new(ErrorKind::WouldBlock, "wb-once")),
            Ok(4),
        ]),
        flush_events: VecDeque::from([
            Err(io::Error::new(ErrorKind::WouldBlock, "wb-flush-once")),
            Ok(()),
        ]),
        cancel_on_wouldblock: None,
        bytes: Vec::new(),
    };
    write_all_with_cancel(
        &mut wb_retry_writer,
        b"data",
        &cancel_false,
        Duration::from_millis(100),
    )
    .expect("wouldblock retry should sleep and succeed");
    flush_with_cancel(
        &mut wb_retry_writer,
        &cancel_false,
        Duration::from_millis(100),
    )
    .expect("flush wouldblock retry should sleep and succeed");
    assert_eq!(wb_retry_writer.bytes, b"data");
    let mut fatal_writer: ScriptedCancelWriter<'_> = ScriptedCancelWriter {
        write_events: VecDeque::from([Err(io::Error::new(ErrorKind::BrokenPipe, "pipe"))]),
        flush_events: VecDeque::from([Err(io::Error::new(ErrorKind::BrokenPipe, "pipe"))]),
        cancel_on_wouldblock: None,
        bytes: Vec::new(),
    };
    let fatal_write_err: io::Error = write_all_with_cancel(
        &mut fatal_writer,
        b"x",
        &cancel_false,
        Duration::from_millis(50),
    )
    .expect_err("fatal write error must propagate");
    assert_eq!(fatal_write_err.kind(), ErrorKind::BrokenPipe);
    let fatal_flush_err: io::Error =
        flush_with_cancel(&mut fatal_writer, &cancel_false, Duration::from_millis(50))
            .expect_err("fatal flush error must propagate");
    assert_eq!(fatal_flush_err.kind(), ErrorKind::BrokenPipe);
    let cancel_on_flush: AtomicBool = AtomicBool::new(false);
    let mut wb_flush_cancel: ScriptedCancelWriter<'_> = ScriptedCancelWriter {
        write_events: VecDeque::new(),
        flush_events: VecDeque::from([Err(io::Error::new(ErrorKind::WouldBlock, "wb-flush"))]),
        cancel_on_wouldblock: Some(&cancel_on_flush),
        bytes: Vec::new(),
    };
    let wb_flush_err: io::Error = flush_with_cancel(
        &mut wb_flush_cancel,
        &cancel_on_flush,
        Duration::from_millis(50),
    )
    .expect_err("flush wouldblock followed by cancel must return Interrupted");
    assert_eq!(wb_flush_err.kind(), ErrorKind::Interrupted);
}

#[test]
fn non_image_attachments_preserve_empty_and_binary_file_placeholders() {
    let empty_att: LlmMediaAttachment = LlmMediaAttachment::new(
        "text/plain".to_string(),
        "empty.txt".to_string(),
        String::new(),
        String::new(),
    );
    let binary_att: LlmMediaAttachment = LlmMediaAttachment::new(
        "application/octet-stream".to_string(),
        "archive.bin".to_string(),
        String::new(),
        String::new(),
    );
    let text_att: LlmMediaAttachment = LlmMediaAttachment::new(
        "text/markdown".to_string(),
        "notes.md".to_string(),
        String::new(),
        "hello notes".to_string(),
    );
    let formatted: String =
        format_user_text_with_non_image_attachments("", &[empty_att, binary_att, text_att]);
    assert!(formatted.contains("[Attachment: empty.txt (text/plain; empty or binary file)]"));
    assert!(
        formatted
            .contains("[Attachment: archive.bin (application/octet-stream; empty or binary file)]")
    );
    assert!(formatted.contains("[Attachment: notes.md]\nhello notes"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn test_provider_connection_preserves_http_status_and_falls_back_to_anthropic_messages() {
    assert_eq!(
        extract_http_status_from_error("Upstream HTTP 401 from `https://a/v1/models`: denied"),
        Some(401)
    );
    assert_eq!(
        extract_http_status_from_error("Upstream HTTP 403 from `https://a/v1/models`: forbidden"),
        Some(403)
    );
    assert_eq!(
        extract_http_status_from_error("Upstream HTTP 404 from `https://a/v1/models`: not found"),
        Some(404)
    );
    assert_eq!(
        extract_http_status_from_error("Upstream HTTP 405 from `https://a/v1/models`: method"),
        Some(405)
    );
    assert_eq!(
        extract_http_status_from_error("Upstream HTTP 500 from `https://a/v1/models`: oops"),
        Some(500)
    );
    assert_eq!(extract_http_status_from_error("connection refused"), None);
    let listener_403: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr_403: SocketAddr = listener_403.local_addr().unwrap();
    let srv_403: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener_403.accept() {
            let _: String = drain_http_request(&mut stream);
            let body: &str = r#"{"error":{"message":"forbidden key"}}"#;
            let resp: String = format!(
                "HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
        }
    });
    let openai_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "probe-403".to_string(),
        "Probe 403".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr_403}/v1"),
        "sk-bad".to_string(),
        "gpt-test".to_string(),
    );
    let res_403: ModelConnectionTestResult =
        ProviderStepResponse::test_provider_connection(&openai_profile);
    assert!(!res_403.get_ok());
    assert_eq!(res_403.get_status_code(), 403);
    srv_403.join().unwrap();
    let listener_anth_ok: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr_anth_ok: SocketAddr = listener_anth_ok.local_addr().unwrap();
    let srv_anth_ok: JoinHandle<(String, String)> = spawn(move || {
        let mut req1_text: String = String::new();
        let mut req2_text: String = String::new();
        if let Ok((mut stream, _)) = listener_anth_ok.accept() {
            req1_text = drain_http_request(&mut stream);
            let body: &str = r#"{"error":{"message":"models unsupported"}}"#;
            let resp: String = format!(
                "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
        }
        if let Ok((mut stream, _)) = listener_anth_ok.accept() {
            req2_text = drain_http_request(&mut stream);
            let body: &str =
                r#"{"id":"msg_1","type":"message","content":[{"type":"text","text":"pong"}]}"#;
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
        }
        (req1_text, req2_text)
    });
    let anth_ok_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "probe-anth-ok".to_string(),
        "Probe Anth OK".to_string(),
        ProviderWireApi::AnthropicMessages,
        format!("http://{addr_anth_ok}/anthropic"),
        "sk-anth-ok".to_string(),
        "step-5".to_string(),
    );
    let res_anth_ok: ModelConnectionTestResult =
        ProviderStepResponse::test_provider_connection(&anth_ok_profile);
    assert!(res_anth_ok.get_ok());
    assert_eq!(res_anth_ok.get_status_code(), 200);
    let (req1_ok, req2_ok): (String, String) = srv_anth_ok.join().unwrap();
    assert!(req1_ok.starts_with("GET /anthropic/v1/models "));
    assert!(req2_ok.starts_with("POST /anthropic/v1/messages "));
    assert!(
        req2_ok
            .to_ascii_lowercase()
            .contains("x-api-key: sk-anth-ok")
    );
    assert!(req2_ok.contains("\"max_tokens\":1"));
    assert!(req2_ok.contains("\"ping\""));
    let listener_anth_fail: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr_anth_fail: SocketAddr = listener_anth_fail.local_addr().unwrap();
    let srv_anth_fail: JoinHandle<()> = spawn(move || {
        for status_line in ["404 Not Found", "401 Unauthorized"] {
            if let Ok((mut stream, _)) = listener_anth_fail.accept() {
                let _: String = drain_http_request(&mut stream);
                let body: &str = r#"{"error":{"message":"probe failed"}}"#;
                let resp: String = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            }
        }
    });
    let anth_fail_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "probe-anth-fail".to_string(),
        "Probe Anth Fail".to_string(),
        ProviderWireApi::AnthropicMessages,
        format!("http://{addr_anth_fail}/v1"),
        "sk-anth-bad".to_string(),
        "step-5".to_string(),
    );
    let res_anth_fail: ModelConnectionTestResult =
        ProviderStepResponse::test_provider_connection(&anth_fail_profile);
    assert!(!res_anth_fail.get_ok());
    assert_eq!(res_anth_fail.get_status_code(), 401);
    srv_anth_fail.join().unwrap();
    let listener_anth_405: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr_anth_405: SocketAddr = listener_anth_405.local_addr().unwrap();
    let srv_anth_405: JoinHandle<()> = spawn(move || {
        for (status_line, body) in [
            (
                "405 Method Not Allowed",
                r#"{"error":{"message":"no get"}}"#,
            ),
            (
                "200 OK",
                r#"{"id":"msg_2","content":[{"type":"text","text":"ok"}]}"#,
            ),
        ] {
            if let Ok((mut stream, _)) = listener_anth_405.accept() {
                let _: String = drain_http_request(&mut stream);
                let resp: String = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            }
        }
    });
    let anth_405_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "probe-anth-405".to_string(),
        "Probe Anth 405".to_string(),
        ProviderWireApi::AnthropicMessages,
        format!("http://{addr_anth_405}/v1"),
        "sk-anth-405".to_string(),
        "step-5".to_string(),
    );
    let res_anth_405: ModelConnectionTestResult =
        ProviderStepResponse::test_provider_connection(&anth_405_profile);
    assert!(res_anth_405.get_ok());
    assert_eq!(res_anth_405.get_status_code(), 200);
    srv_anth_405.join().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn classify_agent_call_unwraps_mcp_invoke_for_deferred_tools_without_recursion() {
    let (cat_theme, src_theme, name_theme): (AgentCallCategory, String, String) =
        classify_agent_call(
            TOOL_MCP_INVOKE,
            r#"{"tool":"client_set_theme","arguments":{"scheme":"linear","mode":"dark"}}"#,
            &[],
        );
    assert_eq!(cat_theme, AgentCallCategory::ClientControl);
    assert_eq!(src_theme, CALL_SOURCE_CLIENT);
    assert_eq!(name_theme, TOOL_CLIENT_SET_THEME);
    let (cat_web, src_web, name_web): (AgentCallCategory, String, String) = classify_agent_call(
        TOOL_MCP_INVOKE,
        r#"{"tool":"web_search","arguments":{"query":"euv-agent"}}"#,
        &[],
    );
    assert_eq!(cat_web, AgentCallCategory::ToolCall);
    assert_eq!(src_web, CALL_SOURCE_BUILTIN);
    assert_eq!(name_web, TOOL_WEB_SEARCH);
    let (cat_mcp, src_mcp, name_mcp): (AgentCallCategory, String, String) = classify_agent_call(
        TOOL_MCP_INVOKE,
        r#"{"tool":"mcp__blender__get_scene","arguments":{}}"#,
        &[],
    );
    assert_eq!(cat_mcp, AgentCallCategory::McpCall);
    assert_eq!(src_mcp, "blender");
    assert_eq!(name_mcp, "get_scene");
    let (cat_skill, src_skill, name_skill): (AgentCallCategory, String, String) =
        classify_agent_call(
            TOOL_MCP_INVOKE,
            r#"{"tool":"load_skill","arguments":{"skill_id":"rust-audit"}}"#,
            &[],
        );
    assert_eq!(cat_skill, AgentCallCategory::SkillLoad);
    assert_eq!(src_skill, CALL_SOURCE_SKILL);
    assert_eq!(name_skill, "rust-audit");
    let (cat_rec, src_rec, name_rec): (AgentCallCategory, String, String) = classify_agent_call(
        TOOL_MCP_INVOKE,
        r#"{"tool":"mcp_invoke","arguments":{}}"#,
        &[],
    );
    assert_eq!(cat_rec, AgentCallCategory::ToolCall);
    assert_eq!(src_rec, CALL_SOURCE_BUILTIN);
    assert_eq!(name_rec, TOOL_MCP_INVOKE);
    let (cat_empty, src_empty, name_empty): (AgentCallCategory, String, String) =
        classify_agent_call(TOOL_MCP_INVOKE, "{}", &[]);
    assert_eq!(cat_empty, AgentCallCategory::ToolCall);
    assert_eq!(src_empty, CALL_SOURCE_BUILTIN);
    assert_eq!(name_empty, TOOL_MCP_INVOKE);
    let (cat_str_args, src_str_args, name_str_args): (AgentCallCategory, String, String) =
        classify_agent_call(
            TOOL_MCP_INVOKE,
            r#"{"tool":"client_set_theme","arguments":"{\"scheme\":\"linear\"}"}"#,
            &[],
        );
    assert_eq!(cat_str_args, AgentCallCategory::ClientControl);
    assert_eq!(src_str_args, CALL_SOURCE_CLIENT);
    assert_eq!(name_str_args, TOOL_CLIENT_SET_THEME);
    let (cat_no_args, src_no_args, name_no_args): (AgentCallCategory, String, String) =
        classify_agent_call(TOOL_MCP_INVOKE, r#"{"tool":"client_set_theme"}"#, &[]);
    assert_eq!(cat_no_args, AgentCallCategory::ClientControl);
    assert_eq!(src_no_args, CALL_SOURCE_CLIENT);
    assert_eq!(name_no_args, TOOL_CLIENT_SET_THEME);
    let (cat_bad_json, src_bad_json, name_bad_json): (AgentCallCategory, String, String) =
        classify_agent_call(TOOL_MCP_INVOKE, "not-valid-json", &[]);
    assert_eq!(cat_bad_json, AgentCallCategory::ToolCall);
    assert_eq!(src_bad_json, CALL_SOURCE_BUILTIN);
    assert_eq!(name_bad_json, TOOL_MCP_INVOKE);
    let (cat_blank, src_blank, name_blank): (AgentCallCategory, String, String) =
        classify_agent_call(TOOL_MCP_INVOKE, r#"{"tool":"   "}"#, &[]);
    assert_eq!(cat_blank, AgentCallCategory::ToolCall);
    assert_eq!(src_blank, CALL_SOURCE_BUILTIN);
    assert_eq!(name_blank, TOOL_MCP_INVOKE);
    assert_eq!(
        extract_http_status_from_error(&format!("{LLM_ERR_UPSTREAM_HTTP_PREFIX}999 broken")),
        None
    );
    assert_eq!(
        extract_http_status_from_error(&format!("{LLM_ERR_UPSTREAM_HTTP_PREFIX}42 broken")),
        None
    );
    assert_eq!(
        extract_http_status_from_error(&format!("{LLM_ERR_UPSTREAM_HTTP_PREFIX}422 invalid")),
        Some(422)
    );
    let listener_anth_422: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr_anth_422: SocketAddr = listener_anth_422.local_addr().unwrap();
    let srv_anth_422: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener_anth_422.accept() {
            let _: String = drain_http_request(&mut stream);
            let body: &str = r#"{"error":{"message":"unprocessable"}}"#;
            let resp: String = format!(
                "HTTP/1.1 422 Unprocessable Entity\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
        }
    });
    let anth_422_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "probe-anth-422".to_string(),
        "Probe Anth 422".to_string(),
        ProviderWireApi::AnthropicMessages,
        format!("http://{addr_anth_422}/v1"),
        "sk-anth-422".to_string(),
        "step-5".to_string(),
    );
    let res_anth_422: ModelConnectionTestResult =
        ProviderStepResponse::test_provider_connection(&anth_422_profile);
    assert!(!res_anth_422.get_ok());
    assert_eq!(res_anth_422.get_status_code(), 422);
    srv_anth_422.join().unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn generic_request_params_and_prompt_contracts_across_all_wire_apis() {
    let msgs: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "hello".to_string(),
    )];
    let mut oai_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-generic".to_string(),
        "OpenAI Generic".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "sk-oai".to_string(),
        "gpt-5".to_string(),
    );
    let (oai_url, oai_default_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&oai_profile, &msgs, &[], false);
    assert_eq!(oai_url, "https://api.openai.com/v1/chat/completions");
    assert!(oai_default_body.get("max_tokens").is_none());
    assert!(oai_default_body.get("max_completion_tokens").is_none());
    assert!(oai_default_body.get("temperature").is_none());
    let _: Option<Value> = oai_profile
        .get_mut_request_params()
        .insert("max_completion_tokens".to_string(), json!(16_384));
    let _: Option<Value> = oai_profile
        .get_mut_request_params()
        .insert("reasoning_effort".to_string(), json!("high"));
    let _: Option<Value> = oai_profile
        .get_mut_request_params()
        .insert("top_p".to_string(), json!(0.9));
    let (_url, oai_custom_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&oai_profile, &msgs, &[], false);
    assert_eq!(oai_custom_body["max_completion_tokens"], json!(16_384));
    assert_eq!(oai_custom_body["reasoning_effort"], json!("high"));
    assert_eq!(oai_custom_body["top_p"], json!(0.9));
    assert!(oai_custom_body.get("max_tokens").is_none());
    let mut anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "anth-temp".to_string(),
        "Anth Temp".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.example.com/v1".to_string(),
        "sk-anth".to_string(),
        "step-5".to_string(),
    );
    let (url_def, body_def): (String, Value) =
        build_provider_request_payload(&anth_profile, &msgs, &[], false);
    assert_eq!(url_def, "https://api.example.com/v1/messages");
    assert_eq!(body_def["max_tokens"], json!(DEFAULT_MODEL_MAX_TOKENS));
    assert!(body_def.get("temperature").is_none());
    assert!(body_def.get("thinking").is_none());
    let _: Option<Value> = anth_profile
        .get_mut_request_params()
        .insert("temperature".to_string(), json!(0.35));
    let _: Option<Value> = anth_profile.get_mut_request_params().insert(
        "thinking".to_string(),
        json!({"type": "enabled", "budget_tokens": 4096}),
    );
    let (_url_med, body_med): (String, Value) =
        build_provider_request_payload(&anth_profile, &msgs, &[], false);
    assert_eq!(body_med["temperature"], json!(0.35));
    assert_eq!(body_med["thinking"]["type"], json!("enabled"));
    assert_eq!(body_med["thinking"]["budget_tokens"], json!(4096));
    let mut gem_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "gem-generic".to_string(),
        "Gemini Generic".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        "https://generativelanguage.googleapis.com/v1beta".to_string(),
        "gm-key".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let (_g_url_empty, gem_empty): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&gem_profile, &msgs, &[], false);
    assert!(gem_empty.get("generationConfig").is_none());
    let _: Option<Value> = gem_profile
        .get_mut_request_params()
        .insert("generationConfig.temperature".to_string(), json!(0.4));
    let _: Option<Value> = gem_profile
        .get_mut_request_params()
        .insert("generationConfig.maxOutputTokens".to_string(), json!(4096));
    let (_g_url_set, gem_custom): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&gem_profile, &msgs, &[], false);
    assert_eq!(gem_custom["generationConfig"]["temperature"], json!(0.4));
    assert_eq!(
        gem_custom["generationConfig"]["maxOutputTokens"],
        json!(4096)
    );
    let mut resp_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "resp-generic".to_string(),
        "Responses Generic".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-resp".to_string(),
        "gpt-5-codex".to_string(),
    );
    let (_r_url_empty, resp_empty): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&resp_profile, &msgs, &[], false);
    assert!(resp_empty.get("max_output_tokens").is_none());
    let _: Option<Value> = resp_profile
        .get_mut_request_params()
        .insert("max_output_tokens".to_string(), json!(8192));
    let _: Option<Value> = resp_profile
        .get_mut_request_params()
        .insert("reasoning.effort".to_string(), json!("high"));
    let (_r_url_set, resp_custom): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&resp_profile, &msgs, &[], false);
    assert_eq!(resp_custom["max_output_tokens"], json!(8192));
    assert_eq!(resp_custom["reasoning"]["effort"], json!("high"));
    let upsert_schema: Value = build_client_control_tool_schemas()
        .into_iter()
        .find(|tool: &Value| {
            tool.pointer("/function/name").and_then(Value::as_str) == Some(TOOL_CLIENT_UPSERT_MODEL)
        })
        .expect("client_upsert_model tool schema present");
    assert!(
        upsert_schema
            .pointer("/function/parameters/properties/request_params")
            .is_some()
    );
    assert!(
        upsert_schema
            .pointer("/function/parameters/properties/custom_headers")
            .is_some()
    );
    assert!(
        upsert_schema
            .pointer("/function/parameters/properties/max_tokens")
            .is_none()
    );
    assert!(
        upsert_schema
            .pointer("/function/parameters/properties/temperature")
            .is_none()
    );
    assert!(BUILTIN_AGENT_EXECUTION_PROMPT.contains("tool_search"));
    assert!(BUILTIN_AGENT_EXECUTION_PROMPT.contains("mcp_invoke"));
    for scheme in [
        "shadcn",
        "cupertino",
        "material",
        "fluent",
        "antdesign",
        "bootstrap",
        "daisyui",
        "geist",
        "heroui",
        "linear",
        "mantine",
        "monochrome",
        "notion",
        "park",
        "radix",
        "stripe",
        "supabase",
    ] {
        assert!(
            PARAM_DESC_THEME_SCHEME.contains(scheme),
            "missing scheme `{scheme}` in PARAM_DESC_THEME_SCHEME"
        );
    }
    for fake in ["catppuccin", "nord", "tokyo_night"] {
        assert!(
            !PARAM_DESC_THEME_SCHEME.contains(fake),
            "fake scheme `{fake}` must not appear in PARAM_DESC_THEME_SCHEME"
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn openai_chat_forwards_user_request_params_verbatim_and_strips_rejected_prompt_cache_key() {
    let root: PathBuf = make_temp_dir("llm-oai-generic-params");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let (mock_url, reqs, srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                400,
                r#"{"error":{"message":"Unknown parameter: 'prompt_cache_key'"}}"#.to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"generic turn 1 ok"}}],"usage":{"prompt_tokens":40,"completion_tokens":10}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"generic turn 2 cached ok"}}],"usage":{"prompt_tokens":42,"completion_tokens":12}}).to_string(),
            ),
        ]);
    let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-generic-live".to_string(),
        "OpenAI Generic Live".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-compat".to_string(),
        "gpt-5".to_string(),
    );
    let _: Option<Value> = profile
        .get_mut_request_params()
        .insert("max_completion_tokens".to_string(), json!(3072));
    let _: Option<Value> = profile
        .get_mut_request_params()
        .insert("seed".to_string(), json!(42));
    let turn1: LlmAgentTurnResult = run_agent_turn(
        &engine,
        &profile,
        &[LlmChatMessage::new(LlmMessageRole::User, "hi".to_string())],
    )
    .expect("turn 1 should succeed after stripping auto prompt_cache_key");
    assert_eq!(turn1.get_assistant_markdown(), "generic turn 1 ok");
    let turn2: LlmAgentTurnResult = run_agent_turn(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "again".to_string(),
        )],
    )
    .expect("turn 2 should omit prompt_cache_key proactively");
    assert_eq!(turn2.get_assistant_markdown(), "generic turn 2 cached ok");
    srv.join().unwrap();
    let recorded: Vec<String> = reqs.blocking_read().clone();
    assert_eq!(recorded.len(), 3);
    let r0: Value = from_str::<Value>(&recorded[0]).unwrap();
    let r1: Value = from_str::<Value>(&recorded[1]).unwrap();
    let r2: Value = from_str::<Value>(&recorded[2]).unwrap();
    assert!(r0.get(JKEY_PROMPT_CACHE_KEY).is_some());
    assert_eq!(r0["max_completion_tokens"], json!(3072));
    assert_eq!(r0["seed"], json!(42));
    assert!(r0.get(JKEY_MAX_TOKENS).is_none());
    assert!(r1.get(JKEY_PROMPT_CACHE_KEY).is_none());
    assert_eq!(r1["max_completion_tokens"], json!(3072));
    assert!(r2.get(JKEY_PROMPT_CACHE_KEY).is_none());
    assert_eq!(r2["seed"], json!(42));
    let mut explicit_cache_prof: ModelProviderProfile = profile.clone();
    let _: Option<Value> = explicit_cache_prof
        .get_mut_request_params()
        .insert(JKEY_PROMPT_CACHE_KEY.to_string(), json!("user-pinned-key"));
    let mut explicit_payload: Value = json!({"prompt_cache_key": "user-pinned-key"});
    ProviderStepResponse::apply_cached_provider_param_compat(
        &explicit_cache_prof,
        &mut explicit_payload,
    );
    assert_eq!(
        explicit_payload.get(JKEY_PROMPT_CACHE_KEY),
        Some(&json!("user-pinned-key"))
    );
    assert!(!ProviderStepResponse::try_mutate_payload_for_param_error(
        &explicit_cache_prof,
        &mut explicit_payload,
        "HTTP 400: unknown parameter prompt_cache_key"
    ));
    let mut null_payload: Value = Value::Null;
    ProviderStepResponse::apply_cached_provider_param_compat(&profile, &mut null_payload);
    assert!(!ProviderStepResponse::try_mutate_payload_for_param_error(
        &profile,
        &mut null_payload,
        "HTTP 400: unknown parameter prompt_cache_key"
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn openai_chat_auto_rewrites_rejected_max_tokens_to_max_completion_tokens_and_caches() {
    let root: PathBuf = make_temp_dir("llm-oai-max-tokens-compat");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let (mock_url, reqs, srv): (String, Arc<RwLock<Vec<String>>>, JoinHandle<()>) =
        spawn_status_recording_mock_server(vec![
            (
                400,
                r#"{"error":{"message":"Unsupported parameter: 'max_tokens' is not supported with this model. Use 'max_completion_tokens' instead."}}"#.to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"rewritten turn 1 ok"}}],"usage":{"prompt_tokens":30,"completion_tokens":8}}).to_string(),
            ),
            (
                200,
                json!({"choices":[{"message":{"role":"assistant","content":"cached turn 2 ok"}}],"usage":{"prompt_tokens":32,"completion_tokens":9}}).to_string(),
            ),
        ]);
    let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-max-tokens-live".to_string(),
        "OpenAI Legacy Max Tokens".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-compat".to_string(),
        "gpt-5-compat-test".to_string(),
    );
    let _: Option<Value> = profile
        .get_mut_request_params()
        .insert(JKEY_MAX_TOKENS.to_string(), json!(4096));
    let turn1: LlmAgentTurnResult = run_agent_turn(
        &engine,
        &profile,
        &[LlmChatMessage::new(LlmMessageRole::User, "hi".to_string())],
    )
    .expect("turn 1 should retry with max_completion_tokens after HTTP 400");
    assert_eq!(turn1.get_assistant_markdown(), "rewritten turn 1 ok");
    let turn2: LlmAgentTurnResult = run_agent_turn(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "second".to_string(),
        )],
    )
    .expect("turn 2 should proactively rewrite max_tokens from cache");
    assert_eq!(turn2.get_assistant_markdown(), "cached turn 2 ok");
    srv.join().unwrap();
    let recorded: Vec<String> = reqs.blocking_read().clone();
    assert_eq!(recorded.len(), 3);
    let r0: Value = from_str::<Value>(&recorded[0]).unwrap();
    let r1: Value = from_str::<Value>(&recorded[1]).unwrap();
    let r2: Value = from_str::<Value>(&recorded[2]).unwrap();
    assert_eq!(r0[JKEY_MAX_TOKENS], json!(4096));
    assert!(r0.get(JKEY_MAX_COMPLETION_TOKENS).is_none());
    assert!(r1.get(JKEY_MAX_TOKENS).is_none());
    assert_eq!(r1[JKEY_MAX_COMPLETION_TOKENS], json!(4096));
    assert!(r2.get(JKEY_MAX_TOKENS).is_none());
    assert_eq!(r2[JKEY_MAX_COMPLETION_TOKENS], json!(4096));
    let mut both_payload: Value = json!({"max_tokens": 2048, "max_completion_tokens": 8192});
    ProviderStepResponse::apply_cached_provider_param_compat(&profile, &mut both_payload);
    assert!(both_payload.get(JKEY_MAX_TOKENS).is_none());
    assert_eq!(both_payload[JKEY_MAX_COMPLETION_TOKENS], json!(8192));
    let resp_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "oai-max-output-unit".to_string(),
        "OpenAI Max Output".to_string(),
        ProviderWireApi::OpenAiResponses,
        format!("{mock_url}/v1"),
        "sk-compat".to_string(),
        "gpt-5-responses-test".to_string(),
    );
    let mut resp_payload: Value = json!({"max_tokens": 1024});
    assert!(ProviderStepResponse::try_mutate_payload_for_param_error(
        &resp_profile,
        &mut resp_payload,
        "Upstream HTTP 400: Unsupported parameter: 'max_tokens' is not supported with this model. Use 'max_output_tokens' instead."
    ));
    assert!(resp_payload.get(JKEY_MAX_TOKENS).is_none());
    assert_eq!(resp_payload[JKEY_MAX_OUTPUT_TOKENS], json!(1024));
    let mut resp_cached_payload: Value = json!({"max_tokens": 512});
    ProviderStepResponse::apply_cached_provider_param_compat(
        &resp_profile,
        &mut resp_cached_payload,
    );
    assert!(resp_cached_payload.get(JKEY_MAX_TOKENS).is_none());
    assert_eq!(resp_cached_payload[JKEY_MAX_OUTPUT_TOKENS], json!(512));
    assert!(detect_max_tokens_replacement_key("Upstream HTTP 500: internal error").is_none());
    assert!(
        detect_max_tokens_replacement_key("Upstream HTTP 400: Unsupported parameter: 'max_tokens'")
            .is_none()
    );
    assert!(
        detect_max_tokens_replacement_key(
            "Upstream HTTP 400: max_tokens and max_completion_tokens note"
        )
        .is_none()
    );
    let schemas: Vec<Value> = build_client_control_tool_schemas();
    let compact_schema: &Value = schemas
        .iter()
        .find(|t: &&Value| {
            t.pointer("/function/name").and_then(Value::as_str) == Some(TOOL_CLIENT_COMPACT_CONTEXT)
        })
        .expect("client_compact_context schema");
    assert!(
        compact_schema
            .pointer("/function/parameters/properties/keep_ratio_pct")
            .is_some()
    );
    assert!(
        compact_schema
            .pointer("/function/parameters/properties/keep_recent_turns")
            .is_none()
    );
    assert!(schemas.iter().any(|t: &Value| {
        t.pointer("/function/name").and_then(Value::as_str) == Some(TOOL_CLIENT_SNAPSHOT)
    }));
    assert!(schemas.iter().any(|t: &Value| {
        t.pointer("/function/name").and_then(Value::as_str) == Some(TOOL_CLIENT_MODELS_ADMIN)
    }));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
