use super::*;

#[test]
fn pairing_uri_roundtrip_with_percent_encoding_special_chars_and_utf8() {
    let payload: PeerPairingPayload = PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        "pc-mac-01".to_string(),
        "Dev MacBook Pro & Lab #1".to_string(),
        "http://192.168.1.42:47890".to_string(),
        "tok+abc/def=123?x&y%99".to_string(),
        "euv-agent workspace".to_string(),
    );
    let uri: String = payload.to_pairing_uri();
    assert!(uri.starts_with(PAIR_URI_SCHEME));
    assert!(uri.contains("%26"));
    assert!(uri.contains("%20"));
    assert!(uri.contains("%2599"));
    let decoded: PeerPairingPayload = PeerPairingPayload::from_pairing_uri(&uri).unwrap();
    assert_eq!(decoded, payload);
}

#[test]
fn pairing_uri_accepts_raw_json_fallback_and_defaults_version() {
    let endpoint_with_slash: String = ["http:", "", "10.0.0.8:47890", ""].join("/");
    let endpoint_clean: String = ["http:", "", "10.0.0.8:47890"].join("/");
    let raw_json: String = format!(
        "{{\"device_id\":\"pc-linux-9\",\"device_name\":\"Workstation\",\"endpoint_url\":\"{endpoint_with_slash}\",\"token\":\"secret-xyz\",\"workspace_name\":\"core\"}}"
    );
    let decoded: PeerPairingPayload = PeerPairingPayload::from_pairing_uri(&raw_json).unwrap();
    assert_eq!(decoded.get_version(), PAIR_PAYLOAD_VERSION);
    assert_eq!(decoded.get_device_id(), "pc-linux-9");
    assert_eq!(decoded.get_device_name(), "Workstation");
    assert_eq!(decoded.get_endpoint_url(), &endpoint_clean);
    assert_eq!(decoded.get_token(), "secret-xyz");
    assert_eq!(decoded.get_workspace_name(), "core");
}

#[test]
fn pairing_uri_rejects_empty_bad_scheme_missing_fields_and_bad_percent() {
    assert!(PeerPairingPayload::from_pairing_uri("   ").is_err());
    assert!(PeerPairingPayload::from_pairing_uri("https://example.com?id=1").is_err());
    assert!(PeerPairingPayload::from_pairing_uri("euv-pair://v1").is_err());
    assert!(PeerPairingPayload::from_pairing_uri("euv-pair://v1?id=pc1&token=abc").is_err());
    assert!(
        PeerPairingPayload::from_pairing_uri("euv-pair://v1?id=pc1&url=http%3A%2F%2F1.2.3.4%3A80")
            .is_err()
    );
    assert!(
        PeerPairingPayload::from_pairing_uri("euv-pair://v1?url=http%3A%2F%2F1.2.3.4%3A80&token=t")
            .is_err()
    );
    assert!(
        PeerPairingPayload::from_pairing_uri("euv-pair://v1?id=pc%ZZ&url=http://a:1&token=t")
            .is_err()
    );
    assert!(
        PeerPairingPayload::from_pairing_uri("euv-pair://v1?id=pc%2&url=http://a:1&token=t")
            .is_err()
    );
}

#[test]
fn thread_execution_target_helpers_and_serde_roundtrip() {
    let local: ThreadExecutionTarget = ThreadExecutionTarget::default();
    assert!(!local.is_remote());
    assert_eq!(local.pc_id_ref(), None);
    assert_eq!(local.pc_name_ref(), None);
    assert_eq!(local.display_label(), PAIR_LOCAL_TARGET_LABEL);
    let remote: ThreadExecutionTarget = ThreadExecutionTarget::RemotePc {
        pc_id: "pc-1".to_string(),
        pc_name: "Studio Mac".to_string(),
    };
    assert!(remote.is_remote());
    assert_eq!(remote.pc_id_ref(), Some("pc-1"));
    assert_eq!(remote.pc_name_ref(), Some("Studio Mac"));
    assert_eq!(remote.display_label(), "Studio Mac");
    let unnamed: ThreadExecutionTarget = ThreadExecutionTarget::RemotePc {
        pc_id: "pc-2".to_string(),
        pc_name: "  ".to_string(),
    };
    assert_eq!(unnamed.display_label(), PAIR_DEFAULT_PC_NAME);
    let encoded: String = to_string(&remote).unwrap();
    let decoded: ThreadExecutionTarget = from_str(&encoded).unwrap();
    assert_eq!(decoded, remote);
}

#[test]
fn paired_pc_store_upsert_find_remove_and_remote_stream_event_roundtrip() {
    let mut store: PairedPcStore = PairedPcStore::default();
    assert_eq!(store.get_version(), PAIRED_PC_STORE_VERSION);
    let mut profile: PairedPcProfile = PairedPcProfile::new(
        "pc-alpha".to_string(),
        "Alpha PC".to_string(),
        "http://192.168.1.10:47890".to_string(),
        "tok-1".to_string(),
        "repo-a".to_string(),
        "gpt-5.4".to_string(),
    );
    let _: &mut PairedPcProfile = profile.set_paired_at_epoch_secs(100);
    let _: &mut PairedPcProfile = profile.set_last_seen_epoch_secs(200);
    let _: &mut PairedPcProfile = profile.set_online(true);
    store.upsert_peer(profile);
    assert_eq!(store.get_peers().len(), 1);
    assert_eq!(
        store.find_peer("pc-alpha").unwrap().get_model_label(),
        "gpt-5.4"
    );
    let mut updated: PairedPcProfile = PairedPcProfile::new(
        "pc-alpha".to_string(),
        "Alpha PC Updated".to_string(),
        "http://192.168.1.11:47890".to_string(),
        "tok-2".to_string(),
        "repo-b".to_string(),
        "claude-sonnet".to_string(),
    );
    let _: &mut PairedPcProfile = updated.set_paired_at_epoch_secs(100);
    let _: &mut PairedPcProfile = updated.set_last_seen_epoch_secs(300);
    let _: &mut PairedPcProfile = updated.set_online(true);
    store.upsert_peer(updated);
    assert_eq!(store.get_peers().len(), 1);
    assert_eq!(
        store.find_peer("pc-alpha").unwrap().get_name(),
        "Alpha PC Updated"
    );
    assert!(store.remove_peer("pc-alpha"));
    assert!(!store.remove_peer("pc-alpha"));
    assert!(store.get_peers().is_empty());
    let mut turn_result: LlmAgentTurnResult = LlmAgentTurnResult::new(
        "Completed on PC".to_string(),
        "gpt-5.4".to_string(),
        1,
        42,
        120,
        30,
    );
    let mut pending: LlmPendingApproval = LlmPendingApproval::new(
        "apr-1".to_string(),
        "cargo test".to_string(),
        "needs confirmation".to_string(),
    );
    let _: &mut LlmPendingApproval = pending.set_tool_call_id("call-1".to_string());
    let _: &mut LlmPendingApproval = pending.set_tool_name("run_command".to_string());
    let _: &mut LlmAgentTurnResult = turn_result.set_pending_approvals(vec![pending]);
    let _: &mut LlmAgentTurnResult = turn_result.set_suspended_convo(vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "Run tests".to_string(),
    )]);
    let events: Vec<LlmStreamEvent> = vec![
        LlmStreamEvent::Delta("hello ".to_string()),
        LlmStreamEvent::ReasoningDelta("thinking...".to_string()),
        LlmStreamEvent::ToolStarted("write_file".to_string()),
        LlmStreamEvent::CallStarted(AgentCallRecord::new(
            "c-1".to_string(),
            AgentCallCategory::ToolCall,
            "builtin".to_string(),
            "write_file".to_string(),
            "{}".to_string(),
            AgentCallStatus::Running,
        )),
        LlmStreamEvent::CallFinished(AgentCallRecord::new(
            "c-1".to_string(),
            AgentCallCategory::ToolCall,
            "builtin".to_string(),
            "write_file".to_string(),
            "{}".to_string(),
            AgentCallStatus::Succeeded,
        )),
        LlmStreamEvent::CharterUpdated(TaskCharter::new("Build feature".to_string())),
        LlmStreamEvent::MetricsUpdated(CoordinationMetrics::default()),
        LlmStreamEvent::DynamicUiMounted(DynamicUiBlock::Callout {
            title: "Result".to_string(),
            description: "OK".to_string(),
            tone: DynamicTone::Success,
        }),
        LlmStreamEvent::TurnCheckpoint(vec![
            LlmChatMessage::new(LlmMessageRole::User, "Run cargo check".to_string()),
            LlmChatMessage::new(LlmMessageRole::Tool, "Finished check cleanly".to_string()),
        ]),
        LlmStreamEvent::SubagentStarted({
            let mut ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
                "subagent-1-1".to_string(),
                "subagent-1-1".to_string(),
                "Spawn Subagent".to_string(),
                "Audit parser".to_string(),
                1,
            );
            let _: &mut SubagentLifecycleEvent = ev.set_parent_agent_id(None);
            assert_eq!(ev.try_get_parent_agent_id(), None);
            ev
        }),
        LlmStreamEvent::SubagentFinished({
            let mut ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
                "subagent-1-1/s1-1".to_string(),
                "subagent-1-1/s1-1".to_string(),
                "Fork Subagent".to_string(),
                "Verify leaf".to_string(),
                2,
            );
            let _: &mut SubagentLifecycleEvent = ev
                .set_parent_agent_id(Some("subagent-1-1".to_string()))
                .set_succeeded(true)
                .set_output_markdown("Verified cleanly".to_string())
                .set_elapsed_ms(1250);
            assert_eq!(ev.try_get_parent_agent_id(), Some("subagent-1-1"));
            ev
        }),
        LlmStreamEvent::Completed(Box::new(Ok(turn_result))),
        LlmStreamEvent::Completed(Box::new(Err("network failed".to_string()))),
    ];
    let mut tool_req: PluginToolCallRequest =
        PluginToolCallRequest::new("subagent_spawn_async".to_string(), "{}".to_string());
    assert_eq!(tool_req.try_get_caller_thread_id(), None);
    let _: &mut PluginToolCallRequest = tool_req.set_caller_thread_id(Some("thread-9".to_string()));
    assert_eq!(tool_req.try_get_caller_thread_id(), Some("thread-9"));
    let mut turn_limits: SubAgentTurnLimits = SubAgentTurnLimits::new(Vec::new(), 4, 0, 1);
    assert_eq!(turn_limits.try_get_parent_agent_id(), None);
    let _: &mut SubAgentTurnLimits =
        turn_limits.set_parent_agent_id(Some("subagent-1-1".to_string()));
    assert_eq!(turn_limits.try_get_parent_agent_id(), Some("subagent-1-1"));
    for event in events {
        let wire: RemoteStreamEvent = RemoteStreamEvent::from_llm_event(event.clone());
        let json: String = to_string(&wire).unwrap();
        let decoded: RemoteStreamEvent = from_str(&json).unwrap();
        assert_eq!(decoded.into_llm_event(), event);
    }
}

#[test]
fn unified_qr_protocol_parses_pair_config_sync_inline_and_rejects_invalid() {
    let pair_payload: PeerPairingPayload = PeerPairingPayload::new(
        PAIR_PAYLOAD_VERSION,
        "pc-unified-1".to_string(),
        "Studio Workstation".to_string(),
        "http://192.168.1.77:47890".to_string(),
        "tok-unified-secret".to_string(),
        "euv-agent".to_string(),
    );
    let unified_pair_uri: String = pair_payload.to_unified_pair_uri();
    assert!(unified_pair_uri.starts_with(UNIFIED_QR_PAIR_PREFIX));
    let parsed_pair: EuvAgentQrProtocol =
        PeerPairingPayload::parse_qr_protocol(&unified_pair_uri).unwrap();
    assert_eq!(
        parsed_pair,
        EuvAgentQrProtocol::RemoteControlPair(pair_payload.clone())
    );
    let legacy_uri: String = pair_payload.to_pairing_uri();
    let parsed_legacy: EuvAgentQrProtocol =
        PeerPairingPayload::parse_qr_protocol(&legacy_uri).unwrap();
    assert_eq!(
        parsed_legacy,
        EuvAgentQrProtocol::RemoteControlPair(pair_payload)
    );
    let sync_payload: ConfigSyncQrPayload = ConfigSyncQrPayload::new(
        PAIR_PAYLOAD_VERSION,
        "pc-unified-1".to_string(),
        "Studio Workstation".to_string(),
        "http://192.168.1.77:47890".to_string(),
        "tok-sync-999".to_string(),
    );
    let sync_uri: String = sync_payload.to_config_sync_uri();
    assert!(sync_uri.starts_with(UNIFIED_QR_CONFIG_SYNC_PREFIX));
    let parsed_sync: EuvAgentQrProtocol = PeerPairingPayload::parse_qr_protocol(&sync_uri).unwrap();
    assert_eq!(
        parsed_sync,
        EuvAgentQrProtocol::FullConfigSyncLan(sync_payload)
    );
    let mut envelope: FullConfigTransferEnvelope = FullConfigTransferEnvelope::default();
    let _: &mut FullConfigTransferEnvelope = envelope
        .set_exported_at(1_733_700_000)
        .set_source_device("MacBook Studio".to_string())
        .set_permission_mode(PermissionMode::AutoSafe);
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    vault.set_secret(
        "model.openai.api_key".to_string(),
        "sk-test-123".to_string(),
    );
    let _: &mut FullConfigTransferEnvelope = envelope.set_secrets(vault);
    let inline_uri: String = PeerPairingPayload::encode_config_inline_qr_uri(&envelope).unwrap();
    assert!(inline_uri.starts_with(UNIFIED_QR_CONFIG_INLINE_PREFIX));
    let parsed_inline: EuvAgentQrProtocol =
        PeerPairingPayload::parse_qr_protocol(&inline_uri).unwrap();
    match parsed_inline {
        EuvAgentQrProtocol::FullConfigSyncInline(decoded) => {
            assert_eq!(decoded.get_source_device(), "MacBook Studio");
            assert_eq!(decoded.get_exported_at(), 1_733_700_000);
            assert_eq!(
                decoded.get_secrets().get_secret("model.openai.api_key"),
                Some("sk-test-123")
            );
        }
        other => panic!("expected FullConfigSyncInline, got {other:?}"),
    }
    assert!(PeerPairingPayload::parse_qr_protocol("").is_err());
    assert!(PeerPairingPayload::parse_qr_protocol("https://evil.example/pair?id=1").is_err());
    assert!(PeerPairingPayload::parse_qr_protocol("euv-agent://unknown?foo=bar").is_err());
    assert!(PeerPairingPayload::parse_qr_protocol("euv-agent://config-sync?id=pc1").is_err());
    assert!(
        PeerPairingPayload::parse_qr_protocol(
            "euv-agent://config-sync?v=99&id=pc1&url=http://1.2.3.4:1&token=t"
        )
        .is_err()
    );
    assert!(
        PeerPairingPayload::parse_qr_protocol("euv-agent://config-inline?z=!!!not-base64!!!")
            .is_err()
    );
    assert!(PeerPairingPayload::parse_qr_protocol("euv-agent://config-inline?z=AAAA").is_err());
}

#[test]
fn client_update_preferences_parses_and_validates_live_theme_locale_and_output_level() {
    let args: String = json!({
        "design_scheme": "Supabase",
        "theme_mode": "DARK",
        "ui_locale": "ja",
        "output_level": "ai_only"
    })
    .to_string();
    let parsed: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_UPDATE_PREFERENCES, &args).unwrap();
    let mut prefs: UserPreferences = UserPreferences::default();
    match parsed {
        ClientControlAction::UpdatePreferences(patch) => {
            prefs = patch.apply_to_preferences(&prefs);
        }
        other => panic!("expected UpdatePreferences, got {other:?}"),
    }
    assert_eq!(prefs.get_design_scheme(), "supabase");
    assert_eq!(prefs.get_theme_mode(), "dark");
    assert_eq!(prefs.get_ui_locale(), AppLocale::Ja);
    assert_eq!(prefs.get_output_level(), ChatOutputLevel::AiOnly);
    let args_tool_calls: String = json!({
        "scheme": "linear",
        "mode": "light",
        "locale": "zh-CN",
        "output_level": "tool-calls"
    })
    .to_string();
    let parsed_tc: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_UPDATE_PREFERENCES, &args_tool_calls)
            .unwrap();
    match parsed_tc {
        ClientControlAction::UpdatePreferences(patch) => {
            prefs = patch.apply_to_preferences(&prefs);
        }
        other => panic!("expected UpdatePreferences, got {other:?}"),
    }
    assert_eq!(prefs.get_design_scheme(), "linear");
    assert_eq!(prefs.get_theme_mode(), "light");
    assert_eq!(prefs.get_ui_locale(), AppLocale::ZhCn);
    assert_eq!(prefs.get_output_level(), ChatOutputLevel::ToolCalls);
    let args_full: String = json!({"output_level": "full"}).to_string();
    let parsed_full: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_UPDATE_PREFERENCES, &args_full).unwrap();
    match parsed_full {
        ClientControlAction::UpdatePreferences(patch) => {
            prefs = patch.apply_to_preferences(&prefs);
        }
        other => panic!("expected UpdatePreferences, got {other:?}"),
    }
    assert_eq!(prefs.get_output_level(), ChatOutputLevel::FullProcess);
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            r#"{"theme_mode":"sepia"}"#,
        )
        .is_err()
    );
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            r#"{"ui_locale":"xx-INVALID"}"#,
        )
        .is_err()
    );
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            r#"{"output_level":"verbose_debug"}"#,
        )
        .is_err()
    );
}
