use super::*;

#[test]
fn app_state_persists_single_redacted_config_and_separate_secrets_vault() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("unified-config-app");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
    ReactiveRuntime::reset();
    let spec_copy: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws_copy.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec_copy).unwrap();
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
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
        AgentConfigStore::load_bundle(&cfg_path_compact);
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
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
        AgentConfigStore::load_bundle(&cfg_path_subagent);
    assert!(bundle.get_subagents().find_profile("auditor").is_some());
    let ws_copy: PathBuf = make_app_temp_dir("subagent-directive-copy");
    seed_sample_workspace(&ws_copy);
    let copy_dir: PathBuf = ws_copy.join(".euv-agent-session");
    fs::create_dir_all(&copy_dir).unwrap();
    let _: u64 = fs::copy(&cfg_path_subagent, copy_dir.join(CLIENT_CONFIG_FILE_NAME)).unwrap();
    ReactiveRuntime::reset();
    let spec_copy: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws_copy.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec_copy).unwrap();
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
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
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
        AgentConfigStore::load_bundle(&config_path);
    assert_eq!(
        reloaded_bundle
            .get_models()
            .active_profile()
            .unwrap()
            .get_context_window(),
        32_000
    );
    ReactiveRuntime::reset();
    let spec2: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec2).unwrap();
    assert_eq!(state2.active_context_window_tokens(), 32_000);
    assert!(
        state2
            .get_model_form_context_window()
            .get_untracked()
            .is_empty()
    );
    let active_prof2: ModelProviderProfile = state2
        .get_model_store()
        .get_untracked()
        .active_profile()
        .cloned()
        .expect("active profile");
    state2.load_profile_into_form(&active_prof2);
    assert_eq!(
        state2.get_model_form_context_window().get_untracked(),
        "32000"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn cfg_node_visible(tree: &SceneTree, node_id: NodeId) -> bool {
    let mut current: Option<NodeId> = Some(node_id);
    while let Some(nid) = current {
        let node: &SceneNode = match tree.get_node(nid) {
            Some(node) => node,
            None => return false,
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        current = node.parent_id();
    }
    true
}

fn cfg_is_descendant(tree: &SceneTree, node_id: NodeId, ancestor: NodeId) -> bool {
    let mut current: Option<NodeId> = Some(node_id);
    while let Some(nid) = current {
        if nid == ancestor {
            return true;
        }
        let Some(node) = tree.get_node(nid) else {
            return false;
        };
        current = node.parent_id();
    }
    false
}

fn cfg_find_settings_dialog(tree: &SceneTree) -> Option<NodeId> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let is_dialog: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            a.get_role() == A11yRole::Dialog && a.get_label() == SHELL_MODAL_SETTINGS_TITLE
        });
        if !is_dialog {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if cfg_node_visible(tree, nid) {
            return Some(nid);
        }
    }
    None
}

fn cfg_find_nth_visible_node(app: &App, label: &str, nth: usize) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let dialog_opt: Option<NodeId> = cfg_find_settings_dialog(tree);
            let mut a11y_seen: usize = 0;
            let mut text_fallback: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(dialog_id) = dialog_opt
                    && !cfg_is_descendant(tree, nid, dialog_id)
                {
                    continue;
                }
                if !cfg_node_visible(tree, nid) {
                    continue;
                }
                let has_bounds: bool = tree
                    .node_screen_bounds(nid)
                    .is_some_and(|b: Rect| b.get_width() > 0.0 && b.get_height() > 0.0);
                if !has_bounds {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    if a11y_seen == nth {
                        return Some(nid);
                    }
                    a11y_seen = a11y_seen.saturating_add(1);
                    continue;
                }
                if nth == 0
                    && text_fallback.is_none()
                    && let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt.trim() == label
                {
                    text_fallback = Some(node.parent_id().unwrap_or(nid));
                }
            }
            text_fallback
        },
        None,
    )
}

fn cfg_find_visible_node(app: &App, label: &str) -> Option<NodeId> {
    cfg_find_nth_visible_node(app, label, 0)
}

fn cfg_find_visible_switch(app: &App) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let dialog_opt: Option<NodeId> = cfg_find_settings_dialog(tree);
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(dialog_id) = dialog_opt
                    && !cfg_is_descendant(tree, nid, dialog_id)
                {
                    continue;
                }
                if !cfg_node_visible(tree, nid) {
                    continue;
                }
                let is_switch: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Switch);
                let has_bounds: bool = tree
                    .node_screen_bounds(nid)
                    .is_some_and(|b: Rect| b.get_width() > 0.0 && b.get_height() > 0.0);
                if is_switch && has_bounds {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn cfg_scroll_modal_to_node(app: &mut App, node_id: NodeId) {
    let vp_w: f32 = app.get_window_state().get_logical_width();
    let vp_h: f32 = app.get_window_state().get_logical_height();
    let x: f32 = vp_w * 0.55;
    let y: f32 = vp_h * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..10 {
        let bounds_opt: Option<Rect> = app
            .get_scene()
            .with_read(|tree: &SceneTree| tree.node_screen_bounds(node_id), None);
        let Some(bounds) = bounds_opt else {
            return;
        };
        let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
        if cy >= 110.0 && cy <= vp_h - 110.0 {
            return;
        }
        let delta_y: f32 = cy - y;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, delta_y)));
        let _: FrameStats = app.step_frame().unwrap();
    }
}

fn cfg_click_node_id(app: &mut App, node_id: NodeId) {
    cfg_scroll_modal_to_node(app, node_id);
    let bounds: Rect = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.node_screen_bounds(node_id), None)
        .expect("missing node bounds for click");
    let x: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let y: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
}

fn cfg_click_label(app: &mut App, label: &str) {
    let nid: NodeId = cfg_find_visible_node(app, label)
        .unwrap_or_else(|| panic!("missing visible settings control `{label}`"));
    cfg_click_node_id(app, nid);
}

fn cfg_find_visible_inputs_sorted(app: &App) -> Vec<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let dialog_opt: Option<NodeId> = cfg_find_settings_dialog(tree);
            let mut entries: Vec<(f32, f32, NodeId)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(dialog_id) = dialog_opt
                    && !cfg_is_descendant(tree, nid, dialog_id)
                {
                    continue;
                }
                if !cfg_node_visible(tree, nid) {
                    continue;
                }
                let is_input: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::TextInput);
                if !is_input {
                    continue;
                }
                if let Some(b) = tree.node_screen_bounds(nid)
                    && b.get_width() > 0.0
                    && b.get_height() > 0.0
                {
                    entries.push((b.get_y(), b.get_x(), nid));
                }
            }
            entries.sort_by(|a: &(f32, f32, NodeId), b: &(f32, f32, NodeId)| {
                a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
            });
            entries
                .into_iter()
                .map(|(_, _, nid): (f32, f32, NodeId)| nid)
                .collect()
        },
        Vec::new(),
    )
}

fn cfg_type_into_node_id(app: &mut App, nid: NodeId, text: &str) {
    cfg_click_node_id(app, nid);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('a'),
            Modifiers::new(false, true, false, false),
            false,
        ),
    ));
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(
            KeyCode::Character('a'),
            Modifiers::new(false, true, false, false),
            false,
        ),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    if !text.is_empty() {
        app.dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
    }
    let _: FrameStats = app.step_frame().unwrap();
}

fn cfg_type_into_input_idx(app: &mut App, input_idx: usize, text: &str) {
    let inputs: Vec<NodeId> = cfg_find_visible_inputs_sorted(app);
    let nid: NodeId = *inputs.get(input_idx).unwrap_or_else(|| {
        panic!(
            "missing settings TextInput #{input_idx} (found {})",
            inputs.len()
        )
    });
    cfg_type_into_node_id(app, nid, text);
}

fn cfg_type_into_label(app: &mut App, placeholder: &str, text: &str) {
    let nid: NodeId = cfg_find_visible_node(app, placeholder)
        .unwrap_or_else(|| panic!("missing visible settings input `{placeholder}`"));
    cfg_type_into_node_id(app, nid, text);
}

fn cfg_scene_has_text(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, node): (usize, &SceneNode)| {
                    if !node.get_alive() {
                        return false;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !cfg_node_visible(tree, nid) {
                        return false;
                    }
                    matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt.contains(needle))
                })
        },
        false,
    )
}

#[test]
fn settings_modal_five_categories_voice_audio_models_and_agent_safety_work_end_to_end() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("settings-five-cats-voice");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(cfg_scene_has_text(&app, SET_TAB_GENERAL));
    assert!(cfg_scene_has_text(&app, SET_TAB_MODELS));
    assert!(cfg_scene_has_text(&app, SET_TAB_VOICE));
    assert!(cfg_scene_has_text(&app, SET_TAB_AGENT));
    assert!(cfg_scene_has_text(&app, SET_TAB_EXTENSIONS));
    cfg_click_label(&mut app, SET_TAB_MODELS);
    assert!(cfg_scene_has_text(&app, MOD_FIELD_URL_LABEL));
    cfg_click_label(&mut app, SET_TAB_VOICE);
    assert!(cfg_scene_has_text(&app, SET_SEC_VOICE_ENGINE_TITLE));
    cfg_click_label(&mut app, SET_VOICE_ENG_API);
    assert_eq!(
        state
            .get_voice_config()
            .get_untracked()
            .get_active_tts_model_id(),
        VOICE_MODEL_ID_API_TTS
    );
    assert!(cfg_scene_has_text(&app, SET_VOICE_HINT_API));
    cfg_click_label(&mut app, SET_VOICE_ENG_LOCAL);
    assert_eq!(
        state
            .get_voice_config()
            .get_untracked()
            .get_active_tts_model_id(),
        VOICE_MODEL_ID_BREEZE2_TW
    );
    assert!(cfg_scene_has_text(&app, SET_VOICE_HINT_LOCAL));
    let mut kokoro_cfg: VoiceConfig = state.get_voice_config().get_untracked();
    let _: &mut VoiceConfig =
        kokoro_cfg.set_active_tts_model_id(VOICE_MODEL_ID_KOKORO_V1.to_string());
    state.update_voice_config(kokoro_cfg);
    let _: FrameStats = app.step_frame().unwrap();
    cfg_click_label(&mut app, SET_VOICE_ENG_NATIVE);
    assert_eq!(
        state
            .get_voice_config()
            .get_untracked()
            .get_active_tts_model_id(),
        VOICE_MODEL_ID_SYSTEM_NATIVE
    );
    assert!(cfg_scene_has_text(&app, SET_VOICE_HINT_NATIVE));
    cfg_type_into_input_idx(&mut app, 0, "https://voice.example/v1");
    cfg_type_into_input_idx(&mut app, 1, "sk-typed-key-999");
    cfg_type_into_input_idx(&mut app, 2, "tts-1-hd");
    cfg_type_into_input_idx(&mut app, 3, "nova voice");
    assert_ne!(
        state.get_voice_config().get_untracked().get_api_key(),
        "{secret:voice.api_key}"
    );
    cfg_click_label(&mut app, SET_VOICE_BTN_SAVE_API);
    let saved_voice: VoiceConfig = state.get_voice_config().get_untracked();
    assert_eq!(saved_voice.get_api_base_url(), "https://voice.example/v1");
    assert_eq!(saved_voice.get_api_key(), "{secret:voice.api_key}");
    assert_eq!(saved_voice.get_api_tts_model(), "tts-1-hd");
    assert_eq!(saved_voice.get_tts_voice_name(), "nova voice");
    assert_eq!(
        state.resolve_runtime_secret("{secret:voice.api_key}"),
        "sk-typed-key-999"
    );
    assert!(cfg_scene_has_text(&app, SET_VOICE_API_SAVED_OK));
    cfg_click_label(&mut app, "1.5x");
    assert!((state.get_voice_config().get_untracked().get_tts_rate() - 1.5).abs() < 0.01);
    let auto_switch: NodeId = cfg_find_visible_switch(&app).expect("auto-read switch");
    cfg_click_node_id(&mut app, auto_switch);
    assert!(
        state
            .get_voice_config()
            .get_untracked()
            .get_auto_speak_replies()
    );
    cfg_click_label(&mut app, "en-US");
    assert_eq!(
        state.get_voice_config().get_untracked().get_stt_language(),
        "en-US"
    );
    cfg_click_label(&mut app, "auto");
    assert_eq!(
        state.get_voice_config().get_untracked().get_stt_language(),
        "auto"
    );
    let _: bool = state.get_voice_notice().set(String::new());
    let _: bool = state.get_voice_studio_notice().set(String::new());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state
        .get_voice_studio_notice()
        .set("Studio info ready".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(cfg_scene_has_text(&app, "Studio info ready"));
    let _: bool = state
        .get_voice_notice()
        .set("TTS failed: missing credentials".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(cfg_scene_has_text(&app, "TTS failed: missing credentials"));
    let _: bool = state
        .get_voice_studio_notice()
        .set("TTS failed: missing credentials".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_voice_is_speaking().set(true);
    let _: FrameStats = app.step_frame().unwrap();
    cfg_click_label(&mut app, SET_VOICE_BTN_STOP_SPEAK);
    assert!(!state.get_voice_is_speaking().get_untracked());
    cfg_type_into_label(&mut app, SET_VOICE_TEST_PLACEHOLDER, "Test voice sentence");
    cfg_click_label(&mut app, SET_VOICE_BTN_TEST_SPEAK);
    cfg_type_into_label(&mut app, SET_VOICE_TEST_PLACEHOLDER, "");
    cfg_click_label(&mut app, SET_VOICE_BTN_TEST_SPEAK);
    state.stop_speaking();
    cfg_click_label(&mut app, SET_TAB_AGENT);
    assert!(cfg_scene_has_text(&app, SET_FIELD_PERSONA_LABEL));
    cfg_click_label(&mut app, SET_TAB_GENERAL);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(cfg_scene_has_text(&app, SET_TAB_VOICE));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn settings_modal_extensions_sync_toggles_plugins_mcp_and_json_export_import() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("settings-extensions-sync");
    seed_sample_workspace(&ws);
    let mcp_json: String = json!({
        "mcpServers": {
            "docs-enabled": {
                "command": "npx",
                "args": ["-y", "demo-mcp"],
                "disabled": false
            },
            "docs-disabled": {
                "url": "http://127.0.0.1:9999/sse",
                "disabled": true
            }
        }
    })
    .to_string();
    fs::write(ws.join(".mcp.json"), mcp_json).unwrap();
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    cfg_click_label(&mut app, SET_TAB_EXTENSIONS);
    assert!(cfg_scene_has_text(&app, SET_SEC_PLUGINS_TITLE));
    cfg_click_label(&mut app, SET_MCP_BADGE_ENABLED);
    assert!(cfg_scene_has_text(&app, SET_MCP_BADGE_DISABLED));
    cfg_click_label(&mut app, SET_MCP_BADGE_DISABLED);
    cfg_click_label(&mut app, SET_SEC_MCP_A2A_TITLE);
    assert!(cfg_scene_has_text(&app, SET_MCP_SUBTITLE));
    cfg_click_label(&mut app, SET_MCP_BTN_IMPORT);
    assert!(cfg_scene_has_text(&app, "docs-enabled"));
    cfg_click_label(&mut app, SET_SEC_PAIRING_TITLE);
    assert!(cfg_scene_has_text(&app, SET_SEC_QR_HOST_TITLE));
    cfg_click_label(&mut app, SET_SEC_STORAGE_SYNC_TITLE);
    assert!(cfg_scene_has_text(&app, SET_STORAGE_TRANSFER_LABEL));
    cfg_click_label(&mut app, SET_STORAGE_BTN_IMPORT);
    assert!(cfg_scene_has_text(&app, SET_STORAGE_IMPORT_EMPTY));
    cfg_type_into_label(
        &mut app,
        SET_STORAGE_TRANSFER_PLACEHOLDER,
        "{not-valid-json",
    );
    cfg_click_label(&mut app, SET_STORAGE_BTN_IMPORT);
    assert!(cfg_scene_has_text(&app, "Invalid JSON bundle:"));
    cfg_click_label(&mut app, SET_STORAGE_BTN_EXPORT);
    assert!(cfg_scene_has_text(&app, SET_STORAGE_EXPORT_OK));
    cfg_click_label(&mut app, SET_STORAGE_BTN_IMPORT);
    assert!(cfg_scene_has_text(&app, SET_STORAGE_IMPORT_OK));
    cfg_click_label(&mut app, SET_PLUGINS_BTN_OPEN_CENTER);
    assert!(!state.get_settings_modal_open().get_untracked());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_PLUGINS
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
