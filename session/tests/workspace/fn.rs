use super::*;

#[test]
fn three_tier_session_config_and_categorized_catalog_without_secrets() {
    let mut profile_local: ModelProviderProfile = ModelProviderProfile::new(
        "local-pro".to_string(),
        "Local Pro".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "{secret:model.local-pro.api_key}".to_string(),
        "gpt-5-mini".to_string(),
    );
    let _: &mut ModelProviderProfile = profile_local.set_context_window(128_000);
    let profile_fallback: ModelProviderProfile = ModelProviderProfile::new(
        "fallback".to_string(),
        "Fallback".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://fallback.example.com/v1".to_string(),
        "sk-super-secret-plaintext-value".to_string(),
        "gpt-4o-mini".to_string(),
    );
    let mut models: ModelConfigStore = ModelConfigStore::new(
        "fallback".to_string(),
        vec![profile_local.clone(), profile_fallback],
    );
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    vault.set_secret(
        "model.local-pro.api_key".to_string(),
        "sk-vault-resolved-9999".to_string(),
    );
    let mut prefs: UserPreferences = UserPreferences::default();
    let _: &mut NewSessionDefaults = prefs
        .get_mut_new_session_defaults()
        .set_default_workspace_path("/tier2/ws".to_string())
        .set_default_permission_mode(PermissionMode::AutoSafe)
        .set_default_model_profile_id("local-pro".to_string())
        .set_default_output_level(ChatOutputLevel::ToolCalls);
    let boot_ws: PathBuf = PathBuf::from("/tier1/boot");
    let cfg_tier2: ResolvedSessionConfig = SessionConfigResolver::resolve_effective_config(
        None,
        &prefs,
        &models,
        &boot_ws,
        PermissionMode::AskAlways,
    );
    assert_eq!(cfg_tier2.get_workspace_path(), "/tier2/ws");
    assert_eq!(cfg_tier2.get_permission_mode(), PermissionMode::AutoSafe);
    assert_eq!(cfg_tier2.get_model_profile_id(), "local-pro");
    assert_eq!(cfg_tier2.get_output_level(), ChatOutputLevel::ToolCalls);
    let mut thread: ConversationThread = ConversationThread::new(
        "t-3".to_string(),
        "T3".to_string(),
        "10:00".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut ConversationThread = thread
        .set_workspace_path(Some("/tier3/custom".to_string()))
        .set_permission_mode(Some(PermissionMode::Yolo))
        .set_model_profile_id(Some("fallback".to_string()))
        .set_output_level(Some(ChatOutputLevel::FullProcess));
    let cfg_tier3: ResolvedSessionConfig = SessionConfigResolver::resolve_effective_config(
        Some(&thread),
        &prefs,
        &models,
        &boot_ws,
        PermissionMode::AskAlways,
    );
    assert_eq!(cfg_tier3.get_workspace_path(), "/tier3/custom");
    assert_eq!(cfg_tier3.get_permission_mode(), PermissionMode::Yolo);
    assert_eq!(cfg_tier3.get_model_profile_id(), "fallback");
    assert_eq!(cfg_tier3.get_output_level(), ChatOutputLevel::FullProcess);
    let resolved_prof: ModelProviderProfile =
        SessionConfigResolver::resolve_profile_secrets_for_runtime(&profile_local, &vault);
    assert_eq!(resolved_prof.get_api_key(), "sk-vault-resolved-9999");
    let peer: PairedPcProfile = PairedPcProfile::new(
        "pc-remote-1".to_string(),
        "Studio Mac".to_string(),
        "http://127.0.0.1:47891".to_string(),
        "tok-peer-secret".to_string(),
        "repo".to_string(),
        "claude-sonnet".to_string(),
    );
    let remote_entry: RemoteModelCatalogEntry = RemoteModelCatalogEntry::new(
        "remote-claude".to_string(),
        "Claude Remote".to_string(),
        "claude-sonnet-4".to_string(),
        ProviderWireApi::AnthropicMessages,
        200_000,
        true,
        true,
    );
    let eph: ModelProviderProfile = ModelProviderProfile::new(
        "__ephemeral_lease_1".to_string(),
        "Ephemeral".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://eph.example.com".to_string(),
        "sk-ephemeral-secret".to_string(),
        "eph-model".to_string(),
    );
    models.get_mut_profiles().push(eph);
    let catalog: CategorizedModelCatalog = SessionConfigResolver::build_categorized_catalog(
        &models,
        Some(&peer),
        &[remote_entry],
        &ThreadModelSource::Remote {
            pc_id: "pc-remote-1".to_string(),
            profile_id: "remote-claude".to_string(),
        },
        "remote-claude",
    );
    assert_eq!(catalog.get_local_models().len(), 2);
    assert_eq!(catalog.get_remote_models().len(), 1);
    assert_eq!(catalog.try_get_active_peer_id(), Some("pc-remote-1"));
    assert_eq!(catalog.try_get_active_peer_name(), Some("Studio Mac"));
    let cat_json: String = to_string(&catalog).expect("serialize catalog");
    assert!(!cat_json.contains("sk-super-secret-plaintext-value"));
    assert!(!cat_json.contains("sk-ephemeral-secret"));
    assert!(!cat_json.contains("tok-peer-secret"));
    assert!(!cat_json.contains("__ephemeral_"));
}

#[test]
fn effective_sandbox_policy_yolo_vs_preferences_and_privacy_export() {
    let ws: PathBuf = PathBuf::from("/tmp/ws-test");
    let mut prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = prefs
        .set_sandbox_mode("workspace_write".to_string())
        .set_sandbox_network("deny_all".to_string())
        .set_sandbox_require_os_isolation(true);
    let base: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let yolo_pol: SandboxPolicy = SessionWorkspaceServices::effective_sandbox_policy(
        &ws,
        PermissionMode::Yolo,
        &prefs,
        &base,
    );
    assert_eq!(yolo_pol.get_mode(), SandboxMode::FullAccess);
    assert!(yolo_pol.get_full_access_confirmed());
    assert_eq!(yolo_pol.get_network(), &SandboxNetworkPolicy::AllowAll);
    assert!(!yolo_pol.get_require_os_isolation());
    let normal_pol: SandboxPolicy = SessionWorkspaceServices::effective_sandbox_policy(
        &ws,
        PermissionMode::AutoSafe,
        &prefs,
        &base,
    );
    assert_eq!(normal_pol.get_mode(), SandboxMode::WorkspaceWrite);
    assert_eq!(normal_pol.get_network(), &SandboxNetworkPolicy::DenyAll);
    assert!(normal_pol.get_require_os_isolation());
    let plan_pol: SandboxPolicy = SessionWorkspaceServices::effective_sandbox_policy(
        &ws,
        PermissionMode::PlanReadOnly,
        &prefs,
        &base,
    );
    assert_eq!(plan_pol.get_mode(), SandboxMode::ReadOnly);
    let secret: String = "sk-live-secret-token-abcdef123456".to_string();
    let msg: ConversationMessage = ConversationMessage::new(
        "m-1".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "10:00".to_string(),
        format!("My key is {secret}"),
    );
    let thread: ConversationThread = ConversationThread::new(
        "t-exp".to_string(),
        "Export Test".to_string(),
        "10:00".to_string(),
        vec![msg],
        Vec::new(),
    );
    let md: String =
        SessionWorkspaceServices::export_thread_markdown(&thread, "ws", from_ref(&secret))
            .expect("export md")
            .as_str()
            .to_string();
    assert!(!md.contains(&secret));
    let js: String = SessionWorkspaceServices::export_thread_json(&thread, "ws", from_ref(&secret))
        .expect("export json")
        .as_str()
        .to_string();
    assert!(!js.contains(&secret));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn snapshot_create_list_and_rollback_roundtrip() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let data_dir: PathBuf = env::temp_dir().join(format!("euv-session-snap-{nanos}"));
    let m1: ConversationMessage = ConversationMessage::new(
        "m-1".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "10:00".to_string(),
        "Initial state".to_string(),
    );
    let mut thread: ConversationThread = ConversationThread::new(
        "t-snap".to_string(),
        "Snap Thread".to_string(),
        "10:00".to_string(),
        vec![m1],
        Vec::new(),
    );
    let rec: SessionSnapshotRecord = SessionWorkspaceServices::create_snapshot(
        &data_dir,
        &thread,
        "checkpoint-1",
        SessionSnapshotTrigger::Manual,
        20,
    )
    .expect("create snapshot");
    assert_eq!(rec.get_label(), "checkpoint-1");
    thread.get_mut_messages().push(ConversationMessage::new(
        "m-2".to_string(),
        ConversationRole::Assistant,
        "Assistant".to_string(),
        "10:01".to_string(),
        "Later state".to_string(),
    ));
    assert_eq!(thread.get_messages().len(), 2);
    let list_before: Vec<SessionSnapshotSummary> =
        SessionWorkspaceServices::list_snapshots(&data_dir, "t-snap");
    assert_eq!(list_before.len(), 1);
    let restored: SessionSnapshotSummary =
        SessionWorkspaceServices::rollback_snapshot(&data_dir, &mut thread, rec.get_id(), 20)
            .expect("rollback");
    assert_eq!(restored.get_id(), rec.get_id());
    assert_eq!(thread.get_messages().len(), 1);
    assert_eq!(thread.get_messages()[0].get_content(), "Initial state");
    let _: Result<(), io::Error> = fs::remove_dir_all(&data_dir);
}
