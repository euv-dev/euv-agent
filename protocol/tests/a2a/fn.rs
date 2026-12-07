use super::*;

#[test]
fn a2a_agent_card_round_trip_camel_case_and_snake_case_aliases() {
    let skill: A2aAgentSkill = A2aAgentSkill::new(
        "rust-review".to_string(),
        "Rust Reviewer".to_string(),
        "Reviews Rust code for correctness".to_string(),
    );
    let card: A2aAgentCard = A2aAgentCard::build(
        "Reviewer Agent".to_string(),
        "Autonomous reviewer".to_string(),
        "http://127.0.0.1:9420/a2a".to_string(),
        vec![skill],
    );
    let json_text: String = serde_json::to_string(&card).expect("serialize card");
    assert!(json_text.contains("\"protocolVersion\":\"0.3.0\""));
    assert!(json_text.contains("\"stateTransitionHistory\":true"));
    let decoded: A2aAgentCard = serde_json::from_str(&json_text).expect("deserialize card");
    assert_eq!(decoded, card);
    let v02_raw: &str = r#"{
        "name": "Legacy Peer",
        "description": "v0.2 card",
        "url": "http://127.0.0.1:9999",
        "version": "0.2.0",
        "protocol_version": "0.2.0",
        "capabilities": { "streaming": true, "state_transition_history": true },
        "default_input_modes": ["text/plain"],
        "default_output_modes": ["text/plain"]
    }"#;
    let legacy: A2aAgentCard = serde_json::from_str(v02_raw).expect("decode legacy card");
    assert_eq!(legacy.get_name(), "Legacy Peer");
    assert!(legacy.get_capabilities().get_streaming());
    assert!(legacy.get_capabilities().get_state_transition_history());
}

#[test]
fn a2a_task_state_and_part_v02_v03_compat() {
    assert_eq!(A2aTaskState::InputRequired.as_str(), "input-required");
    assert_eq!(
        A2aTaskState::from_str_loose("cancelled"),
        Some(A2aTaskState::Canceled)
    );
    assert!(A2aTaskState::Completed.is_terminal());
    assert!(!A2aTaskState::Working.is_terminal());
    let v02_part_json: serde_json::Value =
        serde_json::json!({ "type": "text", "text": "hello v0.2" });
    let part: A2aPart = A2aPart::from_json_compat(&v02_part_json).expect("v0.2 text part");
    assert_eq!(part.as_text(), Some("hello v0.2"));
    let v03_part_json: serde_json::Value =
        serde_json::json!({ "kind": "data", "data": { "ok": true } });
    let data_part: A2aPart = A2aPart::from_json_compat(&v03_part_json).expect("v0.3 data part");
    assert!(matches!(data_part, A2aPart::Data { .. }));
}

#[test]
fn a2a_task_primary_output_and_stream_events_round_trip() {
    let status_msg: A2aMessage = A2aMessage::text_message(
        "m-1".to_string(),
        A2aRole::Agent,
        "status fallback".to_string(),
    );
    let status: A2aTaskStatus = A2aTaskStatus::create(
        A2aTaskState::Completed,
        Some(status_msg),
        "2026-12-07T00:00:00Z".to_string(),
    );
    let art: A2aArtifact = A2aArtifact::text_artifact(
        "art-1".to_string(),
        "result".to_string(),
        "artifact primary answer".to_string(),
    );
    let task: A2aTask = A2aTask::create(
        "task-1".to_string(),
        "ctx-1".to_string(),
        status.clone(),
        vec![art.clone()],
        Vec::new(),
    );
    assert_eq!(task.primary_output_text(), "artifact primary answer");
    let ev: A2aStreamEvent = A2aStreamEvent::StatusUpdate {
        task_id: "task-1".to_string(),
        context_id: "ctx-1".to_string(),
        status,
        is_final: true,
    };
    let ev_json: String = serde_json::to_string(&ev).expect("serialize status event");
    assert!(ev_json.contains("\"kind\":\"status-update\""));
    assert!(ev_json.contains("\"final\":true"));
    let ev_dec: A2aStreamEvent = serde_json::from_str(&ev_json).expect("decode status event");
    assert_eq!(ev_dec, ev);
    let art_ev: A2aStreamEvent = A2aStreamEvent::ArtifactUpdate {
        task_id: "task-1".to_string(),
        context_id: "ctx-1".to_string(),
        artifact: art,
        append: false,
        last_chunk: true,
    };
    let art_json: String = serde_json::to_string(&art_ev).expect("serialize artifact event");
    assert!(art_json.contains("\"kind\":\"artifact-update\""));
    let art_dec: A2aStreamEvent = serde_json::from_str(&art_json).expect("decode artifact event");
    assert_eq!(art_dec, art_ev);
}

#[test]
fn a2a_jsonrpc_and_peer_store_defaults() {
    let req: A2aJsonRpcRequest = A2aJsonRpcRequest::create(
        serde_json::json!("req-1"),
        A2A_METHOD_MESSAGE_SEND.to_string(),
        serde_json::json!({}),
    );
    assert_eq!(req.get_jsonrpc(), A2A_JSONRPC_VERSION);
    let resp_ok: A2aJsonRpcResponse =
        A2aJsonRpcResponse::ok(serde_json::json!("req-1"), serde_json::json!({"ok": true}));
    assert!(resp_ok.try_get_result().is_some());
    assert!(resp_ok.try_get_error().is_none());
    let resp_err: A2aJsonRpcResponse = A2aJsonRpcResponse::err(
        serde_json::json!("req-1"),
        A2A_RPC_ERR_TASK_NOT_FOUND,
        "task not found".to_string(),
    );
    assert_eq!(
        resp_err
            .try_get_error()
            .map(|e: &A2aJsonRpcError| e.get_code()),
        Some(A2A_RPC_ERR_TASK_NOT_FOUND)
    );
    let store: A2aPeerStore = A2aPeerStore::default();
    assert_eq!(store.get_schema_version(), A2A_PEERS_SCHEMA_VERSION);
    assert_eq!(store.get_server().get_bind_addr(), A2A_DEFAULT_BIND_ADDR);
}
