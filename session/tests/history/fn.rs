use super::*;

#[test]
fn wire_notice_stripping_and_display_sanitization_remove_internal_payloads() {
    let raw_user: &str = "[Remote PC Workstation] Check build\n<availability_notice>\nadded tools: foo\n</availability_notice>\n<live_vision_hint>frame 1</live_vision_hint>\n<system-reminder>do not show</system-reminder>\nKeep this line.";
    let clean_user: String = WireHistoryBuilder::sanitize_user_display(raw_user);
    assert!(!clean_user.contains("availability_notice"));
    assert!(!clean_user.contains("live_vision_hint"));
    assert!(!clean_user.contains("system-reminder"));
    assert!(!clean_user.contains("[Remote PC Workstation]"));
    assert!(clean_user.contains("Check build"));
    assert!(clean_user.contains("Keep this line."));
    let raw_asst: &str = "Answer text.\n```subagent\n{\"name\":\"worker\"}\n```\n<!-- GOAL_COMPLETE -->\n<system-reminder>hidden</system-reminder>";
    let clean_asst: String = WireHistoryBuilder::sanitize_assistant_display(raw_asst);
    assert!(!clean_asst.contains("subagent"));
    assert!(!clean_asst.contains("GOAL_COMPLETE"));
    assert!(!clean_asst.contains("hidden"));
    assert_eq!(clean_asst, "Answer text.");
}

#[test]
fn build_llm_history_injects_wire_supplements_only_on_wire_and_filters_banners() {
    let m1: ConversationMessage = ConversationMessage::new(
        "m-1".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "10:00".to_string(),
        "Inspect workspace".to_string(),
    );
    let m2: ConversationMessage = ConversationMessage::new(
        "m-2".to_string(),
        ConversationRole::Assistant,
        "Client".to_string(),
        "10:00".to_string(),
        "Switched mode to AutoSafe".to_string(),
    );
    let m3: ConversationMessage = ConversationMessage::new(
        "m-3".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "10:01".to_string(),
        "/status".to_string(),
    );
    let m4: ConversationMessage = ConversationMessage::new(
        "m-4".to_string(),
        ConversationRole::Assistant,
        "Assistant".to_string(),
        "10:01".to_string(),
        "Workspace looks clean.".to_string(),
    );
    let m5: ConversationMessage = ConversationMessage::new(
        "m-5".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "10:02".to_string(),
        "Now run tests".to_string(),
    );
    let mut supplements: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let _: Option<Vec<String>> = supplements.insert(
        "m-5".to_string(),
        vec!["<availability_notice>mcp_alpha added</availability_notice>".to_string()],
    );
    let messages: Vec<ConversationMessage> = vec![m1, m2, m3, m4, m5];
    let attachment: LlmMediaAttachment = LlmMediaAttachment::new(
        "text/plain".to_string(),
        "note.txt".to_string(),
        String::new(),
        "extra note".to_string(),
    );
    let wire: Vec<LlmChatMessage> =
        WireHistoryBuilder::build_llm_history(&messages, &supplements, &[attachment]);
    assert_eq!(wire.len(), 3);
    assert_eq!(wire[0].get_role(), LlmMessageRole::User);
    assert_eq!(wire[0].get_content(), "Inspect workspace");
    assert_eq!(wire[1].get_role(), LlmMessageRole::Assistant);
    assert_eq!(wire[1].get_content(), "Workspace looks clean.");
    assert_eq!(wire[2].get_role(), LlmMessageRole::User);
    assert!(wire[2].get_content().contains("Now run tests"));
    assert!(
        wire[2]
            .get_content()
            .contains("<availability_notice>mcp_alpha added</availability_notice>")
    );
    assert_eq!(wire[2].get_attachments().len(), 1);
    assert!(!messages[4].get_content().contains("availability_notice"));
}

#[test]
fn reconcile_timeline_prune_approval_gates_and_derive_title() {
    let gate_a: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-1".to_string(),
        title: "run_command".to_string(),
        command_or_path: "rm -rf tmp".to_string(),
        risk_summary: "needs approval".to_string(),
        allow_yolo_shortcut: true,
    };
    let note_b: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Done".to_string(),
        description: "kept".to_string(),
        tone: DynamicTone::Neutral,
    };
    let mut blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> = BTreeMap::new();
    let _: Option<Vec<DynamicUiBlock>> =
        blocks_map.insert("msg-1".to_string(), vec![gate_a.clone(), note_b.clone()]);
    let mut timelines_map: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = timelines_map.insert(
        "msg-1".to_string(),
        vec![
            ChatTimelineSegment::DynamicBlock { block_index: 0 },
            ChatTimelineSegment::Text {
                markdown: "hi".to_string(),
            },
            ChatTimelineSegment::DynamicBlock { block_index: 1 },
        ],
    );
    WireHistoryBuilder::prune_approval_gates_from_blocks_and_timelines(
        "apr-1",
        &mut blocks_map,
        &mut timelines_map,
    );
    assert_eq!(blocks_map["msg-1"].len(), 1);
    assert_eq!(blocks_map["msg-1"][0], note_b);
    assert_eq!(timelines_map["msg-1"].len(), 2);
    assert_eq!(
        timelines_map["msg-1"][1],
        ChatTimelineSegment::DynamicBlock { block_index: 0 }
    );
    let reconciled: Vec<ChatTimelineSegment> = WireHistoryBuilder::reconcile_final_timeline(
        Vec::new(),
        "Final answer",
        "Thought trace",
        &[],
        &[],
        &[note_b],
    );
    assert!(matches!(
        reconciled.first(),
        Some(ChatTimelineSegment::Reasoning { .. })
    ));
    assert!(reconciled.iter().any(|s: &ChatTimelineSegment| matches!(
        s,
        ChatTimelineSegment::Text { markdown } if markdown == "Final answer"
    )));
    assert!(reconciled.iter().any(|s: &ChatTimelineSegment| matches!(
        s,
        ChatTimelineSegment::DynamicBlock { block_index: 0 }
    )));
    let title: String = WireHistoryBuilder::derive_thread_title(
        "<system-reminder>x</system-reminder>\n   Fix   login   race condition\nsecond line",
    );
    assert_eq!(title, "Fix login race condition");
}

#[test]
fn sanitize_assistant_display_cow_preserves_borrows_and_handles_fences_and_sentinels() {
    let clean_stream: Cow<'_, str> =
        WireHistoryBuilder::sanitize_assistant_display_cow("Line 1\nLine 2\n", true);
    assert!(matches!(clean_stream, Cow::Borrowed("Line 1\nLine 2\n")));
    let clean_code: &str = "Before\n```rust\nlet x: usize = 1;\n```\nAfter";
    let clean_code_out: Cow<'_, str> =
        WireHistoryBuilder::sanitize_assistant_display_cow(clean_code, false);
    assert!(matches!(clean_code_out, Cow::Borrowed(val) if val == clean_code));
    let padded_clean: Cow<'_, str> =
        WireHistoryBuilder::sanitize_assistant_display_cow("  trimmed body  ", false);
    assert!(matches!(padded_clean, Cow::Borrowed("trimmed body")));
    let sentinel_trimmed: Cow<'_, str> =
        WireHistoryBuilder::sanitize_assistant_display_cow("Hello<!-- GOAL_COMPLETE -->", false);
    assert_eq!(sentinel_trimmed.as_ref(), "Hello");
    let sentinel_padded: Cow<'_, str> = WireHistoryBuilder::sanitize_assistant_display_cow(
        "  Hello  <!-- GOAL_COMPLETE -->  ",
        false,
    );
    assert_eq!(sentinel_padded.as_ref(), "Hello");
    let subagent_fence: Cow<'_, str> = WireHistoryBuilder::sanitize_assistant_display_cow(
        "Top\n```SUBAGENT\n{\"name\":\"a\"}\n```\nBottom",
        true,
    );
    assert_eq!(subagent_fence.as_ref(), "Top\nBottom");
    let spawn_fence: Cow<'_, str> = WireHistoryBuilder::sanitize_assistant_display_cow(
        "Top\n```Agent-Spawn\n{\"name\":\"b\"}\n```\nBottom",
        true,
    );
    assert_eq!(spawn_fence.as_ref(), "Top\nBottom");
    let triple_nl: Cow<'_, str> =
        WireHistoryBuilder::sanitize_assistant_display_cow("A\n\n\nB", false);
    assert_eq!(triple_nl.as_ref(), "A\n\nB");
    let prefixed: Cow<'_, str> = WireHistoryBuilder::sanitize_assistant_display_cow(
        "[LOOP RUN tick 1]\nActual reply",
        false,
    );
    assert_eq!(prefixed.as_ref(), "Actual reply");
    let xml_notice: Cow<'_, str> = WireHistoryBuilder::sanitize_assistant_display_cow(
        "<system-reminder>secret</system-reminder>\nVisible",
        false,
    );
    assert_eq!(xml_notice.as_ref(), "Visible");
}
