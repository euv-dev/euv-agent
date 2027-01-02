use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn read_http_request(stream: &mut TcpStream) -> String {
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;
    loop {
        let n: usize = match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => count,
            Err(_) => break,
        };
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = buf.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            header_end = Some(pos + 4);
            let head_str: String = String::from_utf8_lossy(&buf[..pos]).into_owned();
            for line in head_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end) = header_end
            && buf.len() >= end + content_len
        {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn_mock_openai_sse_server(
    responses: Vec<Vec<String>>,
    chunk_delay_ms: u64,
) -> (String, Arc<AtomicUsize>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let calls: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let calls_bg: Arc<AtomicUsize> = Arc::clone(&calls);
    let handle: JoinHandle<()> = spawn(move || {
        for chunks in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: String = read_http_request(&mut stream);
            let _: usize = calls_bg.fetch_add(1, Ordering::SeqCst);
            let header: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
            if stream.write_all(header.as_bytes()).is_err() {
                break;
            }
            for frame in chunks.iter() {
                if chunk_delay_ms > 0 {
                    sleep(Duration::from_millis(chunk_delay_ms));
                }
                if stream.write_all(frame.as_bytes()).is_err() {
                    break;
                }
                let _: Result<(), io::Error> = stream.flush();
            }
        }
    });
    (format!("http://{addr}/v1"), calls, handle)
}

#[cfg(not(target_arch = "wasm32"))]
fn wait_until_terminal(ctrl: &mut AgentSessionController, timeout_secs: u64) -> Vec<SessionEvent> {
    let deadline: Instant = Instant::now() + Duration::from_secs(timeout_secs);
    let mut all_events: Vec<SessionEvent> = Vec::new();
    while Instant::now() < deadline {
        let batch: Vec<SessionEvent> = ctrl.poll_events();
        let finished: bool = batch.iter().any(|ev: &SessionEvent| {
            matches!(
                ev,
                SessionEvent::TurnCompleted { .. }
                    | SessionEvent::TurnFailed { .. }
                    | SessionEvent::TurnCancelled { .. }
            )
        });
        all_events.extend(batch);
        if finished {
            return all_events;
        }
        sleep(Duration::from_millis(15));
    }
    all_events
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn e2e_mock_sse_streaming_approval_pause_resume_and_cancellation() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let ws: PathBuf = env::temp_dir().join(format!("euv-session-e2e-{nanos}"));
    fs::create_dir_all(&ws).expect("create ws");
    let turn1_tool_call: Vec<String> = vec![
        "data: {\"id\":\"cmpl-1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_w1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"hello.txt\\\",\\\"content\\\":\\\"approved-content\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"cmpl-1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":40,\"completion_tokens\":12}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let turn2_resumed: Vec<String> = vec![
        "data: {\"id\":\"cmpl-2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"File written \"},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"cmpl-2\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"successfully.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":60,\"completion_tokens\":8}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, calls, server_handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_openai_sse_server(vec![turn1_tool_call, turn2_resumed], 0);
    let mut opts: SessionBootOptions = SessionBootOptions::isolated_memory(ws.clone());
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AskAlways));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot controller");
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "mock-openai".to_string(),
        "Mock OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        base_url,
        "sk-mock-test".to_string(),
        "gpt-mock".to_string(),
    );
    ctrl.upsert_local_model_profile(profile, true)
        .expect("upsert profile");
    let start_events: Vec<SessionEvent> = ctrl
        .submit_input("Create hello.txt with approved-content")
        .expect("submit prompt");
    assert!(
        start_events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::TurnStarted { .. }))
    );
    let pause_events: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    let approval_id: String = pause_events
        .iter()
        .find_map(|ev: &SessionEvent| match ev {
            SessionEvent::ApprovalRequired { approval, .. } => {
                Some(approval.get_approval_id().clone())
            }
            _ => None,
        })
        .expect("expected ApprovalRequired event");
    assert!(!ws.join("hello.txt").exists());
    let resolve_events: Vec<SessionEvent> = ctrl
        .resolve_approval(&approval_id, true, false, false)
        .expect("resolve approval");
    assert!(resolve_events.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::ApprovalResolved { approved: true, .. }
    )));
    let resume_events: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    assert!(resume_events.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnCompleted {
            assistant_markdown,
            awaiting_approval: false,
            ..
        } if assistant_markdown.contains("File written successfully.")
    )));
    let written: String = fs::read_to_string(ws.join("hello.txt")).expect("read created file");
    assert_eq!(written, "approved-content");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(ctrl.analytics_store().event_count() >= 1);
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let slow_frames: Vec<String> = (0..30_usize)
        .map(|idx: usize| {
            format!(
                "data: {{\"id\":\"cmpl-c\",\"choices\":[{{\"index\":0,\"delta\":{{\"content\":\"chunk-{idx} \"}},\"finish_reason\":null}}]}}\n\n"
            )
        })
        .collect();
    let (slow_url, _, slow_handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_openai_sse_server(vec![slow_frames], 60);
    let slow_profile: ModelProviderProfile = ModelProviderProfile::new(
        "mock-slow".to_string(),
        "Mock Slow".to_string(),
        ProviderWireApi::OpenAiChat,
        slow_url,
        "sk-mock-slow".to_string(),
        "gpt-mock-slow".to_string(),
    );
    ctrl.upsert_local_model_profile(slow_profile, true)
        .expect("upsert slow");
    let _: Vec<SessionEvent> = ctrl
        .submit_input("Stream slowly so we can cancel")
        .expect("submit slow");
    sleep(Duration::from_millis(80));
    let cancel_events: Vec<SessionEvent> = ctrl.cancel_active_turn();
    assert!(
        cancel_events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::TurnCancelled { .. }))
    );
    assert!(!ctrl.status_snapshot().get_is_running());
    let _: Result<(), Box<dyn Any + Send>> = slow_handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn e2e_approval_denial_and_one_shot_bypass_sandbox_restores_policy() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let ws: PathBuf = env::temp_dir().join(format!("euv-session-appr-{nanos}"));
    fs::create_dir_all(&ws).expect("create ws");
    let deny_call: Vec<String> = vec![
        "data: {\"id\":\"cmpl-d1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_deny\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"denied.txt\\\",\\\"content\\\":\\\"nope\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"cmpl-d1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let bypass_call: Vec<String> = vec![
        "data: {\"id\":\"cmpl-b1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_bypass\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"escalated.txt\\\",\\\"content\\\":\\\"one-shot-ok\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"cmpl-b1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let bypass_done: Vec<String> = vec![
        "data: {\"id\":\"cmpl-b2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Escalated write done.\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, _, server_handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_openai_sse_server(vec![deny_call, bypass_call, bypass_done], 0);
    let mut opts: SessionBootOptions = SessionBootOptions::isolated_memory(ws.clone());
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AskAlways));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot controller");
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "mock-appr".to_string(),
        "Mock Approval".to_string(),
        ProviderWireApi::OpenAiChat,
        base_url,
        "sk-mock-appr".to_string(),
        "gpt-mock".to_string(),
    );
    ctrl.upsert_local_model_profile(profile, true)
        .expect("upsert profile");
    let _: Vec<SessionEvent> = ctrl
        .submit_input("Attempt denied write")
        .expect("submit deny prompt");
    let deny_pause: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    let deny_id: String = deny_pause
        .iter()
        .find_map(|ev: &SessionEvent| match ev {
            SessionEvent::ApprovalRequired { approval, .. } => {
                Some(approval.get_approval_id().clone())
            }
            _ => None,
        })
        .expect("expected deny ApprovalRequired");
    let deny_events: Vec<SessionEvent> = ctrl
        .resolve_approval(&deny_id, false, false, false)
        .expect("deny approval");
    assert!(deny_events.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::ApprovalResolved {
            approved: false,
            ..
        }
    )));
    assert!(!ws.join("denied.txt").exists());
    assert_eq!(ctrl.status_snapshot().get_pending_approval_count(), 0);
    let initial_sb: SandboxMode = ctrl.engine().sandbox_engine().policy().get_mode();
    assert_eq!(initial_sb, SandboxMode::WorkspaceWrite);
    let _: Vec<SessionEvent> = ctrl
        .submit_input("Attempt one-shot sandbox bypass write")
        .expect("submit bypass prompt");
    let bypass_pause: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    let bypass_id: String = bypass_pause
        .iter()
        .find_map(|ev: &SessionEvent| match ev {
            SessionEvent::ApprovalRequired { approval, .. } => {
                Some(approval.get_approval_id().clone())
            }
            _ => None,
        })
        .expect("expected bypass ApprovalRequired");
    let _: Vec<SessionEvent> = ctrl
        .resolve_approval(&bypass_id, true, false, true)
        .expect("approve with one-shot bypass");
    assert_eq!(
        ctrl.engine().sandbox_engine().policy().get_mode(),
        initial_sb
    );
    let done_events: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    assert!(done_events.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnCompleted {
            assistant_markdown,
            ..
        } if assistant_markdown.contains("Escalated write done.")
    )));
    assert_eq!(
        fs::read_to_string(ws.join("escalated.txt")).expect("read escalated file"),
        "one-shot-ok"
    );
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn e2e_yolo_approval_escalation_restores_pre_yolo_sandbox_on_exit() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let ws: PathBuf = env::temp_dir().join(format!("euv-session-yolo-sb-{nanos}"));
    fs::create_dir_all(&ws).expect("create ws");
    let write_call: Vec<String> = vec![
        "data: {\"id\":\"cmpl-y1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_y1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"yolo_esc.txt\\\",\\\"content\\\":\\\"ok\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"cmpl-y1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let done_resp: Vec<String> = vec![
        "data: {\"id\":\"cmpl-y2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Done in YOLO.\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, _, server_handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_openai_sse_server(vec![write_call, done_resp], 0);
    let mut opts: SessionBootOptions = SessionBootOptions::isolated_memory(ws.clone());
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AskAlways));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot controller");
    assert_eq!(
        ctrl.engine().sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "mock-yolo-sb".to_string(),
        "Mock YOLO".to_string(),
        ProviderWireApi::OpenAiChat,
        base_url,
        "sk-mock-yolo".to_string(),
        "gpt-mock".to_string(),
    );
    ctrl.upsert_local_model_profile(profile, true)
        .expect("upsert profile");
    let _: Vec<SessionEvent> = ctrl
        .submit_input("Create yolo_esc.txt")
        .expect("submit prompt");
    let pause_events: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    let approval_id: String = pause_events
        .iter()
        .find_map(|ev: &SessionEvent| match ev {
            SessionEvent::ApprovalRequired { approval, .. } => {
                Some(approval.get_approval_id().clone())
            }
            _ => None,
        })
        .expect("expected ApprovalRequired");
    let _: Vec<SessionEvent> = ctrl
        .resolve_approval(&approval_id, true, true, false)
        .expect("resolve with switch_to_yolo");
    assert_eq!(
        ctrl.engine().sandbox_engine().policy().get_mode(),
        SandboxMode::FullAccess
    );
    let _: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    assert_eq!(
        fs::read_to_string(ws.join("yolo_esc.txt")).expect("read yolo_esc.txt"),
        "ok"
    );
    let _: Vec<SessionEvent> = ctrl.set_permission_mode(PermissionMode::AskAlways);
    assert_eq!(
        ctrl.engine().sandbox_engine().policy().get_mode(),
        SandboxMode::WorkspaceWrite
    );
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn e2e_reasoning_tool_calls_queued_followup_failed_turn_retry_and_remote_forwarding() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-session-rich-{nanos}"));
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&ws).expect("create ws");
    fs::write(ws.join("info.txt"), "hello-from-disk").expect("write info");
    let turn1_read: Vec<String> = vec![
        "data: {\"id\":\"r1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"Need to inspect info.txt.\",\"tool_calls\":[{\"index\":0,\"id\":\"call_r1\",\"type\":\"function\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"info.txt\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"r1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":30,\"completion_tokens\":10}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let turn1_finish: Vec<String> = vec![
        "data: {\"id\":\"r2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"Read complete.\",\"content\":\"Read ok.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":50,\"completion_tokens\":6}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let queued_reply: Vec<String> = vec![
        "data: {\"id\":\"r3\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Queued turn answered.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":20,\"completion_tokens\":5}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let retry_reply: Vec<String> = vec![
        "data: {\"id\":\"r4\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Retry succeeded.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":25,\"completion_tokens\":5}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, _, server_handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_openai_sse_server(
            vec![turn1_read, turn1_finish, queued_reply, retry_reply],
            15,
        );
    let mut opts: SessionBootOptions = SessionBootOptions::isolated_memory(ws.clone());
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AutoSafe));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot controller");
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "mock-rich".to_string(),
        "Mock Rich".to_string(),
        ProviderWireApi::OpenAiChat,
        base_url,
        "sk-rich-secret".to_string(),
        "gpt-rich".to_string(),
    );
    ctrl.upsert_local_model_profile(profile, true)
        .expect("upsert rich");
    let _: Vec<SessionEvent> = ctrl
        .submit_input("Read info.txt please")
        .expect("submit read");
    let queued_ev: Vec<SessionEvent> = ctrl
        .submit_prompt("Follow up after read", Vec::new())
        .expect("queue followup");
    assert!(queued_ev.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::Notice { message, .. } if message.contains("Queued follow-up prompt")
    )));
    let mut collected: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    let second_events: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    collected.extend(second_events);
    assert!(
        collected
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::ReasoningDelta { .. }))
    );
    assert!(
        collected
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::CallStarted { .. }))
    );
    assert!(
        collected
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::CallFinished { .. }))
    );
    assert!(collected.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnCompleted {
            assistant_markdown,
            ..
        } if assistant_markdown.contains("Queued turn answered.")
    )));
    let err_listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind error server");
    let err_addr: SocketAddr = err_listener.local_addr().expect("err addr");
    let err_handle: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = err_listener.accept() {
            let _: String = read_http_request(&mut stream);
            let resp: &str = "HTTP/1.1 500 Internal Server Error\r\nContent-Type: text/plain\r\nContent-Length: 13\r\nConnection: close\r\n\r\nupstream boom";
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let fail_prof: ModelProviderProfile = ModelProviderProfile::new(
        "mock-fail".to_string(),
        "Mock Fail".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{err_addr}/v1"),
        "sk-fail".to_string(),
        "gpt-fail".to_string(),
    );
    ctrl.upsert_local_model_profile(fail_prof, true)
        .expect("upsert fail");
    let _: Vec<SessionEvent> = ctrl
        .submit_input("Trigger upstream 500")
        .expect("submit fail");
    let fail_events: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    assert!(
        fail_events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::TurnFailed { .. }))
    );
    let active_tid: String = ctrl.active_thread_id().to_string();
    assert!(
        ctrl.turn_orchestrator()
            .failed_checkpoint(&active_tid)
            .is_some()
    );
    let _: Result<(), Box<dyn Any + Send>> = err_handle.join();
    let _: Vec<SessionEvent> = ctrl.select_local_model("mock-rich").expect("back to rich");
    let retry_start: Vec<SessionEvent> = ctrl.retry_failed_turn(None).expect("retry failed turn");
    assert!(
        retry_start
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::TurnStarted { .. }))
    );
    let retry_done: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    assert!(retry_done.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnCompleted {
            assistant_markdown,
            ..
        } if assistant_markdown.contains("Retry succeeded.")
    )));
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let remote_resp_1: Vec<String> = vec![
        "data: {\"id\":\"rem1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Remote host model reply.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":4}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let remote_resp_2: Vec<String> = vec![
        "data: {\"id\":\"rem2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Ephemeral forwarded reply.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":4}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (rem_llm_url, _, rem_llm_handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_openai_sse_server(vec![remote_resp_1, remote_resp_2], 0);
    let mut host_ctrl: AgentSessionController =
        AgentSessionController::boot(SessionBootOptions::isolated_memory(ws.clone()))
            .expect("boot host");
    let host_model: ModelProviderProfile = ModelProviderProfile::new(
        "host-llm".to_string(),
        "Host LLM".to_string(),
        ProviderWireApi::OpenAiChat,
        rem_llm_url.clone(),
        "sk-host-llm".to_string(),
        "gpt-host-llm".to_string(),
    );
    host_ctrl
        .upsert_local_model_profile(host_model, true)
        .expect("upsert host llm");
    let host_cfg: LocalHostStartConfig = LocalHostStartConfig::new(
        "127.0.0.1:0".to_string(),
        "rem-tok-e2e-99".to_string(),
        "host-llm".to_string(),
        PermissionMode::AutoSafe,
    );
    let host_engine: AgentRuntimeEngine = host_ctrl.engine().clone();
    let host_reg: Arc<RwLock<PluginRegistry>> = Arc::clone(host_ctrl.plugin_registry());
    let host_bb: CoordinationBlackboard = host_ctrl.blackboard().clone();
    let host_models: ModelConfigStore = host_ctrl.config_bundle().get_models().clone();
    let host_vault: SecretVaultStore = host_ctrl.secrets_vault().clone();
    let host_ep: String = host_ctrl
        .remote_coordinator_mut()
        .start_local_host(
            host_engine,
            host_reg,
            host_bb,
            &host_models,
            &host_vault,
            host_cfg,
        )
        .expect("start host bridge");
    let pair_uri: String = PeerPairingPayload::new(
        1,
        "pc-e2e-rem".to_string(),
        "Remote E2E Host".to_string(),
        host_ep,
        "rem-tok-e2e-99".to_string(),
        "ws".to_string(),
    )
    .to_unified_pair_uri();
    let paired: PairedPcProfile = ctrl
        .remote_coordinator_mut()
        .pair_from_uri(&pair_uri)
        .expect("pair remote");
    let _: Vec<SessionEvent> = ctrl
        .select_remote_model(paired.get_id(), "host-llm")
        .expect("select remote host model");
    let rem_start: Vec<SessionEvent> = ctrl
        .submit_input("Run on remote host model")
        .expect("submit remote host turn");
    assert!(rem_start.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnStarted {
            is_remote: true,
            ..
        }
    )));
    let rem_done: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    assert!(rem_done.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnCompleted {
            assistant_markdown,
            ..
        } if assistant_markdown.contains("Remote host model reply.")
    )));
    let local_eph_prof: ModelProviderProfile = ModelProviderProfile::new(
        "local-eph-llm".to_string(),
        "Local Ephemeral LLM".to_string(),
        ProviderWireApi::OpenAiChat,
        rem_llm_url,
        "sk-local-ephemeral-e2e".to_string(),
        "gpt-local-eph".to_string(),
    );
    ctrl.upsert_local_model_profile(local_eph_prof, true)
        .expect("upsert local eph");
    let eph_start: Vec<SessionEvent> = ctrl
        .submit_input("Run local model forwarded to remote host")
        .expect("submit ephemeral turn");
    assert!(eph_start.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnStarted {
            is_remote: true,
            ..
        }
    )));
    let eph_done: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    assert!(eph_done.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnCompleted {
            assistant_markdown,
            ..
        } if assistant_markdown.contains("Ephemeral forwarded reply.")
    )));
    assert!(
        eph_done
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::EphemeralLeaseRevoked { .. }))
    );
    let _: bool = host_ctrl.remote_coordinator_mut().stop_local_host();
    let _: Result<(), Box<dyn Any + Send>> = rem_llm_handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn approval_coordinator_format_outcomes_plugin_dispatch_and_controller_lifecycle_coverage() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-sess-appr-cov-{nanos}"));
    let cfg_dir: PathBuf = root.join("cfg");
    let ws_dir: PathBuf = root.join("ws");
    fs::create_dir_all(&cfg_dir).expect("cfg");
    fs::create_dir_all(&ws_dir).expect("ws");
    let mut opts: SessionBootOptions = SessionBootOptions::new(
        PersistentStoragePaths::from_config_dir(&cfg_dir),
        ws_dir.clone(),
    );
    let _: &mut SessionBootOptions = opts
        .set_user_home(None)
        .set_permission_mode_override(Some(PermissionMode::AskAlways))
        .set_model_profile_override(Some("custom-prof".to_string()));
    let mut ctrl: AgentSessionController = AgentSessionController::boot(opts).expect("boot");
    let t1: String = ctrl.active_thread_id().to_string();
    assert!(ctrl.switch_thread("missing-tid").is_err());
    assert!(ctrl.delete_thread("missing-tid").is_err());
    assert!(ctrl.delete_thread(&t1).is_err());
    let t2: String = ctrl.create_thread(Some("Second Thread"));
    ctrl.switch_thread(&t2).expect("switch t2");
    if let Some(th) = ctrl.active_thread_mut() {
        th.get_mut_messages().push(ConversationMessage::new(
            "m-clear-1".to_string(),
            ConversationRole::User,
            "You".to_string(),
            "12:00".to_string(),
            "hello".to_string(),
        ));
    }
    let cleared_snap: Option<SessionSnapshotSummary> = ctrl.clear_active_thread().expect("clear");
    assert!(cleared_snap.is_some());
    ctrl.delete_thread(&t2).expect("delete t2");
    assert_eq!(ctrl.active_thread_id(), t1.as_str());
    if let Some(th) = ctrl.active_thread_mut() {
        let _: &mut ConversationThread = th.set_model_source(ThreadModelSource::Remote {
            pc_id: "pc-missing".to_string(),
            profile_id: "rem-prof".to_string(),
        });
    }
    let rem_snap: SessionStatusSnapshot = ctrl.status_snapshot();
    assert_eq!(rem_snap.get_active_model_profile_id(), "rem-prof");
    let mut gate_thread: ConversationThread = ConversationThread::new(
        "t-appr".to_string(),
        "Approval Thread".to_string(),
        "12:01".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let top_gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-top".to_string(),
        title: "Approve command".to_string(),
        command_or_path: "echo hi".to_string(),
        risk_summary: "needs check".to_string(),
        allow_yolo_shortcut: true,
    };
    let msg_gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-msg".to_string(),
        title: "Approve write".to_string(),
        command_or_path: "out.txt".to_string(),
        risk_summary: "write".to_string(),
        allow_yolo_shortcut: false,
    };
    gate_thread.get_mut_dynamic_blocks().push(top_gate);
    let _: Option<Vec<DynamicUiBlock>> = gate_thread
        .get_mut_message_blocks()
        .insert("m-g1".to_string(), vec![msg_gate]);
    assert!(thread_has_approval_gate(&gate_thread, "apr-top"));
    assert!(thread_has_approval_gate(&gate_thread, "apr-msg"));
    assert!(!thread_has_approval_gate(&gate_thread, "apr-none"));
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-fmt-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "run_command".to_string(),
        "{}".to_string(),
        AgentCallStatus::Running,
    );
    let _: &mut AgentCallRecord = call_rec.set_message_id("m-g1".to_string());
    gate_thread.get_mut_call_records().push(call_rec);
    let mut pending_meta: LlmPendingApproval = LlmPendingApproval::default();
    let _: &mut LlmPendingApproval = pending_meta
        .set_approval_id("apr-top".to_string())
        .set_tool_call_id("call-fmt-1".to_string())
        .set_tool_name("run_command".to_string())
        .set_command_or_path("echo hi".to_string())
        .set_reason("confirm".to_string());
    let mut cmd_ok: CommandExecutionOutcome = CommandExecutionOutcome::default();
    let _: &mut CommandExecutionOutcome = cmd_ok
        .set_verdict(PermissionVerdict::Allow)
        .set_exit_code(0)
        .set_stdout("ok".to_string());
    let (j1, _): (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        true,
        AgentRpcResponse::CommandResult(cmd_ok.clone()),
    );
    assert!(!j1.is_empty());
    let (j1_deny, _): (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        false,
        AgentRpcResponse::CommandResult(cmd_ok),
    );
    assert!(j1_deny.contains("denied"));
    let mut fw_ok: FileWriteOutcome = FileWriteOutcome::default();
    let _: &mut FileWriteOutcome = fw_ok.set_verdict(PermissionVerdict::Allow);
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        true,
        AgentRpcResponse::FileWriteResult(fw_ok.clone()),
    );
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        false,
        AgentRpcResponse::FileWriteResult(fw_ok),
    );
    let preview: FilePreviewPayload = FilePreviewPayload::default();
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        true,
        AgentRpcResponse::FilePreview(preview.clone()),
    );
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        false,
        AgentRpcResponse::FilePreview(preview),
    );
    let dir_tree: FileTreeNode = FileTreeNode::default();
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        true,
        AgentRpcResponse::DirectoryTree(dir_tree.clone()),
    );
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        false,
        AgentRpcResponse::DirectoryTree(dir_tree),
    );
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        true,
        AgentRpcResponse::Error {
            code: "ERR".to_string(),
            message: "boom".to_string(),
        },
    );
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        false,
        AgentRpcResponse::Error {
            code: "ERR".to_string(),
            message: "boom".to_string(),
        },
    );
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        true,
        AgentRpcResponse::Pong {
            timestamp: "12:02".to_string(),
        },
    );
    let _: (String, String) = format_approval_rpc_response(
        Some(&mut gate_thread),
        Some(&pending_meta),
        false,
        AgentRpcResponse::Pong {
            timestamp: "12:02".to_string(),
        },
    );
    let mut coord: ApprovalCoordinator = ApprovalCoordinator::new();
    let empty_state: PendingToolResumeState =
        PendingToolResumeState::new("   ".to_string(), Vec::new(), Vec::new());
    coord.register_suspended_turn(empty_state);
    assert!(coord.pending_approvals_for_thread("t-appr").is_empty());
    let mut p1: LlmPendingApproval = LlmPendingApproval::default();
    let _: &mut LlmPendingApproval = p1
        .set_approval_id("apr-top".to_string())
        .set_tool_call_id("tc-1".to_string())
        .set_tool_name("run_command".to_string());
    let mut p2: LlmPendingApproval = LlmPendingApproval::default();
    let _: &mut LlmPendingApproval = p2
        .set_approval_id("apr-msg".to_string())
        .set_tool_call_id("tc-2".to_string())
        .set_tool_name("write_file".to_string());
    let mut p3: LlmPendingApproval = LlmPendingApproval::default();
    let _: &mut LlmPendingApproval = p3
        .set_approval_id("apr-third".to_string())
        .set_tool_call_id("tc-3".to_string())
        .set_tool_name("read_file".to_string());
    let resume_st: PendingToolResumeState = PendingToolResumeState::new(
        "t-appr".to_string(),
        vec![LlmChatMessage::new(
            LlmMessageRole::User,
            "do work".to_string(),
        )],
        vec![p1, p2, p3],
    );
    coord.register_suspended_turn(resume_st);
    assert_eq!(coord.pending_approvals_for_thread("t-appr").len(), 3);
    let mut threads_arr: Vec<ConversationThread> = vec![gate_thread];
    let not_found: ApprovalResolutionOutcome = coord
        .resolve_approval(
            "apr-unknown",
            (true, false, false),
            ctrl.engine(),
            None,
            &mut threads_arr,
        )
        .expect("not found outcome");
    assert!(matches!(not_found, ApprovalResolutionOutcome::NotFound));
    let still_wait: ApprovalResolutionOutcome = coord
        .resolve_approval(
            "apr-top",
            (true, false, true),
            ctrl.engine(),
            None,
            &mut threads_arr,
        )
        .expect("bypass approve");
    assert!(matches!(
        still_wait,
        ApprovalResolutionOutcome::StillWaiting { remaining: 2, .. }
    ));
    let denied_one: ApprovalResolutionOutcome = coord
        .resolve_approval(
            "apr-msg",
            (false, false, false),
            ctrl.engine(),
            None,
            &mut threads_arr,
        )
        .expect("deny one");
    assert!(matches!(
        denied_one,
        ApprovalResolutionOutcome::Denied { .. }
    ));
    let dead_peer: PairedPcProfile = PairedPcProfile::new(
        "pc-dead".to_string(),
        "Dead Peer".to_string(),
        "http://127.0.0.1:9".to_string(),
        "tok".to_string(),
        "ws".to_string(),
        "gpt-mock".to_string(),
    );
    let ready_res: ApprovalResolutionOutcome = coord
        .resolve_approval(
            "apr-third",
            (true, false, false),
            ctrl.engine(),
            Some(&dead_peer),
            &mut threads_arr,
        )
        .expect("remote error still resumes");
    assert!(matches!(
        ready_res,
        ApprovalResolutionOutcome::ReadyToResume { .. }
    ));
    let engine_only_resp: AgentRpcResponse =
        ctrl.engine().dispatch_rpc(AgentRpcRequest::ExecuteCommand {
            command: "echo engine-pending".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "test".to_string(),
        });
    assert!(matches!(
        engine_only_resp,
        AgentRpcResponse::CommandResult(_)
    ));
    if let Some(eng_appr) = ctrl
        .engine()
        .permission_policy_snapshot()
        .get_pending()
        .first()
        .cloned()
    {
        let eng_res: ApprovalResolutionOutcome = coord
            .resolve_approval(
                eng_appr.get_id(),
                (true, false, false),
                ctrl.engine(),
                None,
                &mut threads_arr,
            )
            .expect("resolve engine-only approval");
        assert!(matches!(
            eng_res,
            ApprovalResolutionOutcome::StillWaiting { remaining: 0, .. }
        ));
    }
    let cu_req: PluginToolCallRequest =
        PluginToolCallRequest::new("computer_use_list_windows".to_string(), "{}".to_string());
    let _: Option<PluginToolCallResult> =
        dispatch_shared_plugin_tool(ctrl.plugin_registry(), &cu_req);
    let unknown_plugin_req: PluginToolCallRequest =
        PluginToolCallRequest::new("nonexistent_plugin_tool_xyz".to_string(), "{}".to_string());
    assert!(dispatch_shared_plugin_tool(ctrl.plugin_registry(), &unknown_plugin_req).is_none());
    let empty_model_slot: Arc<RwLock<Option<ModelProviderProfile>>> = Arc::new(RwLock::new(None));
    let pc_exec: RemoteChatExecutor = build_pc_remote_chat_executor(
        ctrl.engine().clone(),
        Arc::clone(ctrl.plugin_registry()),
        ctrl.blackboard().clone(),
        empty_model_slot,
    );
    let remote_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
        "t-rem-empty".to_string(),
        vec![LlmChatMessage::new(LlmMessageRole::User, "hi".to_string())],
        PermissionMode::Yolo,
        None,
        TaskCharter::default(),
        10,
        80,
    );
    let saw_no_model_err: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let saw_bg: Arc<AtomicBool> = Arc::clone(&saw_no_model_err);
    pc_exec(
        remote_req,
        None,
        Arc::new(AtomicBool::new(false)),
        Box::new(move |ev: RemoteStreamEvent| -> bool {
            if matches!(ev, RemoteStreamEvent::Completed(ref res) if res.is_err()) {
                saw_bg.store(true, Ordering::SeqCst);
            }
            true
        }),
    );
    assert!(saw_no_model_err.load(Ordering::SeqCst));
    let mut orch: TurnOrchestrator = TurnOrchestrator::new();
    let missing_peer_req: TurnDispatchRequest = TurnDispatchRequest::new(
        "t-rem-miss".to_string(),
        Vec::new(),
        ModelProviderProfile::default(),
        PermissionMode::AutoSafe,
        ws_dir.clone(),
    );
    assert!(orch.spawn_remote_turn(missing_peer_req).is_err());
    let mut cp: FailedTurnResumeCheckpoint = FailedTurnResumeCheckpoint::default();
    let _: &mut FailedTurnResumeCheckpoint = cp.set_checkpoint_convo(vec![
        LlmChatMessage::new(LlmMessageRole::User, "first".to_string()),
        LlmChatMessage::new(LlmMessageRole::Assistant, "partial".to_string()),
    ]);
    let resumed_cp: Vec<LlmChatMessage> =
        TurnOrchestrator::build_retry_resume_history(Some(&cp), &[], &BTreeMap::new(), "fb");
    assert!(resumed_cp.len() >= 3);
    let preserved_asst: Vec<ConversationMessage> = vec![
        ConversationMessage::new(
            "m-u1".to_string(),
            ConversationRole::User,
            "You".to_string(),
            "12:00".to_string(),
            "ask".to_string(),
        ),
        ConversationMessage::new(
            "m-a1".to_string(),
            ConversationRole::Assistant,
            "AI".to_string(),
            "12:01".to_string(),
            "partial".to_string(),
        ),
    ];
    let resumed_asst: Vec<LlmChatMessage> = TurnOrchestrator::build_retry_resume_history(
        None,
        &preserved_asst,
        &BTreeMap::new(),
        "fallback",
    );
    assert!(resumed_asst.len() >= 3);
    let resumed_usr: Vec<LlmChatMessage> = TurnOrchestrator::build_retry_resume_history(
        None,
        &preserved_asst[..1],
        &BTreeMap::new(),
        "fallback prompt",
    );
    assert!(!resumed_usr.is_empty());
    let mut turn_threads: Vec<ConversationThread> = vec![ConversationThread::new(
        "t-commit-cov".to_string(),
        "Commit Cov".to_string(),
        "12:10".to_string(),
        Vec::new(),
        Vec::new(),
    )];
    let mut turn_subagents: SubagentTreeCoordinator = SubagentTreeCoordinator::new();
    let mut turn_approvals: ApprovalCoordinator = ApprovalCoordinator::new();
    let mut turn_remote: RemotePeerCoordinator = RemotePeerCoordinator::new();
    let mut turn_analytics: AnalyticsStore = ctrl.analytics_store().clone();
    let mut turn_progress: TurnLiveProgress = TurnLiveProgress::default();
    let _: &mut TurnLiveProgress = turn_progress
        .set_model_id("fallback-model".to_string())
        .set_provider_name(String::new())
        .set_streaming_text("Live text fallback".to_string())
        .set_streaming_reasoning("Live reasoning fallback".to_string());
    let callout_blk: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Heads up".to_string(),
        description: "Duplicate check".to_string(),
        tone: DynamicTone::Neutral,
    };
    turn_progress
        .get_mut_mounted_blocks()
        .push(callout_blk.clone());
    let mut empty_tool_pending: LlmPendingApproval = LlmPendingApproval::default();
    let _: &mut LlmPendingApproval = empty_tool_pending
        .set_approval_id("apr-commit-1".to_string())
        .set_tool_name(String::new())
        .set_command_or_path("echo 1".to_string())
        .set_reason("confirm".to_string());
    let mut turn_result: LlmAgentTurnResult = LlmAgentTurnResult::default();
    let _: &mut LlmAgentTurnResult = turn_result
        .set_assistant_markdown(String::new())
        .set_reasoning_content(String::new())
        .set_model_id(String::new())
        .set_dynamic_blocks(vec![callout_blk])
        .set_pending_approvals(vec![empty_tool_pending])
        .set_updated_charter(Some(Box::new(TaskCharter::default())))
        .set_committed_prompt_snapshot(Some(Box::new(FrozenPromptSnapshot::default())));
    let mut commit_events: Vec<SessionEvent> = Vec::new();
    let _: Option<(String, String)> = commit_completed_turn(
        "t-commit-cov",
        turn_progress,
        turn_result,
        &mut (
            &mut turn_threads,
            &mut turn_subagents,
            &mut turn_approvals,
            &mut turn_remote,
            &mut turn_analytics,
            ctrl.subagent_scheduler(),
        ),
        ("m-commit-1", "12:11"),
        &mut commit_events,
    );
    assert!(
        commit_events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::ApprovalRequired { .. }))
    );
    let mut fail_progress: TurnLiveProgress = TurnLiveProgress::default();
    let _: &mut TurnLiveProgress =
        fail_progress.set_streaming_text("Partial output before crash".to_string());
    let mut fail_checkpoints: BTreeMap<String, FailedTurnResumeCheckpoint> = BTreeMap::new();
    let mut fail_events: Vec<SessionEvent> = Vec::new();
    commit_failed_turn(
        "t-commit-cov",
        fail_progress,
        ("upstream crashed".to_string(), 3),
        &mut (
            &mut turn_threads,
            &mut turn_subagents,
            &mut turn_approvals,
            &mut turn_remote,
            &mut turn_analytics,
            ctrl.subagent_scheduler(),
        ),
        ("m-part-1", "m-err-1", "12:12"),
        &mut fail_checkpoints,
        &mut fail_events,
    );
    assert!(fail_events.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnFailed {
            resumable: true,
            ..
        }
    )));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn e2e_subagent_lifecycle_and_dynamic_ui_events_flow_through_turn_manager() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let ws: PathBuf = env::temp_dir().join(format!("euv-session-sub-ui-{nanos}"));
    fs::create_dir_all(&ws).expect("create ws");
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind sub ui server");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let srv_handle: JoinHandle<()> = spawn(move || {
        let mut parent_turns: usize = 0;
        for _ in 0..3_usize {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let req_text: String = read_http_request(&mut stream);
            let sse_frames: Vec<&str> = if req_text.contains("Audit subagent task") {
                vec![
                    "data: {\"id\":\"sub-1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Subagent verified clean.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":30,\"completion_tokens\":9}}\n\n",
                    "data: [DONE]\n\n",
                ]
            } else if parent_turns == 0 {
                parent_turns += 1;
                vec![
                    "data: {\"id\":\"p-1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_ui_1\",\"type\":\"function\",\"function\":{\"name\":\"render_euv_ui\",\"arguments\":\"{\\\"openui\\\":\\\"title = \\\\\\\"Live Status\\\\\\\"\\\\nroot = Column([Heading(\\\\\\\"OK\\\\\\\", 2)])\\\"}\"}},{\"index\":1,\"id\":\"call_sub_1\",\"type\":\"function\",\"function\":{\"name\":\"spawn_subagent\",\"arguments\":\"{\\\"task\\\":\\\"Audit subagent task\\\",\\\"name\\\":\\\"auditor\\\",\\\"max_rounds\\\":2}\"}}]},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"p-1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":70,\"completion_tokens\":22}}\n\n",
                    "data: [DONE]\n\n",
                ]
            } else {
                vec![
                    "data: {\"id\":\"p-2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Mounted UI and finished subagent audit.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":90,\"completion_tokens\":14}}\n\n",
                    "data: [DONE]\n\n",
                ]
            };
            let header: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
            if stream.write_all(header.as_bytes()).is_err() {
                break;
            }
            for frame in sse_frames.iter() {
                if stream.write_all(frame.as_bytes()).is_err() {
                    break;
                }
                let _: Result<(), io::Error> = stream.flush();
            }
        }
    });
    let mut opts: SessionBootOptions = SessionBootOptions::isolated_memory(ws.clone());
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AutoSafe));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot controller");
    let profile: ModelProviderProfile = ModelProviderProfile::new(
        "mock-sub-ui".to_string(),
        "Mock Sub UI".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-mock-sub-ui".to_string(),
        "gpt-mock-sub".to_string(),
    );
    ctrl.upsert_local_model_profile(profile, true)
        .expect("upsert profile");
    let _: Vec<SessionEvent> = ctrl
        .submit_input("Render status UI and run subagent audit")
        .expect("submit");
    let events: Vec<SessionEvent> = wait_until_terminal(&mut ctrl, 10);
    let _: Result<(), Box<dyn Any + Send>> = srv_handle.join();
    assert!(
        events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::DynamicUiMounted { .. })),
        "expected DynamicUiMounted event, got {events:?}"
    );
    assert!(
        events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::SubagentStarted { .. })),
        "expected SubagentStarted event, got {events:?}"
    );
    assert!(
        events.iter().any(|ev: &SessionEvent| matches!(
            ev,
            SessionEvent::SubagentFinished {
                succeeded: true,
                ..
            }
        )),
        "expected SubagentFinished event, got {events:?}"
    );
    assert!(
        events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::TurnCompleted { .. }))
    );
    assert!(ctrl.threads().len() >= 2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
