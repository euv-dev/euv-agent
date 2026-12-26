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
        .set_auto_compact_keep_ratio_pct(15);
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
    assert_eq!(after.len(), 3);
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
    assert_eq!(after[1].get_content(), "Recent assistant turn 2");
    assert_eq!(after[2].get_content(), "Recent user turn 3");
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
    state.submit_user_input("/compact keep 15");
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_auto_compact_keep_ratio_pct(),
        15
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
            .get_auto_compact_keep_ratio_pct(),
        15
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
        let settings_label: &str = t(current_ui_locale(), I18N_KEY_NAV_SETTINGS);
        let is_dialog: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            a.get_role() == A11yRole::Dialog && a.get_label() == settings_label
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
            let mut a11y_hits: Vec<(f32, f32, usize, NodeId)> = Vec::new();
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
                let Some(bounds) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    continue;
                }
                let is_label_group_wrapper: bool =
                    node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Group
                            && tree.children_iter(nid).any(|cid: NodeId| {
                                tree.get_node(cid).is_some_and(|child: &SceneNode| {
                                    child
                                        .a11y_props_ref()
                                        .is_some_and(|ca: &A11yProps| ca.get_label() == label)
                                })
                            })
                    });
                if !is_label_group_wrapper
                    && node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    a11y_hits.push((bounds.get_y(), bounds.get_x(), idx, nid));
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
            a11y_hits.sort_by(
                |a: &(f32, f32, usize, NodeId), b: &(f32, f32, usize, NodeId)| {
                    a.0.total_cmp(&b.0)
                        .then_with(|| a.1.total_cmp(&b.1))
                        .then_with(|| a.2.cmp(&b.2))
                },
            );
            a11y_hits
                .get(nth)
                .map(|entry: &(f32, f32, usize, NodeId)| entry.3)
                .or(text_fallback)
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
                let is_setting_switch: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Switch && a.get_label().is_empty()
                });
                let has_bounds: bool = tree
                    .node_screen_bounds(nid)
                    .is_some_and(|b: Rect| b.get_width() > 0.0 && b.get_height() > 0.0);
                if is_setting_switch && has_bounds {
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
        if cy >= 220.0 && cy <= vp_h - 140.0 {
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
    let loc: AppLocale = AppLocale::En;
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_GENERAL)
    ));
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_MODELS)
    ));
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_AGENT)
    ));
    assert!(!cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_VOICE)
    ));
    assert!(!cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_EXTENSIONS)
    ));
    cfg_click_label(&mut app, SET_TAB_MODELS);
    assert!(cfg_scene_has_text(&app, MOD_FIELD_URL_LABEL));
    state.close_overlay(OverlayLayer::SettingsModal);
    state.select_plugin_view(VIEW_ID_VOICE);
    let _: FrameStats = settle_app_animations(&mut app);
    cfg_click_label(&mut app, t(loc, I18N_KEY_SETTINGS_TAB_VOICE));
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_VOICE_SEC_ENGINE)
    ));
    cfg_click_label(&mut app, t(loc, I18N_KEY_SETTINGS_VOICE_ENG_API));
    assert_eq!(
        state
            .get_voice_config()
            .get_untracked()
            .get_active_tts_model_id(),
        VOICE_MODEL_ID_API_TTS
    );
    assert!(cfg_scene_has_text(&app, SET_VOICE_HINT_API));
    cfg_click_label(&mut app, t(loc, I18N_KEY_SETTINGS_VOICE_ENG_LOCAL));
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
    cfg_click_label(&mut app, t(loc, I18N_KEY_SETTINGS_VOICE_ENG_NATIVE));
    assert_eq!(
        state
            .get_voice_config()
            .get_untracked()
            .get_active_tts_model_id(),
        VOICE_MODEL_ID_SYSTEM_NATIVE
    );
    assert!(cfg_scene_has_text(&app, SET_VOICE_HINT_NATIVE));
    let url_nid: NodeId = cfg_find_nth_visible_node(&app, SET_VOICE_PLACEHOLDER_BASE_URL, 0)
        .expect("voice API base URL input");
    let key_nid: NodeId = cfg_find_nth_visible_node(&app, SET_VOICE_PLACEHOLDER_API_KEY, 1)
        .expect("voice API key input");
    assert_ne!(url_nid, key_nid);
    cfg_type_into_node_id(&mut app, url_nid, "https://voice.example/v1");
    cfg_type_into_node_id(&mut app, key_nid, "sk-typed-key-999");
    cfg_type_into_label(&mut app, SET_VOICE_PLACEHOLDER_TTS_MODEL, "tts-1-hd");
    cfg_type_into_label(&mut app, SET_VOICE_PLACEHOLDER_VOICE_NAME, "nova voice");
    assert_ne!(
        state.get_voice_config().get_untracked().get_api_key(),
        "{secret:voice.api_key}"
    );
    cfg_click_label(&mut app, t(loc, I18N_KEY_SETTINGS_VOICE_BTN_SAVE_API));
    let saved_voice: VoiceConfig = state.get_voice_config().get_untracked();
    assert_eq!(
        saved_voice.get_api_base_url(),
        "https://voice.example/v1",
        "url_nid={url_nid:?} key_nid={key_nid:?} api_key={:?}",
        saved_voice.get_api_key()
    );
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
    cfg_click_label(&mut app, PUI_VOICE_BTN_STOP_SPEAK);
    assert!(!state.get_voice_is_speaking().get_untracked());
    cfg_type_into_label(&mut app, PUI_VOICE_TTS_PLACEHOLDER, "Test voice sentence");
    cfg_click_label(&mut app, PUI_VOICE_BTN_SPEAK);
    cfg_type_into_label(&mut app, PUI_VOICE_TTS_PLACEHOLDER, "");
    cfg_click_label(&mut app, PUI_VOICE_BTN_SPEAK);
    state.stop_speaking();
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    cfg_click_label(&mut app, t(loc, I18N_KEY_SETTINGS_TAB_AGENT));
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_FIELD_PERSONA)
    ));
    cfg_type_into_label(&mut app, SET_FIELD_MAX_TOOL_CALLS_PLACEHOLDER, "bad");
    cfg_type_into_label(&mut app, SET_FIELD_MAX_TOOL_CALLS_PLACEHOLDER, "0");
    cfg_type_into_label(&mut app, SET_FIELD_MAX_TOOL_CALLS_PLACEHOLDER, "2048");
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_max_tool_calls(),
        2048
    );
    cfg_type_into_label(&mut app, SET_FIELD_MAX_SUBAGENTS_PLACEHOLDER, "12");
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_max_subagents(),
        12
    );
    cfg_click_label(&mut app, SET_TAB_GENERAL);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_GENERAL)
    ));
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_MODELS)
    ));
    assert!(cfg_scene_has_text(
        &app,
        t(loc, I18N_KEY_SETTINGS_TAB_AGENT)
    ));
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
    state.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
    let _: FrameStats = settle_app_animations(&mut app);
    let ext_loc: AppLocale = AppLocale::En;
    assert!(cfg_scene_has_text(
        &app,
        t(ext_loc, I18N_KEY_SETTINGS_TAB_EXTENSIONS)
    ));
    cfg_click_label(&mut app, SET_SEC_MCP_A2A_TITLE);
    assert!(cfg_scene_has_text(&app, SET_MCP_SUBTITLE));
    cfg_click_label(&mut app, SET_MCP_BTN_IMPORT);
    assert!(cfg_scene_has_text(&app, "docs-enabled"));
    cfg_click_label(&mut app, t(ext_loc, I18N_KEY_SETTINGS_SEC_PAIRING));
    assert!(cfg_scene_has_text(&app, SET_SEC_QR_HOST_TITLE));
    cfg_click_label(&mut app, t(ext_loc, I18N_KEY_SETTINGS_SEC_STORAGE_SYNC));
    assert!(cfg_scene_has_text(&app, SET_STORAGE_TRANSFER_LABEL));
    cfg_click_label(&mut app, t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_IMPORT));
    assert!(cfg_scene_has_text(&app, SET_STORAGE_IMPORT_EMPTY));
    cfg_type_into_label(
        &mut app,
        SET_STORAGE_TRANSFER_PLACEHOLDER,
        "{not-valid-json",
    );
    cfg_click_label(&mut app, t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_IMPORT));
    assert!(cfg_scene_has_text(&app, "Invalid JSON bundle:"));
    cfg_click_label(&mut app, t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_EXPORT));
    assert!(cfg_scene_has_text(&app, SET_STORAGE_EXPORT_OK));
    cfg_click_label(&mut app, t(ext_loc, I18N_KEY_SETTINGS_STORAGE_BTN_IMPORT));
    assert!(cfg_scene_has_text(&app, SET_STORAGE_IMPORT_OK));
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_PLUGINS
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round7_idle_ticks_workbench_isolation_tier2_perm_and_loop_delay() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("round7-idle-isolation");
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
    assert!(!state.poll_scheduled_tasks());
    assert!(!state.poll_plugin_background_ticks());
    assert!(!state.poll_pending_computer_use());
    assert_eq!(state.poll_remote_events(), 0);
    let _: ScheduledAgentTask = state
        .add_scheduled_task("future", "summarize", 86_400)
        .unwrap();
    assert!(!state.poll_scheduled_tasks());
    let before_msgs: usize = state.get_chat_messages().get_untracked().len();
    assert!(state.dispatch_plugin_command_in_workbench("/plugins disable builtin.memory"));
    assert_eq!(state.get_chat_messages().get_untracked().len(), before_msgs);
    assert!(state.dispatch_plugin_command_in_workbench("/memory list"));
    assert_eq!(state.get_chat_messages().get_untracked().len(), before_msgs);
    assert!(state.dispatch_plugin_command_in_workbench("/plugins enable builtin.memory"));
    assert_eq!(state.get_chat_messages().get_untracked().len(), before_msgs);
    assert!(state.dispatch_plugin_command_in_workbench("/plugins disable builtin.command_palette"));
    assert!(state.dispatch_plugin_command_in_workbench("/palette"));
    assert_eq!(state.get_chat_messages().get_untracked().len(), before_msgs);
    assert!(state.dispatch_plugin_command_in_workbench("/plugins enable builtin.command_palette"));
    assert_eq!(state.get_chat_messages().get_untracked().len(), before_msgs);
    state.open_models_settings();
    assert!(state.get_settings_modal_open().get_untracked());
    assert_eq!(state.get_settings_active_tab().get_untracked(), 1);
    state.open_settings_tab(0);
    assert_eq!(state.get_settings_active_tab().get_untracked(), 0);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut NewSessionDefaults = prefs
        .get_mut_new_session_defaults()
        .set_default_permission_mode(PermissionMode::PlanReadOnly);
    let _: bool = state.get_user_preferences().set(prefs);
    state.set_chat_mode_for_thread("brand-new-tier2-thread", ChatExecutionMode::Standard);
    let effective: ResolvedSessionConfig =
        state.resolve_thread_effective_config("brand-new-tier2-thread");
    assert_eq!(
        effective.get_permission_mode(),
        PermissionMode::PlanReadOnly
    );
    let _: bool = state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Loop {
            prompt: "ping".to_string(),
            interval_secs: 60,
            max_iterations: 3,
            completed_runs: 0,
            next_tick_epoch_secs: u64::MAX / 2_000,
        });
    assert!(state.next_chat_loop_delay_ms().unwrap_or(0) > 0);
    let _: bool = state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Loop {
            prompt: "ping".to_string(),
            interval_secs: 60,
            max_iterations: 3,
            completed_runs: 0,
            next_tick_epoch_secs: 0,
        });
    assert_eq!(state.next_chat_loop_delay_ms(), Some(0));
    assert!(state.has_active_background_work());
    let _: bool = state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Standard);
    assert_eq!(state.next_chat_loop_delay_ms(), None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sidebar_single_entry_point_plugins_open_buttons_and_concurrent_download_pin() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("sidebar-pin-ws");
    seed_sample_workspace(&ws);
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
    let mut sidebar_entries: Vec<(u16, String)> = state
        .get_plugin_snapshots()
        .get_untracked()
        .into_iter()
        .filter(|snap: &PluginStatusSnapshot| snap.get_enabled())
        .flat_map(|snap: PluginStatusSnapshot| snap.get_manifest().get_views().clone())
        .filter(|view: &PluginViewSpec| view.get_show_in_sidebar())
        .map(|view: PluginViewSpec| (view.get_order(), view.get_id().clone()))
        .collect();
    sidebar_entries.sort();
    let sidebar_ids: Vec<String> = sidebar_entries
        .into_iter()
        .map(|(_, id): (u16, String)| id)
        .collect();
    assert_eq!(
        sidebar_ids,
        vec![
            VIEW_ID_CORE_CHAT.to_string(),
            VIEW_ID_CORE_PLUGINS.to_string()
        ]
    );
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    let open_label: &str = t(AppLocale::En, I18N_KEY_PLUGINS_BTN_OPEN);
    let open_button_count: usize = app.get_scene().with_read(
        |tree: &SceneTree| -> usize {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Button && a.get_label() == open_label
                        })
                })
                .count()
        },
        0,
    );
    assert_eq!(open_button_count, 10);
    {
        let mut active: RefMut<'_, BTreeSet<String>> = state.active_voice_downloads.borrow_mut();
        let _: bool = active.insert("model-a".to_string());
        let _: bool = active.insert("model-b".to_string());
    }
    let _: bool = state
        .get_voice_downloading_model_id()
        .set(Some("model-a".to_string()));
    let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    state.pending_voice_rxs.borrow_mut().push(rx);
    tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "model-a".to_string(),
        message: "42%".to_string(),
    })
    .unwrap();
    tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "model-b".to_string(),
        message: "15%".to_string(),
    })
    .unwrap();
    assert!(state.poll_voice_events());
    assert_eq!(
        state.get_voice_downloading_model_id().get_untracked(),
        Some("model-a".to_string())
    );
    assert_eq!(
        state.get_voice_download_progress().get_untracked(),
        "42%".to_string()
    );
    tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "model-b".to_string(),
        message: "30%".to_string(),
    })
    .unwrap();
    assert!(!state.poll_voice_events());
    assert_eq!(
        state.get_voice_downloading_model_id().get_untracked(),
        Some("model-a".to_string())
    );
    assert_eq!(
        state.get_voice_download_progress().get_untracked(),
        "42%".to_string()
    );
    {
        let mut active: RefMut<'_, BTreeSet<String>> = state.active_voice_downloads.borrow_mut();
        let _: bool = active.remove("model-a");
    }
    let _: bool = state.get_voice_downloading_model_id().set(None);
    tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "model-c".to_string(),
        message: "99%".to_string(),
    })
    .unwrap();
    assert!(!state.poll_voice_events());
    assert_eq!(state.get_voice_downloading_model_id().get_untracked(), None);
    tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "model-b".to_string(),
        message: "60%".to_string(),
    })
    .unwrap();
    assert!(state.poll_voice_events());
    assert_eq!(
        state.get_voice_downloading_model_id().get_untracked(),
        Some("model-b".to_string())
    );
    assert_eq!(
        state.get_voice_download_progress().get_untracked(),
        "60%".to_string()
    );
    drop(tx);
    drop(app);
    drop(state);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn error_boundary_isolates_panicking_subtree_without_crashing() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win_cfg
        .set_title("eb-test".to_string())
        .set_size(640, 480)
        .set_render(RenderConfig::default());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win_cfg).set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::default();
    let fault_seen: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fault_seen_cb: Rc<Cell<bool>> = Rc::clone(&fault_seen);
    app.mount(move || -> NodeId {
        let on_err = move |_rec: &FaultRecord, _tel: ErrorBoundaryTelemetry| {
            fault_seen_cb.set(true);
        };
        let panic_content = move || -> NodeId {
            panic_any("simulated round7 boundary panic");
        };
        let isolated: NodeId = EuvErrorBoundary::new("round7-test-eb".to_string(), tokens)
            .on_error(on_err)
            .content(panic_content)
            .mount();
        view! {
            column {
                { isolated }
                text { "sibling-survived" }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(fault_seen.get());
    let has_sibling: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt.contains("sibling-survived"))
            })
        },
        false,
    );
    assert!(has_sibling);
    drop(app);
}

#[test]
fn remote_events_poll_computer_use_relocate_and_reduced_motion_paths() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("cov-round7-home");
    let ws: PathBuf = make_app_temp_dir("cov-round7-ws");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let (tx_ev, rx_ev): (Sender<Vec<PeerSyncEvent>>, Receiver<Vec<PeerSyncEvent>>) = channel();
    *state.remote_events_poll_rx.borrow_mut() = Some(rx_ev);
    assert_eq!(state.poll_remote_events(), 0);
    let mut ev: PeerSyncEvent = PeerSyncEvent::default();
    let _: &mut PeerSyncEvent = ev
        .set_seq(42)
        .set_origin_device("mac-peer".to_string())
        .set_summary("synced".to_string());
    tx_ev.send(vec![ev]).unwrap();
    assert_eq!(state.poll_remote_events(), 1);
    assert_eq!(state.get_last_peer_event_seq().get_untracked(), 42);
    drop(tx_ev);
    let (tx_drop, rx_drop): (Sender<Vec<PeerSyncEvent>>, Receiver<Vec<PeerSyncEvent>>) = channel();
    drop(tx_drop);
    *state.remote_events_poll_rx.borrow_mut() = Some(rx_drop);
    assert_eq!(state.poll_remote_events(), 0);
    let closed_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let closed_addr: SocketAddr = closed_listener.local_addr().unwrap();
    drop(closed_listener);
    let mut conn: PeerConnectionConfig = state.get_peer_connection().get_untracked();
    let _: &mut PeerConnectionConfig = conn
        .set_connected(true)
        .set_endpoint_url(format!("http://{closed_addr}"))
        .set_auth_token("tok".to_string());
    let _: bool = state.get_peer_connection().set(conn);
    assert_eq!(state.poll_remote_events(), 0);
    let mut conn_off: PeerConnectionConfig = state.get_peer_connection().get_untracked();
    let _: &mut PeerConnectionConfig = conn_off.set_connected(false);
    let _: bool = state.get_peer_connection().set(conn_off);
    let ev_deadline: Instant = Instant::now() + Duration::from_secs(3);
    while state.remote_events_poll_rx.borrow().is_some() && Instant::now() < ev_deadline {
        let _: usize = state.poll_remote_events();
        sleep(Duration::from_millis(5));
    }
    assert!(state.remote_events_poll_rx.borrow().is_none());
    let (tx_cu1, rx_cu1): (
        Sender<PendingComputerUseOutcome>,
        Receiver<PendingComputerUseOutcome>,
    ) = channel();
    *state.pending_computer_use_rx.borrow_mut() = Some(rx_cu1);
    assert!(!state.poll_pending_computer_use());
    drop(tx_cu1);
    assert!(!state.poll_pending_computer_use());
    let (tx_cu2, rx_cu2): (
        Sender<PendingComputerUseOutcome>,
        Receiver<PendingComputerUseOutcome>,
    ) = channel();
    tx_cu2.send((false, None)).unwrap();
    *state.pending_computer_use_rx.borrow_mut() = Some(rx_cu2);
    assert!(!state.poll_pending_computer_use());
    let (tx_cu3, rx_cu3): (
        Sender<PendingComputerUseOutcome>,
        Receiver<PendingComputerUseOutcome>,
    ) = channel();
    tx_cu3
        .send((
            false,
            Some(PluginCommandResult::new(true, "ok".to_string())),
        ))
        .unwrap();
    *state.pending_computer_use_rx.borrow_mut() = Some(rx_cu3);
    assert!(state.poll_pending_computer_use());
    let (tx_cu4, rx_cu4): (
        Sender<PendingComputerUseOutcome>,
        Receiver<PendingComputerUseOutcome>,
    ) = channel();
    tx_cu4
        .send((true, Some(PluginCommandResult::new(true, String::new()))))
        .unwrap();
    *state.pending_computer_use_rx.borrow_mut() = Some(rx_cu4);
    assert!(state.poll_pending_computer_use());
    assert!(state.dispatch_plugin_command_in_workbench("/cu act"));
    let cu_deadline: Instant = Instant::now() + Duration::from_secs(3);
    let mut cu_applied: bool = false;
    while !cu_applied && Instant::now() < cu_deadline {
        cu_applied = state.poll_pending_computer_use();
        sleep(Duration::from_millis(5));
    }
    assert!(cu_applied);
    let _: bool = state.get_reduced_motion().set(true);
    let _: bool = state.tick_voice_call_audio_frame(1.0 / 60.0);
    assert!(!state.tick_voice_call_audio_frame(1.0 / 60.0));
    let light_home: PathBuf = make_app_temp_dir("cov-round7-light");
    let light_cfg: PathBuf = light_home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(CLIENT_CONFIG_FILE_NAME);
    fs::create_dir_all(light_cfg.parent().unwrap()).unwrap();
    let mut light_bundle: ClientConfigBundle = ClientConfigBundle::default();
    let mut light_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = light_prefs.set_theme_mode("light".to_string());
    let _: &mut ClientConfigBundle = light_bundle.set_preferences(light_prefs);
    let _: (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&light_cfg, &light_bundle).unwrap();
    let _: String = state.relocate_persistent_home(&light_home).unwrap();
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Light
    );
    let dark_home: PathBuf = make_app_temp_dir("cov-round7-dark");
    let dark_cfg: PathBuf = dark_home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(CLIENT_CONFIG_FILE_NAME);
    fs::create_dir_all(dark_cfg.parent().unwrap()).unwrap();
    let mut dark_bundle: ClientConfigBundle = ClientConfigBundle::default();
    let mut dark_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = dark_prefs.set_theme_mode("dark".to_string());
    let _: &mut ClientConfigBundle = dark_bundle.set_preferences(dark_prefs);
    let _: (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&dark_cfg, &dark_bundle).unwrap();
    let _: String = state.relocate_persistent_home(&dark_home).unwrap();
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
    let bad_home: PathBuf = make_app_temp_dir("cov-round7-bad");
    let bad_cfg: PathBuf = bad_home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(CLIENT_CONFIG_FILE_NAME);
    fs::create_dir_all(bad_cfg.parent().unwrap()).unwrap();
    fs::write(&bad_cfg, "{bad-json").unwrap();
    let _: String = state.relocate_persistent_home(&bad_home).unwrap();
    assert!(state.is_config_persist_blocked());
    let _: FrameStats = app.step_frame().unwrap();
    drop(app);
    drop(state);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&light_home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dark_home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&bad_home);
}
