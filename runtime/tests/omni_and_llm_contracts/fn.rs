use super::*;

#[test]
fn omni_web_html_url_base64_and_image_helpers_handle_boundaries() {
    assert!(validate_http_url("https://example.com/docs").is_ok());
    assert!(validate_http_url("http://example.com").is_ok());
    assert!(validate_http_url("ftp://example.com").is_err());
    assert!(validate_http_url("").is_err());
    assert_eq!(url_encode_query_component("a b+c/d"), "a+b%2Bc%2Fd");
    assert_eq!(url_decode_percent("hello%20world%21"), "hello world!");
    assert_eq!(
        decode_html_entities("a &amp; b &lt;c&gt; &quot;d&quot; &#39;e&#39;"),
        "a & b <c> \"d\" 'e'"
    );
    let html: &str = "<html><head><title>Test Page</title><style>body{color:red}</style><script>alert(1)</script></head><body><h1>Hello</h1><p>World &amp; Friends</p></body></html>";
    let (title, md): (String, String) = html_to_clean_markdown(html);
    assert_eq!(title, "Test Page");
    assert!(md.contains("Hello"));
    assert!(md.contains("World & Friends"));
    assert!(!md.contains("alert(1)"));
    let ddg_html: &str = concat!(
        "<div><a class=\"result__a\" href=\"https://duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.com%2Fguide\">",
        "Example Guide</a><a class=\"result__snippet\">Fast Rust UI toolkit</a></div>",
        "<div><a class=\"result__a\" href=\"https://example.org/api\">",
        "API Docs</a><a class=\"result__snippet\">Reference manual</a></div>"
    );
    let hits: Vec<WebSearchHit> = parse_web_search_html(ddg_html, 5);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].get_title(), "Example Guide");
    assert!(hits[0].get_url().contains("example.com/guide"));
    assert!(parse_web_search_html(ddg_html, 0).is_empty());
    assert_eq!(OmniMemoryStore::encode_base64_standard(b"euv"), "ZXV2");
    assert_eq!(OmniMemoryStore::encode_base64_standard(b"ab"), "YWI=");
    assert_eq!(OmniMemoryStore::encode_base64_standard(b"a"), "YQ==");
    let png_header: [u8; 24] = [
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0,
        0, 64, 0, 0, 0, 32,
    ];
    let img_info: ImageInspectionResult =
        inspect_image_bytes("icon.png", &png_header, false).unwrap();
    assert_eq!(img_info.get_width(), 64);
    assert_eq!(img_info.get_height(), 32);
    assert_eq!(img_info.get_mime_type(), "image/png");
    assert!(inspect_image_bytes("bad.bin", b"not-an-image", false).is_err());
}

#[test]
fn try_execute_omni_tool_covers_memory_git_glob_files_image_http_and_readonly_guards() {
    let root: PathBuf = make_temp_dir("omni-dispatch");
    init_sample_git_repo(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join("notes.txt"), "hello world\n").unwrap();
    let png_bytes: [u8; 24] = [
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0,
        0, 16, 0, 0, 0, 16,
    ];
    fs::write(root.join("logo.png"), png_bytes).unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::Linux,
        PermissionMode::AutoSafe,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(pol);
    }
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(root.join("memory.json"));
    assert!(try_execute_omni_tool(&engine, &mem_store, "not_an_omni_tool", &json!({})).is_none());
    let (store_out, store_mut, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &engine,
            &mem_store,
            TOOL_MEMORY_SAVE,
            &json!({"key":"deploy_branch","content":"Always release from master after green CI","tags":["release","ci"]}),
        )
        .unwrap();
    assert!(!store_mut);
    assert!(store_out.contains("deploy_branch"));
    let (recall_out, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MEMORY_SEARCH,
        &json!({"query":"release master ci","limit":5}),
    )
    .unwrap();
    assert!(recall_out.contains("deploy_branch"));
    let (forget_out, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MEMORY_DELETE,
        &json!({"key":"deploy_branch"}),
    )
    .unwrap();
    assert!(forget_out.contains("true") || forget_out.contains("deleted"));
    let (git_st, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_GIT_STATUS, &json!({})).unwrap();
    assert!(git_st.contains("branch") || git_st.contains("entries"));
    let (git_df, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_GIT_DIFF, &json!({})).unwrap();
    assert!(!git_df.is_empty());
    let (git_lg, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_GIT_LOG, &json!({"limit":3})).unwrap();
    assert!(git_lg.contains("entries") || git_lg.contains("commit"));
    let (glob_out, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_GLOB_FILES,
        &json!({"pattern":"**/*.rs","max_results":20}),
    )
    .unwrap();
    assert!(glob_out.contains("src/main.rs"));
    let (img_out, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_INSPECT_IMAGE,
        &json!({"path":"logo.png","include_base64":true}),
    )
    .unwrap();
    assert!(img_out.contains("image/png"));
    let (mv_out, mv_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_MOVE_FILE,
        &json!({"from":"notes.txt","to":"notes_moved.txt"}),
    )
    .unwrap();
    assert!(mv_mut);
    assert!(mv_out.contains("notes_moved.txt"));
    let (del_out, del_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_DELETE_FILE,
        &json!({"path":"notes_moved.txt"}),
    )
    .unwrap();
    assert!(del_mut);
    assert!(del_out.contains("notes_moved.txt"));
    let (http_err, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_HTTP_REQUEST_CALL,
        &json!({"method":"GET","url":"ftp://invalid.local/resource"}),
    )
    .unwrap();
    assert!(http_err.contains("error"));
    let (speak_err, _, _): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&engine, &mem_store, TOOL_SPEAK_TEXT, &json!({"text":"   "}))
            .unwrap();
    assert!(speak_err.contains("error"));
    let readonly_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::Linux,
        PermissionMode::PlanReadOnly,
    );
    let (ro_del, ro_mut, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &readonly_engine,
        &mem_store,
        TOOL_DELETE_FILE,
        &json!({"path":"src/main.rs"}),
    )
    .unwrap();
    assert!(!ro_mut);
    assert!(ro_del.contains("error") || ro_del.contains("PlanReadOnly") || ro_del.contains("read"));
    let (ro_http, _, _): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &readonly_engine,
        &mem_store,
        TOOL_HTTP_REQUEST_CALL,
        &json!({"method":"POST","url":"https://example.com/api","body":"{}"}),
    )
    .unwrap();
    assert!(ro_http.contains("error") || ro_http.contains("Plan"));
    assert!(!default_omni_memory_path().to_string_lossy().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn llm_cline_parser_tool_formatters_and_analytics_from_events_cover_edge_cases() {
    let cline_raw: &str = concat!(
        "{\"providers\":{\"openai\":{\"baseUrl\":\"https://api.example.com/v1\",\"apiKey\":\"sk-123\",\"model\":\"gpt-4.1\"},",
        "\"anthropic\":{\"base_url\":\"https://api.anthropic.com\",\"api_key\":\"sk-ant\",\"model_id\":\"claude-3-7-sonnet\"},",
        "\"broken\":{\"model\":\"missing-url\"}}}"
    );
    let parsed: Vec<ModelProviderProfile> = parse_cline_json_providers(cline_raw);
    assert_eq!(parsed.len(), 2);
    assert!(parse_cline_json_providers("{bad-json").is_empty());
    assert!(parse_cline_json_providers("{}").is_empty());
    let cmd_out: CommandExecutionOutcome = CommandExecutionOutcome::default();
    assert!(ProviderStepResponse::format_command_outcome_tool_json(&cmd_out).contains("exit_code"));
    let write_out: FileWriteOutcome = FileWriteOutcome::default();
    assert!(
        ProviderStepResponse::format_file_write_outcome_tool_json(&write_out)
            .contains("bytes_written")
    );
    assert!(ProviderStepResponse::format_approval_denied_tool_json().contains("denied"));
    assert!(
        ProviderStepResponse::format_tool_error_json("ERR_TEST", "failed").contains("ERR_TEST")
    );
    assert!(
        format_tool_error_with_hint("read_file", "ERR_MISSING", "not found", "check path")
            .contains("check path")
    );
    let long_text: String = "x".repeat(500);
    let budgeted: String = ProviderStepResponse::budget_tool_output(&long_text, 120);
    assert!(budgeted.len() <= 240);
    assert!(budgeted.contains("truncated"));
    let mut evt: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = evt
        .set_timestamp_epoch_secs(1_700_000_000)
        .set_thread_id("t1".to_string())
        .set_model_id("gpt-4.1".to_string())
        .set_prompt_tokens(50)
        .set_completion_tokens(25)
        .set_total_tokens(75)
        .set_success(true);
    let tmp_dir: PathBuf = make_temp_dir("analytics-from-events");
    let store: AnalyticsStore = AnalyticsStore::from_events(tmp_dir.join("a.json"), vec![evt]);
    assert_eq!(store.events_snapshot().len(), 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp_dir);
    assert!(!default_skill_sources_path().to_string_lossy().is_empty());
}

#[test]
fn dynamic_ui_runtime_registry_telemetry_and_run_dynamic_logic_tools_work_end_to_end() {
    let root: PathBuf = make_temp_dir("dynamic-ui-runtime");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(root.clone()),
        DevicePlatform::MacOs,
        PermissionMode::default(),
    );
    let schemas: Vec<Value> = build_agent_tool_schemas();
    let web_schemas: Vec<Value> = ProviderStepResponse::build_web_client_safe_tool_schemas();
    for expected in [
        TOOL_GET_DYNAMIC_UI_STATE,
        TOOL_GET_DYNAMIC_UI_EVENTS,
        TOOL_RUN_DYNAMIC_LOGIC,
    ] {
        assert!(schemas.iter().any(|s: &Value| {
            s.pointer("/function/name").and_then(Value::as_str) == Some(expected)
        }));
        assert!(web_schemas.iter().any(|s: &Value| {
            s.pointer("/function/name").and_then(Value::as_str) == Some(expected)
        }));
    }
    let run_schema: &Value = schemas
        .iter()
        .find(|s: &&Value| {
            s.pointer("/function/name").and_then(Value::as_str) == Some(TOOL_RUN_DYNAMIC_LOGIC)
        })
        .unwrap();
    assert_eq!(
        run_schema
            .pointer("/function/parameters/properties/ops/items/type")
            .and_then(Value::as_str),
        Some("object")
    );

    let render_call: LlmToolCall = LlmToolCall::new(
        "call_render".to_string(),
        TOOL_RENDER_EUV_UI.to_string(),
        json!({
            "openui": "app_id = \"feed_app\"\ntitle = \"Live Feed\"\nstate = { items: [{ id: 1, name: \"Alpha\", score: 40 }, { id: 2, name: \"Beta\", score: 90 }, { id: 3, name: \"Gamma\", score: 70 }], selected: \"\" }\nroot = Column([Text(\"Feed\")])"
        })
        .to_string(),
    );
    let (render_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &render_call);
    assert!(render_out.contains("\"mounted\":true"));
    let mut initial_state: BTreeMap<String, Value> = engine
        .get_dynamic_app_snapshot("feed_app")
        .unwrap()
        .get_state()
        .clone();
    let _: &mut Value = initial_state
        .entry("selected".to_string())
        .or_insert_with(|| json!(""));
    let mut handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    let _: Option<Vec<DynamicLogicOp>> = handlers.insert(
        "select_top".to_string(),
        vec![
            DynamicLogicOp::SortItems {
                key: "items".to_string(),
                by_field: "score".to_string(),
                descending: true,
            },
            DynamicLogicOp::EvalExpr {
                target_key: "selected".to_string(),
                expr: "items[0].name".to_string(),
            },
            DynamicLogicOp::EmitEvent {
                event_type: "custom".to_string(),
                target_id: "feed_list".to_string(),
                payload_expr: "selected".to_string(),
            },
            DynamicLogicOp::Return {
                value_expr: "selected".to_string(),
            },
        ],
    );
    engine.register_dynamic_app("feed_app", "Live Feed", &initial_state, &handlers);

    engine.update_dynamic_scroll_metrics(
        "feed_app",
        "Live Feed",
        "feed_list",
        DynamicScrollMetrics::new(0.0, 240.0, 0.0, 40.0, 400.0, 1200.0, 0.3),
    );
    let _: DynamicUiEventRecord = engine.record_dynamic_ui_event(
        "feed_app",
        "Live Feed",
        "click",
        "row_2",
        "Beta",
        json!({"item": {"id": 2, "name": "Beta"}, "index": 1}),
    );

    let state_call: LlmToolCall = LlmToolCall::new(
        "call_state".to_string(),
        TOOL_GET_DYNAMIC_UI_STATE.to_string(),
        json!({"app_id": "feed_app"}).to_string(),
    );
    let (state_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &state_call);
    let state_json: Value = serde_json::from_str(&state_out).unwrap();
    assert_eq!(
        state_json.pointer("/ok").and_then(Value::as_bool),
        Some(true)
    );
    assert_eq!(
        state_json
            .pointer("/app/scroll_positions/feed_list/scroll_y")
            .and_then(Value::as_f64),
        Some(240.0)
    );
    assert_eq!(
        state_json
            .pointer("/app/last_event/target_label")
            .and_then(Value::as_str),
        Some("Beta")
    );

    let events_call: LlmToolCall = LlmToolCall::new(
        "call_events".to_string(),
        TOOL_GET_DYNAMIC_UI_EVENTS.to_string(),
        json!({"app_id": "feed_app", "event_type": "click", "limit": 5}).to_string(),
    );
    let (events_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &events_call);
    let events_json: Value = serde_json::from_str(&events_out).unwrap();
    assert_eq!(
        events_json.pointer("/count").and_then(Value::as_u64),
        Some(1)
    );
    assert_eq!(
        events_json
            .pointer("/events/0/payload/item/name")
            .and_then(Value::as_str),
        Some("Beta")
    );

    let logic_call: LlmToolCall = LlmToolCall::new(
        "call_logic".to_string(),
        TOOL_RUN_DYNAMIC_LOGIC.to_string(),
        json!({
            "app_id": "feed_app",
            "handler_id": "select_top",
            "persist": true
        })
        .to_string(),
    );
    let (logic_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        ProviderStepResponse::execute_agent_tool_call(&engine, &logic_call);
    let logic_json: Value = serde_json::from_str(&logic_out).unwrap();
    assert_eq!(
        logic_json.pointer("/ok").and_then(Value::as_bool),
        Some(true)
    );
    assert_eq!(
        logic_json.pointer("/report/result").and_then(Value::as_str),
        Some("Beta")
    );
    assert_eq!(
        engine
            .get_dynamic_app_snapshot("feed_app")
            .unwrap()
            .get_state()
            .get("selected")
            .and_then(Value::as_str),
        Some("Beta")
    );

    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
