use super::*;

fn is_node_hidden(tree: &SceneTree, nid: NodeId) -> bool {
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

fn find_visible_text_y(tree: &SceneTree, needle: &str) -> Option<f32> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if is_node_hidden(tree, nid) {
            continue;
        }
        let matched: bool = match node.get_kind() {
            NodeKind::Text(t) => t.contains(needle),
            _ => false,
        };
        if matched && let Some(b) = tree.node_screen_bounds(nid) {
            return Some(b.get_y());
        }
    }
    None
}

fn collect_a11y_button_ys(tree: &SceneTree, label_needle: &str) -> Vec<f32> {
    let mut ys: Vec<f32> = Vec::new();
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if is_node_hidden(tree, nid) {
            continue;
        }
        if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            a.get_role() == A11yRole::Button && a.get_label().contains(label_needle)
        }) && let Some(b) = tree.node_screen_bounds(nid)
        {
            ys.push(b.get_y());
        }
    }
    ys.sort_by(|a: &f32, b: &f32| a.total_cmp(b));
    ys
}

fn read_mock_http_body(stream: &mut TcpStream) -> String {
    let mut raw: Vec<u8> = Vec::new();
    let mut chunk: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;
    loop {
        let n: usize = match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        raw.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            let end_idx: usize = pos + 4;
            header_end = Some(end_idx);
            let header_str: String = String::from_utf8_lossy(&raw[..end_idx]).to_string();
            for line in header_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end_idx) = header_end
            && raw.len() >= end_idx.saturating_add(content_len)
        {
            break;
        }
    }
    if let Some(end_idx) = header_end {
        String::from_utf8_lossy(&raw[end_idx..]).to_string()
    } else {
        String::from_utf8_lossy(&raw).to_string()
    }
}

fn spawn_timeline_mock_llm_server(responses: Vec<&'static str>) -> (String, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let handle: JoinHandle<()> = spawn(move || {
        for body in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: String = read_mock_http_body(&mut stream);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (addr, handle)
}

fn attach_mock_model(state: &AgentClientState, mock_url: &str) {
    let mut store: ModelConfigStore = ModelConfigStore::default();
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-timeline".to_string(),
        "Mock Timeline".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-mock".to_string(),
        "timeline-model".to_string(),
    );
    store.upsert_profile(profile, true).unwrap();
    let _: bool = state.get_model_store().set(store);
}

fn wait_until_idle(state: &AgentClientState) {
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while state.get_composer_streaming().get_untracked() && Instant::now() < deadline {
        let _: bool = state.poll_pending_llm_turn();
        sleep(Duration::from_millis(10));
    }
    let _: bool = state.poll_pending_llm_turn();
    assert!(!state.get_composer_streaming().get_untracked());
}

fn assert_interleaved_scene_y_order(app: &mut App, phase: &str) {
    let _: FrameStats = settle_app_animations(app);
    let (r_ys, c1_ys, c2_ys): (Vec<f32>, Vec<f32>, Vec<f32>) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Vec<f32>, Vec<f32>, Vec<f32>) {
            (
                collect_a11y_button_ys(tree, CHAT_REASONING_TITLE),
                collect_a11y_button_ys(tree, "read_file"),
                collect_a11y_button_ys(tree, "run_command"),
            )
        },
        (Vec::new(), Vec::new(), Vec::new()),
    );
    let (y_t1, y_t2, y_t3): (Option<f32>, Option<f32>, Option<f32>) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<f32>, Option<f32>, Option<f32>) {
            (
                find_visible_text_y(tree, "TIMELINE_TEXT_STEP_1"),
                find_visible_text_y(tree, "TIMELINE_TEXT_STEP_2"),
                find_visible_text_y(tree, "TIMELINE_TEXT_STEP_3"),
            )
        },
        (None, None, None),
    );
    assert_eq!(
        r_ys.len(),
        2,
        "{phase}: expected 2 reasoning cards, got {r_ys:?}"
    );
    assert_eq!(
        c1_ys.len(),
        1,
        "{phase}: expected 1 read_file card, got {c1_ys:?}"
    );
    assert_eq!(
        c2_ys.len(),
        1,
        "{phase}: expected 1 run_command card, got {c2_ys:?}"
    );
    let y_r1: f32 = r_ys[0];
    let y_r2: f32 = r_ys[1];
    let y_c1: f32 = c1_ys[0];
    let y_c2: f32 = c2_ys[0];
    let y_t1_v: f32 = y_t1.expect("TIMELINE_TEXT_STEP_1 must be visible");
    let y_t2_v: f32 = y_t2.expect("TIMELINE_TEXT_STEP_2 must be visible");
    let y_t3_v: f32 = y_t3.expect("TIMELINE_TEXT_STEP_3 must be visible");
    assert!(
        y_r1 < y_t1_v
            && y_t1_v < y_c1
            && y_c1 < y_r2
            && y_r2 < y_t2_v
            && y_t2_v < y_c2
            && y_c2 < y_t3_v,
        "{phase}: strict monotonic Y violated: r1={y_r1}, t1={y_t1_v}, c1={y_c1}, r2={y_r2}, t2={y_t2_v}, c2={y_c2}, t3={y_t3_v}"
    );
}

#[test]
fn interleaved_multistep_timeline_preserves_monotonic_y_live_persisted_and_reloaded() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("timeline-order");
    let home: PathBuf = make_app_temp_dir("timeline-home");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        1800,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let _: FrameStats = settle_app_animations(&mut app);
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let cur_gen: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((cur_gen, rx));
    let _: bool = state
        .get_streaming_msg_author()
        .set("step-model".to_string());
    let _: bool = state.get_composer_streaming().set(true);
    let mut call_1: AgentCallRecord = AgentCallRecord::new(
        "call-tl-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "read_file".to_string(),
        "{\"path\":\"src/lib.rs\"}".to_string(),
        AgentCallStatus::Running,
    );
    let mut call_1_done: AgentCallRecord = call_1.clone();
    let _: &mut AgentCallRecord = call_1_done
        .set_status(AgentCallStatus::Succeeded)
        .set_duration_ms(11)
        .set_output_text("{\"content\":\"pub fn greet()\"}".to_string());
    let mut call_2: AgentCallRecord = AgentCallRecord::new(
        "call-tl-2".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        "{\"command\":\"echo ok\"}".to_string(),
        AgentCallStatus::Running,
    );
    let mut call_2_done: AgentCallRecord = call_2.clone();
    let _: &mut AgentCallRecord = call_2_done
        .set_status(AgentCallStatus::Succeeded)
        .set_duration_ms(19)
        .set_output_text(
            "{\"verdict\":\"allow\",\"command\":\"echo ok\",\"cwd\":\"/tmp\",\"exit_code\":0,\"duration_ms\":19,\"stdout\":\"ok\\n\",\"stderr\":\"\"}"
                .to_string(),
        );
    let _: &mut AgentCallRecord = call_1.set_timestamp("10:00:01".to_string());
    let _: &mut AgentCallRecord = call_2.set_timestamp("10:00:02".to_string());
    let events: Vec<LlmStreamEvent> = vec![
        LlmStreamEvent::ReasoningDelta("First thought".to_string()),
        LlmStreamEvent::Delta("TIMELINE_TEXT_STEP_1".to_string()),
        LlmStreamEvent::CallStarted(call_1),
        LlmStreamEvent::CallFinished(call_1_done.clone()),
        LlmStreamEvent::ReasoningDelta("\n\n".to_string()),
        LlmStreamEvent::ReasoningDelta("Second thought".to_string()),
        LlmStreamEvent::Delta("\n\n".to_string()),
        LlmStreamEvent::Delta("TIMELINE_TEXT_STEP_2".to_string()),
        LlmStreamEvent::CallStarted(call_2),
        LlmStreamEvent::CallFinished(call_2_done.clone()),
        LlmStreamEvent::Delta("\n\n".to_string()),
        LlmStreamEvent::Delta("TIMELINE_TEXT_STEP_3".to_string()),
    ];
    for ev in events.into_iter() {
        let _: Result<(), SendError<LlmStreamEvent>> = tx.send(ev);
    }
    let _: bool = state.poll_pending_llm_turn();
    let live_tl: Vec<ChatTimelineSegment> = state.get_streaming_timeline().get_untracked();
    assert_eq!(live_tl.len(), 7);
    assert!(
        matches!(&live_tl[0], ChatTimelineSegment::Reasoning { text } if text == "First thought")
    );
    assert!(
        matches!(&live_tl[1], ChatTimelineSegment::Text { markdown } if markdown == "TIMELINE_TEXT_STEP_1")
    );
    assert!(matches!(&live_tl[2], ChatTimelineSegment::Call { call_id } if call_id == "call-tl-1"));
    assert!(
        matches!(&live_tl[3], ChatTimelineSegment::Reasoning { text } if text == "Second thought")
    );
    assert!(
        matches!(&live_tl[4], ChatTimelineSegment::Text { markdown } if markdown == "TIMELINE_TEXT_STEP_2")
    );
    assert!(matches!(&live_tl[5], ChatTimelineSegment::Call { call_id } if call_id == "call-tl-2"));
    assert!(
        matches!(&live_tl[6], ChatTimelineSegment::Text { markdown } if markdown == "TIMELINE_TEXT_STEP_3")
    );
    assert_interleaved_scene_y_order(&mut app, "live-streaming");
    let mut turn_res: LlmAgentTurnResult = LlmAgentTurnResult::new(
        "TIMELINE_TEXT_STEP_1\n\nTIMELINE_TEXT_STEP_2\n\nTIMELINE_TEXT_STEP_3".to_string(),
        "step-model".to_string(),
        2,
        45,
        100,
        60,
    );
    let _: &mut LlmAgentTurnResult = turn_res
        .set_reasoning_content("First thought\n\nSecond thought".to_string())
        .set_call_records(vec![call_1_done, call_2_done]);
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::Completed(Box::new(Ok(turn_res))));
    wait_until_idle(&state);
    let final_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let last_msg: &ChatMessageData = final_msgs.last().unwrap();
    let persisted_tl: Vec<ChatTimelineSegment> = state.message_timeline_for(last_msg.get_id());
    assert_eq!(persisted_tl, live_tl);
    assert_interleaved_scene_y_order(&mut app, "finalized");
    let threads_path: PathBuf = home.join(".euv-agent").join("threads.json");
    let bundle: PersistedThreadsBundle = PersistedThreadsBundle::new(
        THREADS_BUNDLE_VERSION,
        state.get_active_thread_id().get_untracked(),
        state.get_threads().get_untracked(),
    );
    save_threads_bundle(&threads_path, &bundle).unwrap();
    let reloaded_bundle: PersistedThreadsBundle =
        try_load_threads_bundle(&threads_path).unwrap().unwrap();
    let reloaded_thread: &AgentConversationThread = &reloaded_bundle.get_threads()[0];
    assert_eq!(
        reloaded_thread
            .get_message_timelines()
            .get(last_msg.get_id())
            .cloned()
            .unwrap_or_default(),
        live_tl
    );
    ReactiveRuntime::reset();
    let (mut app2, state2): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        1800,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state2.set_ui_locale(AppLocale::En);
    let _: bool = state2
        .get_chat_messages()
        .set(reloaded_thread.get_messages().clone());
    let _: bool = state2
        .get_message_blocks()
        .set(reloaded_thread.get_message_blocks().clone());
    let _: bool = state2
        .get_message_reasonings()
        .set(reloaded_thread.get_message_reasonings().clone());
    let _: bool = state2
        .get_message_timelines()
        .set(reloaded_thread.get_message_timelines().clone());
    let _: bool = state2
        .get_thread_call_records()
        .set(reloaded_thread.get_call_records().clone());
    assert_interleaved_scene_y_order(&mut app2, "reloaded-from-threads-json");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn approved_command_updates_tool_call_card_in_place_without_code_preview_wall() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("timeline-approve-cmd");
    seed_sample_workspace(&ws);
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"BEFORE_APPROVAL_NARRATION\",\"tool_calls\":[{\"id\":\"call_approve_cmd_1\",\"type\":\"function\",\"function\":{\"name\":\"run_command\",\"arguments\":\"{\\\"command\\\":\\\"seq 1 3 | sed s/^/APPROVED_ROW_/\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":45,\"completion_tokens\":20}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"AFTER_APPROVAL_NARRATION\"}}],\"usage\":{\"prompt_tokens\":90,\"completion_tokens\":18}}";
    let (mock_url, srv_handle): (String, JoinHandle<()>) =
        spawn_timeline_mock_llm_server(vec![mock_step_1, mock_step_2]);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        1400,
        1.0,
        ws.clone(),
        PermissionMode::AskAlways,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    attach_mock_model(&state, &mock_url);
    state.submit_user_input("Run diagnostic command");
    wait_until_idle(&state);
    let resume_snap: PendingToolResumeState = state.pending_tool_resume_snapshot().unwrap();
    let approval_id: String = resume_snap.get_pending()[0].get_approval_id().clone();
    state.resolve_approval(&approval_id, true, false);
    wait_until_idle(&state);
    assert!(
        !state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::CodePreview { .. })),
        "approved command must not emit standalone CodePreview BASH wall"
    );
    for blocks in state.get_message_blocks().get_untracked().values() {
        assert!(
            !blocks
                .iter()
                .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::CodePreview { .. })),
            "message_blocks must not contain standalone CodePreview BASH wall"
        );
    }
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        !msgs
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("exited with")),
        "approved command must not inject redundant Client prose bubble"
    );
    let calls: Vec<AgentCallRecord> = state.get_thread_call_records().get_untracked();
    let rec: &AgentCallRecord = calls
        .iter()
        .find(|r: &&AgentCallRecord| r.get_id() == "call_approve_cmd_1")
        .expect("suspended LLM tool call record must be updated in place");
    assert_eq!(rec.get_status(), AgentCallStatus::Succeeded);
    assert!(rec.get_output_text().contains("exit code: 0"));
    assert!(rec.get_output_text().contains("APPROVED_ROW_1"));
    assert!(rec.get_output_text().contains("APPROVED_ROW_2"));
    assert!(rec.get_output_text().contains("APPROVED_ROW_3"));
    let _: FrameStats = settle_app_animations(&mut app);
    let (y_before, call_ys, y_after, collapsed_hides_body): (
        Option<f32>,
        Vec<f32>,
        Option<f32>,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<f32>, Vec<f32>, Option<f32>, bool) {
            (
                find_visible_text_y(tree, "BEFORE_APPROVAL_NARRATION"),
                collect_a11y_button_ys(tree, "run_command"),
                find_visible_text_y(tree, "AFTER_APPROVAL_NARRATION"),
                find_visible_text_y(tree, "APPROVED_ROW_2").is_none()
                    && find_visible_text_y(tree, CHAT_CALL_OUTPUT_LABEL).is_none(),
            )
        },
        (None, Vec::new(), None, false),
    );
    assert!(
        collapsed_hides_body,
        "approved command tool card must start collapsed"
    );
    assert_eq!(call_ys.len(), 1);
    let y_b: f32 = y_before.expect("BEFORE_APPROVAL_NARRATION must remain visible");
    let y_c: f32 = call_ys[0];
    let y_a: f32 = y_after.expect("AFTER_APPROVAL_NARRATION must be visible");
    assert!(
        y_b < y_c && y_c < y_a,
        "approved command must stay strictly between pre- and post-approval AI text: before={y_b}, call={y_c}, after={y_a}"
    );
    state.toggle_call_record_expanded("call_approve_cmd_1");
    let _: FrameStats = settle_app_animations(&mut app);
    let expanded_has_all_lines: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            find_visible_text_y(tree, CHAT_CALL_OUTPUT_LABEL).is_some()
                && find_visible_text_y(tree, "APPROVED_ROW_1").is_some()
                && find_visible_text_y(tree, "APPROVED_ROW_2").is_some()
                && find_visible_text_y(tree, "APPROVED_ROW_3").is_some()
        },
        false,
    );
    assert!(
        expanded_has_all_lines,
        "expanding approved command card must reveal full multi-line output"
    );
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn manual_run_command_mounts_collapsible_tool_call_card_without_code_wall() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("timeline-manual-run");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        1400,
        1.0,
        ws.clone(),
        PermissionMode::Yolo,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    state.push_chat_turn(
        ChatRole::Assistant,
        "assistant",
        "AI_BEFORE_MANUAL_RUN".to_string(),
        Vec::new(),
    );
    state.run_command("awk 'BEGIN{for(i=1;i<=3;i++) printf \"MANUAL_ROW_%d_DONE\\n\", i}'");
    state.push_chat_turn(
        ChatRole::Assistant,
        "assistant",
        "AI_AFTER_MANUAL_RUN".to_string(),
        Vec::new(),
    );
    assert!(
        !state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::CodePreview { .. })),
        "manual /run must not emit standalone CodePreview BASH wall"
    );
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        !msgs
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("exited with")),
        "manual /run must not emit redundant exited-with prose bubble"
    );
    let calls: Vec<AgentCallRecord> = state.get_thread_call_records().get_untracked();
    assert_eq!(calls.len(), 1);
    let rec: &AgentCallRecord = &calls[0];
    assert_eq!(rec.get_status(), AgentCallStatus::Succeeded);
    assert!(rec.get_name().starts_with("$ awk"));
    assert!(rec.get_output_text().contains("exit code: 0"));
    assert!(rec.get_output_text().contains("MANUAL_ROW_1_DONE"));
    assert!(rec.get_output_text().contains("MANUAL_ROW_2_DONE"));
    assert!(rec.get_output_text().contains("MANUAL_ROW_3_DONE"));
    let rec_id: String = rec.get_id().clone();
    let _: FrameStats = settle_app_animations(&mut app);
    let (y_before, cmd_ys, y_after, hidden_by_default): (Option<f32>, Vec<f32>, Option<f32>, bool) =
        app.get_scene().with_read(
            |tree: &SceneTree| -> (Option<f32>, Vec<f32>, Option<f32>, bool) {
                (
                    find_visible_text_y(tree, "AI_BEFORE_MANUAL_RUN"),
                    collect_a11y_button_ys(tree, "$ awk"),
                    find_visible_text_y(tree, "AI_AFTER_MANUAL_RUN"),
                    find_visible_text_y(tree, "MANUAL_ROW_2_DONE").is_none()
                        && find_visible_text_y(tree, CHAT_CALL_OUTPUT_LABEL).is_none(),
                )
            },
            (None, Vec::new(), None, false),
        );
    assert!(
        hidden_by_default,
        "manual command tool card must start collapsed"
    );
    assert_eq!(cmd_ys.len(), 1);
    let y_b: f32 = y_before.expect("AI_BEFORE_MANUAL_RUN must be visible");
    let y_c: f32 = cmd_ys[0];
    let y_a: f32 = y_after.expect("AI_AFTER_MANUAL_RUN must be visible");
    assert!(
        y_b < y_c && y_c < y_a,
        "manual command card must preserve chronological position: before={y_b}, cmd={y_c}, after={y_a}"
    );
    state.toggle_call_record_expanded(&rec_id);
    let _: FrameStats = settle_app_animations(&mut app);
    let expanded_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            find_visible_text_y(tree, CHAT_CALL_OUTPUT_LABEL).is_some()
                && find_visible_text_y(tree, "MANUAL_ROW_1_DONE").is_some()
                && find_visible_text_y(tree, "MANUAL_ROW_2_DONE").is_some()
                && find_visible_text_y(tree, "MANUAL_ROW_3_DONE").is_some()
        },
        false,
    );
    assert!(
        expanded_visible,
        "expanding manual command tool card must display full preserved stdout"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn legacy_threads_json_without_message_timelines_deserializes_cleanly() {
    let legacy_json: &str = r#"{
        "version": 1,
        "active_thread_id": "thread-1",
        "threads": [
            {
                "id": "thread-1",
                "title": "Legacy Thread",
                "created_at": "10:00",
                "updated_at": "10:01",
                "messages": [
                    {
                        "id": "turn-1",
                        "role": "assistant",
                        "author": "legacy-model",
                        "timestamp": "10:01",
                        "content": "Legacy reply preserved"
                    }
                ],
                "dynamic_blocks": [],
                "message_blocks": {},
                "message_reasonings": { "turn-1": "Legacy thought" },
                "call_records": []
            }
        ]
    }"#;
    let bundle: PersistedThreadsBundle = deserialize_threads_bundle_json(legacy_json).unwrap();
    assert_eq!(bundle.get_threads().len(), 1);
    let thread: &AgentConversationThread = &bundle.get_threads()[0];
    assert!(thread.get_message_timelines().is_empty());
    assert_eq!(thread.get_messages().len(), 1);
    assert_eq!(
        thread.get_messages()[0].get_content(),
        "Legacy reply preserved"
    );
    assert_eq!(
        thread
            .get_message_reasonings()
            .get("turn-1")
            .map(String::as_str),
        Some("Legacy thought")
    );
}

fn find_a11y_button_node_and_center(
    tree: &SceneTree,
    exact_label: &str,
) -> Option<(NodeId, f32, f32)> {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if is_node_hidden(tree, nid) {
            continue;
        }
        if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            a.get_role() == A11yRole::Button && a.get_label() == exact_label
        }) && let Some(b) = tree.node_screen_bounds(nid)
        {
            return Some((
                nid,
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            ));
        }
    }
    None
}

#[test]
fn push_to_talk_mic_preserves_node_id_and_stops_on_release_or_drag_off() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("ptt-voice-input");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        900,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let (mic_id_initial, mic_x, mic_y): (NodeId, f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<(NodeId, f32, f32)> {
                find_a11y_button_node_and_center(tree, CHAT_VOICE_A11Y_MIC)
            },
            None,
        )
        .expect("Push-to-Talk microphone button must be mounted");
    let wid: WindowId = app.get_window_state().get_id();
    let mic_ev: PointerEvent = PointerEvent::mouse(mic_x, mic_y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, mic_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, mic_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let (mic_id_after_down, _, _): (NodeId, f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<(NodeId, f32, f32)> {
                find_a11y_button_node_and_center(tree, CHAT_VOICE_A11Y_MIC)
            },
            None,
        )
        .expect("mic button must remain mounted after pointer down");
    assert_eq!(mic_id_after_down, mic_id_initial);
    let _: bool = state.get_voice_busy().set(false);
    let _: bool = state.get_voice_is_recording().set(true);
    let _: bool = state
        .get_voice_notice()
        .set(MSG_VOICE_RECORDING_STARTED.to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let (mic_id_while_rec, notice_visible): (Option<NodeId>, bool) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<NodeId>, bool) {
            (
                find_a11y_button_node_and_center(tree, CHAT_VOICE_A11Y_MIC)
                    .map(|v: (NodeId, f32, f32)| v.0),
                find_visible_text_y(tree, CHAT_VOICE_BTN_RECORDING).is_some(),
            )
        },
        (None, false),
    );
    assert_eq!(mic_id_while_rec, Some(mic_id_initial));
    assert!(notice_visible);
    app.dispatch_window_event(WindowEvent::PointerUp(wid, mic_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_voice_is_recording().get_untracked());
    assert!(state.get_voice_busy().get_untracked());
    let mic_id_after_up: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| -> Option<NodeId> {
            find_a11y_button_node_and_center(tree, CHAT_VOICE_A11Y_MIC)
                .map(|v: (NodeId, f32, f32)| v.0)
        },
        None,
    );
    assert_eq!(mic_id_after_up, Some(mic_id_initial));
    let _: bool = state.get_voice_busy().set(false);
    let _: bool = state.get_voice_is_recording().set(false);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, mic_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, mic_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_voice_busy().set(false);
    let _: bool = state.get_voice_is_recording().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let away_ev: PointerEvent = PointerEvent::mouse(640.0, 220.0);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, away_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, away_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_voice_is_recording().get_untracked());
    assert!(state.get_voice_busy().get_untracked());
    let _: bool = state.get_voice_busy().set(false);
    let _: bool = state.get_voice_is_recording().set(false);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, mic_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, mic_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_voice_busy().set(false);
    let _: bool = state.get_voice_is_recording().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_voice_is_recording().get_untracked());
    assert!(state.get_voice_busy().get_untracked());
    let _: bool = state.get_voice_busy().set(false);
    state.stop_voice_recording();
    assert!(!state.get_voice_is_recording().get_untracked());
    assert!(!state.get_voice_busy().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn attach_file_from_path_summarizes_selected_directory_as_text_attachment() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("attach-dir-summary");
    seed_sample_workspace(&ws);
    fs::create_dir_all(ws.join(".git")).unwrap();
    fs::write(ws.join(".git/HEAD"), "ref: refs/heads/master\n").unwrap();
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let ws_str: String = ws.to_string_lossy().into_owned();
    let att: LlmMediaAttachment = state.attach_file_from_path(&ws_str).unwrap();
    assert_eq!(att.get_mime_type(), MIME_TEXT_PLAIN);
    assert!(att.get_filename().ends_with('/'));
    assert!(att.get_text_extract().contains("src/"));
    assert!(att.get_text_extract().contains("lib.rs"));
    assert!(att.get_text_extract().contains("AGENTS.md"));
    assert!(!att.get_text_extract().contains(".git"));
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn stop_button_cancels_blocked_llm_turn_immediately_and_preserves_partial_output() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("stop-button-immediate");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        900,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let active_id: String = state.get_active_thread_id().get_untracked();
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let (unblock_tx, unblock_rx): (Sender<()>, Receiver<()>) = channel();
    let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    *state.llm_cancel_flag.borrow_mut() = Some(Arc::clone(&cancel_flag));
    let cur_gen: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((cur_gen, rx));
    let _: bool = state
        .get_streaming_msg_author()
        .set("blocked-model".to_string());
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_queued_user_prompts()
        .set(vec!["queued follow-up".to_string()]);
    let _: bool = state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Goal {
            objective: "Finish verification".to_string(),
            iteration: 1,
            max_iterations: 4,
            verified: false,
        });
    let running_call: AgentCallRecord = AgentCallRecord::new(
        "call-stop-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "run_command".to_string(),
        "{\"command\":\"sleep 60\"}".to_string(),
        AgentCallStatus::Running,
    );
    let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::ReasoningDelta(
        "STOP_TEST_REASONING_PARTIAL".to_string(),
    ));
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::Delta("STOP_TEST_PARTIAL_REPLY".to_string()));
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::CallStarted(running_call));
    let blocked_worker: JoinHandle<()> = spawn(move || {
        let _: Result<(), RecvTimeoutError> = unblock_rx.recv_timeout(Duration::from_secs(5));
        let _: Result<(), SendError<LlmStreamEvent>> =
            tx.send(LlmStreamEvent::Delta("LATE_STRAY_DELTA".to_string()));
        let _: Result<(), SendError<LlmStreamEvent>> = tx.send(LlmStreamEvent::Completed(
            Box::new(Ok(LlmAgentTurnResult::default())),
        ));
    });
    assert!(state.poll_pending_llm_turn());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_composer_streaming().get_untracked());
    let (_, stop_x, stop_y): (NodeId, f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<(NodeId, f32, f32)> {
                find_a11y_button_node_and_center(tree, "Stop")
            },
            None,
        )
        .expect("Stop button must be mounted while streaming");
    let wid: WindowId = app.get_window_state().get_id();
    let stop_ev: PointerEvent = PointerEvent::mouse(stop_x, stop_y);
    let stop_started: Instant = Instant::now();
    app.dispatch_window_event(WindowEvent::PointerMove(wid, stop_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, stop_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, stop_ev));
    let stop_elapsed: Duration = stop_started.elapsed();
    assert!(
        stop_elapsed < Duration::from_millis(50),
        "Stop click must complete immediately in <50ms, took {stop_elapsed:?}"
    );
    assert!(!state.get_composer_streaming().get_untracked());
    assert!(cancel_flag.load(Ordering::Acquire));
    assert_eq!(
        state.get_status_banner().get_untracked(),
        MSG_LLM_STREAM_STOPPED
    );
    assert!(state.get_streaming_msg_content().get_untracked().is_empty());
    assert!(
        state
            .get_streaming_reasoning_content()
            .get_untracked()
            .is_empty()
    );
    assert!(state.get_streaming_timeline().get_untracked().is_empty());
    assert!(
        state
            .get_streaming_call_records()
            .get_untracked()
            .is_empty()
    );
    assert!(state.get_queued_user_prompts().get_untracked().is_empty());
    assert_eq!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Standard
    );
    let status_after_stop: ThreadRunStatus = state
        .get_thread_run_states()
        .get_untracked()
        .get(&active_id)
        .map(|rt: &ThreadSidebarRuntime| rt.get_status())
        .unwrap_or(ThreadRunStatus::Idle);
    assert_eq!(status_after_stop, ThreadRunStatus::Idle);
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let partial_msg: &ChatMessageData = msgs
        .iter()
        .rev()
        .find(|m: &&ChatMessageData| m.get_content().contains("STOP_TEST_PARTIAL_REPLY"))
        .expect("partial streamed reply must be preserved on Stop");
    let preserved_reasoning: String = state
        .get_message_reasonings()
        .get_untracked()
        .get(partial_msg.get_id())
        .cloned()
        .unwrap_or_default();
    assert!(preserved_reasoning.contains("STOP_TEST_REASONING_PARTIAL"));
    let call_records: Vec<AgentCallRecord> = state.get_thread_call_records().get_untracked();
    let cancelled_call: &AgentCallRecord = call_records
        .iter()
        .find(|rec: &&AgentCallRecord| rec.get_id() == "call-stop-1")
        .expect("in-flight call record must be preserved on Stop");
    assert_eq!(cancelled_call.get_status(), AgentCallStatus::Cancelled);
    assert_eq!(cancelled_call.get_message_id(), partial_msg.get_id());
    assert!(!cancelled_call.get_output_text().trim().is_empty());
    let _: Result<(), SendError<()>> = unblock_tx.send(());
    let _: bool = blocked_worker.join().is_ok();
    let _: bool = state.poll_pending_llm_turn();
    assert!(!state.get_composer_streaming().get_untracked());
    assert!(
        !state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("LATE_STRAY_DELTA"))
    );
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_msg_content()
        .set("DESYNC_FALLBACK_PARTIAL".to_string());
    state.cancel_active_llm_turn();
    assert!(!state.get_composer_streaming().get_untracked());
    assert_eq!(
        state.get_status_banner().get_untracked(),
        MSG_LLM_STREAM_STOPPED
    );
    let status_after_fallback: ThreadRunStatus = state
        .get_thread_run_states()
        .get_untracked()
        .get(&active_id)
        .map(|rt: &ThreadSidebarRuntime| rt.get_status())
        .unwrap_or(ThreadRunStatus::Idle);
    assert_eq!(status_after_fallback, ThreadRunStatus::Idle);
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("DESYNC_FALLBACK_PARTIAL"))
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn tl_scene_contains_text(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                if matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt.contains(needle)) {
                    return true;
                }
                if matches!(*node.get_kind(), NodeKind::View) {
                    let mut line: String = String::new();
                    for cid in tree.children_iter(nid) {
                        if let Some(child) = tree.get_node(cid)
                            && child.get_alive()
                            && child.style_ref().get_layout().get_display() != Display::None
                            && let NodeKind::Text(ref txt) = *child.get_kind()
                        {
                            line.push_str(txt);
                        }
                    }
                    if line.contains(needle) {
                        return true;
                    }
                }
            }
            false
        },
        false,
    )
}

fn tl_find_visible_copy_buttons(app: &App) -> Vec<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<NodeId> {
            let mut hits: Vec<(f32, f32, usize, NodeId)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                let is_copy: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label() == "Copy"
                });
                if !is_copy {
                    continue;
                }
                if let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                {
                    hits.push((bounds.get_y(), bounds.get_x(), idx, nid));
                }
            }
            hits.sort_by(
                |a: &(f32, f32, usize, NodeId), b: &(f32, f32, usize, NodeId)| {
                    a.0.total_cmp(&b.0)
                        .then_with(|| a.1.total_cmp(&b.1))
                        .then_with(|| a.2.cmp(&b.2))
                },
            );
            hits.into_iter()
                .map(|entry: (f32, f32, usize, NodeId)| entry.3)
                .collect()
        },
        Vec::new(),
    )
}

fn tl_scroll_and_click_node(app: &mut App, node_id: NodeId) -> bool {
    let wid: WindowId = app.get_window_state().get_id();
    let scroll_ancestors: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<NodeId> {
            let mut out: Vec<NodeId> = Vec::new();
            let mut cur: Option<NodeId> = Some(node_id);
            while let Some(nid) = cur {
                let Some(node) = tree.get_node(nid) else {
                    break;
                };
                if matches!(node.get_kind(), NodeKind::ScrollView) {
                    out.push(nid);
                }
                cur = node.parent_id();
            }
            out.reverse();
            out
        },
        Vec::new(),
    );
    for scroll_id in scroll_ancestors {
        let mut prev_y: Option<f32> = None;
        for _ in 0..8 {
            let Some(sb) = app
                .get_scene()
                .with_read(|t: &SceneTree| t.node_screen_bounds(scroll_id), None)
            else {
                break;
            };
            let Some(tb) = app
                .get_scene()
                .with_read(|t: &SceneTree| t.node_screen_bounds(node_id), None)
            else {
                return false;
            };
            if let Some(last_y) = prev_y
                && (tb.get_y() - last_y).abs() < 0.5
            {
                break;
            }
            prev_y = Some(tb.get_y());
            let sx: f32 = sb.get_x() + sb.get_width() * 0.5;
            let sy: f32 = sb.get_y() + sb.get_height() * 0.45;
            let dy: f32 = tb.get_y() + tb.get_height() * 0.5 - sy;
            if dy.abs() <= 4.0 {
                break;
            }
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(sx, sy)));
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
            let _: FrameStats = settle_app_animations(app);
        }
    }
    let bounds_opt: Option<Rect> = app.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            if !tree.is_node_structurally_visible(node_id) {
                return None;
            }
            let bounds: Rect = tree.node_screen_bounds(node_id)?;
            if bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
                Some(bounds)
            } else {
                None
            }
        },
        None,
    );
    let Some(bounds) = bounds_opt else {
        return false;
    };
    let ev: PointerEvent = PointerEvent::mouse(
        bounds.get_x() + bounds.get_width() * 0.5,
        bounds.get_y() + bounds.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(app);
    true
}

#[test]
fn chat_topology_builder_and_inspector_empty_disabled_charter_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let base: PathBuf = make_app_temp_dir("cov-chat-topo");
    let home: PathBuf = base.join("home");
    let ws: PathBuf = base.join("ws");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&ws).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    let _: bool = state
        .get_progressive_state()
        .set(ProgressiveContextState::default());
    state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(tl_scene_contains_text(
        &app,
        t(loc, I18N_KEY_INSPECTOR_EMPTY_SKILLS)
    ));
    let skill_meta: SkillMetadata = SkillMetadata::new(
        "code-audit".to_string(),
        "code-audit".to_string(),
        "Audits workspace modules".to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        ws.join(".agents/skills/code-audit/SKILL.md")
            .to_string_lossy()
            .into_owned(),
    );
    let mut tier0_prog: ProgressiveContextState = ProgressiveContextState::default();
    let _: &mut ProgressiveContextState = tier0_prog.set_discovered(vec![skill_meta]);
    let _: bool = state.get_progressive_state().set(tier0_prog);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state
            .loaded_skill_summaries()
            .iter()
            .any(|skill: &LoadedSkillSummary| !skill.get_active())
    );
    assert!(tl_scene_contains_text(
        &app,
        t(loc, I18N_KEY_CHAT_SKILL_BADGE_TIER0)
    ));
    assert!(tl_scene_contains_text(
        &app,
        t(loc, I18N_KEY_INSPECTOR_BTN_LOAD)
    ));
    let mut mcp_srv: DiscoveredMcpServer = DiscoveredMcpServer::default();
    let _: &mut DiscoveredMcpServer = mcp_srv
        .set_name("offline-mcp".to_string())
        .set_transport("stdio".to_string())
        .set_command_or_url("echo".to_string())
        .set_source_path("mcp.json".to_string())
        .set_disabled(true);
    let mut prog: ProgressiveContextState = state.get_progressive_state().get_untracked();
    let _: &mut ProgressiveContextState = prog.set_mcp_servers(vec![mcp_srv]);
    let _: bool = state.get_progressive_state().set(prog);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Mcp);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(tl_scene_contains_text(
        &app,
        t(loc, I18N_KEY_SKILLS_BADGE_DISABLED)
    ));
    let mut charter: TaskCharter = TaskCharter::new("Ship release".to_string());
    let _: &mut TaskCharter = charter.set_verified_facts(vec![BlackboardFact::new(
        "build.cmd".to_string(),
        "cargo test".to_string(),
        "verifier".to_string(),
        1,
    )]);
    let _: bool = state.get_task_charter().set(charter);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Charter);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(tl_scene_contains_text(&app, "build.cmd"));
    state.close_chat_inspector();
    let long_brief: String = "x".repeat(200);
    let _: AsyncSubAgentTaskRecord =
        state
            .subagent_scheduler()
            .spawn_board_task(SubAgentDispatchRequest::new(
                "anon-worker".to_string(),
                String::new(),
                long_brief,
                SwarmWorkspaceMode::Inherit,
                false,
                SWARM_COORDINATOR_NAME.to_string(),
            ));
    let mut manifest: PluginManifest = PluginManifest::default();
    let _: &mut PluginManifest = manifest
        .set_id("sample.cov-ext".to_string())
        .set_name("Cov Ext".to_string())
        .set_commands(vec![PluginSlashCommandSpec::new(
            "/covping".to_string(),
            String::new(),
            "Ping coverage".to_string(),
        )]);
    let mut snaps: Vec<PluginStatusSnapshot> = state.get_plugin_snapshots().get_untracked();
    snaps.push(PluginStatusSnapshot::new(
        manifest, true, false, true, false,
    ));
    let _: bool = state.get_plugin_snapshots().set(snaps);
    let graph: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    assert!(
        graph
            .get_nodes()
            .iter()
            .any(|node: &AgentTopologyNode| node.get_id().starts_with("mcp:"))
    );
    assert!(
        graph
            .get_nodes()
            .iter()
            .any(|node: &AgentTopologyNode| node.get_id().starts_with("plugin:"))
    );
    assert!(
        graph
            .get_nodes()
            .iter()
            .any(|node: &AgentTopologyNode| node.get_id().starts_with("subagent:"))
    );
    let _: bool = state.get_composer_draft().set("/covping".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(tl_scene_contains_text(&app, "Ping coverage"));
    let _: bool = state.get_composer_draft().set("/goal".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(tl_scene_contains_text(&app, "/goal"));
    let _: bool = state.get_composer_draft().set(String::new());
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_telemetry(TelemetryVisibility::new(true, true, true, true))
        .set_density(UiDensity::Compact)
        .set_reduced_motion(true);
    state.update_preferences(prefs);
    let raw_tele: String =
        format!("ctx 12%{CHAT_TELE_SEP}1.4s{CHAT_TELE_SEP}10 20 {CHAT_TELE_TOK_MARKER}");
    let _: bool = state.get_composer_telemetry().set(raw_tele);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(tl_scene_contains_text(&app, "1.4s"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn chat_call_record_formatting_and_copy_callbacks_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let base: PathBuf = make_app_temp_dir("cov-chat-copy");
    let home: PathBuf = base.join("home");
    let ws: PathBuf = base.join("ws");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&ws).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        1600,
        ws,
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_output_level(ChatOutputLevel::FullProcess)
        .set_reduced_motion(true);
    state.update_preferences(prefs);
    let mut call_pending: AgentCallRecord = AgentCallRecord::new(
        "call-cov-pending".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "read_file".to_string(),
        r#"{"path":"a.rs"}"#.to_string(),
        AgentCallStatus::Running,
    );
    let _: &mut AgentCallRecord = call_pending.set_message_id("msg-cov-1".to_string());
    let mut call_empty: AgentCallRecord = AgentCallRecord::new(
        "call-cov-empty".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        r#"{"cmd":"true"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_empty
        .set_message_id("msg-cov-1".to_string())
        .set_output_text(
            json!({
                "exit_code": 0,
                "duration_ms": 5,
                "stdout": "",
                "stderr": ""
            })
            .to_string(),
        );
    let mut call_cwd: AgentCallRecord = AgentCallRecord::new(
        "call-cov-cwd".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        r#"{"cmd":"pwd"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_cwd
        .set_message_id("msg-cov-1".to_string())
        .set_output_text(
            json!({
                "exit_code": 0,
                "duration_ms": 9,
                "cwd": "/work",
                "stdout": "ok",
                "stderr": ""
            })
            .to_string(),
        );
    let _: bool = state
        .get_thread_call_records()
        .set(vec![call_pending, call_empty, call_cwd]);
    state.toggle_call_record_expanded("call-cov-pending");
    state.toggle_call_record_expanded("call-cov-empty");
    state.toggle_call_record_expanded("call-cov-cwd");
    let primary_md: String = "Primary\n\n```rust\nlet p = 1;\n```\n".to_string();
    let tail_md: String = "Tail\n\n```rust\nlet c = 2;\n```\n".to_string();
    let msg: ChatMessageData = ChatMessageData::new(
        "msg-cov-1".to_string(),
        ChatRole::Assistant,
        "Assistant".to_string(),
        "12:00".to_string(),
        primary_md.clone(),
    );
    let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = timelines.insert(
        "msg-cov-1".to_string(),
        vec![
            ChatTimelineSegment::Text {
                markdown: primary_md,
            },
            ChatTimelineSegment::Call {
                call_id: "call-cov-pending".to_string(),
            },
            ChatTimelineSegment::Text {
                markdown: "Mid1".to_string(),
            },
            ChatTimelineSegment::Call {
                call_id: "call-cov-empty".to_string(),
            },
            ChatTimelineSegment::Text {
                markdown: "Mid2".to_string(),
            },
            ChatTimelineSegment::Call {
                call_id: "call-cov-cwd".to_string(),
            },
            ChatTimelineSegment::Text { markdown: tail_md },
        ],
    );
    let _: bool = state.get_message_timelines().set(timelines);
    let _: bool = state.get_chat_messages().set(vec![msg]);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(tl_scene_contains_text(
        &app,
        t(loc, I18N_KEY_INSPECTOR_OUTPUT_PENDING)
    ));
    assert!(tl_scene_contains_text(
        &app,
        t(loc, I18N_KEY_COMMON_NO_OUTPUT)
    ));
    assert!(tl_scene_contains_text(&app, "/work"));
    let persisted_copy_btns: Vec<NodeId> = tl_find_visible_copy_buttons(&app);
    assert!(persisted_copy_btns.len() >= 4);
    for btn_id in persisted_copy_btns {
        let _: bool = tl_scroll_and_click_node(&mut app, btn_id);
    }
    let copied_call_lbl: &str = t(loc, I18N_KEY_CHAT_LOG_COPIED_CALL);
    let copied_md_lbl: &str = t(loc, I18N_KEY_CHAT_LOG_COPIED_MD);
    assert!(
        state
            .get_log_entries()
            .get_untracked()
            .iter()
            .any(|entry: &LogEntry| entry.get_message().as_str() == copied_call_lbl)
    );
    assert!(
        state
            .get_log_entries()
            .get_untracked()
            .iter()
            .any(|entry: &LogEntry| entry.get_message().as_str() == copied_md_lbl)
    );
    let _: bool = state.get_chat_messages().set(Vec::new());
    let _: bool = state.get_message_timelines().set(BTreeMap::new());
    let _: bool = state.get_thread_call_records().set(Vec::new());
    let live_one: String = "Live1\n\n```rust\nlet a = 1;\n```\n".to_string();
    let live_two: String = "Live2\n\n```rust\nlet b = 2;\n```\n".to_string();
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Text {
            markdown: live_one.clone(),
        }]);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_streaming_timeline().set(vec![
        ChatTimelineSegment::Text { markdown: live_one },
        ChatTimelineSegment::Text { markdown: live_two },
    ]);
    let _: FrameStats = settle_app_animations(&mut app);
    let logs_before_tl_copy: usize = state.get_log_entries().get_untracked().len();
    let live_copy_btns: Vec<NodeId> = tl_find_visible_copy_buttons(&app);
    assert!(!live_copy_btns.is_empty());
    for btn_id in live_copy_btns {
        let _: bool = tl_scroll_and_click_node(&mut app, btn_id);
    }
    assert!(state.get_log_entries().get_untracked().len() > logs_before_tl_copy);
    let _: bool = state
        .get_streaming_msg_content()
        .set("Flat\n\n```rust\nlet f = 3;\n```\n".to_string());
    let _: bool = state.get_streaming_timeline().set(Vec::new());
    let _: FrameStats = settle_app_animations(&mut app);
    let logs_before_flat_copy: usize = state.get_log_entries().get_untracked().len();
    let flat_copy_btns: Vec<NodeId> = tl_find_visible_copy_buttons(&app);
    assert!(!flat_copy_btns.is_empty());
    for btn_id in flat_copy_btns {
        let _: bool = tl_scroll_and_click_node(&mut app, btn_id);
    }
    assert!(state.get_log_entries().get_untracked().len() > logs_before_flat_copy);
    let _: bool = state.get_composer_streaming().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}
