use super::*;

#[test]
fn engine_gates_git_clone_promotes_to_yolo_and_runs_shell_commands() {
    let source_repo: PathBuf = make_temp_dir("git-src");
    let workspace: PathBuf = make_temp_dir("git-ws");
    init_sample_git_repo(&source_repo);
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        workspace.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let clone_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::GitClone {
        url: source_repo.to_string_lossy().to_string(),
        target_dir: Some("cloned-demo".to_string()),
        origin_device: "ios-phone".to_string(),
    });
    let approval_id: String = match clone_resp {
        AgentRpcResponse::CommandResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::RequireApproval);
            outcome.pending_approval_id().unwrap().to_string()
        }
        other => panic!("expected gated CommandResult, got {other:?}"),
    };
    let resolved_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
        approval_id,
        approve: true,
        switch_to_yolo: true,
    });
    match resolved_resp {
        AgentRpcResponse::CommandResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::Allow);
            assert_eq!(outcome.get_exit_code(), 0);
        }
        other => panic!("expected successful clone CommandResult, got {other:?}"),
    }
    assert!(workspace.join("cloned-demo/README.md").is_file());
    assert!(engine.device_info().get_yolo_enabled());
    let shell_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: "echo yolo-ok".to_string(),
        cwd: Some("cloned-demo".to_string()),
        harness: AgentHarnessKind::Native,
        origin_device: "ios-phone".to_string(),
    });
    match shell_resp {
        AgentRpcResponse::CommandResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::Allow);
            assert_eq!(outcome.get_exit_code(), 0);
            assert!(outcome.get_stdout().contains("yolo-ok"));
        }
        other => panic!("expected CommandResult, got {other:?}"),
    }
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::PlanReadOnly,
    });
    let denied_write: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: "blocked.txt".to_string(),
        content: "nope".to_string(),
        origin_device: "pc".to_string(),
    });
    match denied_write {
        AgentRpcResponse::FileWriteResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::Deny);
            assert_eq!(outcome.get_bytes_written(), 0);
        }
        other => panic!("expected denied FileWriteResult, got {other:?}"),
    }
    assert!(!workspace.join("blocked.txt").exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&source_repo);
    let _: Result<(), io::Error> = fs::remove_dir_all(&workspace);
}

#[test]
fn yolo_engine_allows_mutating_piped_commands_and_file_writes_unconditionally() {
    let workspace: PathBuf = make_temp_dir("yolo-allow-all");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        workspace.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let write_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: "temp.txt".to_string(),
        content: "hello-yolo\n".to_string(),
        origin_device: "pc".to_string(),
    });
    match write_resp {
        AgentRpcResponse::FileWriteResult(out) => {
            assert_eq!(out.get_verdict(), PermissionVerdict::Allow);
            assert!(out.pending_approval_id().is_none());
        }
        other => panic!("expected FileWriteResult Allow, got {other:?}"),
    }
    let pipe_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: "cat temp.txt | wc -c && rm -f temp.txt".to_string(),
        cwd: None,
        harness: AgentHarnessKind::Native,
        origin_device: "pc".to_string(),
    });
    match pipe_resp {
        AgentRpcResponse::CommandResult(out) => {
            assert_eq!(out.get_verdict(), PermissionVerdict::Allow);
            assert_eq!(out.get_exit_code(), 0);
            assert!(out.pending_approval_id().is_none());
        }
        other => panic!("expected CommandResult Allow, got {other:?}"),
    }
    assert!(!workspace.join("temp.txt").exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&workspace);
}

#[cfg(unix)]
#[test]
fn execute_shell_command_with_timeout_reaps_hanging_command_and_returns_124() {
    let workspace: PathBuf = make_temp_dir("cmd-timeout");
    let started: Instant = Instant::now();
    let outcome: CommandExecutionOutcome = execute_shell_command_with_timeout(
        &workspace,
        "sleep 15",
        AgentHarnessKind::Native,
        PermissionMode::Yolo,
        Duration::from_millis(160),
    )
    .expect("timeout returns structured CommandExecutionOutcome");
    assert_eq!(outcome.get_exit_code(), SHELL_COMMAND_TIMEOUT_EXIT_CODE);
    assert!(outcome.get_stderr().contains("timed out"));
    assert!(started.elapsed() < Duration::from_secs(4));
    let _: Result<(), io::Error> = fs::remove_dir_all(&workspace);
}

#[test]
fn sensevoice_language_normalizer_and_avfoundation_device_parser_cover_all_variants() {
    assert_eq!(normalize_sensevoice_language("zh-CN"), Some("zh"));
    assert_eq!(normalize_sensevoice_language("EN_US"), Some("en"));
    assert_eq!(normalize_sensevoice_language("ja-JP"), Some("ja"));
    assert_eq!(normalize_sensevoice_language("ko_KR"), Some("ko"));
    assert_eq!(normalize_sensevoice_language("yue-HK"), Some("yue"));
    assert_eq!(normalize_sensevoice_language("fr-FR"), Some("auto"));
    assert_eq!(normalize_sensevoice_language("auto"), None);
    assert_eq!(normalize_sensevoice_language("   "), None);
    let listing_with_mic: &str = "[AVFoundation indev @ 0x1] AVFoundation video devices:\n[AVFoundation indev @ 0x1] [0] FaceTime HD Camera\n[AVFoundation indev @ 0x1] AVFoundation audio devices:\n[AVFoundation indev @ 0x1] [1] MacBook Pro Microphone\n";
    assert_eq!(
        parse_avfoundation_audio_device_index(listing_with_mic).as_deref(),
        Some(":1")
    );
    let listing_no_mic: &str = "[AVFoundation indev @ 0x1] AVFoundation video devices:\n[AVFoundation indev @ 0x1] [0] Capture screen 0\n[AVFoundation indev @ 0x1] AVFoundation audio devices:\n";
    assert_eq!(parse_avfoundation_audio_device_index(listing_no_mic), None);
}

#[cfg(unix)]
#[test]
fn verify_recorder_child_started_distinguishes_running_from_immediate_exit() {
    let mut alive_child: Child = Command::new("sh")
        .arg("-c")
        .arg("sleep 1")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let alive_res: Result<(), String> = verify_recorder_child_started(&mut alive_child);
    let _: Result<(), io::Error> = alive_child.kill();
    let _: Result<ExitStatus, io::Error> = alive_child.wait();
    assert!(alive_res.is_ok());
    let mut stderr_child: Child = Command::new("sh")
        .arg("-c")
        .arg("echo mic-denied >&2; exit 1")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr_res: Result<(), String> = verify_recorder_child_started(&mut stderr_child);
    assert!(
        stderr_res
            .as_ref()
            .err()
            .is_some_and(|e: &String| e.contains("mic-denied"))
    );
    let mut silent_child: Child = Command::new("sh")
        .arg("-c")
        .arg("exit 2")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let silent_res: Result<(), String> = verify_recorder_child_started(&mut silent_child);
    assert!(
        silent_res
            .as_ref()
            .err()
            .is_some_and(|e: &String| e.contains("exited immediately"))
    );
}

#[test]
fn parallel_resumable_download_retries_transient_errors_and_resumes_from_checkpoint() {
    let dir: PathBuf = make_temp_dir("parallel-dl");
    let dest: PathBuf = dir.join("model.bin");
    let part: PathBuf = dir.join("model.bin.part");
    let manifest: PathBuf = dir.join("model.bin.part.json");
    let payload: Vec<u8> = (0..(16 * 1024usize))
        .map(|i: usize| ((i.wrapping_mul(37) ^ (i >> 3)) & 0xFF) as u8)
        .collect();
    let payload_srv: Arc<Vec<u8>> = Arc::new(payload.clone());
    let fail_chunk2_always: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let fail_chunk1_once: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let chunk3_hits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let stop_srv: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let p_bg: Arc<Vec<u8>> = Arc::clone(&payload_srv);
    let f2_bg: Arc<AtomicBool> = Arc::clone(&fail_chunk2_always);
    let f1_bg: Arc<AtomicBool> = Arc::clone(&fail_chunk1_once);
    let c3_bg: Arc<AtomicUsize> = Arc::clone(&chunk3_hits);
    let stop_bg: Arc<AtomicBool> = Arc::clone(&stop_srv);
    let srv_handle: JoinHandle<()> = spawn(move || {
        while !stop_bg.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let p_c: Arc<Vec<u8>> = Arc::clone(&p_bg);
                    let f2_c: Arc<AtomicBool> = Arc::clone(&f2_bg);
                    let f1_c: Arc<AtomicBool> = Arc::clone(&f1_bg);
                    let c3_c: Arc<AtomicUsize> = Arc::clone(&c3_bg);
                    let _: JoinHandle<()> = spawn(move || {
                        let _: Result<(), io::Error> =
                            stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut buf: [u8; 2048] = [0u8; 2048];
                        let n: usize = stream.read(&mut buf).unwrap_or(0);
                        let req_str: String = String::from_utf8_lossy(&buf[..n]).into_owned();
                        let mut range_pair: Option<(usize, usize)> = None;
                        for line in req_str.lines() {
                            if line.to_ascii_lowercase().starts_with("range:")
                                && let Some(spec) = line.split("bytes=").nth(1)
                            {
                                let parts: Vec<&str> = spec.trim().split('-').collect();
                                if parts.len() == 2
                                    && let (Ok(s), Ok(e)) =
                                        (parts[0].parse::<usize>(), parts[1].parse::<usize>())
                                {
                                    range_pair = Some((s, e));
                                }
                            }
                        }
                        let req_line: &str = req_str.lines().next().unwrap_or("");
                        if req_line.contains("/full.bin") {
                            let hdr: String = format!(
                                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                p_c.len()
                            );
                            let _: Result<(), io::Error> = stream.write_all(hdr.as_bytes());
                            let _: Result<(), io::Error> = stream.write_all(&p_c);
                            return;
                        }
                        if let Some((start, end)) = range_pair {
                            let end_clamped: usize = end.min(p_c.len().saturating_sub(1));
                            if start == 4096 && f1_c.swap(false, Ordering::AcqRel) {
                                let resp: &str = "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 4\r\nConnection: close\r\n\r\nbusy";
                                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                                return;
                            }
                            if start == 8192 && f2_c.load(Ordering::Acquire) {
                                let resp: &str = "HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nConnection: close\r\n\r\nfail";
                                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                                return;
                            }
                            if start == 12288 {
                                let _: usize = c3_c.fetch_add(1, Ordering::AcqRel);
                            }
                            let slice: &[u8] = &p_c[start..=end_clamped];
                            let hdr: String = format!(
                                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end_clamped}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                p_c.len(),
                                slice.len()
                            );
                            let _: Result<(), io::Error> = stream.write_all(hdr.as_bytes());
                            let _: Result<(), io::Error> = stream.write_all(slice);
                        } else {
                            let hdr: String = format!(
                                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                p_c.len()
                            );
                            let _: Result<(), io::Error> = stream.write_all(hdr.as_bytes());
                            let _: Result<(), io::Error> = stream.write_all(&p_c);
                        }
                    });
                }
                Err(_) => {
                    sleep(Duration::from_millis(5));
                }
            }
        }
    });
    let url: String = format!("http://{addr}/model.bin");
    let mut progress_1: Vec<u64> = Vec::new();
    let first_attempt: Result<u64, String> = download_url_to_file_parallel_with_options(
        &url,
        &dest,
        4096,
        4,
        &mut |dl: u64, _tot: Option<u64>, _lbl: &str| {
            progress_1.push(dl);
        },
    );
    assert!(
        first_attempt.is_err(),
        "Hard chunk 2 failure must abort pass 1 while preserving checkpoint"
    );
    assert!(part.is_file(), ".part file must remain on disk for resume");
    assert!(
        manifest.is_file(),
        ".part.json checkpoint must remain on disk for resume"
    );
    let hits_before_resume: usize = chunk3_hits.load(Ordering::Acquire);
    fail_chunk2_always.store(false, Ordering::Release);
    let mut progress_2: Vec<u64> = Vec::new();
    let second_attempt: u64 = download_url_to_file_parallel_with_options(
        &url,
        &dest,
        4096,
        4,
        &mut |dl: u64, _tot: Option<u64>, _lbl: &str| {
            progress_2.push(dl);
        },
    )
    .expect("resumed parallel download must succeed");
    assert_eq!(second_attempt, payload.len() as u64);
    assert!(dest.is_file());
    assert!(!part.exists());
    assert!(!manifest.exists());
    assert_eq!(fs::read(&dest).unwrap(), payload);
    assert!(progress_2.first().copied().unwrap_or(0) >= 4096);
    if hits_before_resume >= 1 {
        assert_eq!(
            chunk3_hits.load(Ordering::Acquire),
            hits_before_resume,
            "Chunk 3 already completed in pass 1 must not be re-downloaded on resume"
        );
    }
    let full_dest: PathBuf = dir.join("full.bin");
    let full_url: String = format!("http://{addr}/full.bin");
    let full_bytes: u64 = download_url_to_file_parallel_with_options(
        &full_url,
        &full_dest,
        4096,
        2,
        &mut |_dl: u64, _tot: Option<u64>, _lbl: &str| {},
    )
    .expect("200 OK full-body download must succeed");
    assert_eq!(full_bytes, payload.len() as u64);
    assert_eq!(fs::read(&full_dest).unwrap(), payload);
    stop_srv.store(true, Ordering::Release);
    let _: bool = srv_handle.join().is_ok();
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
