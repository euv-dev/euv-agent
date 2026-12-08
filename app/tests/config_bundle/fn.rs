use super::*;

#[test]
fn app_state_persists_single_redacted_config_and_separate_secrets_vault() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("unified-config-app");
    seed_sample_workspace(&ws);
    reset_reactive_runtime();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let _: bool = state
        .get_model_form_id()
        .set("custom-vault-model".to_string());
    let _: bool = state
        .get_model_form_name()
        .set("Custom Vault Model".to_string());
    let _: bool = state
        .get_model_form_base_url()
        .set("https://api.openai.com/v1".to_string());
    let _: bool = state
        .get_model_form_api_key()
        .set("sk-app-live-secret-555".to_string());
    let _: bool = state.get_model_form_model_id().set("gpt-5.2".to_string());
    state.save_model_form_and_activate().unwrap();
    let mut voice_cfg: VoiceConfig = state.get_voice_config().get_untracked();
    let _: &mut VoiceConfig = voice_cfg
        .set_api_key("sk-voice-app-secret-666".to_string())
        .set_auto_speak_replies(true);
    state.update_voice_config(voice_cfg);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_reduced_motion(true);
    state.update_preferences(prefs);
    let config_path: PathBuf = state.active_client_config_path();
    let vault_path: PathBuf = state.active_secrets_vault_path();
    assert!(config_path.is_file());
    assert!(vault_path.is_file());
    let raw_config: String = fs::read_to_string(&config_path).unwrap();
    assert!(!raw_config.contains("sk-app-live-secret-555"));
    assert!(!raw_config.contains("sk-voice-app-secret-666"));
    assert!(raw_config.contains("{secret:model.custom-vault-model.api_key}"));
    assert!(raw_config.contains("{secret:voice.api_key}"));
    assert_eq!(
        state.resolve_runtime_secret("{secret:model.custom-vault-model.api_key}"),
        "sk-app-live-secret-555"
    );
    assert_eq!(
        state.resolve_runtime_secret("{secret:voice.api_key}"),
        "sk-voice-app-secret-666"
    );
    let active_key_ref: String = state
        .get_model_store()
        .get_untracked()
        .active_profile()
        .unwrap()
        .get_api_key()
        .clone();
    assert_eq!(active_key_ref, "{secret:model.custom-vault-model.api_key}");
    let ws_copy: PathBuf = make_app_temp_dir("unified-config-app-copy");
    seed_sample_workspace(&ws_copy);
    let copy_session_dir: PathBuf = ws_copy.join(".euv-agent-session");
    fs::create_dir_all(&copy_session_dir).unwrap();
    let _: u64 = fs::copy(&config_path, copy_session_dir.join(CLIENT_CONFIG_FILE_NAME)).unwrap();
    reset_reactive_runtime();
    let spec_copy: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws_copy.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app2, state2): (App, AgentClientState) =
        create_agent_app_for_platform(spec_copy).unwrap();
    assert!(
        state2
            .get_user_preferences()
            .get_untracked()
            .get_reduced_motion()
    );
    assert!(
        state2
            .get_voice_config()
            .get_untracked()
            .get_auto_speak_replies()
    );
    assert_eq!(
        state2
            .get_model_store()
            .get_untracked()
            .active_profile()
            .unwrap()
            .get_id(),
        "custom-vault-model"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_copy);
}

#[test]
fn auto_compact_triggers_at_configured_threshold_preserves_recent_and_supports_slash_config() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("auto-compact-app");
    seed_sample_workspace(&ws);
    reset_reactive_runtime();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let _: bool = state
        .get_model_form_id()
        .set("compact-test-model".to_string());
    let _: bool = state
        .get_model_form_name()
        .set("Compact Test Model".to_string());
    let _: bool = state
        .get_model_form_base_url()
        .set("https://api.example.com/v1".to_string());
    let _: bool = state.get_model_form_api_key().set("sk-test".to_string());
    let _: bool = state
        .get_model_form_model_id()
        .set("compact-model".to_string());
    let _: bool = state
        .get_model_form_context_window()
        .set("4096".to_string());
    state.save_model_form_and_activate().unwrap();
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_auto_compact_enabled(true)
        .set_auto_compact_threshold_pct(50)
        .set_auto_compact_keep_recent_turns(3);
    state.update_preferences(prefs);
    assert_eq!(state.active_context_window_tokens(), 4_096);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Please refactor protocol/src/config/impl.rs for unified persistence".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Updated runtime/src/config_store/fn.rs and verified 0600 permissions.".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "!cargo test --workspace".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Recent user turn 1".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Recent assistant turn 2".to_string(),
        vec![DynamicUiBlock::Callout {
            title: "Kept Block".to_string(),
            description: "Must stay intact after compaction".to_string(),
            tone: DynamicTone::Success,
        }],
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Recent user turn 3".to_string(),
        Vec::new(),
    );
    let recent_with_block_id: String = state.get_chat_messages().get_untracked()[4]
        .get_id()
        .clone();
    assert!(
        state
            .get_message_blocks()
            .get_untracked()
            .contains_key(&recent_with_block_id)
    );
    state.get_last_context_tokens().set(1_000);
    assert!(!state.maybe_auto_compact_context());
    assert_eq!(state.get_chat_messages().get_untracked().len(), 6);
    let mut disabled_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = disabled_prefs.set_auto_compact_enabled(false);
    state.update_preferences(disabled_prefs);
    state.get_last_context_tokens().set(3_500);
    assert!(!state.maybe_auto_compact_context());
    assert_eq!(state.get_chat_messages().get_untracked().len(), 6);
    let mut enabled_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = enabled_prefs.set_auto_compact_enabled(true);
    state.update_preferences(enabled_prefs);
    assert!(state.context_occupancy_pct() >= 50);
    assert!(state.maybe_auto_compact_context());
    let after: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(after.len(), 4);
    assert!(after[0].get_content().contains(COMPACT_HEADER_MARKER));
    assert!(
        after[0]
            .get_content()
            .contains("protocol/src/config/impl.rs")
    );
    assert!(
        after[0]
            .get_content()
            .contains("runtime/src/config_store/fn.rs")
    );
    assert_eq!(after[1].get_content(), "Recent user turn 1");
    assert_eq!(after[2].get_content(), "Recent assistant turn 2");
    assert_eq!(after[3].get_content(), "Recent user turn 3");
    assert!(
        state
            .get_message_blocks()
            .get_untracked()
            .contains_key(&recent_with_block_id)
    );
    assert!(state.context_occupancy_pct() < 50);
    assert!(
        state
            .get_status_banner()
            .get_untracked()
            .contains("Auto-compacted context (threshold 50%)")
    );
    state.submit_user_input("/compact threshold 65");
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_auto_compact_threshold_pct(),
        65
    );
    state.submit_user_input("/compact keep 6");
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_auto_compact_keep_recent_turns(),
        6
    );
    state.submit_user_input("/compact auto off");
    assert!(
        !state
            .get_user_preferences()
            .get_untracked()
            .get_auto_compact_enabled()
    );
    let cfg_path_compact: PathBuf = state.active_client_config_path();
    let (persisted, _): (ClientConfigBundle, SecretVaultStore) =
        load_client_config_bundle(&cfg_path_compact);
    assert_eq!(
        persisted.get_preferences().get_auto_compact_threshold_pct(),
        65
    );
    assert_eq!(
        persisted
            .get_preferences()
            .get_auto_compact_keep_recent_turns(),
        6
    );
    assert!(!persisted.get_preferences().get_auto_compact_enabled());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn ai_subagent_directives_define_spawn_drain_and_persist_inside_unified_config() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("subagent-directive-app");
    seed_sample_workspace(&ws);
    reset_reactive_runtime();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    let ai_markdown: &str = "Delegating audit work.\n```subagent\n{\"action\":\"spawn\",\"name\":\"auditor\",\"role\":\"Security Auditor\",\"brief\":\"Audit config redaction\"}\n```\n";
    let handled: usize = state.dispatch_ai_subagent_directives(ai_markdown);
    assert_eq!(handled, 1);
    let task_ids: Vec<String> = state
        .subagent_scheduler()
        .list_tasks()
        .into_iter()
        .map(|rec: AsyncSubAgentTaskRecord| rec.get_task_id().clone())
        .collect();
    assert_eq!(task_ids.len(), 1);
    let wait_res: AsyncSubAgentWaitResult = state.subagent_scheduler().wait_tasks(
        &task_ids,
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(3),
    );
    assert!(!wait_res.get_timed_out());
    assert_eq!(wait_res.get_completed().len(), 1);
    assert!(state.poll_async_subagents());
    assert!(!state.poll_async_subagents());
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        msgs.iter()
            .any(|m: &ChatMessageData| m.get_content().contains("@auditor"))
    );
    let cfg_path_subagent: PathBuf = state.active_client_config_path();
    let (bundle, _): (ClientConfigBundle, SecretVaultStore) =
        load_client_config_bundle(&cfg_path_subagent);
    assert!(bundle.get_subagents().find_profile("auditor").is_some());
    let ws_copy: PathBuf = make_app_temp_dir("subagent-directive-copy");
    seed_sample_workspace(&ws_copy);
    let copy_dir: PathBuf = ws_copy.join(".euv-agent-session");
    fs::create_dir_all(&copy_dir).unwrap();
    let _: u64 = fs::copy(&cfg_path_subagent, copy_dir.join(CLIENT_CONFIG_FILE_NAME)).unwrap();
    reset_reactive_runtime();
    let spec_copy: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws_copy.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app2, state2): (App, AgentClientState) =
        create_agent_app_for_platform(spec_copy).unwrap();
    assert!(
        state2
            .subagent_scheduler()
            .find_profile("auditor")
            .is_some()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_copy);
}

#[test]
fn latest_speakable_assistant_text_tracks_live_streaming_and_skips_client_noise() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-speakable-reply");
    seed_sample_workspace(&ws);
    reset_reactive_runtime();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    assert_eq!(state.latest_speakable_assistant_text(), None);
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Plugin enabled.".to_string(),
        Vec::new(),
    );
    assert_eq!(
        state.latest_speakable_assistant_text().as_deref(),
        Some("Plugin enabled.")
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        "GPT-4o",
        "- **已修复**语音播报内容。\n\n```euv-ui\n{\"kind\":\"callout\",\"title\":\"Hidden\"}\n```"
            .to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Active TTS model set.".to_string(),
        Vec::new(),
    );
    assert_eq!(
        state.latest_speakable_assistant_text().as_deref(),
        Some("已修复语音播报内容。")
    );
    let _: bool = state
        .get_streaming_msg_content()
        .set("### 正在流式输出\n- 第一条实时响应".to_string());
    assert_eq!(
        state.latest_speakable_assistant_text().as_deref(),
        Some("正在流式输出\n第一条实时响应")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn per_model_context_window_switches_cleanly_and_ignores_legacy_global_override() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("per-model-ctx-win");
    seed_sample_workspace(&ws);
    reset_reactive_runtime();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) = create_agent_app_for_platform(spec).unwrap();
    assert_eq!(
        state.active_context_window_tokens(),
        u64::from(DEFAULT_MODEL_CONTEXT_WINDOW)
    );
    let _: bool = state.get_model_form_id().set("model-a".to_string());
    let _: bool = state.get_model_form_name().set("Model A".to_string());
    let _: bool = state
        .get_model_form_base_url()
        .set("https://api.model-a.example/v1".to_string());
    let _: bool = state.get_model_form_api_key().set("sk-model-a".to_string());
    let _: bool = state.get_model_form_model_id().set("small-32k".to_string());
    let _: bool = state
        .get_model_form_context_window()
        .set("32000".to_string());
    state.save_model_form_and_activate().unwrap();
    assert_eq!(state.active_context_window_tokens(), 32_000);
    let _: bool = state.get_model_form_id().set("model-b".to_string());
    let _: bool = state.get_model_form_name().set("Model B".to_string());
    let _: bool = state
        .get_model_form_base_url()
        .set("https://api.model-b.example/v1".to_string());
    let _: bool = state.get_model_form_api_key().set("sk-model-b".to_string());
    let _: bool = state
        .get_model_form_model_id()
        .set("large-200k".to_string());
    let _: bool = state
        .get_model_form_context_window()
        .set("200000".to_string());
    state.save_model_form_and_activate().unwrap();
    assert_eq!(state.active_context_window_tokens(), 200_000);
    state.get_last_context_tokens().set(16_000);
    assert_eq!(state.context_occupancy_pct(), 8);
    assert!(state.select_model_profile("model-a"));
    assert_eq!(state.active_context_window_tokens(), 32_000);
    assert_eq!(state.context_occupancy_pct(), 50);
    assert_eq!(
        state.get_model_form_context_window().get_untracked(),
        "32000"
    );
    assert!(state.select_model_profile("model-b"));
    assert_eq!(state.active_context_window_tokens(), 200_000);
    assert_eq!(state.context_occupancy_pct(), 8);
    assert_eq!(
        state.get_model_form_context_window().get_untracked(),
        "200000"
    );
    state.submit_user_input("/compact window 64000");
    assert_eq!(state.active_context_window_tokens(), 64_000);
    assert_eq!(state.context_occupancy_pct(), 25);
    assert_eq!(
        state.get_model_form_context_window().get_untracked(),
        "64000"
    );
    assert!(state.select_model_profile("model-a"));
    assert_eq!(state.active_context_window_tokens(), 32_000);
    let config_path: PathBuf = state.active_client_config_path();
    let raw_cfg: String = fs::read_to_string(&config_path).unwrap();
    let mut cfg_json: Value = from_str::<Value>(&raw_cfg).unwrap();
    if let Some(prefs_obj) = cfg_json
        .get_mut("preferences")
        .and_then(|v: &mut Value| v.as_object_mut())
    {
        let _: Option<Value> = prefs_obj.insert(
            "context_window_override_tokens".to_string(),
            Value::from(64_000_u64),
        );
    }
    let injected_raw: String = to_string(&cfg_json).unwrap();
    fs::write(&config_path, injected_raw).unwrap();
    let (reloaded_bundle, _): (ClientConfigBundle, SecretVaultStore) =
        load_client_config_bundle(&config_path);
    assert_eq!(
        reloaded_bundle
            .get_models()
            .active_profile()
            .unwrap()
            .get_context_window(),
        32_000
    );
    reset_reactive_runtime();
    let spec2: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app2, state2): (App, AgentClientState) = create_agent_app_for_platform(spec2).unwrap();
    assert_eq!(state2.active_context_window_tokens(), 32_000);
    assert_eq!(
        state2.get_model_form_context_window().get_untracked(),
        "32000"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
