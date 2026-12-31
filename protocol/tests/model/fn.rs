use super::*;

#[test]
fn custom_model_store_validates_upserts_selects_and_parses_env_refs() {
    let presets: Vec<ProviderPresetSpec> = ModelConfigStore::default_provider_presets();
    assert_eq!(presets.len(), 8);
    assert_eq!(
        ModelConfigStore::parse_env_secret_reference("{env:OPENAI_API_KEY}"),
        Some("OPENAI_API_KEY".to_string())
    );
    assert_eq!(
        ModelConfigStore::parse_env_secret_reference("$DEEPSEEK_API_KEY"),
        Some("DEEPSEEK_API_KEY".to_string())
    );
    assert_eq!(
        ModelConfigStore::parse_env_secret_reference("sk-literal-secret"),
        None
    );
    let mut store: ModelConfigStore = ModelConfigStore::default();
    assert!(store.active_profile().is_none());
    let invalid: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "bad".to_string(),
        "Bad".to_string(),
        ProviderWireApi::OpenAiChat,
        "ftp://invalid".to_string(),
        String::new(),
        "m".to_string(),
    );
    assert!(store.upsert_profile(invalid, true).is_err());
    let deepseek: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "deepseek".to_string(),
        "DeepSeek".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.deepseek.com/v1/".to_string(),
        "{env:DEEPSEEK_API_KEY}".to_string(),
        "deepseek-chat".to_string(),
    );
    assert_eq!(
        deepseek.normalized_base_url(),
        "https://api.deepseek.com/v1"
    );
    store.upsert_profile(deepseek, true).unwrap();
    assert_eq!(
        store.active_profile().unwrap().get_model_id(),
        "deepseek-chat"
    );
    let local: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "local-ollama".to_string(),
        "Local Ollama".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:11434/v1".to_string(),
        "ollama".to_string(),
        "qwen2.5-coder:32b".to_string(),
    );
    store.upsert_profile(local, false).unwrap();
    assert!(store.select_profile("Local Ollama"));
    assert_eq!(store.active_profile().unwrap().get_id(), "local-ollama");
    assert!(store.remove_profile("local-ollama"));
    assert_eq!(store.active_profile().unwrap().get_id(), "deepseek");
    assert_eq!(AgentCommand::parse("/models"), Ok(AgentCommand::Models));
}

#[test]
fn agent_call_record_round_trips_serde_and_formats_category_status_and_target() {
    let mut mcp_rec: AgentCallRecord = AgentCallRecord::new(
        "call-1".to_string(),
        AgentCallCategory::McpCall,
        "github".to_string(),
        "search_issues".to_string(),
        r#"{"query":"bug"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    mcp_rec.set_message_id("turn-4".to_string());
    mcp_rec.set_output_text(r#"{"count":3}"#.to_string());
    mcp_rec.set_duration_ms(42);
    mcp_rec.set_timestamp("12:34:56".to_string());
    assert_eq!(mcp_rec.get_category().badge_label(), CALL_CAT_BADGE_MCP);
    assert_eq!(mcp_rec.get_status().badge_label(), CALL_STATUS_BADGE_OK);
    assert!(mcp_rec.get_status().is_terminal());
    assert_eq!(mcp_rec.display_target(), "github/search_issues");
    let encoded: String = to_string(&mcp_rec).unwrap();
    let decoded: AgentCallRecord = from_str(&encoded).unwrap();
    assert_eq!(decoded, mcp_rec);
    let legacy_partial: AgentCallRecord =
        from_str(r#"{"id":"call-legacy","name":"read_file"}"#).unwrap();
    assert_eq!(legacy_partial.get_category(), AgentCallCategory::ToolCall);
    assert_eq!(legacy_partial.get_status(), AgentCallStatus::Running);
    assert!(!legacy_partial.get_status().is_terminal());
    assert_eq!(legacy_partial.display_target(), "read_file");
}

#[test]
fn thinking_blocks_reasoning_fields_and_stream_event_roundtrip_backward_compatibly() {
    let tb: LlmThinkingBlock =
        LlmThinkingBlock::thinking("Inspect workspace".to_string(), "sig-abc-123".to_string());
    assert_eq!(tb.get_kind(), THINKING_BLOCK_KIND_THINKING);
    assert_eq!(tb.get_thinking(), "Inspect workspace");
    assert_eq!(tb.get_signature(), "sig-abc-123");
    assert!(tb.get_data().is_empty());
    let rb: LlmThinkingBlock = LlmThinkingBlock::redacted("opaque-redacted-bytes".to_string());
    assert_eq!(rb.get_kind(), THINKING_BLOCK_KIND_REDACTED);
    assert_eq!(rb.get_data(), "opaque-redacted-bytes");
    let mut call: LlmToolCall = LlmToolCall::new(
        "call_gem".to_string(),
        "read_file".to_string(),
        r#"{"path":"Cargo.toml"}"#.to_string(),
    );
    call.set_thought_signature("gem-sig-99".to_string());
    let mut msg: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, "Done".to_string());
    msg.set_tool_calls(vec![call.clone()]);
    msg.set_reasoning_content("Inspect workspace".to_string());
    msg.set_thinking_blocks(vec![tb.clone(), rb.clone()]);
    let encoded_msg: String = to_string(&msg).unwrap();
    let decoded_msg: LlmChatMessage = from_str(&encoded_msg).unwrap();
    assert_eq!(decoded_msg, msg);
    assert_eq!(
        decoded_msg.get_tool_calls()[0].get_thought_signature(),
        "gem-sig-99"
    );
    let legacy_msg: LlmChatMessage =
        from_str(r#"{"role":"assistant","content":"legacy"}"#).unwrap();
    assert!(legacy_msg.get_reasoning_content().is_empty());
    assert!(legacy_msg.get_thinking_blocks().is_empty());
    let legacy_call: LlmToolCall =
        from_str(r#"{"call_id":"c1","name":"read_file","arguments_json":"{}"}"#).unwrap();
    assert!(legacy_call.get_thought_signature().is_empty());
    let mut turn: LlmAgentTurnResult =
        LlmAgentTurnResult::new("Answer".to_string(), "step-5".to_string(), 1, 50, 100, 20);
    turn.set_reasoning_content("Step-by-step reasoning".to_string());
    let turn_json: String = to_string(&turn).unwrap();
    let decoded_turn: LlmAgentTurnResult = from_str(&turn_json).unwrap();
    assert_eq!(
        decoded_turn.get_reasoning_content(),
        "Step-by-step reasoning"
    );
    let ev: LlmStreamEvent = LlmStreamEvent::ReasoningDelta("thinking...".to_string());
    assert_eq!(
        ev,
        LlmStreamEvent::ReasoningDelta("thinking...".to_string())
    );
}

#[test]
fn model_profile_generic_request_params_parse_format_merge_and_migrate_legacy_json() {
    let openai_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "openai".to_string(),
        "OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "{env:OPENAI_API_KEY}".to_string(),
        "gpt-5".to_string(),
    );
    assert!(openai_profile.get_request_params().is_empty());
    let anthropic_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "anthropic".to_string(),
        "Anthropic".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "{env:ANTHROPIC_API_KEY}".to_string(),
        "claude-sonnet-4-5".to_string(),
    );
    assert_eq!(
        anthropic_profile
            .get_request_params()
            .get(PARAM_KEY_MAX_TOKENS),
        Some(&json!(DEFAULT_MODEL_MAX_TOKENS))
    );
    assert_eq!(
        ModelProviderProfile::parse_param_value("64000"),
        json!(64000)
    );
    assert_eq!(ModelProviderProfile::parse_param_value("0.25"), json!(0.25));
    assert_eq!(ModelProviderProfile::parse_param_value("true"), json!(true));
    assert_eq!(ModelProviderProfile::parse_param_value("null"), Value::Null);
    assert_eq!(
        ModelProviderProfile::parse_param_value(r#"{"type":"enabled","budget_tokens":4096}"#),
        json!({"type": "enabled", "budget_tokens": 4096})
    );
    assert_eq!(
        ModelProviderProfile::parse_param_value(r#"["END","STOP"]"#),
        json!(["END", "STOP"])
    );
    assert_eq!(
        ModelProviderProfile::parse_param_value("high"),
        json!("high")
    );
    assert_eq!(
        ModelProviderProfile::parse_param_value(r#""123""#),
        json!("123")
    );
    assert_eq!(
        ModelProviderProfile::format_param_value(&json!("high")),
        "high"
    );
    assert_eq!(
        ModelProviderProfile::format_param_value(&json!("123")),
        r#""123""#
    );
    assert_eq!(
        ModelProviderProfile::format_param_value(&json!(8192)),
        "8192"
    );
    assert_eq!(
        ModelProviderProfile::format_param_value(&json!(true)),
        "true"
    );
    let round_trip_str: Value = ModelProviderProfile::parse_param_value(
        &ModelProviderProfile::format_param_value(&json!("123")),
    );
    assert_eq!(round_trip_str, json!("123"));
    let mut custom_profile: ModelProviderProfile = openai_profile.clone();
    let mut params: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = params.insert("max_completion_tokens".to_string(), json!(16384));
    let _: Option<Value> = params.insert("reasoning.effort".to_string(), json!("high"));
    let _: Option<Value> = params.insert("reasoning.summary".to_string(), json!("auto"));
    let _: Option<Value> = params.insert("   ".to_string(), json!("ignored"));
    let _: &mut ModelProviderProfile = custom_profile.set_request_params(params);
    let mut payload: Value = json!({"model": "gpt-5", "messages": []});
    custom_profile.apply_request_params(&mut payload);
    assert_eq!(payload["max_completion_tokens"], json!(16384));
    assert_eq!(payload["reasoning"]["effort"], json!("high"));
    assert_eq!(payload["reasoning"]["summary"], json!("auto"));
    assert!(payload.get("   ").is_none());
    let legacy_openai_json: &str = r#"{
        "id": "legacy-oai",
        "name": "Legacy OpenAI",
        "wire_api": "open_ai_chat",
        "base_url": "https://api.openai.com/v1",
        "api_key": "sk-test",
        "model_id": "gpt-4o",
        "context_window": 128000,
        "max_tokens": 4096,
        "temperature": 0.2,
        "reasoning_effort": "high"
    }"#;
    let migrated_oai: ModelProviderProfile = from_str(legacy_openai_json).unwrap();
    assert_eq!(
        migrated_oai
            .get_request_params()
            .get(PARAM_KEY_MAX_COMPLETION_TOKENS),
        Some(&json!(4096))
    );
    assert!(
        migrated_oai
            .get_request_params()
            .get(PARAM_KEY_MAX_TOKENS)
            .is_none()
    );
    assert_eq!(
        migrated_oai.get_request_params().get("temperature"),
        Some(&json!(0.2))
    );
    assert_eq!(
        migrated_oai.get_request_params().get("reasoning_effort"),
        Some(&json!("high"))
    );
    let legacy_gateway_gpt5_json: &str = r#"{
        "id": "legacy-gw-gpt5",
        "name": "Legacy Gateway GPT-5",
        "wire_api": "open_ai_chat",
        "base_url": "https://gateway.example.com/v1",
        "api_key": "sk-gw",
        "model_id": "openai/gpt-5-mini",
        "max_tokens": 8192
    }"#;
    let migrated_gw_gpt5: ModelProviderProfile = from_str(legacy_gateway_gpt5_json).unwrap();
    assert_eq!(
        migrated_gw_gpt5
            .get_request_params()
            .get(PARAM_KEY_MAX_COMPLETION_TOKENS),
        Some(&json!(8192))
    );
    let legacy_o3_json: &str = r#"{
        "id": "legacy-o3",
        "name": "Legacy O3",
        "wire_api": "open_ai_chat",
        "base_url": "https://gateway.example.com/v1",
        "api_key": "sk-gw",
        "model_id": "o3-mini",
        "max_tokens": 4096
    }"#;
    let migrated_o3: ModelProviderProfile = from_str(legacy_o3_json).unwrap();
    assert_eq!(
        migrated_o3
            .get_request_params()
            .get(PARAM_KEY_MAX_COMPLETION_TOKENS),
        Some(&json!(4096))
    );
    let legacy_deepseek_json: &str = r#"{
        "id": "legacy-ds",
        "name": "Legacy DeepSeek",
        "wire_api": "open_ai_chat",
        "base_url": "https://api.deepseek.com/v1",
        "api_key": "sk-ds",
        "model_id": "deepseek-chat",
        "max_tokens": 4096
    }"#;
    let migrated_ds: ModelProviderProfile = from_str(legacy_deepseek_json).unwrap();
    assert_eq!(
        migrated_ds.get_request_params().get(PARAM_KEY_MAX_TOKENS),
        Some(&json!(4096))
    );
    assert!(ModelProviderProfile::prefers_max_completion_tokens(
        "https://api.openai.com/v1",
        "gpt-4o"
    ));
    assert!(ModelProviderProfile::prefers_max_completion_tokens(
        "https://proxy.example.com/v1",
        "o4-mini"
    ));
    assert!(!ModelProviderProfile::prefers_max_completion_tokens(
        "https://api.deepseek.com/v1",
        "deepseek-chat"
    ));
    let re_encoded: String = to_string(&migrated_oai).unwrap();
    let re_val: Value = from_str(&re_encoded).unwrap();
    assert!(re_val.get("max_tokens").is_none());
    assert!(re_val.get("temperature").is_none());
    assert!(re_val.get("reasoning_effort").is_none());
    assert!(re_val.get("request_params").is_some());
    let legacy_gemini_json: &str = r#"{
        "id": "legacy-gem",
        "name": "Legacy Gemini",
        "wire_api": "gemini_generate_content",
        "base_url": "https://generativelanguage.googleapis.com/v1beta",
        "api_key": "gm-test",
        "model_id": "gemini-2.5-pro",
        "max_tokens": 8192,
        "temperature": 0.5
    }"#;
    let migrated_gem: ModelProviderProfile = from_str(legacy_gemini_json).unwrap();
    assert_eq!(
        migrated_gem
            .get_request_params()
            .get("generationConfig.maxOutputTokens"),
        Some(&json!(8192))
    );
    assert_eq!(
        migrated_gem
            .get_request_params()
            .get("generationConfig.temperature"),
        Some(&json!(0.5))
    );
    let legacy_responses_json: &str = r#"{
        "id": "legacy-resp",
        "name": "Legacy Responses",
        "wire_api": "open_ai_responses",
        "base_url": "https://api.openai.com/v1",
        "api_key": "sk-test",
        "model_id": "gpt-5-codex",
        "max_tokens": 12000,
        "reasoning_effort": "medium"
    }"#;
    let migrated_resp: ModelProviderProfile = from_str(legacy_responses_json).unwrap();
    assert_eq!(
        migrated_resp.get_request_params().get("max_output_tokens"),
        Some(&json!(12000))
    );
    assert_eq!(
        migrated_resp.get_request_params().get("reasoning.effort"),
        Some(&json!("medium"))
    );
    let explicit_empty_json: &str = r#"{
        "id": "explicit-empty",
        "name": "Explicit Empty",
        "wire_api": "open_ai_chat",
        "base_url": "https://api.openai.com/v1",
        "api_key": "sk-test",
        "model_id": "gpt-5",
        "max_tokens": 8192,
        "request_params": {}
    }"#;
    let explicit_empty: ModelProviderProfile = from_str(explicit_empty_json).unwrap();
    assert!(explicit_empty.get_request_params().is_empty());
    assert_eq!(ModelProviderProfile::parse_param_value("   "), json!(""));
    let padded_fmt: String = ModelProviderProfile::format_param_value(&json!("  hi  "));
    assert_eq!(
        ModelProviderProfile::parse_param_value(&padded_fmt),
        json!("  hi  ")
    );
    let mut merge_prof: ModelProviderProfile = openai_profile.clone();
    let _: Option<Value> = merge_prof
        .get_mut_request_params()
        .insert("a..b".to_string(), json!(1));
    let _: Option<Value> = merge_prof
        .get_mut_request_params()
        .insert("scalar.child".to_string(), json!("promoted"));
    let _: Option<Value> = merge_prof
        .get_mut_request_params()
        .insert("nested".to_string(), json!({"y": 2, "inner": {"b": true}}));
    let mut merge_payload: Value =
        json!({"scalar": 99, "nested": {"x": 1, "inner": {"a": true}}, "a..b": 0});
    merge_prof.apply_request_params(&mut merge_payload);
    assert_eq!(merge_payload["a..b"], json!(1));
    assert_eq!(merge_payload["scalar"]["child"], json!("promoted"));
    assert_eq!(merge_payload["nested"]["x"], json!(1));
    assert_eq!(merge_payload["nested"]["y"], json!(2));
    assert_eq!(merge_payload["nested"]["inner"]["a"], json!(true));
    assert_eq!(merge_payload["nested"]["inner"]["b"], json!(true));
    let mut non_obj_payload: Value = Value::Null;
    merge_prof.apply_request_params(&mut non_obj_payload);
    assert_eq!(non_obj_payload, Value::Null);
    assert_eq!(openai_profile.configured_max_output_tokens(), 0);
    assert_eq!(
        anthropic_profile.configured_max_output_tokens(),
        u64::from(DEFAULT_MODEL_MAX_TOKENS)
    );
    let mut nested_gem: ModelProviderProfile = openai_profile.clone();
    let _: Option<Value> = nested_gem.get_mut_request_params().insert(
        PARAM_KEY_GEMINI_GENERATION_CONFIG.to_string(),
        json!({"maxOutputTokens": 4096}),
    );
    assert_eq!(nested_gem.configured_max_output_tokens(), 4096);
    let _: Option<Value> = nested_gem
        .get_mut_request_params()
        .insert(PARAM_KEY_MAX_COMPLETION_TOKENS.to_string(), json!(12_000));
    assert_eq!(nested_gem.configured_max_output_tokens(), 12_000);
}
