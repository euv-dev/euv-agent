use super::*;

#[test]
fn persisted_conversation_bundle_matches_gui_threads_json_schema() {
    let raw_gui_json: &str = r#"{
        "version": 1,
        "active_thread_id": "thread-1",
        "threads": [
            {
                "id": "thread-1",
                "title": "Refactor CLI",
                "created_at": "2026-12-30 10:00",
                "updated_at": "2026-12-30 10:05",
                "messages": [
                    {
                        "id": "m1",
                        "role": "user",
                        "author": "User",
                        "timestamp": "10:00",
                        "content": "hello cli",
                        "token_usage": "",
                        "citations": [
                            { "index": 1, "title": "Doc", "url": "https://example.com", "snippet": "ref" }
                        ],
                        "attachments": [
                            { "name": "lib.rs", "mime": "text/rust", "size_label": "2 KB" }
                        ],
                        "tool_calls": [
                            { "id": "tc1", "name": "read_file", "summary": "lib.rs", "status": "succeeded" }
                        ]
                    }
                ],
                "message_wire_supplements": {
                    "m1": ["<availability_notice>ok</availability_notice>"]
                },
                "last_run_status": "running",
                "last_run_duration_secs": 12,
                "parent_thread_id": "thread-1"
            }
        ]
    }"#;
    let parsed: PersistedConversationBundle =
        PersistedConversationBundle::from_json_str(raw_gui_json, "2026-12-30 10:06")
            .expect("parse gui threads.json");
    assert_eq!(parsed.get_version(), 1);
    assert_eq!(parsed.get_active_thread_id(), "thread-1");
    assert_eq!(parsed.get_threads().len(), 1);
    let thread: &ConversationThread = &parsed.get_threads()[0];
    assert_eq!(thread.get_title(), "Refactor CLI");
    assert_eq!(thread.get_last_run_status(), ThreadRunStatus::Idle);
    assert_eq!(thread.try_get_parent_thread_id().as_deref(), None);
    assert_eq!(thread.get_messages().len(), 1);
    let msg: &ConversationMessage = &thread.get_messages()[0];
    assert_eq!(msg.get_role(), ConversationRole::User);
    assert!(!msg.get_is_streaming());
    assert_eq!(msg.get_citations().len(), 1);
    assert_eq!(msg.get_attachments().len(), 1);
    assert_eq!(
        msg.get_tool_calls()[0].get_status(),
        ConversationToolStatus::Succeeded
    );
    assert_eq!(
        thread
            .get_message_wire_supplements()
            .get("m1")
            .map(Vec::len),
        Some(1)
    );
    let encoded: String = parsed.to_json_string().expect("re-encode bundle");
    let reparsed: PersistedConversationBundle =
        PersistedConversationBundle::from_json_str(&encoded, "2026-12-30 10:06")
            .expect("reparse encoded bundle");
    assert_eq!(reparsed, parsed);
}

#[test]
fn conversation_thread_truncates_oversized_call_payloads_on_utf8_boundary() {
    let mut big_payload: String = String::new();
    for _ in 0..3000 {
        big_payload.push('中');
    }
    let truncated: String = ConversationThread::truncate_persisted_call_text(
        &big_payload,
        CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES,
    );
    assert!(truncated.ends_with("..."));
    assert!(truncated.len() <= CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES + 3);
    let mut big_call: AgentCallRecord = AgentCallRecord::new(
        "call-big-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "run_command".to_string(),
        big_payload.clone(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = big_call.set_output_text(big_payload);
    let mut thread: ConversationThread = ConversationThread::new(
        "thread-big".to_string(),
        "Big Call".to_string(),
        "2026-12-30 10:10".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut ConversationThread = thread.set_call_records(vec![big_call]);
    let bundle: PersistedConversationBundle = PersistedConversationBundle::new(
        CONVERSATION_BUNDLE_VERSION,
        "thread-big".to_string(),
        vec![thread],
    );
    let encoded: String = bundle.to_json_string().expect("encode oversized bundle");
    let decoded: PersistedConversationBundle =
        PersistedConversationBundle::from_json_str(&encoded, "2026-12-30 10:11")
            .expect("decode oversized bundle");
    assert_eq!(decoded.get_threads().len(), 1);
    let saved_call: &AgentCallRecord = &decoded.get_threads()[0].get_call_records()[0];
    assert!(saved_call.get_arguments_json().ends_with("..."));
    assert!(saved_call.get_output_text().ends_with("..."));
}
