use super::*;

#[test]
fn remote_model_catalog_entry_and_response_sanitize_and_roundtrip() {
    let mut pricing: ModelPricingPerMillion = ModelPricingPerMillion::default();
    let _: &mut ModelPricingPerMillion = pricing
        .set_input(2.5)
        .set_cache_read(0.25)
        .set_cache_write(3.125)
        .set_output(10.0)
        .set_currency("USD".to_string());
    let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "pc-openai".to_string(),
        "PC OpenAI".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.openai.com/v1".to_string(),
        "sk-canary-ephemeral-9f3a7c".to_string(),
        "gpt-5.4".to_string(),
    );
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = headers.insert(
        "Authorization".to_string(),
        "Bearer sk-canary-ephemeral-9f3a7c".to_string(),
    );
    let _: &mut ModelProviderProfile = profile
        .set_context_window(256_000)
        .set_custom_headers(headers)
        .set_pricing(Some(pricing.clone()));
    let entry: RemoteModelCatalogEntry = RemoteModelCatalogEntry::from_profile(&profile, true);
    assert_eq!(entry.get_profile_id(), "pc-openai");
    assert_eq!(entry.get_display_name(), "PC OpenAI");
    assert_eq!(entry.get_model_id(), "gpt-5.4");
    assert_eq!(entry.get_wire_api(), ProviderWireApi::OpenAiResponses);
    assert_eq!(entry.get_context_window(), 256_000);
    assert!(entry.get_is_active());
    assert!(entry.get_has_api_key());
    assert_eq!(entry.try_get_pricing(), Some(&pricing));
    let response: RemoteModelCatalogResponse = RemoteModelCatalogResponse::new(
        7,
        "pc-openai".to_string(),
        vec![entry.clone()],
        1_735_000_123_456,
    );
    let encoded: String = to_string(&response).unwrap();
    assert!(!encoded.contains("sk-canary-ephemeral-9f3a7c"));
    assert!(!encoded.contains("api.openai.com"));
    let decoded: RemoteModelCatalogResponse = from_str(&encoded).unwrap();
    assert_eq!(decoded, response);
}

#[test]
fn remote_chat_model_selection_and_thread_model_source_roundtrip() {
    let default_sel: RemoteChatModelSelection = RemoteChatModelSelection::default();
    assert_eq!(default_sel, RemoteChatModelSelection::RemoteDefault);
    let default_json: String = to_string(&default_sel).unwrap();
    assert!(default_json.contains("\"kind\":\"remote_default\""));
    let decoded_default: RemoteChatModelSelection = from_str(&default_json).unwrap();
    assert_eq!(decoded_default, RemoteChatModelSelection::RemoteDefault);
    let profile_sel: RemoteChatModelSelection = RemoteChatModelSelection::RemoteProfile {
        profile_id: "pc-claude".to_string(),
    };
    let profile_json: String = to_string(&profile_sel).unwrap();
    assert!(profile_json.contains("\"kind\":\"remote_profile\""));
    let decoded_profile: RemoteChatModelSelection = from_str(&profile_json).unwrap();
    assert_eq!(decoded_profile, profile_sel);
    let payload: EphemeralModelForwardPayload = EphemeralModelForwardPayload::new(
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-canary-ephemeral-9f3a7c".to_string(),
        "claude-sonnet-4-6".to_string(),
        200_000,
    );
    let nonce: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let env: EncryptedEphemeralModelEnvelope = EncryptedEphemeralModelEnvelope::encrypt_for_remote(
        "bridge-token-123",
        "thread-77",
        "lease-77".to_string(),
        120,
        nonce,
        &payload,
    )
    .unwrap();
    let eph_sel: RemoteChatModelSelection =
        RemoteChatModelSelection::EphemeralForwarded { envelope: env };
    let eph_json: String = to_string(&eph_sel).unwrap();
    assert!(eph_json.contains("\"kind\":\"ephemeral_forwarded\""));
    assert!(!eph_json.contains("sk-canary-ephemeral-9f3a7c"));
    let decoded_eph: RemoteChatModelSelection = from_str(&eph_json).unwrap();
    assert_eq!(decoded_eph, eph_sel);
    let local_src: ThreadModelSource = ThreadModelSource::default();
    assert_eq!(local_src, ThreadModelSource::Local);
    let local_json: String = to_string(&local_src).unwrap();
    assert!(local_json.contains("\"kind\":\"local\""));
    assert_eq!(
        from_str::<ThreadModelSource>(&local_json).unwrap(),
        local_src
    );
    let remote_src: ThreadModelSource = ThreadModelSource::Remote {
        pc_id: "pc-studio-1".to_string(),
        profile_id: "pc-claude".to_string(),
    };
    let remote_json: String = to_string(&remote_src).unwrap();
    assert!(remote_json.contains("\"kind\":\"remote\""));
    assert_eq!(
        from_str::<ThreadModelSource>(&remote_json).unwrap(),
        remote_src
    );
}

#[test]
fn pairing_claim_remote_state_and_chat_stream_request_backwards_compat_defaults() {
    let legacy_claim_json: &str = r#"{"device_id":"pc-1","device_name":"Studio","workspace_name":"ws","workspace_root":"/tmp/ws","active_model_label":"gpt-5","protocol_version":"euv-pair/v1"}"#;
    let claim: RemotePairClaimResponse = from_str(legacy_claim_json).unwrap();
    assert!(claim.get_remote_models().is_empty());
    assert_eq!(claim.get_remote_model_catalog_version(), 0);
    assert!(claim.get_active_profile_id().is_empty());
    let legacy_state_json: &str = r#"{"device_id":"pc-1","device_name":"Studio","workspace_name":"ws","workspace_root":"/tmp/ws","active_model_label":"gpt-5","permission_mode":"AutoSafe","pending_approval_count":0,"protocol_version":"euv-pair/v1"}"#;
    let state: RemoteHostStateSnapshot = from_str(legacy_state_json).unwrap();
    assert!(state.get_remote_models().is_empty());
    assert_eq!(state.get_remote_model_catalog_version(), 0);
    assert!(state.get_active_profile_id().is_empty());
    let legacy_stream_json: &str = r#"{"thread_id":"t-1","messages":[],"permission_mode":"AutoSafe","custom_system_persona":null,"charter":{"goal":"","constraints":[],"decisions":[],"done":[]},"occupancy_pct":10,"compact_threshold_pct":80}"#;
    let stream_req: RemoteChatStreamRequest = from_str(legacy_stream_json).unwrap();
    assert_eq!(
        stream_req.get_model_selection(),
        &RemoteChatModelSelection::RemoteDefault
    );
    let revoke_req: RemoteEphemeralRevokeRequest =
        RemoteEphemeralRevokeRequest::new("lease-9".to_string());
    let revoke_req_decoded: RemoteEphemeralRevokeRequest =
        from_str(&to_string(&revoke_req).unwrap()).unwrap();
    assert_eq!(revoke_req_decoded, revoke_req);
    let revoke_resp: RemoteEphemeralRevokeResponse = RemoteEphemeralRevokeResponse::new(true);
    let revoke_resp_decoded: RemoteEphemeralRevokeResponse =
        from_str(&to_string(&revoke_resp).unwrap()).unwrap();
    assert_eq!(revoke_resp_decoded, revoke_resp);
}
