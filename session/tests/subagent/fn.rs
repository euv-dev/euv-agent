use super::*;

#[test]
fn subagent_child_creation_inheritance_live_streaming_and_finalization_parity() {
    let mut parent: ConversationThread = ConversationThread::new(
        "t-root".to_string(),
        "Root".to_string(),
        "10:00".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut ConversationThread = parent
        .set_workspace_path(Some("/repo/root".to_string()))
        .set_permission_mode(Some(PermissionMode::AutoSafe))
        .set_model_profile_id(Some("parent-model".to_string()))
        .set_model_source(ThreadModelSource::Local)
        .set_output_level(Some(ChatOutputLevel::FullProcess))
        .set_execution_target(ThreadExecutionTarget::Local);
    let mut threads: Vec<ConversationThread> = vec![parent];
    let mut coord: SubagentTreeCoordinator = SubagentTreeCoordinator::new();
    let start_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "sub-task-1".to_string(),
        "researcher".to_string(),
        "Code Auditor".to_string(),
        "<system-reminder>internal</system-reminder>\nAudit module X".to_string(),
        1,
    );
    let child_id: String = coord
        .apply_subagent_lifecycle_event(
            &mut threads,
            "t-root",
            false,
            &start_ev,
            None,
            (
                "/fallback",
                PermissionMode::AskAlways,
                ChatOutputLevel::AiOnly,
                "10:01",
            ),
        )
        .expect("child created");
    assert_eq!(threads.len(), 2);
    let child_ref: &ConversationThread =
        SubagentTreeCoordinator::find_child_thread_by_task_id(&threads, "sub-task-1")
            .expect("find child by task id");
    assert_eq!(child_ref.get_id(), &child_id);
    assert_eq!(
        child_ref.try_get_parent_thread_id().as_deref(),
        Some("t-root")
    );
    assert_eq!(
        child_ref.try_get_subagent_name().as_deref(),
        Some("researcher")
    );
    assert_eq!(
        child_ref.try_get_workspace_path().as_deref(),
        Some("/repo/root")
    );
    assert_eq!(
        child_ref.try_get_permission_mode(),
        Some(PermissionMode::AutoSafe)
    );
    assert_eq!(
        child_ref.try_get_model_profile_id().as_deref(),
        Some("parent-model")
    );
    assert_eq!(
        child_ref.try_get_output_level(),
        Some(ChatOutputLevel::FullProcess)
    );
    assert_eq!(child_ref.get_messages().len(), 1);
    assert_eq!(
        child_ref.get_messages()[0].get_role(),
        ConversationRole::User
    );
    assert_eq!(child_ref.get_messages()[0].get_content(), "Audit module X");
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-task-1",
        &LlmStreamEvent::ReasoningDelta("Analyzing AST".to_string()),
    );
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-task-1",
        &LlmStreamEvent::Delta("Found 0 issues.".to_string()),
    );
    let call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "read_file".to_string(),
        "{\"path\":\"src/lib.rs\"}".to_string(),
        AgentCallStatus::Succeeded,
    );
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-task-1",
        &LlmStreamEvent::CallFinished(call_rec.clone()),
    );
    let mut finish_ev: SubagentLifecycleEvent = start_ev;
    let _: &mut SubagentLifecycleEvent = finish_ev
        .set_succeeded(true)
        .set_full_output_markdown("Full audit report: **clean**.".to_string())
        .set_reasoning_content("Analyzing AST thoroughly.".to_string())
        .set_call_records(vec![call_rec])
        .set_elapsed_ms(2_400)
        .set_model_id("gpt-5-mini".to_string())
        .set_prompt_tokens(120)
        .set_completion_tokens(45);
    let usage: SessionUsageEvent = coord
        .finalize_child_thread(
            &mut threads,
            &child_id,
            &finish_ev,
            "msg-sub-final".to_string(),
            "10:02",
        )
        .expect("usage event");
    assert_eq!(usage.get_source(), UsageEventSource::SubAgent);
    assert_eq!(usage.get_prompt_tokens(), 120);
    assert_eq!(usage.get_completion_tokens(), 45);
    let child_final: &ConversationThread =
        SubagentTreeCoordinator::find_child_thread_by_task_id(&threads, "sub-task-1")
            .expect("child present");
    assert_eq!(
        child_final.get_last_run_status(),
        ThreadRunStatus::Completed
    );
    assert_eq!(child_final.get_last_run_duration_secs(), 2);
    assert_eq!(child_final.get_messages().len(), 2);
    assert_eq!(
        child_final.get_messages()[1].get_content(),
        "Full audit report: **clean**."
    );
    assert_eq!(
        child_final
            .get_message_reasonings()
            .get("msg-sub-final")
            .map(String::as_str),
        Some("Analyzing AST thoroughly.")
    );
    assert_eq!(child_final.get_call_records().len(), 1);
    assert!(
        child_final
            .get_message_timelines()
            .contains_key("msg-sub-final")
    );
}

#[test]
fn collect_subtree_ids_is_cycle_safe_and_depth_capped() {
    let mut threads: Vec<ConversationThread> = Vec::new();
    for idx in 0..20_usize {
        let id: String = format!("n-{idx}");
        let mut t: ConversationThread = ConversationThread::new(
            id,
            format!("Node {idx}"),
            "10:00".to_string(),
            Vec::new(),
            Vec::new(),
        );
        if idx > 0 {
            let _: &mut ConversationThread = t.set_parent_thread_id(Some(format!("n-{}", idx - 1)));
        }
        threads.push(t);
    }
    let _: &mut ConversationThread = threads[0].set_parent_thread_id(Some("n-1".to_string()));
    let subtree: Vec<String> = SubagentTreeCoordinator::collect_subtree_ids(&threads, "n-0");
    assert_eq!(subtree.first().map(String::as_str), Some("n-0"));
    assert!(subtree.len() <= 17);
    assert!(!subtree.contains(&"n-19".to_string()));
}

#[test]
fn subagent_lifecycle_nested_grandchild_scheduler_model_stream_variants_and_failed_finalization() {
    let opts: SessionBootOptions = SessionBootOptions::new(
        PersistentStoragePaths::isolated_memory(),
        PathBuf::from("/tmp/subagent-cov-ws"),
    );
    let ctrl: AgentSessionController = AgentSessionController::boot(opts).expect("boot");
    let mut root: ConversationThread = ConversationThread::new(
        "t-main".to_string(),
        "Main".to_string(),
        "11:00".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut ConversationThread = root.set_workspace_path(None);
    let mut threads: Vec<ConversationThread> = vec![root];
    let mut coord: SubagentTreeCoordinator = SubagentTreeCoordinator::new();
    let empty_id_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "   ".to_string(),
        "ignored".to_string(),
        "Role".to_string(),
        "brief".to_string(),
        1,
    );
    assert!(
        coord
            .apply_subagent_lifecycle_event(
                &mut threads,
                "t-main",
                false,
                &empty_id_ev,
                Some(ctrl.subagent_scheduler()),
                (
                    "/fallback/ws",
                    PermissionMode::AutoSafe,
                    ChatOutputLevel::FullProcess,
                    "11:01",
                ),
            )
            .is_none()
    );
    let empty_name_tid: String = SubagentTreeCoordinator::create_child_thread(
        &mut threads,
        ("", ""),
        ("", "", ""),
        Some("override-model"),
        (
            Some("/fallback/ws"),
            PermissionMode::AutoSafe,
            ChatOutputLevel::AiOnly,
        ),
        ("t-empty-name".to_string(), "m-en-1".to_string(), "11:01"),
    );
    assert_eq!(empty_name_tid, "t-empty-name");
    let no_role_tid: String = SubagentTreeCoordinator::create_child_thread(
        &mut threads,
        ("t-main", "task-norole"),
        ("@solo", "", "Solo task"),
        None,
        (
            Some("/fallback/ws"),
            PermissionMode::AutoSafe,
            ChatOutputLevel::AiOnly,
        ),
        ("t-norole".to_string(), "m-nr-1".to_string(), "11:01"),
    );
    assert_eq!(no_role_tid, "t-norole");
    let parent_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "sub-parent-1".to_string(),
        "planner".to_string(),
        "Lead".to_string(),
        "Coordinate sub-work".to_string(),
        1,
    );
    let parent_tid: String = coord
        .apply_subagent_lifecycle_event(
            &mut threads,
            "t-main",
            false,
            &parent_ev,
            Some(ctrl.subagent_scheduler()),
            (
                "/fallback/ws",
                PermissionMode::AutoSafe,
                ChatOutputLevel::FullProcess,
                "11:02",
            ),
        )
        .expect("parent subagent thread");
    let mut grand_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "sub-grand-2".to_string(),
        "worker".to_string(),
        "Worker".to_string(),
        "Run leaf check".to_string(),
        2,
    );
    let _: &mut SubagentLifecycleEvent =
        grand_ev.set_parent_agent_id(Some("sub-parent-1".to_string()));
    let grand_tid: String = coord
        .apply_subagent_lifecycle_event(
            &mut threads,
            "t-main",
            false,
            &grand_ev,
            Some(ctrl.subagent_scheduler()),
            (
                "/fallback/ws",
                PermissionMode::AutoSafe,
                ChatOutputLevel::FullProcess,
                "11:03",
            ),
        )
        .expect("grandchild thread");
    let grand_ref: &ConversationThread =
        SubagentTreeCoordinator::find_child_thread_by_task_id(&threads, "sub-grand-2")
            .expect("grandchild present");
    assert_eq!(
        grand_ref.try_get_parent_thread_id().as_deref(),
        Some(parent_tid.as_str())
    );
    coord.apply_subagent_stream_event(
        &mut threads,
        "unknown-task-id",
        &LlmStreamEvent::Delta("ignored".to_string()),
    );
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-grand-2",
        &LlmStreamEvent::Delta("Live streamed body".to_string()),
    );
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-grand-2",
        &LlmStreamEvent::ReasoningDelta("Live streamed reasoning".to_string()),
    );
    let notice_blk: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Check".to_string(),
        description: "Running leaf verification".to_string(),
        tone: DynamicTone::Neutral,
    };
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-grand-2",
        &LlmStreamEvent::DynamicUiMounted(notice_blk.clone()),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let _: &mut TaskCharter = charter.set_goal("Verify leaf".to_string());
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-grand-2",
        &LlmStreamEvent::CharterUpdated(charter),
    );
    let mut metrics: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = metrics.set_tool_calls_attempted(2);
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-grand-2",
        &LlmStreamEvent::MetricsUpdated(metrics),
    );
    coord.apply_subagent_stream_event(
        &mut threads,
        "sub-grand-2",
        &LlmStreamEvent::ToolStarted("read_file".to_string()),
    );
    let mut finish_grand: SubagentLifecycleEvent = grand_ev;
    let _: &mut SubagentLifecycleEvent = finish_grand
        .set_succeeded(false)
        .set_full_output_markdown(String::new())
        .set_reasoning_content(String::new())
        .set_dynamic_blocks(vec![notice_blk])
        .set_elapsed_ms(1_500);
    let finished_id: Option<String> = coord.apply_subagent_lifecycle_event(
        &mut threads,
        "t-main",
        true,
        &finish_grand,
        Some(ctrl.subagent_scheduler()),
        (
            "/fallback/ws",
            PermissionMode::AutoSafe,
            ChatOutputLevel::FullProcess,
            "11:04",
        ),
    );
    assert_eq!(finished_id.as_deref(), Some(grand_tid.as_str()));
    let grand_done: &ConversationThread =
        SubagentTreeCoordinator::find_child_thread_by_task_id(&threads, "sub-grand-2")
            .expect("grand done");
    assert_eq!(grand_done.get_last_run_status(), ThreadRunStatus::Failed);
    assert_eq!(grand_done.get_dynamic_blocks().len(), 1);
    assert!(
        grand_done
            .get_messages()
            .iter()
            .any(|m: &ConversationMessage| m.get_content().contains("Live streamed body"))
    );
    assert!(
        coord
            .finalize_child_thread(
                &mut threads,
                "no-such-child",
                &finish_grand,
                "m-x".to_string(),
                "11:05"
            )
            .is_none()
    );
}
