use super::*;

#[test]
fn custom_model_store_validates_upserts_selects_and_parses_env_refs() {
    let presets: Vec<ProviderPresetSpec> = default_provider_presets();
    assert_eq!(presets.len(), 8);
    assert_eq!(
        parse_env_secret_reference("{env:OPENAI_API_KEY}"),
        Some("OPENAI_API_KEY".to_string())
    );
    assert_eq!(
        parse_env_secret_reference("$DEEPSEEK_API_KEY"),
        Some("DEEPSEEK_API_KEY".to_string())
    );
    assert_eq!(parse_env_secret_reference("sk-literal-secret"), None);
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
    assert_eq!(parse_agent_command("/models"), Ok(AgentCommand::Models));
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
