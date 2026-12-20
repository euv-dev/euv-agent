use super::*;

#[test]
fn save_client_config_bundle_redacts_all_plaintext_secrets_to_vault_and_sets_0600() {
    let dir: PathBuf = make_temp_dir("unified-config-redact");
    let config_path: PathBuf = dir.join(CLIENT_CONFIG_FILE_NAME);
    let mut models: ModelConfigStore = ModelConfigStore::default();
    let p1: ModelProviderProfile = ModelProviderProfile::new(
        "openai-prod".to_string(),
        "OpenAI Prod".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-live-super-secret-model-key".to_string(),
        "gpt-5.2".to_string(),
    );
    let p2: ModelProviderProfile = ModelProviderProfile::new(
        "env-profile".to_string(),
        "Env Profile".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.openai.com/v1".to_string(),
        "{env:MY_ENV_API_KEY}".to_string(),
        "gpt-4.1".to_string(),
    );
    models.upsert_profile(p1, true).unwrap();
    models.upsert_profile(p2, false).unwrap();
    let mut voice: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = voice
        .set_api_key("sk-voice-plaintext-secret-99".to_string())
        .set_tts_rate(1.25);
    let peer: PeerClientConfig = PeerClientConfig::new(
        "127.0.0.1:47890".to_string(),
        "http://192.168.1.50:47890".to_string(),
        "peer-secret-token-xyz".to_string(),
    );
    let mut prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = prefs.set_reduced_motion(true);
    let mut bundle: ClientConfigBundle = ClientConfigBundle::default();
    let _: &mut ClientConfigBundle = bundle
        .set_preferences(prefs)
        .set_models(models)
        .set_voice(voice)
        .set_peer(peer);
    let (redacted, vault): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&config_path, &bundle).unwrap();
    let raw_config_json: String = fs::read_to_string(&config_path).unwrap();
    assert!(!raw_config_json.contains("sk-live-super-secret-model-key"));
    assert!(!raw_config_json.contains("sk-voice-plaintext-secret-99"));
    assert!(!raw_config_json.contains("peer-secret-token-xyz"));
    assert!(raw_config_json.contains("{secret:model.openai-prod.api_key}"));
    assert!(raw_config_json.contains("{env:MY_ENV_API_KEY}"));
    assert!(raw_config_json.contains("{secret:voice.api_key}"));
    assert!(raw_config_json.contains("{secret:peer.pairing_token}"));
    let vault_path: PathBuf = AgentConfigStore::resolve_secrets_vault_path(&config_path, &redacted);
    assert!(vault_path.is_file());
    #[cfg(unix)]
    {
        let mode: u32 = fs::metadata(&vault_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    assert_eq!(
        vault.get_secret("model.openai-prod.api_key"),
        Some("sk-live-super-secret-model-key")
    );
    assert_eq!(
        vault.get_secret(VOICE_API_KEY_SECRET_ID),
        Some("sk-voice-plaintext-secret-99")
    );
    assert_eq!(
        vault.get_secret(PEER_TOKEN_SECRET_ID),
        Some("peer-secret-token-xyz")
    );
    assert_eq!(
        AgentConfigStore::resolve_secret_value("{secret:model.openai-prod.api_key}", &vault),
        "sk-live-super-secret-model-key"
    );
    assert_eq!(
        AgentConfigStore::resolve_secret_value_from_path("{secret:voice.api_key}", &vault_path),
        "sk-voice-plaintext-secret-99"
    );
    assert_eq!(
        AgentConfigStore::resolve_secret_value_from_path(
            "{secret:peer.pairing_token}",
            &vault_path
        ),
        "peer-secret-token-xyz"
    );
    let copy_dir: PathBuf = make_temp_dir("unified-config-portable-copy");
    let copied_config: PathBuf = copy_dir.join(CLIENT_CONFIG_FILE_NAME);
    let _: u64 = fs::copy(&config_path, &copied_config).unwrap();
    let (loaded_portable, empty_vault): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::load_bundle(&copied_config);
    assert!(empty_vault.get_secrets().is_empty());
    assert!(loaded_portable.get_preferences().get_reduced_motion());
    assert_eq!(loaded_portable.get_models().get_profiles().len(), 2);
    assert_eq!(
        loaded_portable
            .get_models()
            .active_profile()
            .unwrap()
            .get_api_key(),
        "{secret:model.openai-prod.api_key}"
    );
    assert!((loaded_portable.get_voice().get_tts_rate() - 1.25).abs() < 0.001);
    let missing_vault: PathBuf =
        AgentConfigStore::resolve_secrets_vault_path(&copied_config, &loaded_portable);
    assert_eq!(
        AgentConfigStore::resolve_secret_value_from_path(
            "{secret:model.openai-prod.api_key}",
            &missing_vault
        ),
        ""
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
    let _: Result<(), io::Error> = fs::remove_dir_all(&copy_dir);
}

#[test]
fn load_client_config_bundle_auto_migrates_legacy_files_and_redacts_keys() {
    let dir: PathBuf = make_temp_dir("unified-config-migrate");
    let mut legacy_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = legacy_prefs.set_default_right_pane_open(false);
    save_user_preferences(&dir.join(PREFERENCES_FILE_NAME), &legacy_prefs).unwrap();
    let mut legacy_models: ModelConfigStore = ModelConfigStore::default();
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "legacy-claude".to_string(),
        "Legacy Claude".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant-legacy-secret-777".to_string(),
        "claude-sonnet-4-6".to_string(),
    );
    legacy_models.upsert_profile(profile, true).unwrap();
    ProviderStepResponse::save_model_config_store(&dir.join("models.json"), &legacy_models)
        .unwrap();
    let mut legacy_voice: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = legacy_voice
        .set_api_key("sk-voice-legacy-888".to_string())
        .set_auto_speak_replies(true);
    save_voice_config(&dir.join(VOICE_CONFIG_FILE_NAME), &legacy_voice).unwrap();
    let mut legacy_plugins: PluginRegistryConfig = PluginRegistryConfig::default();
    let mut overrides: BTreeMap<String, bool> = BTreeMap::new();
    let _: Option<bool> = overrides.insert("builtin.replay".to_string(), false);
    let _: &mut PluginRegistryConfig = legacy_plugins.set_enabled_overrides(overrides);
    let plugin_json: String = to_string_pretty(&legacy_plugins).unwrap();
    fs::write(dir.join(PLUGINS_CONFIG_FILE_NAME), plugin_json).unwrap();
    let task: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-1".to_string(),
        "Daily check".to_string(),
        "Summarize git status".to_string(),
        1800,
        true,
    );
    let sched_json: String = to_string_pretty(&vec![task]).unwrap();
    fs::write(dir.join("schedules.json"), sched_json).unwrap();
    let config_path: PathBuf = dir.join(CLIENT_CONFIG_FILE_NAME);
    assert!(!config_path.exists());
    let (bundle, vault): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::load_bundle(&config_path);
    assert!(config_path.is_file());
    let raw_unified: String = fs::read_to_string(&config_path).unwrap();
    assert!(!raw_unified.contains("sk-ant-legacy-secret-777"));
    assert!(!raw_unified.contains("sk-voice-legacy-888"));
    assert!(raw_unified.contains("{secret:model.legacy-claude.api_key}"));
    assert!(raw_unified.contains("{secret:voice.api_key}"));
    assert!(!bundle.get_preferences().get_default_right_pane_open());
    assert_eq!(bundle.get_models().get_profiles().len(), 1);
    assert_eq!(
        bundle
            .get_plugins()
            .get_enabled_overrides()
            .get("builtin.replay"),
        Some(&false)
    );
    assert!(bundle.get_voice().get_auto_speak_replies());
    assert_eq!(bundle.get_schedules().len(), 1);
    assert_eq!(
        vault.get_secret("model.legacy-claude.api_key"),
        Some("sk-ant-legacy-secret-777")
    );
    let vault_path: PathBuf = AgentConfigStore::resolve_secrets_vault_path(&config_path, &bundle);
    assert_eq!(
        AgentConfigStore::resolve_secret_value_from_path(
            "{secret:model.legacy-claude.api_key}",
            &vault_path
        ),
        "sk-ant-legacy-secret-777"
    );
    assert_eq!(
        AgentConfigStore::resolve_secret_value_from_path("{secret:voice.api_key}", &vault_path),
        "sk-voice-legacy-888"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn load_client_config_bundle_imports_legacy_subagents_when_existing_config_is_empty() {
    let dir: PathBuf = make_temp_dir("unified-config-legacy-subagents");
    let config_path: PathBuf = dir.join(CLIENT_CONFIG_FILE_NAME);
    let mut initial_bundle: ClientConfigBundle = ClientConfigBundle::default();
    let _: &mut ClientConfigBundle = initial_bundle.set_permission_mode(PermissionMode::Yolo);
    let _: (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&config_path, &initial_bundle).unwrap();
    let mut legacy_subagents: SubAgentConfigStore = SubAgentConfigStore::default();
    legacy_subagents.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_RESEARCHER,
    ));
    AsyncSubAgentScheduler::save_config_store(
        &dir.join(SUBAGENTS_CONFIG_FILE_NAME),
        &legacy_subagents,
    )
    .unwrap();
    let (loaded, _vault): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::load_bundle(&config_path);
    assert_eq!(loaded.get_permission_mode(), PermissionMode::Yolo);
    assert_eq!(loaded.get_subagents().get_profiles().len(), 1);
    assert_eq!(
        loaded.get_subagents().get_profiles()[0].get_name(),
        SUBAGENT_TEMPLATE_RESEARCHER
    );
    let raw_saved: String = fs::read_to_string(&config_path).unwrap();
    assert!(raw_saved.contains(SUBAGENT_TEMPLATE_RESEARCHER));
    let mut extra_legacy: SubAgentConfigStore = SubAgentConfigStore::default();
    extra_legacy.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_CODER,
    ));
    AsyncSubAgentScheduler::save_config_store(&dir.join(SUBAGENTS_CONFIG_FILE_NAME), &extra_legacy)
        .unwrap();
    let (reloaded, _vault2): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::load_bundle(&config_path);
    assert_eq!(reloaded.get_subagents().get_profiles().len(), 1);
    assert_eq!(
        reloaded.get_subagents().get_profiles()[0].get_name(),
        SUBAGENT_TEMPLATE_RESEARCHER
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn write_file_atomically_and_backup_swap_commit_and_rollback_preserve_data() {
    let dir: PathBuf = make_temp_dir("config-store-backup-swap");
    let target: PathBuf = dir.join("state.json");
    AgentConfigStore::write_file_atomically(&target, b"{\"v\":1}", None, true).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "{\"v\":1}");
    assert!(!AgentConfigStore::backup_path_for(&target).exists());
    AgentConfigStore::write_file_atomically(&target, b"{\"v\":2}", None, true).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "{\"v\":2}");
    assert_eq!(
        fs::read_to_string(AgentConfigStore::backup_path_for(&target)).unwrap(),
        "{\"v\":1}"
    );
    let swap_target: PathBuf = dir.join("swap.json");
    fs::write(&swap_target, b"original-payload").unwrap();
    let missing_tmp: PathBuf = dir.join("missing.tmp");
    assert!(replace_file_via_backup_swap(&missing_tmp, &swap_target, true).is_err());
    assert_eq!(
        fs::read_to_string(&swap_target).unwrap(),
        "original-payload"
    );
    let staged_tmp: PathBuf = dir.join("staged.tmp");
    fs::write(&staged_tmp, b"replacement-payload").unwrap();
    replace_file_via_backup_swap(&staged_tmp, &swap_target, true).unwrap();
    assert_eq!(
        fs::read_to_string(&swap_target).unwrap(),
        "replacement-payload"
    );
    assert_eq!(
        fs::read_to_string(AgentConfigStore::backup_path_for(&swap_target)).unwrap(),
        "original-payload"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn save_client_config_bundle_skips_rewriting_unmodified_secrets_on_non_secret_save() {
    let dir: PathBuf = make_temp_dir("config-store-non-secret-save");
    let config_path: PathBuf = dir.join(CLIENT_CONFIG_FILE_NAME);
    let mut empty_bundle: ClientConfigBundle = ClientConfigBundle::default();
    let mut empty_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = empty_prefs.set_reduced_motion(true);
    let _: &mut ClientConfigBundle = empty_bundle.set_preferences(empty_prefs);
    let (saved_empty, _): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&config_path, &empty_bundle).unwrap();
    let vault_path: PathBuf =
        AgentConfigStore::resolve_secrets_vault_path(&config_path, &saved_empty);
    assert!(!vault_path.exists());
    let mut models: ModelConfigStore = ModelConfigStore::default();
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "p-non-secret".to_string(),
        "Non Secret Test".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-keep-me-untouched".to_string(),
        "gpt-5.4".to_string(),
    );
    models.upsert_profile(profile, true).unwrap();
    let mut with_secret: ClientConfigBundle = saved_empty;
    let _: &mut ClientConfigBundle = with_secret.set_models(models);
    let (mut redacted, initial_vault): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&config_path, &with_secret).unwrap();
    assert!(vault_path.is_file());
    assert_eq!(
        initial_vault.get_secret("model.p-non-secret.api_key"),
        Some("sk-keep-me-untouched")
    );
    #[cfg(unix)]
    let initial_ino: u64 = fs::metadata(&vault_path).unwrap().ino();
    let vault_bak: PathBuf = AgentConfigStore::backup_path_for(&vault_path);
    assert!(!vault_bak.exists());
    let mut updated_prefs: UserPreferences = redacted.get_preferences().clone();
    let _: &mut UserPreferences = updated_prefs.set_reduced_motion(false);
    let _: &mut ClientConfigBundle = redacted.set_preferences(updated_prefs);
    let (resaved, reloaded_vault): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&config_path, &redacted).unwrap();
    assert!(!resaved.get_preferences().get_reduced_motion());
    assert_eq!(
        reloaded_vault.get_secret("model.p-non-secret.api_key"),
        Some("sk-keep-me-untouched")
    );
    assert!(!vault_bak.exists());
    #[cfg(unix)]
    assert_eq!(fs::metadata(&vault_path).unwrap().ino(), initial_ino);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn replace_file_via_backup_swap_handles_existing_backup_and_no_backup_modes() {
    let dir: PathBuf = make_temp_dir("config-store-backup-swap-cov");
    let target: PathBuf = dir.join("settings.json");
    let bak: PathBuf = AgentConfigStore::backup_path_for(&target);
    let tmp_a: PathBuf = dir.join("settings.json.tmp.a");
    let tmp_b: PathBuf = dir.join("settings.json.tmp.b");
    fs::write(&target, b"v1").unwrap();
    fs::write(&bak, b"existing-bak").unwrap();
    fs::write(&tmp_a, b"v2").unwrap();
    replace_file_via_backup_swap(&tmp_a, &target, true).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"v2");
    assert_eq!(fs::read(&bak).unwrap(), b"existing-bak");
    fs::write(&tmp_b, b"v3").unwrap();
    replace_file_via_backup_swap(&tmp_b, &target, false).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"v3");
    assert_eq!(fs::read(&bak).unwrap(), b"existing-bak");
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
