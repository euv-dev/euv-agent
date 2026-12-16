use super::*;

#[test]
fn analytics_cache_hit_kpi_chart_series_and_live_refresh_work_without_page_switch() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("analytics-cache-hit");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let now_secs: u64 = current_epoch_secs();
    let mut local_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = local_ev
        .set_timestamp_epoch_secs(now_secs)
        .set_thread_id(state.get_active_thread_id().get_untracked())
        .set_thread_title("Cache Analytics Thread".to_string())
        .set_provider_name("Anthropic".to_string())
        .set_model_id("claude-sonnet-4".to_string())
        .set_prompt_tokens(2_000)
        .set_completion_tokens(400)
        .set_total_tokens(2_400)
        .set_cache_read_tokens(1_400)
        .set_cache_creation_tokens(200)
        .set_elapsed_ms(550)
        .set_success(true);
    let mut remote_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = remote_ev
        .set_timestamp_epoch_secs(now_secs)
        .set_thread_id("remote-th-1".to_string())
        .set_thread_title("Remote PC Thread".to_string())
        .set_provider_name("Anthropic".to_string())
        .set_model_id("claude-sonnet-4".to_string())
        .set_prompt_tokens(50_000)
        .set_completion_tokens(5_000)
        .set_total_tokens(55_000)
        .set_cache_read_tokens(45_000)
        .set_remote_pc_id(Some("pc-remote-99".to_string()))
        .set_elapsed_ms(900)
        .set_success(true);
    state.record_session_usage_event(local_ev);
    state.record_session_usage_event(remote_ev);
    let snap: AnalyticsDashboardSnapshot = state.get_analytics_snapshot().get_untracked();
    assert_eq!(snap.get_total_turns(), 1);
    assert_eq!(snap.get_total_prompt_tokens(), 2_000);
    assert_eq!(snap.get_total_cache_read_tokens(), 1_400);
    assert_eq!(snap.get_total_cache_creation_tokens(), 200);
    assert!((snap.get_cache_hit_rate_pct() - 70.0).abs() < 0.01);
    let tokens: ThemeTokens = state.get_theme().get_tokens().get();
    let chart_opt: EuvChartOption = build_token_line_chart_option(&snap, tokens);
    let series_names: Vec<String> = chart_opt
        .get_series()
        .iter()
        .map(|item: &EuvChartSeries| item.get_name().clone())
        .collect();
    assert!(
        series_names
            .iter()
            .any(|name: &String| name == ANALYTICS_SERIES_CACHED)
    );
    let (mut app, live_state): (App, AgentClientState) =
        AgentClientState::create_app_with_viewport(
            true,
            RenderMode::Software,
            1280,
            820,
            1.0,
            ws.clone(),
            PermissionMode::AutoSafe,
        )
        .unwrap();
    live_state.record_session_usage_event(
        state
            .analytics_store()
            .events_snapshot()
            .into_iter()
            .next()
            .unwrap(),
    );
    live_state.select_plugin_view(VIEW_ID_ANALYTICS);
    settle_app_animations(&mut app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    let errors: Vec<&UiAnomalyFinding> = report
        .get_findings()
        .iter()
        .filter(|item: &&UiAnomalyFinding| item.get_severity() == UiAnomalySeverity::Error)
        .collect();
    assert!(errors.is_empty(), "analytics desktop errors: {errors:?}");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn live_ai_config_mutation_and_filesystem_hot_reload_update_signals_without_echo() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("live-hot-reload");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let local_tid: String = state.get_active_thread_id().get_untracked();
    let theme_res: Value = state
        .execute_client_control_action_for_thread(
            &local_tid,
            ClientControlAction::SetTheme {
                scheme: Some("supabase".to_string()),
                mode: Some("dark".to_string()),
            },
        )
        .unwrap();
    assert_eq!(theme_res["ok"], json!(true));
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "supabase"
    );
    let mut patch: ClientPreferencesPatch = ClientPreferencesPatch::default();
    let _: &mut ClientPreferencesPatch = patch
        .set_output_level(Some(ChatOutputLevel::AiOnly))
        .set_ui_locale(Some(AppLocale::ZhCn));
    let _: Value = state
        .execute_client_control_action_for_thread(
            &local_tid,
            ClientControlAction::UpdatePreferences(patch),
        )
        .unwrap();
    assert_eq!(state.active_locale_untracked(), AppLocale::ZhCn);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::AiOnly
    );
    assert!(!state.poll_live_config_hot_reload());
    let cfg_path: PathBuf = state.active_client_config_path();
    let (mut disk_bundle, _): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::load_bundle(&cfg_path);
    let mut ext_prefs: UserPreferences = disk_bundle.get_preferences().clone();
    let _: &mut UserPreferences = ext_prefs
        .set_design_scheme("linear".to_string())
        .set_theme_mode("light".to_string())
        .set_ui_locale(AppLocale::Ja)
        .set_output_level(ChatOutputLevel::ToolCalls);
    let _: &mut ClientConfigBundle = disk_bundle.set_preferences(ext_prefs);
    sleep(Duration::from_millis(20));
    let _: (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&cfg_path, &disk_bundle).unwrap();
    assert!(state.poll_live_config_hot_reload());
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "linear"
    );
    assert_eq!(state.active_locale_untracked(), AppLocale::Ja);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::ToolCalls
    );
    assert!(!state.poll_live_config_hot_reload());
    let _: bool = state.poll_live_config_hot_reload_if_due();
    assert!(!state.poll_live_config_hot_reload_if_due());
    if let Some(data_dir) = cfg_path.parent() {
        let raw_cfg: String = fs::read_to_string(&cfg_path).unwrap();
        let mut ext_bundle: ClientConfigBundle = from_str(&raw_cfg).unwrap();
        let _: &mut UserPreferences = ext_bundle
            .get_mut_preferences()
            .set_design_scheme("ant".to_string());
        fs::write(&cfg_path, to_string(&ext_bundle).unwrap()).unwrap();
        let mcp_path: PathBuf = data_dir.join("mcp.json");
        fs::write(&mcp_path, r#"{"mcpServers":{}}"#).unwrap();
    }
    let paired_path: PathBuf = state.active_paired_pcs_path();
    let mut ext_peers: PairedPcStore = PairedPcStore::default();
    ext_peers.upsert_peer(PairedPcProfile::new(
        "pc-hot-1".to_string(),
        "Hot Reload PC".to_string(),
        "http://127.0.0.1:49999".to_string(),
        "tok-hot".to_string(),
        "repo".to_string(),
        "gpt-5.4".to_string(),
    ));
    let _: Result<(), String> = QrCodeMatrix::save_paired_pcs(&paired_path, &ext_peers);
    let analytics_path: PathBuf = state.analytics_store().path();
    fs::write(&analytics_path, "[]").unwrap();
    let a2a_path: PathBuf = state.a2a_registry().path();
    fs::write(&a2a_path, r#"{"peers":[]}"#).unwrap();
    sleep(Duration::from_millis(20));
    assert!(state.poll_live_config_hot_reload());
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "ant"
    );
    assert_eq!(state.get_paired_pcs().get_untracked().len(), 1);
    let remote_tid: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: "pc-isolated".to_string(),
        pc_name: "Studio PC".to_string(),
    });
    let blocked: Result<Value, String> = state.execute_client_control_action_for_thread(
        &remote_tid,
        ClientControlAction::SetTheme {
            scheme: Some("radix".to_string()),
            mode: Some("dark".to_string()),
        },
    );
    assert!(blocked.is_err());
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "ant"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn unified_qr_scanner_dispatches_inline_and_lan_full_config_overwrite_and_rejects_bad_qr() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("unified-qr-sync");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let orig_scheme: String = state
        .get_user_preferences()
        .get_untracked()
        .get_design_scheme()
        .clone();
    assert!(
        state
            .handle_scanned_qr_payload("https://bad.example/qr")
            .is_err()
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        &orig_scheme
    );
    let mut env_inline: FullConfigTransferEnvelope = FullConfigTransferEnvelope::default();
    let mut prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = prefs
        .set_design_scheme("cupertino".to_string())
        .set_theme_mode("dark".to_string())
        .set_ui_locale(AppLocale::ZhTw)
        .set_output_level(ChatOutputLevel::AiOnly)
        .set_auto_hide_chrome_on_scroll(false);
    let mut models: ModelConfigStore = ModelConfigStore::default();
    let mut custom_profile: ModelProviderProfile = ModelProviderProfile::new(
        "sync-model-1".to_string(),
        "Sync OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "{secret:model.sync.api_key}".to_string(),
        "gpt-5.4-sync".to_string(),
    );
    let _: &mut ModelProviderProfile = custom_profile.set_context_window(128_000);
    models.upsert_profile(custom_profile, true).unwrap();
    let mut voice_cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = voice_cfg.set_auto_speak_replies(true);
    let mut cfg: ClientConfigBundle = ClientConfigBundle::default();
    let _: &mut ClientConfigBundle = cfg
        .set_preferences(prefs)
        .set_models(models)
        .set_voice(voice_cfg);
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    vault.set_secret(
        "model.sync.api_key".to_string(),
        "sk-sync-inline-77".to_string(),
    );
    let sched: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-sync-1".to_string(),
        "Morning Sync".to_string(),
        "Summarize git status".to_string(),
        3600,
        true,
    );
    let paired_pc: PairedPcProfile = PairedPcProfile::new(
        "pc-transferred".to_string(),
        "Studio Transferred".to_string(),
        "http://192.168.1.50:47890".to_string(),
        "tok-50".to_string(),
        "core".to_string(),
        "gpt-5.4".to_string(),
    );
    let a2a_peer: A2aPeerProfile = A2aPeerProfile::create(
        "a2a-sync-1".to_string(),
        "Remote Agent".to_string(),
        "http://192.168.1.51:47895".to_string(),
        "tok-a2a".to_string(),
    );
    let _: &mut FullConfigTransferEnvelope = env_inline
        .set_exported_at(1_733_900_000)
        .set_source_device("Source Laptop".to_string())
        .set_client_config(cfg)
        .set_secrets(vault)
        .set_schedules(vec![sched])
        .set_paired_pcs(vec![paired_pc])
        .set_a2a_peers(vec![a2a_peer])
        .set_permission_mode(PermissionMode::AutoSafe);
    let inline_uri: String = PeerPairingPayload::encode_config_inline_qr_uri(&env_inline).unwrap();
    let outcome: QrScanDispatchOutcome = state.handle_scanned_qr_payload(&inline_uri).unwrap();
    assert_eq!(outcome, QrScanDispatchOutcome::FullConfigOverwritten);
    let sync_inline_outcome: QrScanDispatchOutcome =
        state.handle_scanned_qr_payload_sync(&inline_uri).unwrap();
    assert_eq!(
        sync_inline_outcome,
        QrScanDispatchOutcome::FullConfigOverwritten
    );
    assert_eq!(state.get_active_model().get_untracked(), "gpt-5.4-sync");
    assert_eq!(state.get_a2a_peers().get_untracked().len(), 1);
    assert!(
        state
            .get_voice_config()
            .get_untracked()
            .get_auto_speak_replies()
    );
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "cupertino"
    );
    assert_eq!(state.active_locale_untracked(), AppLocale::ZhTw);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_output_level(),
        ChatOutputLevel::AiOnly
    );
    assert_eq!(state.get_scheduled_tasks().get_untracked().len(), 1);
    assert_eq!(state.get_paired_pcs().get_untracked().len(), 1);
    assert_eq!(
        state.resolve_runtime_secret("{secret:model.sync.api_key}"),
        "sk-sync-inline-77"
    );
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::AutoSafe
    );
    let (empty_ctrl_uri, empty_ctrl_mat, empty_ctrl_lan): (String, Option<QrCodeMatrix>, bool) =
        state.build_active_qr_payload_uri().unwrap();
    assert!(empty_ctrl_uri.is_empty());
    assert!(empty_ctrl_mat.is_none());
    assert!(!empty_ctrl_lan);
    let _: bool = state.get_qr_generator_mode().set(1);
    let (offline_uri, _, offline_lan): (String, Option<QrCodeMatrix>, bool) =
        state.build_active_qr_payload_uri().unwrap();
    assert!(offline_uri.starts_with(UNIFIED_QR_CONFIG_INLINE_PREFIX));
    assert!(!offline_lan);
    let _: bool = state.get_host_bind_input().set("127.0.0.1:0".to_string());
    let _: String = state.start_local_pc_bridge_with_qr().unwrap();
    let _: bool = state.get_qr_generator_mode().set(0);
    let (ctrl_uri, ctrl_mat, ctrl_lan): (String, Option<QrCodeMatrix>, bool) =
        state.build_active_qr_payload_uri().unwrap();
    assert!(ctrl_uri.starts_with(UNIFIED_QR_PAIR_PREFIX));
    assert!(ctrl_mat.is_some());
    assert!(ctrl_lan);
    let _: bool = state.get_qr_generator_mode().set(1);
    let (lan_qr_uri, lan_qr_mat, lan_qr_flag): (String, Option<QrCodeMatrix>, bool) =
        state.build_active_qr_payload_uri().unwrap();
    assert!(lan_qr_uri.starts_with(UNIFIED_QR_CONFIG_SYNC_PREFIX));
    assert!(lan_qr_mat.is_some());
    assert!(lan_qr_flag);
    state.stop_local_pc_bridge();
    let host_ws: PathBuf = make_app_temp_dir("unified-qr-host");
    seed_sample_workspace(&host_ws);
    let host_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        host_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mut host_server: PeerBridgeServer =
        PeerBridgeServer::start("127.0.0.1:0", "lan-sync-secret".to_string(), host_engine).unwrap();
    let mut lan_env: FullConfigTransferEnvelope = state.export_full_config_transfer_envelope();
    let mut lan_prefs: UserPreferences = lan_env.get_client_config().get_preferences().clone();
    let _: &mut UserPreferences = lan_prefs
        .set_design_scheme("stripe".to_string())
        .set_theme_mode("light".to_string())
        .set_ui_locale(AppLocale::En);
    let mut lan_cfg: ClientConfigBundle = lan_env.get_client_config().clone();
    let _: &mut ClientConfigBundle = lan_cfg.set_preferences(lan_prefs);
    let _: &mut FullConfigTransferEnvelope = lan_env.set_client_config(lan_cfg);
    let lan_env_copy: FullConfigTransferEnvelope = lan_env.clone();
    host_server.set_config_exporter(Arc::new(move || Ok(lan_env_copy.clone())));
    let pair_qr: PeerPairingPayload = PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        "host-pair-1".to_string(),
        "Host Mac".to_string(),
        host_server.endpoint_url(),
        "lan-sync-secret".to_string(),
        "host-repo".to_string(),
    );
    let sync_pair_out: QrScanDispatchOutcome = state
        .handle_scanned_qr_payload_sync(&pair_qr.to_unified_pair_uri())
        .unwrap();
    assert_eq!(sync_pair_out, QrScanDispatchOutcome::RemotePairCompleted);
    let async_pair_out: QrScanDispatchOutcome = state
        .handle_scanned_qr_payload(&pair_qr.to_unified_pair_uri())
        .unwrap();
    assert_eq!(async_pair_out, QrScanDispatchOutcome::RemotePairStarted);
    for _ in 0..80 {
        let _: bool = state.poll_voice_events();
        if !state.get_voice_busy().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let sync_qr: ConfigSyncQrPayload = ConfigSyncQrPayload::new(
        PAIR_PAYLOAD_VERSION,
        "host-1".to_string(),
        "Host Mac".to_string(),
        host_server.endpoint_url(),
        "lan-sync-secret".to_string(),
    );
    let async_sync_out: QrScanDispatchOutcome = state
        .handle_scanned_qr_payload(&sync_qr.to_config_sync_uri())
        .unwrap();
    assert_eq!(async_sync_out, QrScanDispatchOutcome::FullConfigSyncStarted);
    for _ in 0..80 {
        let _: bool = state.poll_voice_events();
        if !state.get_voice_busy().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "stripe"
    );
    assert_eq!(state.active_locale_untracked(), AppLocale::En);
    let bad_sync_qr: ConfigSyncQrPayload = ConfigSyncQrPayload::new(
        PAIR_PAYLOAD_VERSION,
        "host-1".to_string(),
        "Host Mac".to_string(),
        host_server.endpoint_url(),
        "wrong-lan-secret".to_string(),
    );
    let _: QrScanDispatchOutcome = state
        .handle_scanned_qr_payload(&bad_sync_qr.to_config_sync_uri())
        .unwrap();
    for _ in 0..80 {
        let _: bool = state.poll_voice_events();
        if !state.get_voice_busy().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    let lan_outcome: QrScanDispatchOutcome = state
        .handle_scanned_qr_payload_sync(&sync_qr.to_config_sync_uri())
        .unwrap();
    assert_eq!(lan_outcome, QrScanDispatchOutcome::FullConfigOverwritten);
    host_server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&host_ws);
}

#[test]
fn remote_pc_approval_and_usage_strictly_isolated_and_ui_classified() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let controller_ws: PathBuf = make_app_temp_dir("iso-controller");
    let controlled_ws: PathBuf = make_app_temp_dir("iso-controlled");
    seed_sample_workspace(&controller_ws);
    seed_sample_workspace(&controlled_ws);
    let controlled_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        controlled_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mut remote_server: PeerBridgeServer = PeerBridgeServer::start(
        "127.0.0.1:0",
        "iso-token-77".to_string(),
        controlled_engine.clone(),
    )
    .unwrap();
    remote_server.set_active_model_label("claude-opus-4".to_string());
    let (mut app, controller): (App, AgentClientState) =
        AgentClientState::create_app_with_viewport(
            true,
            RenderMode::Software,
            1280,
            820,
            1.0,
            controller_ws.clone(),
            PermissionMode::AskAlways,
        )
        .unwrap();
    controller.set_permission_mode(PermissionMode::AskAlways);
    assert_eq!(
        controller
            .get_permission_policy()
            .get_untracked()
            .get_mode(),
        PermissionMode::AskAlways
    );
    let pair_payload: PeerPairingPayload = PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        "pc-controlled-1".to_string(),
        "Controlled Studio".to_string(),
        remote_server.endpoint_url(),
        "iso-token-77".to_string(),
        "controlled-repo".to_string(),
    );
    let paired: PairedPcProfile = controller
        .pair_pc_from_uri(&pair_payload.to_unified_pair_uri())
        .unwrap();
    assert_eq!(paired.get_model_label(), "claude-opus-4");
    let remote_tid: String =
        controller.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
            pc_id: paired.get_id().clone(),
            pc_name: paired.get_name().clone(),
        });
    assert!(
        controller
            .get_active_thread_target()
            .get_untracked()
            .is_remote()
    );
    let gated: AgentRpcResponse = controlled_engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: "remote_only_file.txt".to_string(),
        content: "only on controlled host\n".to_string(),
        origin_device: "controller".to_string(),
    });
    let approval_id: String = match gated {
        AgentRpcResponse::FileWriteResult(outcome) => {
            outcome.pending_approval_id().unwrap().to_string()
        }
        other => panic!("expected FileWriteResult, got {other:?}"),
    };
    controller.resolve_approval(&approval_id, true, true);
    assert_eq!(
        controller
            .get_permission_policy()
            .get_untracked()
            .get_mode(),
        PermissionMode::AskAlways
    );
    assert!(!controller_ws.join("remote_only_file.txt").exists());
    assert_eq!(
        fs::read_to_string(controlled_ws.join("remote_only_file.txt")).unwrap(),
        "only on controlled host\n"
    );
    assert_eq!(
        controlled_engine.permission_policy_snapshot().get_mode(),
        PermissionMode::Yolo
    );
    assert_eq!(
        controller.get_active_thread_id().get_untracked(),
        remote_tid
    );
    settle_app_animations(&mut app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    let errors: Vec<&UiAnomalyFinding> = report
        .get_findings()
        .iter()
        .filter(|item: &&UiAnomalyFinding| item.get_severity() == UiAnomalySeverity::Error)
        .collect();
    assert!(errors.is_empty(), "history pane errors: {errors:?}");
    controller.return_to_local_thread();
    assert!(
        !controller
            .get_active_thread_target()
            .get_untracked()
            .is_remote()
    );
    let only_remote: Vec<AgentConversationThread> = controller
        .get_threads()
        .get_untracked()
        .into_iter()
        .filter(|th: &AgentConversationThread| th.get_execution_target().is_remote())
        .collect();
    let _: bool = controller.get_threads().set(only_remote);
    controller.return_to_local_thread();
    assert!(
        !controller
            .get_active_thread_target()
            .get_untracked()
            .is_remote()
    );
    controller.push_overlay(OverlayLayer::SettingsModal);
    let _: bool = controller.get_qr_generator_mode().set(1);
    settle_app_animations(&mut app);
    let loc_now: AppLocale = controller.active_locale_untracked();
    let peer_tab_label: &str = t(loc_now, I18N_KEY_SET_TAB_PEER);
    if let Some((px, py)) = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == peer_tab_label
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    ) {
        let wid: WindowId = app.get_window_state().get_id();
        let ev: PointerEvent = PointerEvent::mouse(px, py);
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
        settle_app_animations(&mut app);
    }
    let _: bool = controller
        .get_host_bind_input()
        .set("127.0.0.1:0".to_string());
    let _: String = controller.start_local_pc_bridge_with_qr().unwrap();
    settle_app_animations(&mut app);
    let settings_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    let settings_errors: Vec<&UiAnomalyFinding> = settings_report
        .get_findings()
        .iter()
        .filter(|item: &&UiAnomalyFinding| item.get_severity() == UiAnomalySeverity::Error)
        .collect();
    assert!(
        settings_errors.is_empty(),
        "settings peer qr sync mode errors: {settings_errors:?}"
    );
    controller.stop_local_pc_bridge();
    remote_server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&controller_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&controlled_ws);
}
