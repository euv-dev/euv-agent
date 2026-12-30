use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn remote_peer_host_pairing_etag_304_ephemeral_aead_and_revocation() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let ws: PathBuf = env::temp_dir().join(format!("euv-session-remote-{nanos}"));
    fs::create_dir_all(&ws).expect("create ws");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let registry: Arc<RwLock<PluginRegistry>> = Arc::new(RwLock::new(PluginRegistry::create(
        ws.clone(),
        PermissionMode::AutoSafe,
        ws.join("plugins.json"),
        ws.join("plugins"),
        RuntimeExternalToolExecutor::create_shared(engine.clone()),
    )));
    let blackboard: CoordinationBlackboard = CoordinationBlackboard::default();
    let host_prof: ModelProviderProfile = ModelProviderProfile::new(
        "host-gpt".to_string(),
        "Host GPT".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:1/v1".to_string(),
        "{secret:model.host-gpt.api_key}".to_string(),
        "gpt-5-host".to_string(),
    );
    let mut host_models: ModelConfigStore =
        ModelConfigStore::new("host-gpt".to_string(), vec![host_prof]);
    let mut host_vault: SecretVaultStore = SecretVaultStore::default();
    host_vault.set_secret(
        "model.host-gpt.api_key".to_string(),
        "sk-host-secret-never-leaked".to_string(),
    );
    let mut host_coord: RemotePeerCoordinator = RemotePeerCoordinator::new();
    let host_cfg: LocalHostStartConfig = LocalHostStartConfig::new(
        "127.0.0.1:0".to_string(),
        "pair-token-xyz-99".to_string(),
        "host-gpt".to_string(),
        PermissionMode::AutoSafe,
    );
    let endpoint: String = host_coord
        .start_local_host(
            engine,
            registry,
            blackboard,
            &host_models,
            &host_vault,
            host_cfg,
        )
        .expect("start local host");
    assert!(host_coord.is_local_host_running());
    assert!(endpoint.starts_with("http://127.0.0.1:"));
    let pairing_uri: String = host_coord.local_host_pairing_uri().expect("pairing uri");
    assert!(pairing_uri.contains("pair-token-xyz-99"));
    let qr: QrCodeMatrix = host_coord
        .local_host_qr_matrix()
        .expect("qr encode")
        .expect("qr matrix");
    assert!(qr.size() >= 21);
    let direct_uri: String = PeerPairingPayload::new(
        1,
        "host-pc-1".to_string(),
        "Test Host".to_string(),
        endpoint.clone(),
        "pair-token-xyz-99".to_string(),
        "ws".to_string(),
    )
    .to_unified_pair_uri();
    let mut client_coord: RemotePeerCoordinator = RemotePeerCoordinator::new();
    let paired: PairedPcProfile = client_coord.pair_from_uri(&direct_uri).expect("pair");
    assert!(paired.get_online());
    let cached_models: &[RemoteModelCatalogEntry] = client_coord.cached_models(paired.get_id());
    assert_eq!(cached_models.len(), 1);
    assert_eq!(cached_models[0].get_profile_id(), "host-gpt");
    let first_refresh: RemoteCatalogFetchOutcome = client_coord
        .refresh_remote_models_for_peer(paired.get_id())
        .expect("refresh 304");
    assert!(matches!(
        first_refresh,
        RemoteCatalogFetchOutcome::NotModified
    ));
    let second_prof: ModelProviderProfile = ModelProviderProfile::new(
        "host-claude".to_string(),
        "Host Claude".to_string(),
        ProviderWireApi::AnthropicMessages,
        "http://127.0.0.1:2/v1".to_string(),
        "sk-host-second".to_string(),
        "claude-sonnet".to_string(),
    );
    host_models.get_mut_profiles().push(second_prof);
    host_coord.sync_local_host_catalog(&host_models, &host_vault, "host-gpt");
    let second_refresh: RemoteCatalogFetchOutcome = client_coord
        .refresh_remote_models_for_peer(paired.get_id())
        .expect("refresh updated");
    assert!(matches!(
        second_refresh,
        RemoteCatalogFetchOutcome::Updated(_)
    ));
    assert_eq!(client_coord.cached_models(paired.get_id()).len(), 2);
    let local_prof: ModelProviderProfile = ModelProviderProfile::new(
        "local-client-key".to_string(),
        "Client Key".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://local.example.com/v1".to_string(),
        "{secret:model.local-client-key.api_key}".to_string(),
        "gpt-local-5".to_string(),
    );
    let raw_secret: &str = "sk-client-ephemeral-secret-77777";
    let (selection, lease): (RemoteChatModelSelection, ActiveEphemeralLease) = client_coord
        .prepare_ephemeral_local_model_selection(
            "thread-remote-1",
            &paired,
            &local_prof,
            raw_secret,
            120,
        )
        .expect("prepare ephemeral");
    let lease_debug: String = format!("{lease:?}");
    let lease_json: String = to_string(&lease).expect("serialize lease");
    assert!(!lease_debug.contains(raw_secret));
    assert!(!lease_json.contains(raw_secret));
    assert!(!lease_debug.contains("pair-token-xyz-99"));
    assert_eq!(lease.get_local_profile_id(), "local-client-key");
    if let RemoteChatModelSelection::EphemeralForwarded { envelope } = selection {
        let decrypted: EphemeralModelForwardPayload = envelope
            .decrypt_from_remote(paired.get_token(), "thread-remote-1")
            .expect("decrypt aead");
        assert_eq!(decrypted.get_api_key(), raw_secret);
        assert_eq!(decrypted.get_model_id(), "gpt-local-5");
    } else {
        panic!("expected EphemeralForwarded selection");
    }
    let revoke_res: Result<bool, String> =
        client_coord.revoke_ephemeral_lease_for_thread("thread-remote-1");
    assert!(revoke_res.is_ok(), "revoke failed: {revoke_res:?}");
    assert!(
        client_coord
            .active_lease_for_thread("thread-remote-1")
            .is_none()
    );
    assert!(host_coord.stop_local_host());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
