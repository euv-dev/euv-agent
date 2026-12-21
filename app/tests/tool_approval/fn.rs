use super::*;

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

fn spawn_app_mock_llm_server(
    responses: Vec<&'static str>,
) -> (String, Arc<Mutex<Vec<String>>>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let recorded: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded_bg: Arc<Mutex<Vec<String>>> = Arc::clone(&recorded);
    let handle: JoinHandle<()> = spawn(move || {
        for body in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let req_body: String = read_mock_http_body(&mut stream);
            if let Ok(mut guard) = recorded_bg.lock() {
                guard.push(req_body);
            }
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (addr, recorded, handle)
}

fn wait_for_llm_turn_idle(state: &AgentClientState) {
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while state.get_composer_streaming().get_untracked() && Instant::now() < deadline {
        let _: bool = state.poll_pending_llm_turn();
        sleep(Duration::from_millis(10));
    }
    let _: bool = state.poll_pending_llm_turn();
    assert!(!state.get_composer_streaming().get_untracked());
}

fn attach_mock_profile(state: &AgentClientState, mock_url: &str) {
    let mut store: ModelConfigStore = ModelConfigStore::default();
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "mock-step5".to_string(),
        "Mock Step5".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-mock".to_string(),
        "step-5".to_string(),
    );
    store.upsert_profile(profile, true).unwrap();
    let _: bool = state.get_model_store().set(store);
}

#[test]
fn approve_once_executes_command_and_resumes_llm_with_real_stdout_tool_result() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("tool-approve-once");
    seed_sample_workspace(&ws);
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"call_app_1\",\"type\":\"function\",\"function\":{\"name\":\"run_command\",\"arguments\":\"{\\\"command\\\":\\\"echo hello_approval\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":40,\"completion_tokens\":12}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Command returned: hello_approval\"}}],\"usage\":{\"prompt_tokens\":80,\"completion_tokens\":16}}";
    let (mock_url, recorded, srv_handle): (String, Arc<Mutex<Vec<String>>>, JoinHandle<()>) =
        spawn_app_mock_llm_server(vec![mock_step_1, mock_step_2]);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    attach_mock_profile(&state, &mock_url);
    state.submit_user_input("Run echo hello_approval");
    wait_for_llm_turn_idle(&state);
    assert_eq!(recorded.lock().unwrap().len(), 1);
    let resume_snap: PendingToolResumeState = state.pending_tool_resume_snapshot().unwrap();
    assert_eq!(resume_snap.get_pending().len(), 1);
    let pending: &LlmPendingApproval = &resume_snap.get_pending()[0];
    assert_eq!(pending.get_tool_call_id(), "call_app_1");
    assert_eq!(pending.get_tool_name(), TOOL_RUN_COMMAND);
    let approval_id: String = pending.get_approval_id().clone();
    let msgs_before: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        msgs_before
            .last()
            .unwrap()
            .get_content()
            .contains("Awaiting permission approval")
    );
    assert!(
        state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::ApprovalGate { .. }))
    );
    state.resolve_approval(&approval_id, true, false);
    wait_for_llm_turn_idle(&state);
    assert!(state.pending_tool_resume_snapshot().is_none());
    assert!(
        !state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::ApprovalGate { .. }))
    );
    let reqs: Vec<String> = recorded.lock().unwrap().clone();
    assert_eq!(reqs.len(), 2);
    let req2: Value = from_str::<Value>(&reqs[1]).unwrap();
    let msgs2: &[Value] = req2.get("messages").unwrap().as_array().unwrap();
    let tool_msg: &Value = msgs2
        .iter()
        .find(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) == Some("tool"))
        .unwrap();
    assert_eq!(
        tool_msg
            .get("tool_call_id")
            .and_then(|v: &Value| v.as_str()),
        Some("call_app_1")
    );
    let tool_payload: Value =
        from_str::<Value>(tool_msg.get("content").unwrap().as_str().unwrap()).unwrap();
    assert_eq!(
        tool_payload.get("verdict").and_then(|v: &Value| v.as_str()),
        Some("allow")
    );
    assert_eq!(
        tool_payload
            .get("exit_code")
            .and_then(|v: &Value| v.as_i64()),
        Some(0)
    );
    assert_eq!(
        tool_payload
            .get("stdout")
            .and_then(|v: &Value| v.as_str())
            .map(|s: &str| s.trim()),
        Some("hello_approval")
    );
    let final_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(
        final_msgs.last().unwrap().get_content(),
        "Command returned: hello_approval"
    );
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn deny_approval_resumes_llm_with_structured_deny_tool_result() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("tool-approve-deny");
    seed_sample_workspace(&ws);
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"call_deny_1\",\"type\":\"function\",\"function\":{\"name\":\"run_command\",\"arguments\":\"{\\\"command\\\":\\\"echo should_not_execute\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":35,\"completion_tokens\":10}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Understood, I did not run the command.\"}}],\"usage\":{\"prompt_tokens\":70,\"completion_tokens\":14}}";
    let (mock_url, recorded, srv_handle): (String, Arc<Mutex<Vec<String>>>, JoinHandle<()>) =
        spawn_app_mock_llm_server(vec![mock_step_1, mock_step_2]);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    attach_mock_profile(&state, &mock_url);
    state.submit_user_input("Run echo should_not_execute");
    wait_for_llm_turn_idle(&state);
    let resume_snap: PendingToolResumeState = state.pending_tool_resume_snapshot().unwrap();
    let approval_id: String = resume_snap.get_pending()[0].get_approval_id().clone();
    state.resolve_approval(&approval_id, false, false);
    wait_for_llm_turn_idle(&state);
    assert!(state.pending_tool_resume_snapshot().is_none());
    let reqs: Vec<String> = recorded.lock().unwrap().clone();
    assert_eq!(reqs.len(), 2);
    let req2: Value = from_str::<Value>(&reqs[1]).unwrap();
    let msgs2: &[Value] = req2.get("messages").unwrap().as_array().unwrap();
    let tool_msg: &Value = msgs2
        .iter()
        .find(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) == Some("tool"))
        .unwrap();
    assert_eq!(
        tool_msg
            .get("tool_call_id")
            .and_then(|v: &Value| v.as_str()),
        Some("call_deny_1")
    );
    let tool_payload: Value =
        from_str::<Value>(tool_msg.get("content").unwrap().as_str().unwrap()).unwrap();
    assert_eq!(
        tool_payload.get("verdict").and_then(|v: &Value| v.as_str()),
        Some("deny")
    );
    assert_eq!(
        tool_payload
            .get("approved")
            .and_then(|v: &Value| v.as_bool()),
        Some(false)
    );
    assert!(
        tool_payload
            .get("reason")
            .and_then(|v: &Value| v.as_str())
            .unwrap()
            .contains("User explicitly denied permission")
    );
    let final_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(
        final_msgs.last().unwrap().get_content(),
        "Understood, I did not run the command."
    );
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn approve_file_write_resumes_llm_with_structured_write_outcome_json() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("tool-approve-write");
    seed_sample_workspace(&ws);
    let mock_step_1: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{\"id\":\"call_write_1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"notes.txt\\\",\\\"content\\\":\\\"approved content\\\\n\\\"}\"}}]}}],\"usage\":{\"prompt_tokens\":35,\"completion_tokens\":12}}";
    let mock_step_2: &str = "{\"choices\":[{\"message\":{\"role\":\"assistant\",\"content\":\"Wrote notes.txt successfully.\"}}],\"usage\":{\"prompt_tokens\":72,\"completion_tokens\":10}}";
    let (mock_url, recorded, srv_handle): (String, Arc<Mutex<Vec<String>>>, JoinHandle<()>) =
        spawn_app_mock_llm_server(vec![mock_step_1, mock_step_2]);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    attach_mock_profile(&state, &mock_url);
    state.submit_user_input("Create notes.txt");
    wait_for_llm_turn_idle(&state);
    let resume_snap: PendingToolResumeState = state.pending_tool_resume_snapshot().unwrap();
    let approval_id: String = resume_snap.get_pending()[0].get_approval_id().clone();
    state.resolve_approval(&approval_id, true, false);
    wait_for_llm_turn_idle(&state);
    assert_eq!(
        fs::read_to_string(ws.join("notes.txt")).unwrap(),
        "approved content\n"
    );
    let reqs: Vec<String> = recorded.lock().unwrap().clone();
    assert_eq!(reqs.len(), 2);
    let req2: Value = from_str::<Value>(&reqs[1]).unwrap();
    let msgs2: &[Value] = req2.get("messages").unwrap().as_array().unwrap();
    let tool_msg: &Value = msgs2
        .iter()
        .find(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) == Some("tool"))
        .unwrap();
    assert_eq!(
        tool_msg
            .get("tool_call_id")
            .and_then(|v: &Value| v.as_str()),
        Some("call_write_1")
    );
    let tool_payload: Value =
        from_str::<Value>(tool_msg.get("content").unwrap().as_str().unwrap()).unwrap();
    assert_eq!(
        tool_payload.get("verdict").and_then(|v: &Value| v.as_str()),
        Some("allow")
    );
    assert_eq!(
        tool_payload
            .get("rel_path")
            .and_then(|v: &Value| v.as_str()),
        Some("notes.txt")
    );
    assert_eq!(
        tool_payload
            .get("bytes_written")
            .and_then(|v: &Value| v.as_u64()),
        Some(17)
    );
    let final_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(
        final_msgs.last().unwrap().get_content(),
        "Wrote notes.txt successfully."
    );
    srv_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn guarded_llm_worker_catches_panics_as_structured_diagnostics() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    set_current_ui_locale(AppLocale::En);
    let str_err: String = run_guarded_llm_worker(|| -> LlmTurnOutcome {
        panic!("simulated clamp min > max");
    })
    .unwrap_err();
    assert!(str_err.starts_with(MSG_LLM_WORKER_PANICKED_PREFIX));
    assert!(str_err.contains("simulated clamp min > max"));
    let string_err: String = run_guarded_llm_worker(|| -> LlmTurnOutcome {
        let detail: String = format!("index out of bounds: {}", 99);
        panic!("{detail}");
    })
    .unwrap_err();
    assert!(string_err.contains("index out of bounds: 99"));
    let non_str_err: String = run_guarded_llm_worker(|| -> LlmTurnOutcome {
        panic_any(404_u32);
    })
    .unwrap_err();
    assert!(non_str_err.contains(MSG_LLM_UNKNOWN_PANIC));
}

#[test]
fn panicked_worker_surfaces_panic_message_and_preserves_partial_stream() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("llm-panic-recovery");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let cur_gen: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((cur_gen, rx));
    let _: bool = state.get_streaming_msg_author().set("step-5".to_string());
    let _: bool = state.get_composer_streaming().set(true);
    let worker: JoinHandle<()> = spawn(move || {
        let tx_stream: Sender<LlmStreamEvent> = tx.clone();
        let outcome: LlmTurnOutcome = run_guarded_llm_worker(move || {
            let _: Result<(), SendError<LlmStreamEvent>> =
                tx_stream.send(LlmStreamEvent::Delta("已生成的部分回复内容".to_string()));
            panic!("synthetic worker crash");
        });
        let _: Result<(), SendError<LlmStreamEvent>> =
            tx.send(LlmStreamEvent::Completed(Box::new(outcome)));
    });
    wait_for_llm_turn_idle(&state);
    worker.join().unwrap();
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        msgs.iter()
            .any(|m: &ChatMessageData| m.get_content().contains("已生成的部分回复内容"))
    );
    let last_msg: &ChatMessageData = msgs.last().unwrap();
    assert!(
        last_msg
            .get_content()
            .contains("LLM worker panicked: synthetic worker crash")
    );
    assert!(!last_msg.get_content().contains(MSG_LLM_WORKER_DISCONNECTED));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
