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
        LlmStreamEvent::Completed(Ok(turn_result)),
        LlmStreamEvent::Completed(Err("network failed".to_string())),
    ];
    for event in events {
        let wire: RemoteStreamEvent = RemoteStreamEvent::from_llm_event(event.clone());
        let json: String = to_string(&wire).unwrap();
        let decoded: RemoteStreamEvent = from_str(&json).unwrap();
        assert_eq!(decoded.into_llm_event(), event);
    }
}
