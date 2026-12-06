use super::*;

fn spawn_mock_llm_server(responses: Vec<&'static str>) -> (String, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let handle: JoinHandle<()> = spawn(move || {
        for body in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buf: [u8; 8192] = [0_u8; 8192];
            let _: Result<usize, io::Error> = stream.read(&mut buf);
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
    save_model_config_store(&cfg_path, &store).unwrap();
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
    let imported: Vec<ModelProviderProfile> = import_external_agent_model_configs(&fake_home);
    assert_eq!(imported.len(), 2);
    let mock_models: &str = "{\"data\":[{\"id\":\"deepseek-chat\"},{\"id\":\"custom-coder\"}]}";
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"call_1\",\"type\":\"function\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"src/lib.rs\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":100,\"completion_tokens\":20}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Found `answer() -> 42` in `src/lib.rs`.\\n```euv-ui\\n{\\\"component\\\":\\\"callout\\\",\\\"title\\\":\\\"Verified\\\",\\\"description\\\":\\\"Read src/lib.rs via tool\\\",\\\"tone\\\":\\\"success\\\"}\\n```\"}}],\"usage\":{\"prompt_tokens\":150,\"completion_tokens\":40}}";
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
    let probe: ModelConnectionTestResult = test_provider_connection(&profile);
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
    let parsed_ui: ParsedAiResponse = parse_ai_response_segments(turn.get_assistant_markdown());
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
    let empty_sys: Vec<LlmChatMessage> = compose_system_context_messages(&engine, None);
    assert!(empty_sys.is_empty());
    let blank_sys: Vec<LlmChatMessage> = compose_system_context_messages(&engine, Some("   \n\t "));
    assert!(blank_sys.is_empty());
    let custom_sys: Vec<LlmChatMessage> =
        compose_system_context_messages(&engine, Some("  Reply as a Rust reviewer.  "));
    assert_eq!(custom_sys.len(), 1);
    assert_eq!(custom_sys[0].get_role(), LlmMessageRole::System);
    assert_eq!(custom_sys[0].get_content(), "Reply as a Rust reviewer.");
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
        create_shared_tool_executor(engine.clone()),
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
