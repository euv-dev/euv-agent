use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn read_http_req(stream: &mut TcpStream) -> String {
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
fn spawn_mock_sse_server(
    responses: Vec<Vec<String>>,
) -> (String, Arc<AtomicUsize>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind mock sse");
    let addr: SocketAddr = listener.local_addr().expect("mock addr");
    let calls: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let calls_bg: Arc<AtomicUsize> = Arc::clone(&calls);
    let handle: JoinHandle<()> = spawn(move || {
        for chunks in responses.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _: String = read_http_req(&mut stream);
            let _: usize = calls_bg.fetch_add(1, Ordering::SeqCst);
            let header: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
            if stream.write_all(header.as_bytes()).is_err() {
                break;
            }
            for frame in chunks.iter() {
                if stream.write_all(frame.as_bytes()).is_err() {
                    break;
                }
                let _: Result<(), io::Error> = stream.flush();
                sleep(Duration::from_millis(2));
            }
        }
    });
    (format!("http://{addr}/v1"), calls, handle)
}

#[cfg(not(target_arch = "wasm32"))]
fn setup_mock_model(cfg_dir: &Path, ws_dir: &Path, base_url: &str) {
    let mut stdin: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let code: i32 = CliApp::run_with_io(
        vec![
            "models".to_string(),
            "add".to_string(),
            base_url.to_string(),
            "gpt-mock".to_string(),
            "sk-mock-e2e".to_string(),
            "--wire-api".to_string(),
            "openai_chat".to_string(),
            "--config-dir".to_string(),
            cfg_dir.to_string_lossy().into_owned(),
            "--workspace".to_string(),
            ws_dir.to_string_lossy().into_owned(),
        ],
        &mut stdin,
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(
        code,
        EXIT_OK,
        "setup model stderr: {}",
        String::from_utf8_lossy(&stderr)
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn one_shot_run_json_and_stream_json_against_mock_openai_sse_server() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-sse-{nanos}"));
    let cfg: PathBuf = root.join("cfg");
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&cfg).expect("cfg");
    fs::create_dir_all(&ws).expect("ws");
    let resp1: Vec<String> = vec![
        "data: {\"id\":\"c1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hello \"},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"c1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"from CLI!\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":4}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let resp2: Vec<String> = vec![
        "data: {\"id\":\"c2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Streamed \"},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"c2\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"NDJSON!\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":5}}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, calls, handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_sse_server(vec![resp1, resp2]);
    setup_mock_model(&cfg, &ws, &base_url);
    let cfg_s: String = cfg.to_string_lossy().into_owned();
    let ws_s: String = ws.to_string_lossy().into_owned();
    let mut stdin_empty: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut stdout_json: Vec<u8> = Vec::new();
    let mut stderr_json: Vec<u8> = Vec::new();
    let code_json: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--json".to_string(),
            "Say hello".to_string(),
        ],
        &mut stdin_empty,
        &mut stdout_json,
        &mut stderr_json,
    );
    assert_eq!(
        code_json,
        EXIT_OK,
        "json run err: {}",
        String::from_utf8_lossy(&stderr_json)
    );
    let parsed_json: Value =
        from_str::<Value>(&String::from_utf8_lossy(&stdout_json)).expect("valid json output");
    assert_eq!(parsed_json["ok"].as_bool(), Some(true));
    assert!(parsed_json["thread_id"].as_str().is_some());
    assert!(
        parsed_json["content"]
            .as_str()
            .unwrap_or("")
            .contains("Hello from CLI!")
    );
    assert!(parsed_json["events"].as_array().is_some());
    let mut stdin_pipe: Cursor<Vec<u8>> = Cursor::new(b"Stream via stdin".to_vec());
    let mut stdout_ndjson: Vec<u8> = Vec::new();
    let mut stderr_ndjson: Vec<u8> = Vec::new();
    let code_stream: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s,
            "--workspace".to_string(),
            ws_s,
            "--stream-json".to_string(),
            "-p".to_string(),
            "-".to_string(),
        ],
        &mut stdin_pipe,
        &mut stdout_ndjson,
        &mut stderr_ndjson,
    );
    assert_eq!(
        code_stream,
        EXIT_OK,
        "stream err: {}",
        String::from_utf8_lossy(&stderr_ndjson)
    );
    let ndjson_text: String = String::from_utf8_lossy(&stdout_ndjson).into_owned();
    let mut parsed_events: Vec<SessionEvent> = Vec::new();
    for line in ndjson_text.lines().filter(|l: &&str| !l.trim().is_empty()) {
        let ev: SessionEvent = from_str::<SessionEvent>(line).expect("valid NDJSON SessionEvent");
        parsed_events.push(ev);
    }
    assert!(
        parsed_events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::TurnStarted { .. }))
    );
    assert!(
        parsed_events
            .iter()
            .any(|ev: &SessionEvent| matches!(ev, SessionEvent::TextDelta { .. }))
    );
    assert!(parsed_events.iter().any(|ev: &SessionEvent| matches!(
        ev,
        SessionEvent::TurnCompleted {
            assistant_markdown,
            ..
        } if assistant_markdown.contains("Streamed NDJSON!")
    )));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn interactive_repl_slash_commands_persist_threads_across_invocations() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-repl-{nanos}"));
    let cfg: PathBuf = root.join("cfg");
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&cfg).expect("cfg");
    fs::create_dir_all(&ws).expect("ws");
    let cfg_s: String = cfg.to_string_lossy().into_owned();
    let ws_s: String = ws.to_string_lossy().into_owned();
    let repl_script: &[u8] = b"/status\n/yolo on\n/new\n/exit\n";
    let mut stdin1: Cursor<Vec<u8>> = Cursor::new(repl_script.to_vec());
    let mut stdout1: Vec<u8> = Vec::new();
    let mut stderr1: Vec<u8> = Vec::new();
    let code1: i32 = CliApp::run_with_io(
        vec![
            "chat".to_string(),
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--no-color".to_string(),
        ],
        &mut stdin1,
        &mut stdout1,
        &mut stderr1,
    );
    assert_eq!(
        code1,
        EXIT_OK,
        "repl1 stderr: {}",
        String::from_utf8_lossy(&stderr1)
    );
    let out1: String = String::from_utf8_lossy(&stdout1).into_owned();
    assert!(out1.contains("Workspace:"));
    assert!(out1.contains("YOLO") || out1.contains("Yolo") || out1.contains("yolo"));
    assert!(cfg.join("threads.json").exists());
    let mut stdin2: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut stdout2: Vec<u8> = Vec::new();
    let mut stderr2: Vec<u8> = Vec::new();
    let code2: i32 = CliApp::run_with_io(
        vec![
            "threads".to_string(),
            "list".to_string(),
            "--json".to_string(),
            "--config-dir".to_string(),
            cfg_s,
            "--workspace".to_string(),
            ws_s,
        ],
        &mut stdin2,
        &mut stdout2,
        &mut stderr2,
    );
    assert_eq!(code2, EXIT_OK);
    let parsed: Value =
        from_str::<Value>(&String::from_utf8_lossy(&stdout2)).expect("threads json");
    assert!(parsed["threads"].as_array().expect("threads").len() >= 2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn interactive_approval_approve_deny_non_interactive_and_yolo_flows() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-appr-{nanos}"));
    let cfg: PathBuf = root.join("cfg");
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&cfg).expect("cfg");
    fs::create_dir_all(&ws).expect("ws");
    let write_call_1: Vec<String> = vec![
        "data: {\"id\":\"a1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_a1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"approved.txt\\\",\\\"content\\\":\\\"yes-ok\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"a1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let resumed_1: Vec<String> = vec![
        "data: {\"id\":\"a2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Approved and written.\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let write_call_deny: Vec<String> = vec![
        "data: {\"id\":\"d1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_d1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"denied.txt\\\",\\\"content\\\":\\\"no\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"d1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let write_call_nonint: Vec<String> = vec![
        "data: {\"id\":\"n1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_n1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"nonint.txt\\\",\\\"content\\\":\\\"blocked\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"n1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let write_call_yolo: Vec<String> = vec![
        "data: {\"id\":\"y1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_y1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"yolo.txt\\\",\\\"content\\\":\\\"auto-ok\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"y1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let resumed_yolo: Vec<String> = vec![
        "data: {\"id\":\"y2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"YOLO write done.\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, calls, handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_sse_server(vec![
            write_call_1,
            resumed_1,
            write_call_deny,
            write_call_nonint,
            write_call_yolo,
            resumed_yolo,
        ]);
    setup_mock_model(&cfg, &ws, &base_url);
    let cfg_s: String = cfg.to_string_lossy().into_owned();
    let ws_s: String = ws.to_string_lossy().into_owned();
    let mut in_approve: Cursor<Vec<u8>> = Cursor::new(b"a\n".to_vec());
    let mut out_approve: Vec<u8> = Vec::new();
    let mut err_approve: Vec<u8> = Vec::new();
    let code_approve: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--mode".to_string(),
            "ask".to_string(),
            "Write approved.txt".to_string(),
        ],
        &mut in_approve,
        &mut out_approve,
        &mut err_approve,
    );
    assert_eq!(
        code_approve,
        EXIT_OK,
        "approve err: {}",
        String::from_utf8_lossy(&err_approve)
    );
    assert_eq!(
        fs::read_to_string(ws.join("approved.txt")).expect("read approved.txt"),
        "yes-ok"
    );
    assert!(String::from_utf8_lossy(&out_approve).contains("Approved and written."));
    let mut in_deny: Cursor<Vec<u8>> = Cursor::new(b"d\n".to_vec());
    let mut out_deny: Vec<u8> = Vec::new();
    let mut err_deny: Vec<u8> = Vec::new();
    let code_deny: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--mode".to_string(),
            "ask".to_string(),
            "Write denied.txt".to_string(),
        ],
        &mut in_deny,
        &mut out_deny,
        &mut err_deny,
    );
    assert_eq!(code_deny, EXIT_APPROVAL_REQUIRED);
    assert!(!ws.join("denied.txt").exists());
    let mut in_nonint: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut out_nonint: Vec<u8> = Vec::new();
    let mut err_nonint: Vec<u8> = Vec::new();
    let code_nonint: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--mode".to_string(),
            "ask".to_string(),
            "--non-interactive".to_string(),
            "--json".to_string(),
            "Write nonint.txt".to_string(),
        ],
        &mut in_nonint,
        &mut out_nonint,
        &mut err_nonint,
    );
    assert_eq!(code_nonint, EXIT_APPROVAL_REQUIRED);
    assert!(!ws.join("nonint.txt").exists());
    let nonint_json: Value =
        from_str::<Value>(&String::from_utf8_lossy(&out_nonint)).expect("nonint json");
    assert_eq!(nonint_json["awaiting_approval"].as_bool(), Some(true));
    let mut in_yolo: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut out_yolo: Vec<u8> = Vec::new();
    let mut err_yolo: Vec<u8> = Vec::new();
    let code_yolo: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s,
            "--workspace".to_string(),
            ws_s,
            "--non-interactive".to_string(),
            "--yolo".to_string(),
            "Write yolo.txt".to_string(),
        ],
        &mut in_yolo,
        &mut out_yolo,
        &mut err_yolo,
    );
    assert_eq!(
        code_yolo,
        EXIT_OK,
        "yolo err: {}",
        String::from_utf8_lossy(&err_yolo)
    );
    assert_eq!(
        fs::read_to_string(ws.join("yolo.txt")).expect("read yolo.txt"),
        "auto-ok"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 6);
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cli_thread_flag_with_yolo_targets_requested_thread_without_mutating_previous() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-thread-yolo-{nanos}"));
    let cfg: PathBuf = root.join("cfg");
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&cfg).expect("cfg");
    fs::create_dir_all(&ws).expect("ws");
    let write_call: Vec<String> = vec![
        "data: {\"id\":\"t1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_ty1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"target_thread.txt\\\",\\\"content\\\":\\\"targeted-yolo\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"t1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let done_resp: Vec<String> = vec![
        "data: {\"id\":\"t2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Targeted YOLO done.\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, calls, handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_sse_server(vec![write_call, done_resp]);
    setup_mock_model(&cfg, &ws, &base_url);
    let mut seed_opts: SessionBootOptions =
        SessionBootOptions::new(PersistentStoragePaths::from_config_dir(&cfg), ws.clone());
    let _: &mut SessionBootOptions = seed_opts.set_user_home(None);
    let mut seed_ctrl: AgentSessionController =
        AgentSessionController::boot(seed_opts).expect("seed boot");
    let t1_id: String = seed_ctrl.active_thread_id().to_string();
    let _: Vec<SessionEvent> = seed_ctrl.set_permission_mode(PermissionMode::AskAlways);
    let t2_id: String = seed_ctrl.create_thread(Some("Target Thread"));
    let _: Vec<SessionEvent> = seed_ctrl.set_permission_mode(PermissionMode::AskAlways);
    seed_ctrl.switch_thread(&t1_id).expect("switch back to t1");
    drop(seed_ctrl);
    let mut stdin_buf: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut stdout_buf: Vec<u8> = Vec::new();
    let mut stderr_buf: Vec<u8> = Vec::new();
    let code: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg.to_string_lossy().into_owned(),
            "--workspace".to_string(),
            ws.to_string_lossy().into_owned(),
            "--thread".to_string(),
            t2_id.clone(),
            "--yolo".to_string(),
            "--non-interactive".to_string(),
            "Write target_thread.txt".to_string(),
        ],
        &mut stdin_buf,
        &mut stdout_buf,
        &mut stderr_buf,
    );
    assert_eq!(
        code,
        EXIT_OK,
        "thread yolo stderr: {}",
        String::from_utf8_lossy(&stderr_buf)
    );
    assert_eq!(
        fs::read_to_string(ws.join("target_thread.txt")).expect("read target_thread.txt"),
        "targeted-yolo"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let mut verify_opts: SessionBootOptions =
        SessionBootOptions::new(PersistentStoragePaths::from_config_dir(&cfg), ws.clone());
    let _: &mut SessionBootOptions = verify_opts.set_user_home(None);
    let verify_ctrl: AgentSessionController =
        AgentSessionController::boot(verify_opts).expect("verify boot");
    let t1_after: &ConversationThread = verify_ctrl.find_thread(&t1_id).expect("find t1");
    let t2_after: &ConversationThread = verify_ctrl.find_thread(&t2_id).expect("find t2");
    assert_eq!(
        t1_after.get_permission_mode(),
        Some(PermissionMode::AskAlways)
    );
    assert_eq!(t2_after.get_permission_mode(), Some(PermissionMode::Yolo));
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cli_e2e_interactive_approvals_bypass_yolo_deny_cancel_and_repl_coverage() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-e2e-cov-{nanos}"));
    let cfg: PathBuf = root.join("cfg");
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&cfg).expect("cfg");
    fs::create_dir_all(&ws).expect("ws");
    let write_bypass: Vec<String> = vec![
        "data: {\"id\":\"c1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_b1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"bypass.txt\\\",\\\"content\\\":\\\"b-ok\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"c1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let done_bypass: Vec<String> = vec![
        "data: {\"id\":\"c2\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Bypass ok.\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let write_yolo_prompt: Vec<String> = vec![
        "data: {\"id\":\"c3\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_y1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"yolo_choice.txt\\\",\\\"content\\\":\\\"y-ok\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"c3\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let done_yolo_prompt: Vec<String> = vec![
        "data: {\"id\":\"c4\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Yolo choice ok.\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let write_deny_prompt: Vec<String> = vec![
        "data: {\"id\":\"c5\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_d1\",\"type\":\"function\",\"function\":{\"name\":\"write_file\",\"arguments\":\"{\\\"path\\\":\\\"denied.txt\\\",\\\"content\\\":\\\"nope\\\"}\"}}]},\"finish_reason\":null}]}\n\n".to_string(),
        "data: {\"id\":\"c5\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let repl_reply: Vec<String> = vec![
        "data: {\"id\":\"c6\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"REPL hello!\"},\"finish_reason\":\"stop\"}]}\n\n".to_string(),
        "data: [DONE]\n\n".to_string(),
    ];
    let (base_url, _calls, handle): (String, Arc<AtomicUsize>, JoinHandle<()>) =
        spawn_mock_sse_server(vec![
            write_bypass,
            done_bypass,
            write_yolo_prompt,
            done_yolo_prompt,
            write_deny_prompt,
            repl_reply,
        ]);
    setup_mock_model(&cfg, &ws, &base_url);
    let cfg_s: String = cfg.to_string_lossy().into_owned();
    let ws_s: String = ws.to_string_lossy().into_owned();
    let mut stdin_b: Cursor<Vec<u8>> = Cursor::new(b"b\n".to_vec());
    let mut out_b: Vec<u8> = Vec::new();
    let mut err_b: Vec<u8> = Vec::new();
    let code_b: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--mode".to_string(),
            "ask_always".to_string(),
            "Write bypass".to_string(),
        ],
        &mut stdin_b,
        &mut out_b,
        &mut err_b,
    );
    assert_eq!(code_b, EXIT_OK);
    let mut stdin_y: Cursor<Vec<u8>> = Cursor::new(b"a\n".to_vec());
    let mut out_y: Vec<u8> = Vec::new();
    let mut err_y: Vec<u8> = Vec::new();
    let code_y: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--new".to_string(),
            "--mode".to_string(),
            "ask_always".to_string(),
            "Write yolo choice".to_string(),
        ],
        &mut stdin_y,
        &mut out_y,
        &mut err_y,
    );
    assert_eq!(code_y, EXIT_OK);
    let mut stdin_n: Cursor<Vec<u8>> = Cursor::new(b"n\n".to_vec());
    let mut out_n: Vec<u8> = Vec::new();
    let mut err_n: Vec<u8> = Vec::new();
    let code_n: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--new".to_string(),
            "--mode".to_string(),
            "ask_always".to_string(),
            "Write denied".to_string(),
        ],
        &mut stdin_n,
        &mut out_n,
        &mut err_n,
    );
    assert_eq!(code_n, EXIT_APPROVAL_REQUIRED);
    let mut stdin_repl: Cursor<Vec<u8>> =
        Cursor::new(b"\n/status\n/boguscmd\nSay hi in REPL\n/exit\n".to_vec());
    let mut out_repl: Vec<u8> = Vec::new();
    let mut err_repl: Vec<u8> = Vec::new();
    let code_repl: i32 = CliApp::run_with_io(
        vec![
            "chat".to_string(),
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--new".to_string(),
        ],
        &mut stdin_repl,
        &mut out_repl,
        &mut err_repl,
    );
    assert_eq!(code_repl, EXIT_OK);
    assert!(String::from_utf8_lossy(&out_repl).contains("REPL hello!"));
    let mut stdin_empty: Cursor<Vec<u8>> = Cursor::new(b"   \n".to_vec());
    let mut out_empty: Vec<u8> = Vec::new();
    let mut err_empty: Vec<u8> = Vec::new();
    let code_empty: i32 = CliApp::run_with_io(
        vec![
            "run".to_string(),
            "--stdin".to_string(),
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
        ],
        &mut stdin_empty,
        &mut out_empty,
        &mut err_empty,
    );
    assert_eq!(code_empty, EXIT_USAGE_ERROR);
    let mut stdin_slash: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut out_slash: Vec<u8> = Vec::new();
    let mut err_slash: Vec<u8> = Vec::new();
    let code_slash: i32 = CliApp::run_with_io(
        vec![
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
            "--json".to_string(),
            "/status".to_string(),
        ],
        &mut stdin_slash,
        &mut out_slash,
        &mut err_slash,
    );
    assert_eq!(code_slash, EXIT_OK);
    let mut stdin_th: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut out_th: Vec<u8> = Vec::new();
    let mut err_th: Vec<u8> = Vec::new();
    let code_th_list: i32 = CliApp::run_with_io(
        vec![
            "threads".to_string(),
            "list".to_string(),
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
        ],
        &mut stdin_th,
        &mut out_th,
        &mut err_th,
    );
    assert_eq!(code_th_list, EXIT_OK);
    let list_txt: String = String::from_utf8_lossy(&out_th).into_owned();
    let active_tid: String = list_txt
        .lines()
        .find(|l: &&str| l.starts_with('*'))
        .and_then(|l: &str| l.split_whitespace().nth(1))
        .unwrap_or("t-1")
        .to_string();
    let mut out_show: Vec<u8> = Vec::new();
    let mut err_show: Vec<u8> = Vec::new();
    let code_show: i32 = CliApp::run_with_io(
        vec![
            "threads".to_string(),
            "show".to_string(),
            active_tid,
            "--config-dir".to_string(),
            cfg_s.clone(),
            "--workspace".to_string(),
            ws_s.clone(),
        ],
        &mut Cursor::new(Vec::new()),
        &mut out_show,
        &mut err_show,
    );
    assert_eq!(code_show, EXIT_OK);
    assert!(String::from_utf8_lossy(&out_show).contains("REPL hello!"));
    let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let mut boot_opts: SessionBootOptions =
        SessionBootOptions::new(PersistentStoragePaths::from_config_dir(&cfg), ws.clone());
    let _: &mut SessionBootOptions = boot_opts.set_user_home(None);
    let mut cancel_ctrl: AgentSessionController =
        AgentSessionController::boot(boot_opts).expect("cancel boot");
    let cancel_args: CliArgs = CliArgs::default();
    let mut cancel_rend: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, false, false, false);
    let mut c_in: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut c_out: Vec<u8> = Vec::new();
    let mut c_err: Vec<u8> = Vec::new();
    let cancel_rep: TurnExecutionReport = drive_active_turn_loop(
        &mut cancel_ctrl,
        &cancel_args,
        &mut cancel_rend,
        (&mut c_in, &mut c_out, &mut c_err),
        Vec::new(),
        Some(&cancel_flag),
    );
    assert_eq!(cancel_rep.outcome, TurnLoopOutcome::Cancelled);
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
