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
