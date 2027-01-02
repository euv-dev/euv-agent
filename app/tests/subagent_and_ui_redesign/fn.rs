use super::*;

fn is_node_hidden_redesign(tree: &SceneTree, nid: NodeId) -> bool {
    let mut cur: Option<NodeId> = Some(nid);
    while let Some(id) = cur {
        let Some(node) = tree.get_node(id) else {
            return true;
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            return true;
        }
        cur = node.parent_id();
    }
    false
}

fn collect_all_visible_texts(tree: &SceneTree) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if is_node_hidden_redesign(tree, nid) {
            continue;
        }
        if let NodeKind::Text(text) = node.get_kind()
            && !text.trim().is_empty()
            && tree
                .node_screen_bounds(nid)
                .is_some_and(|b: Rect| b.get_width() > 0.0 && b.get_height() > 0.0)
        {
            out.push(text.clone());
        }
    }
    out
}

fn find_visible_a11y_button_center(tree: &SceneTree, label_needle: &str) -> Option<(f32, f32)> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if is_node_hidden_redesign(tree, nid) {
            continue;
        }
        if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            matches!(a.get_role(), A11yRole::Button | A11yRole::Tab)
                && a.get_label().contains(label_needle)
        }) && let Some(rect) = tree.node_screen_bounds(nid)
            && rect.get_width() > 0.0
            && rect.get_height() > 0.0
        {
            return Some((
                rect.get_x() + rect.get_width() * 0.5,
                rect.get_y() + rect.get_height() * 0.5,
            ));
        }
    }
    None
}

fn click_point_in_app(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(app);
}

fn assert_zero_ui_audit_errors(app: &App, context: &str) {
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    let errors: Vec<String> = report
        .get_findings()
        .iter()
        .filter(|f: &&UiAnomalyFinding| f.get_severity() == UiAnomalySeverity::Error)
        .map(|f: &UiAnomalyFinding| format!("{:?}: {}", f.get_rule(), f.get_message()))
        .collect();
    assert!(
        errors.is_empty(),
        "{context}: expected 0 UiAnomalyAuditor errors, got: {errors:?}"
    );
}

#[test]
fn subsession_main_session_parity_live_stream_finalize_regenerate_and_breadcrumb() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("subsession-parity-redesign");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        960,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let parent_tid: String = state.get_active_thread_id().get_untracked();
    state.rename_thread(&parent_tid, "Main Architecture Thread");
    let start_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "sub-agent-parity-1".to_string(),
        "planner".to_string(),
        "Architect".to_string(),
        "Analyze authentication middleware and list concrete gaps".to_string(),
        1,
    );
    state.handle_subagent_lifecycle_event(&parent_tid, false, &start_ev);
    let child_tid: String = state
        .get_threads()
        .get_untracked()
        .iter()
        .find(|t: &&AgentConversationThread| {
            t.try_get_subagent_task_id().as_deref() == Some("sub-agent-parity-1")
        })
        .expect("child sub-session must exist after SubagentStarted")
        .get_id()
        .clone();
    assert!(state.is_thread_running(&child_tid));
    let child_initial: AgentConversationThread = state
        .get_threads()
        .get_untracked()
        .into_iter()
        .find(|t: &AgentConversationThread| t.get_id().as_str() == child_tid.as_str())
        .unwrap();
    assert_eq!(child_initial.get_messages().len(), 1);
    let init_msg: &ChatMessageData = &child_initial.get_messages()[0];
    assert_eq!(init_msg.get_role(), ChatRole::User);
    assert_eq!(init_msg.get_author(), CHAT_AUTHOR_USER);
    assert!(!init_msg.get_timestamp().trim().is_empty());
    assert_eq!(
        init_msg.get_content(),
        "Analyze authentication middleware and list concrete gaps"
    );
    state.select_thread(&child_tid);
    let mut live_call: AgentCallRecord = AgentCallRecord::new(
        "sub-call-read-1".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_READ_FILE.to_string(),
        json!({ "path": "src/auth.rs", "start_line": 1, "end_line": 40 }).to_string(),
        AgentCallStatus::Running,
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::ReasoningDelta("Checking token validation path.".to_string()),
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::CallStarted(live_call.clone()),
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::Delta("Found 2 token validation gaps.".to_string()),
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::ToolStarted(TOOL_READ_FILE.to_string()),
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::CallFinished(live_call.clone()),
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::DynamicUiMounted(DynamicUiBlock::Callout {
            title: "Subagent Finding".to_string(),
            description: "JWT expiry unchecked".to_string(),
            tone: DynamicTone::Warning,
        }),
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::TurnCheckpoint(vec![LlmChatMessage::new(
            LlmMessageRole::User,
            "checkpoint".to_string(),
        )]),
    );
    let _: bool = state.forward_subagent_stream_event(
        &parent_tid,
        "planner",
        LlmStreamEvent::SubagentEvent {
            agent_id: "sub-agent-parity-1".to_string(),
            event: Box::new(LlmStreamEvent::MetricsUpdated(
                CoordinationMetrics::default(),
            )),
        },
    );
    assert!(!state.forward_subagent_stream_event(
        &parent_tid,
        "unknown-sub-id",
        LlmStreamEvent::Delta("ignored".to_string()),
    ));
    let nested_sub: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "nested-sub-2".to_string(),
        "nested_worker".to_string(),
        "Helper".to_string(),
        "Check helper".to_string(),
        2,
    );
    assert!(state.forward_subagent_stream_event(
        "",
        "sub-agent-parity-1",
        LlmStreamEvent::SubagentStarted(nested_sub.clone()),
    ));
    assert!(state.forward_subagent_stream_event(
        "",
        "sub-agent-parity-1",
        LlmStreamEvent::SubagentFinished(nested_sub),
    ));
    assert!(!state.forward_subagent_stream_event(
        &parent_tid,
        "sub-agent-parity-1",
        LlmStreamEvent::Completed(Box::new(Err("ignored".to_string()))),
    ));
    assert!(state.get_composer_streaming().get_untracked());
    assert_eq!(
        state.get_streaming_msg_content().get_untracked(),
        "Found 2 token validation gaps."
    );
    assert_eq!(
        state.get_streaming_reasoning_content().get_untracked(),
        "Checking token validation path."
    );
    assert_eq!(state.get_streaming_call_records().get_untracked().len(), 1);
    let _: FrameStats = settle_app_animations(&mut app);
    let breadcrumb_a11y: &str = t(AppLocale::En, I18N_KEY_SHELL_A11Y_BACK_TO_PARENT);
    let crumb_center_opt: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_a11y_button_center(tree, breadcrumb_a11y),
        None,
    );
    assert!(
        crumb_center_opt.is_some(),
        "viewing a sub-session must show clickable parent thread breadcrumb"
    );
    let _: &mut AgentCallRecord = live_call
        .set_status(AgentCallStatus::Succeeded)
        .set_duration_ms(42)
        .set_output_text(json!({ "content": "pub fn verify_token() {}" }).to_string());
    let mut fin_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "sub-agent-parity-1".to_string(),
        "planner".to_string(),
        "Architect".to_string(),
        "Analyze authentication middleware and list concrete gaps".to_string(),
        1,
    );
    let _: &mut SubagentLifecycleEvent = fin_ev
        .set_succeeded(true)
        .set_output_markdown("Short summary".to_string())
        .set_full_output_markdown(
            "## Full Auth Audit\n\n1. Reject expired JWT tokens.\n2. Enforce issuer check."
                .to_string(),
        )
        .set_reasoning_content("Verified auth middleware line by line.".to_string())
        .set_call_records(vec![live_call])
        .set_elapsed_ms(1400)
        .set_model_id("gpt-5-mini".to_string())
        .set_prompt_tokens(320)
        .set_completion_tokens(180);
    state.handle_subagent_lifecycle_event(&parent_tid, true, &fin_ev);
    assert!(!state.is_thread_running(&child_tid));
    let child_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(child_msgs.len(), 2);
    assert_eq!(child_msgs[0].get_role(), ChatRole::User);
    assert_eq!(child_msgs[1].get_role(), ChatRole::Assistant);
    assert!(child_msgs[1].get_content().contains("Full Auth Audit"));
    assert!(!child_msgs[1].get_content().contains("**Sub-agent"));
    assert!(state.is_message_regenerable_in_active_thread(&child_msgs[1]));
    let asst_id: String = child_msgs[1].get_id().clone();
    assert_eq!(
        state
            .get_message_reasonings()
            .get_untracked()
            .get(&asst_id)
            .map(String::as_str),
        Some("Verified auth middleware line by line.")
    );
    assert!(
        state
            .get_thread_call_records()
            .get_untracked()
            .iter()
            .any(|r: &AgentCallRecord| r.get_id() == "sub-call-read-1"
                && r.get_message_id().as_str() == asst_id.as_str())
    );
    assert!(
        state
            .get_message_timelines()
            .get_untracked()
            .get(&asst_id)
            .is_some_and(|segs: &Vec<ChatTimelineSegment>| !segs.is_empty())
    );
    let follow_history: Vec<LlmChatMessage> = build_llm_history_from_messages_with_supplements(
        &child_msgs,
        &state.thread_wire_supplements(&child_tid),
        "Now propose a patch for item 1",
    );
    assert_eq!(follow_history.len(), 3);
    assert_eq!(follow_history[0].get_role(), LlmMessageRole::User);
    assert_eq!(follow_history[1].get_role(), LlmMessageRole::Assistant);
    assert_eq!(follow_history[2].get_role(), LlmMessageRole::User);
    let _: FrameStats = settle_app_animations(&mut app);
    let (cx, cy): (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_visible_a11y_button_center(tree, breadcrumb_a11y),
            None,
        )
        .expect("parent thread breadcrumb must remain clickable after finalize");
    click_point_in_app(&mut app, cx, cy);
    assert_eq!(
        state.get_active_thread_id().get_untracked(),
        parent_tid,
        "clicking parent thread breadcrumb must navigate back to parent thread"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn internal_agent_swarm_and_wire_notices_never_leak_into_chat_bubbles() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("zero-internal-leakage");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        960,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    let tid: String = state.get_active_thread_id().get_untracked();
    let _: bool = state.get_screen_share_active().set(true);
    let _: bool = state.get_camera_active().set(true);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Summarize workspace status".to_string(),
        Vec::new(),
    );
    state.spawn_llm_turn_for_thread(&tid, "Summarize workspace status", Vec::new());
    let stored_user: String = state
        .get_chat_messages()
        .get_untracked()
        .last()
        .unwrap()
        .get_content()
        .clone();
    assert_eq!(stored_user, "Summarize workspace status");
    assert!(!stored_user.contains(LIVE_SCREEN_SHARE_USER_HINT));
    assert!(!stored_user.contains(LIVE_CAMERA_USER_HINT));
    let wire_history: Vec<LlmChatMessage> = build_llm_history_from_messages_with_supplements(
        &state.get_chat_messages().get_untracked(),
        &state.thread_wire_supplements(&tid),
        "",
    );
    let wire_user: &str = wire_history.last().unwrap().get_content().as_str();
    assert!(wire_user.contains(LIVE_SCREEN_SHARE_USER_HINT));
    assert!(wire_user.contains(LIVE_CAMERA_USER_HINT));
    let polluted_reply: String = format!(
        "{PROMPT_AVAILABILITY_NOTICE_OPEN}\nnew tool available\n{PROMPT_AVAILABILITY_NOTICE_CLOSE}\n\n\
        <system-reminder>internal instruction</system-reminder>\n\n\
        [Live Screen Share attached for visual grounding]\n\
        [SWARM AUTO-CONTINUE step 2]\n\
        [AUTONOMOUS GOAL MODE active]\n\
        [GOAL AUTO-AUDIT verifying]\n\
        [LOOP RUN iteration 3]\n\n\
        ```subagent\n{{\"action\":\"spawn\",\"name\":\"worker\"}}\n```\n\n\
        Clean visible assistant answer."
    );
    state.push_chat_turn(ChatRole::Assistant, "gpt-5", polluted_reply, Vec::new());
    let _: FrameStats = settle_app_animations(&mut app);
    let visible_texts: Vec<String> = app
        .get_scene()
        .with_read(collect_all_visible_texts, Vec::new());
    let joined_visible: String = visible_texts.join("\n");
    assert!(joined_visible.contains("Clean visible assistant answer."));
    assert!(!joined_visible.contains(PROMPT_AVAILABILITY_NOTICE_OPEN));
    assert!(!joined_visible.contains("<system-reminder>"));
    assert!(!joined_visible.contains("[Live Screen Share attached"));
    assert!(!joined_visible.contains("[SWARM AUTO-CONTINUE"));
    assert!(!joined_visible.contains("[AUTONOMOUS GOAL MODE"));
    assert!(!joined_visible.contains("[GOAL AUTO-AUDIT"));
    assert!(!joined_visible.contains("[LOOP RUN"));
    assert!(!joined_visible.contains("\"action\":\"spawn\""));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sidebar_subsession_tree_dedup_rail_toggle_expand_collapse_and_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("sidebar-tree-redesign");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        960,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: bool = state.get_left_pane_open().set(true);
    let root_tid: String = state.get_active_thread_id().get_untracked();
    state.rename_thread(&root_tid, "Workspace Audit");
    let child_a: String = state.create_child_subagent_thread(
        &root_tid,
        "planner",
        "Architect",
        "task-tree-1",
        "Plan module decomposition",
    );
    let child_b: String = state.create_child_subagent_thread(
        &root_tid,
        "reviewer",
        "Security",
        "task-tree-2",
        "Audit sandbox boundaries",
    );
    let _: String = state.create_child_subagent_thread(
        &child_a,
        "verifier",
        "Tests",
        "task-tree-3",
        "Run unit verification",
    );
    let mut fin_b: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "task-tree-2".to_string(),
        "reviewer".to_string(),
        "Security".to_string(),
        "Audit sandbox boundaries".to_string(),
        1,
    );
    let _: &mut SubagentLifecycleEvent = fin_b
        .set_succeeded(true)
        .set_full_output_markdown("No security findings.".to_string())
        .set_elapsed_ms(3200);
    state.handle_subagent_lifecycle_event(&root_tid, true, &fin_b);
    let _: FrameStats = settle_app_animations(&mut app);
    let visible_expanded: Vec<String> = app
        .get_scene()
        .with_read(collect_all_visible_texts, Vec::new());
    let joined_expanded: String = visible_expanded.join("\n");
    assert!(
        !joined_expanded.contains("↳"),
        "redesigned sidebar must never render legacy ↳ child prefix"
    );
    assert!(
        !joined_expanded.contains("@planner · @planner"),
        "redesigned sidebar must deduplicate @agent prefix: {joined_expanded}"
    );
    assert!(
        visible_expanded.iter().any(|txt: &String| txt == "+3"),
        "root thread must display clickable +3 descendant count pill"
    );
    assert!(joined_expanded.contains("@planner"));
    assert!(joined_expanded.contains("@reviewer"));
    assert_zero_ui_audit_errors(&app, "sidebar-expanded");
    state.collapse_all_thread_subtrees();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state
            .get_expanded_thread_subtrees()
            .get_untracked()
            .is_empty()
    );
    assert_zero_ui_audit_errors(&app, "sidebar-collapsed");
    state.expand_all_thread_subtrees();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state
            .get_expanded_thread_subtrees()
            .get_untracked()
            .contains(&root_tid)
    );
    assert!(
        state
            .get_expanded_thread_subtrees()
            .get_untracked()
            .contains(&child_a)
    );
    assert!(!child_b.is_empty());
    assert_zero_ui_audit_errors(&app, "sidebar-reexpanded");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn tool_call_cards_and_calls_inspector_redesign_diff_json_waterfall_and_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("tool-call-ui-redesign");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        1100,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let tid: String = state.get_active_thread_id().get_untracked();
    let mut rec_read: AgentCallRecord = AgentCallRecord::new(
        "call-rd-1".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_READ_FILE.to_string(),
        json!({ "path": "src/lib.rs", "start_line": 1, "end_line": 20 }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = rec_read
        .set_duration_ms(18)
        .set_output_text(json!({ "content": "pub fn alpha() -> usize { 1 }" }).to_string());
    let mut rec_edit: AgentCallRecord = AgentCallRecord::new(
        "call-ed-2".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_EDIT_FILE.to_string(),
        json!({
            "path": "src/lib.rs",
            "old_string": "pub fn alpha() -> usize { 1 }",
            "new_string": "pub fn alpha() -> usize { 42 }"
        })
        .to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = rec_edit
        .set_duration_ms(24)
        .set_output_text(json!({ "updated": true, "path": "src/lib.rs" }).to_string());
    let mut rec_shell: AgentCallRecord = AgentCallRecord::new(
        "call-sh-3".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        json!({ "command": "cargo test --lib" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = rec_shell.set_duration_ms(145).set_output_text(
        json!({
            "exit_code": 0,
            "duration_ms": 145,
            "cwd": "app",
            "stdout": "test result: ok. 12 passed",
            "stderr": ""
        })
        .to_string(),
    );
    let mut rec_mcp: AgentCallRecord = AgentCallRecord::new(
        "call-mcp-4".to_string(),
        AgentCallCategory::McpCall,
        "github-mcp".to_string(),
        "list_issues".to_string(),
        json!({ "query": "label:bug", "limit": 5 }).to_string(),
        AgentCallStatus::Failed,
    );
    let _: &mut AgentCallRecord = rec_mcp
        .set_duration_ms(95)
        .set_output_text(json!({ "error": "rate limit exceeded" }).to_string());
    let records: Vec<AgentCallRecord> = vec![rec_read, rec_edit, rec_shell, rec_mcp];
    let (v_read, d_read): (String, String) =
        split_call_verb_and_detail_localized(&records[0], AppLocale::En);
    assert_eq!(v_read, "Read");
    assert!(d_read.contains("src/lib.rs:1-20"));
    let (v_edit, d_edit): (String, String) =
        split_call_verb_and_detail_localized(&records[1], AppLocale::En);
    assert_eq!(v_edit, "Edit");
    assert!(d_edit.contains("src/lib.rs") && d_edit.contains("+1 -1"));
    let (v_shell, d_shell): (String, String) =
        split_call_verb_and_detail_localized(&records[2], AppLocale::En);
    assert_eq!(v_shell, "Shell");
    assert!(d_shell.contains("$ cargo test --lib"));
    let burst_refs: Vec<&AgentCallRecord> = records.iter().collect();
    let burst_summary: String = build_call_burst_human_summary(&burst_refs, AppLocale::En);
    assert!(burst_summary.contains("Read 1 file"));
    assert!(burst_summary.contains("edited 1 file"));
    assert!(burst_summary.contains("ran 1 command"));
    let msg_id: String = state.append_message_to_thread_returning_id(
        &tid,
        ChatRole::Assistant,
        "gpt-5",
        ("All checks completed.".to_string(), String::new()),
        Vec::new(),
        None,
    );
    state.bind_turn_call_records_to_thread_message(&tid, &msg_id, &records);
    let timeline: Vec<ChatTimelineSegment> = vec![
        ChatTimelineSegment::Call {
            call_id: "call-rd-1".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "call-ed-2".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "call-sh-3".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "call-mcp-4".to_string(),
        },
        ChatTimelineSegment::Text {
            markdown: "All checks completed.".to_string(),
        },
    ];
    state.set_message_timeline_for_thread(&tid, &msg_id, timeline);
    let _: FrameStats = settle_app_animations(&mut app);
    let collapsed_texts: String = app
        .get_scene()
        .with_read(collect_all_visible_texts, Vec::new())
        .join("\n");
    assert!(collapsed_texts.contains("Read 1 file"));
    assert!(!collapsed_texts.contains("✓ {"));
    assert_zero_ui_audit_errors(&app, "tool-burst-collapsed");
    let avail_call_ids: BTreeSet<String> = state
        .get_thread_call_records()
        .get_untracked()
        .iter()
        .map(|r: &AgentCallRecord| r.get_id().clone())
        .collect();
    let units: Vec<ChatTimelineRenderUnit> = group_timeline_call_bursts(
        &msg_id,
        &state
            .get_message_timelines()
            .get_untracked()
            .get(&msg_id)
            .cloned()
            .unwrap_or_default(),
        |cid: &str| avail_call_ids.contains(cid),
        true,
        true,
    );
    let burst_gid: String = units
        .iter()
        .find_map(|u: &ChatTimelineRenderUnit| match u {
            ChatTimelineRenderUnit::CallBurst { group_id, .. } => Some(group_id.clone()),
            _ => None,
        })
        .expect("4 consecutive calls must collapse into a CallBurst");
    state.toggle_call_group_expanded(&burst_gid);
    let _: FrameStats = settle_app_animations(&mut app);
    let expanded_burst_texts: String = app
        .get_scene()
        .with_read(collect_all_visible_texts, Vec::new())
        .join("\n");
    assert!(expanded_burst_texts.contains("src/lib.rs:1-20"));
    assert!(expanded_burst_texts.contains("$ cargo test --lib"));
    assert!(expanded_burst_texts.contains("rate limit exceeded"));
    assert!(!expanded_burst_texts.contains("✓ {"));
    assert_zero_ui_audit_errors(&app, "tool-burst-expanded");
    state.set_call_records_expanded_batch(
        &[
            "call-ed-2".to_string(),
            "call-sh-3".to_string(),
            "call-mcp-4".to_string(),
        ],
        true,
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let expanded_cards_texts: String = app
        .get_scene()
        .with_read(collect_all_visible_texts, Vec::new())
        .join("\n");
    assert!(expanded_cards_texts.contains("exit 0"));
    assert!(expanded_cards_texts.contains(CHAT_CALL_OUTPUT_LABEL));
    assert!(expanded_cards_texts.contains("test result: ok. 12 passed"));
    assert!(expanded_cards_texts.contains("+1"));
    assert!(expanded_cards_texts.contains("-1"));
    assert!(expanded_cards_texts.contains("Unified"));
    assert!(expanded_cards_texts.contains("alpha"));
    assert!(expanded_cards_texts.contains("42"));
    assert!(expanded_cards_texts.contains("query"));
    assert_zero_ui_audit_errors(&app, "tool-cards-expanded");
    state.set_call_records_expanded_batch(
        &[
            "call-ed-2".to_string(),
            "call-sh-3".to_string(),
            "call-mcp-4".to_string(),
        ],
        false,
    );
    let _: bool = state
        .get_chat_inspector_tab()
        .set_if_changed(Some(ChatInspectorTab::Calls));
    let _: FrameStats = settle_app_animations(&mut app);
    let inspector_texts: String = app
        .get_scene()
        .with_read(collect_all_visible_texts, Vec::new())
        .join("\n");
    assert!(inspector_texts.contains(t(AppLocale::En, I18N_KEY_INSPECTOR_FILTER_ERRORS)));
    assert!(inspector_texts.contains(t(AppLocale::En, I18N_KEY_INSPECTOR_VIEW_WATERFALL)));
    assert_zero_ui_audit_errors(&app, "calls-inspector-list");
    let (wx, wy): (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                find_visible_a11y_button_center(
                    tree,
                    t(AppLocale::En, I18N_KEY_INSPECTOR_VIEW_WATERFALL),
                )
            },
            None,
        )
        .expect("Waterfall segmented tab must be clickable in Calls Inspector");
    click_point_in_app(&mut app, wx, wy);
    let waterfall_texts: String = app
        .get_scene()
        .with_read(collect_all_visible_texts, Vec::new())
        .join("\n");
    assert!(waterfall_texts.contains(t(AppLocale::En, I18N_KEY_INSPECTOR_WATERFALL_TITLE)));
    assert_zero_ui_audit_errors(&app, "calls-inspector-waterfall");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn call_card_summary_helpers_raw_toggle_full_height_and_inspector_filters_cover_all_variants() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("call-cards-full-cov");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        1100,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let tid: String = state.get_active_thread_id().get_untracked();
    let search_both: AgentCallRecord = AgentCallRecord::new(
        "c-sb".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_SEARCH_FILES.to_string(),
        json!({ "query": "TODO", "path": "src" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let search_q_only: AgentCallRecord = AgentCallRecord::new(
        "c-sq".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_SEARCH_FILES.to_string(),
        json!({ "query": "FIXME" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let search_p_only: AgentCallRecord = AgentCallRecord::new(
        "c-sp".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_SEARCH_FILES.to_string(),
        json!({ "path": "tests" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let search_none: AgentCallRecord = AgentCallRecord::new(
        "c-sn".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_SEARCH_FILES.to_string(),
        "{}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let list_dir: AgentCallRecord = AgentCallRecord::new(
        "c-ls".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_LIST_DIRECTORY.to_string(),
        json!({ "path": "src/pages" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let shell_dollar: AgentCallRecord = AgentCallRecord::new(
        "c-sd".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        json!({ "command": "$ echo hi" }).to_string(),
        AgentCallStatus::Failed,
    );
    let mut shell_stderr: AgentCallRecord = shell_dollar.clone();
    let _: &mut AgentCallRecord = shell_stderr.set_id("c-se".to_string()).set_output_text(
        json!({ "exit_code": 1, "stdout": "", "stderr": "fatal compiler error" }).to_string(),
    );
    let mut shell_plain: AgentCallRecord = AgentCallRecord::new(
        "c-splain".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        json!({ "command": "ls" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = shell_plain.set_output_text("plain stdout text".to_string());
    let sub_both: AgentCallRecord = AgentCallRecord::new(
        "c-sub1".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        HARNESS_TOOL_SPAWN_SUBAGENT.to_string(),
        json!({ "agent_name": "@auditor", "task": "Check all files" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let sub_agent_only: AgentCallRecord = AgentCallRecord::new(
        "c-sub2".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        HARNESS_TOOL_FORK_SUBAGENT.to_string(),
        json!({ "name": "worker" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let sub_task_only: AgentCallRecord = AgentCallRecord::new(
        "c-sub3".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        HARNESS_TOOL_SPAWN_SUBAGENT.to_string(),
        json!({ "brief": "Audit deps" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let sub_empty: AgentCallRecord = AgentCallRecord::new(
        "c-sub4".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        HARNESS_TOOL_SPAWN_SUBAGENT.to_string(),
        "{}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let skill_call: AgentCallRecord = AgentCallRecord::new(
        "c-sk".to_string(),
        AgentCallCategory::SkillLoad,
        "skills".to_string(),
        TOOL_LOAD_SKILL.to_string(),
        json!({ "skill": "rust-standards" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let skill_tool_call: AgentCallRecord = AgentCallRecord::new(
        "c-sk2".to_string(),
        AgentCallCategory::ToolCall,
        "skills".to_string(),
        TOOL_LOAD_SKILL.to_string(),
        json!({ "name": "git-standards" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let mut write_rec: AgentCallRecord = AgentCallRecord::new(
        "c-wr".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_WRITE_FILE.to_string(),
        json!({ "path": "src/new.rs", "content": "pub const X: usize = 1;\n" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = write_rec.set_output_text("written ok".to_string());
    let mut read_plain: AgentCallRecord = AgentCallRecord::new(
        "c-rp".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_READ_FILE.to_string(),
        json!({ "path": "src/main.rs" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord =
        read_plain.set_output_text(json!({ "content": "fn main() {}" }).to_string());
    let mut custom_text: AgentCallRecord = AgentCallRecord::new(
        "c-ct".to_string(),
        AgentCallCategory::ToolCall,
        "custom".to_string(),
        "custom_probe".to_string(),
        "plain non-json args".to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = custom_text.set_output_text("plain non-json out".to_string());
    let custom_url: AgentCallRecord = AgentCallRecord::new(
        "c-cu".to_string(),
        AgentCallCategory::ToolCall,
        "web".to_string(),
        "fetch_page".to_string(),
        json!({ "url": "https://example.com" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let mut edit_no_path: AgentCallRecord = AgentCallRecord::new(
        "c-ed-np".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        TOOL_EDIT_FILE.to_string(),
        json!({ "old_string": "a", "new_string": "b" }).to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = edit_no_path.set_output_text("{}".to_string());
    for rec in [
        &search_both,
        &search_q_only,
        &search_p_only,
        &search_none,
        &list_dir,
        &shell_dollar,
        &sub_both,
        &sub_agent_only,
        &sub_task_only,
        &sub_empty,
        &skill_call,
        &custom_url,
    ] {
        let (v, _): (String, String) = split_call_verb_and_detail_localized(rec, AppLocale::En);
        assert!(!v.is_empty());
    }
    let all_refs: Vec<&AgentCallRecord> = vec![
        &read_plain,
        &write_rec,
        &shell_stderr,
        &search_both,
        &sub_both,
        &skill_call,
        &skill_tool_call,
        &custom_text,
    ];
    let en_summary: String = build_call_burst_human_summary(&all_refs, AppLocale::En);
    assert!(!en_summary.is_empty());
    let zh_summary: String = build_call_burst_human_summary(&all_refs, AppLocale::ZhCn);
    assert!(!zh_summary.is_empty());
    let edit_first: String = build_call_burst_human_summary(&[&write_rec], AppLocale::En);
    assert!(!edit_first.is_empty());
    let shell_first: String = build_call_burst_human_summary(&[&shell_stderr], AppLocale::En);
    assert!(!shell_first.is_empty());
    let search_first: String = build_call_burst_human_summary(&[&search_both], AppLocale::En);
    assert!(!search_first.is_empty());
    let empty_summary: String = build_call_burst_human_summary(&[], AppLocale::En);
    assert!(empty_summary.contains('0'));
    let records: Vec<AgentCallRecord> = vec![
        write_rec,
        read_plain,
        shell_stderr,
        shell_plain,
        custom_text,
        edit_no_path,
        skill_call,
    ];
    let msg_id: String = state.append_message_to_thread_returning_id(
        &tid,
        ChatRole::Assistant,
        "gpt-5",
        ("All tool variants rendered.".to_string(), String::new()),
        Vec::new(),
        None,
    );
    state.bind_turn_call_records_to_thread_message(&tid, &msg_id, &records);
    let _: bool = state
        .get_chat_inspector_tab()
        .set_if_changed(Some(ChatInspectorTab::Calls));
    let all_ids: Vec<String> = records
        .iter()
        .map(|r: &AgentCallRecord| r.get_id().clone())
        .collect();
    state.set_call_records_expanded_batch(&all_ids, true);
    let _: FrameStats = settle_app_animations(&mut app);
    for btn_key in [
        I18N_KEY_CHAT_CALL_VIEW_RAW,
        I18N_KEY_CHAT_CALL_HEIGHT_FULL,
        I18N_KEY_CHAT_CALL_COPY_ALL,
        I18N_KEY_CHAT_CALL_EXPAND_ALL,
        I18N_KEY_INSPECTOR_FILTER_TOOLS,
        I18N_KEY_INSPECTOR_FILTER_MCP,
        I18N_KEY_INSPECTOR_FILTER_SKILLS,
        I18N_KEY_INSPECTOR_FILTER_ERRORS,
    ] {
        let lbl: &str = t(AppLocale::En, btn_key);
        if let Some((bx, by)) = app.get_scene().with_read(
            |tree: &SceneTree| find_visible_a11y_button_center(tree, lbl),
            None,
        ) {
            click_point_in_app(&mut app, bx, by);
        }
    }
    state.select_chat_trace_filter(ChatTraceFilter::Mcp);
    let _: FrameStats = settle_app_animations(&mut app);
    state.select_chat_trace_filter(ChatTraceFilter::Skills);
    let _: FrameStats = settle_app_animations(&mut app);
    state.select_chat_trace_filter(ChatTraceFilter::Tools);
    let _: FrameStats = settle_app_animations(&mut app);
    state.select_chat_trace_filter(ChatTraceFilter::All);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
