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
    let mut sb_pol: SandboxPolicy = engine.sandbox_engine().policy();
    sb_pol
        .get_mut_allowed_read_paths()
        .push(source_repo.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = sb_pol.set_require_os_isolation(false);
    }
    engine.set_sandbox_policy(sb_pol);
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
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut sb_pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = sb_pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(sb_pol);
    }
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
    let mut sb_pol: SandboxPolicy = SandboxPolicy::workspace_write(workspace.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = sb_pol.set_require_os_isolation(false);
    }
    let sandbox: SandboxEngine = SandboxEngine::new(sb_pol);
    let outcome: CommandExecutionOutcome = execute_shell_command_with_sandbox(
        &sandbox,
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
        parse_avfoundation_audio_device_candidates(listing_with_mic)
            .1
            .into_iter()
            .next()
            .as_deref(),
        Some(":1")
    );
    let listing_no_mic: &str = "[AVFoundation indev @ 0x1] AVFoundation video devices:\n[AVFoundation indev @ 0x1] [0] Capture screen 0\n[AVFoundation indev @ 0x1] AVFoundation audio devices:\n";
    assert_eq!(
        parse_avfoundation_audio_device_candidates(listing_no_mic)
            .1
            .into_iter()
            .next(),
        None
    );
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
                        let _: Result<(), io::Error> = stream.set_nonblocking(false);
                        let _: Result<(), io::Error> =
                            stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut req_buf: Vec<u8> = Vec::with_capacity(512);
                        let mut tmp: [u8; 512] = [0u8; 512];
                        while req_buf.len() < 4096 {
                            let n: usize = stream.read(&mut tmp).unwrap_or(0);
                            if n == 0 {
                                break;
                            }
                            req_buf.extend_from_slice(&tmp[..n]);
                            if req_buf.windows(4).any(|w: &[u8]| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                        let req_str: String = String::from_utf8_lossy(&req_buf).into_owned();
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

#[test]
fn sandbox_blocks_git_clone_injection_file_url_and_yolo_escapes() {
    let base: PathBuf = make_temp_dir("cmd-sb-sec");
    let ws: PathBuf = base.join("ws");
    let outside_repo: PathBuf = base.join("outside-repo");
    fs::create_dir_all(ws.join(".git/hooks")).unwrap();
    fs::create_dir_all(&outside_repo).unwrap();
    init_sample_git_repo(&outside_repo);
    fs::write(ws.join(".env"), "API_KEY=secret\n").unwrap();
    fs::write(ws.join(".git/config"), "[core]\n").unwrap();
    let mut strict_pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = strict_pol.set_network(SandboxNetworkPolicy::DenyAll);
    let ro_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = strict_pol.set_require_os_isolation(false);
    }
    ro_engine.set_sandbox_policy(strict_pol.clone());
    let bad_urls: [String; 5] = [
        "--upload-pack=touch pwn".to_string(),
        "file:///etc/passwd".to_string(),
        "ext::sh -c id".to_string(),
        outside_repo.to_string_lossy().into_owned(),
        format!("{}{}", "https:", "//example.com/repo.git"),
    ];
    for bad_url in &bad_urls {
        let resp: AgentRpcResponse = ro_engine.dispatch_rpc(AgentRpcRequest::GitClone {
            url: bad_url.clone(),
            target_dir: Some("dst".to_string()),
            origin_device: "pc".to_string(),
        });
        assert!(match resp {
            AgentRpcResponse::Error { .. } => true,
            AgentRpcResponse::CommandResult(ref outcome) => {
                outcome.get_verdict() == PermissionVerdict::Deny
            }
            _ => false,
        });
    }
    assert!(matches!(
        ro_engine.dispatch_rpc(AgentRpcRequest::ReadFile {
            path: ".env".to_string(),
            max_bytes: 1024,
        }),
        AgentRpcResponse::Error { .. }
    ));
    assert!(match ro_engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: ".git/hooks/pre-commit".to_string(),
        content: "pwn".to_string(),
        origin_device: "pc".to_string(),
    }) {
        AgentRpcResponse::Error { .. } => true,
        AgentRpcResponse::FileWriteResult(ref outcome) => {
            outcome.get_verdict() == PermissionVerdict::Deny
        }
        _ => false,
    });
    assert!(match ro_engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: ".git/config".to_string(),
        content: "pwn".to_string(),
        origin_device: "pc".to_string(),
    }) {
        AgentRpcResponse::Error { .. } => true,
        AgentRpcResponse::FileWriteResult(ref outcome) => {
            outcome.get_verdict() == PermissionVerdict::Deny
        }
        _ => false,
    });
    assert!(
        match ro_engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
            command: "cat /etc/shadow".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "pc".to_string(),
        }) {
            AgentRpcResponse::Error { .. } => true,
            AgentRpcResponse::CommandResult(ref outcome) => {
                outcome.get_verdict() == PermissionVerdict::Deny
            }
            _ => false,
        }
    );
    assert!(
        match ro_engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
            command: "echo x > /tmp/euv-escape-test".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "pc".to_string(),
        }) {
            AgentRpcResponse::Error { .. } => true,
            AgentRpcResponse::CommandResult(ref outcome) => {
                outcome.get_verdict() == PermissionVerdict::Deny
            }
            _ => false,
        }
    );
    #[cfg(unix)]
    {
        symlink(&outside_repo, ws.join("escape_link")).unwrap();
        assert!(match ro_engine.dispatch_rpc(AgentRpcRequest::WriteFile {
            path: "escape_link/new.txt".to_string(),
            content: "pwn".to_string(),
            origin_device: "pc".to_string(),
        }) {
            AgentRpcResponse::Error { .. } => true,
            AgentRpcResponse::FileWriteResult(ref outcome) => {
                outcome.get_verdict() == PermissionVerdict::Deny
            }
            _ => false,
        });
        assert!(!outside_repo.join("new.txt").exists());
    }
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    for inj_url in ["--upload-pack=touch pwn", "ext::sh -c id"] {
        let resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::GitClone {
            url: inj_url.to_string(),
            target_dir: Some("dst".to_string()),
            origin_device: "pc".to_string(),
        });
        assert!(matches!(resp, AgentRpcResponse::Error { .. }));
    }
    let ro_pol: SandboxPolicy = SandboxPolicy::read_only(ws.clone());
    engine.set_sandbox_policy(ro_pol);
    assert!(matches!(
        engine.dispatch_rpc(AgentRpcRequest::WriteFile {
            path: "blocked_under_ro_sandbox.txt".to_string(),
            content: "nope".to_string(),
            origin_device: "pc".to_string(),
        }),
        AgentRpcResponse::Error { .. } | AgentRpcResponse::FileWriteResult(_)
    ));
    assert!(!ws.join("blocked_under_ro_sandbox.txt").exists());
    assert!(ro_engine.sandbox_engine().status(10).get_total_denied() >= 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn command_exec_clone_source_branches_and_engine_rpc_sandbox_guards() {
    let base: PathBuf = make_temp_dir("cmd-eng-cov");
    let ws: PathBuf = base.join("ws");
    let ws_next: PathBuf = base.join("ws-next");
    let outside: PathBuf = base.join("outside");
    let allowed_repo: PathBuf = base.join("allowed-repo");
    fs::create_dir_all(ws.join("sub")).unwrap();
    fs::create_dir_all(ws.join("sub-dir")).unwrap();
    fs::create_dir_all(ws.join("vanish")).unwrap();
    fs::create_dir_all(&ws_next).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::create_dir_all(&allowed_repo).unwrap();
    fs::write(ws.join("sub-dir/child.txt"), "keep").unwrap();
    fs::write(ws.join(".env"), "TOKEN=secret\n").unwrap();
    fs::write(ws.join("README.md"), "hello\n").unwrap();
    init_sample_git_repo(&allowed_repo);
    let mut ro_pol: SandboxPolicy = SandboxPolicy::read_only(ws.clone());
    ro_pol
        .get_mut_allowed_read_paths()
        .push(allowed_repo.clone());
    let ro_sb: SandboxEngine = SandboxEngine::new(ro_pol.clone());
    assert!(
        execute_shell_command_with_sandbox(
            &ro_sb,
            &ws,
            "ping",
            AgentHarnessKind::ClaudeCode,
            PermissionMode::AutoSafe,
            Duration::from_millis(200),
        )
        .is_err()
    );
    let allowed_str: String = allowed_repo.to_string_lossy().into_owned();
    let denied_sources: [String; 8] = [
        "file://localhost/etc/passwd".to_string(),
        "file://remote-host/repo.git".to_string(),
        format!("file://localhost{allowed_str}"),
        format!("file://{allowed_str}"),
        "gopher://example.com/repo.git".to_string(),
        r"C:\nonexistent\repo".to_string(),
        ":empty-host/repo".to_string(),
        "host::repo".to_string(),
    ];
    for src in denied_sources {
        assert!(execute_git_clone_with_sandbox(&ro_sb, &ws, &src, Some("dst")).is_err());
    }
    assert!(
        execute_git_clone_with_sandbox(&ro_sb, &ws, "git@example.com:org/repo.git", Some("dst"))
            .is_err()
    );
    let mut allow_host_ro: SandboxPolicy = ro_pol;
    let _: &mut SandboxPolicy = allow_host_ro.set_network(SandboxNetworkPolicy::AllowHosts(vec![
        "example.com".to_string(),
    ]));
    let allow_host_sb: SandboxEngine = SandboxEngine::new(allow_host_ro);
    let https_err: String = execute_git_clone_with_sandbox(
        &allow_host_sb,
        &ws,
        "https://example.com/org/repo.git",
        Some("dst"),
    )
    .unwrap_err();
    assert!(https_err.contains("sandbox denied"));
    let scp_err: String = execute_git_clone_with_sandbox(
        &allow_host_sb,
        &ws,
        "git@example.com:org/repo.git",
        Some("dst"),
    )
    .unwrap_err();
    assert!(scp_err.contains("sandbox denied"));
    let mut deny_git_pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    deny_git_pol
        .get_mut_allowed_read_paths()
        .push(allowed_repo.clone());
    deny_git_pol
        .get_mut_denied_commands()
        .push("git".to_string());
    let deny_git_sb: SandboxEngine = SandboxEngine::new(deny_git_pol);
    let exec_deny_err: String = execute_git_clone_with_sandbox(
        &deny_git_sb,
        &ws,
        &format!("file://{allowed_str}"),
        Some("dst"),
    )
    .unwrap_err();
    assert!(exec_deny_err.contains("sandbox denied"));
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(pol);
    }
    engine.sync_sandbox_workspace_root(&ws_next);
    assert_eq!(
        engine.sandbox_engine().policy().get_workspace_root(),
        &ws_next
    );
    engine.sync_sandbox_workspace_root(&ws);
    assert!(matches!(
        engine.dispatch_rpc(AgentRpcRequest::ListDirectory {
            path: ".env".to_string(),
            max_depth: 1,
        }),
        AgentRpcResponse::CommandResult(ref outcome)
            if outcome.get_verdict() == PermissionVerdict::RequireApproval
    ));
    assert!(matches!(
        engine.dispatch_rpc(AgentRpcRequest::DiffFile {
            path: ".env".to_string(),
            proposed_content: "x".to_string(),
        }),
        AgentRpcResponse::Error { .. }
    ));
    assert!(matches!(
        engine.dispatch_rpc(AgentRpcRequest::DiffFile {
            path: "README.md".to_string(),
            proposed_content: "updated\n".to_string(),
        }),
        AgentRpcResponse::DiffResult(_)
    ));
    let env_write_id: String = match engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: ".env".to_string(),
        content: "NEW=1\n".to_string(),
        origin_device: "pc".to_string(),
    }) {
        AgentRpcResponse::FileWriteResult(outcome) => {
            outcome.pending_approval_id().unwrap().to_string()
        }
        other => panic!("expected gated FileWriteResult, got {other:?}"),
    };
    assert!(matches!(
        engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: env_write_id,
            approve: true,
            switch_to_yolo: false,
        }),
        AgentRpcResponse::FileWriteResult(_)
    ));
    let dir_write_id: String = match engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: "sub-dir".to_string(),
        content: "nope".to_string(),
        origin_device: "pc".to_string(),
    }) {
        AgentRpcResponse::FileWriteResult(outcome) => {
            outcome.pending_approval_id().unwrap().to_string()
        }
        other => panic!("expected gated FileWriteResult, got {other:?}"),
    };
    assert!(matches!(
        engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: dir_write_id,
            approve: true,
            switch_to_yolo: false,
        }),
        AgentRpcResponse::Error { .. }
    ));
    let ok_cmd_id: String = match engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: "echo ok_sub > ok_sub.txt".to_string(),
        cwd: Some("sub".to_string()),
        harness: AgentHarnessKind::Native,
        origin_device: "pc".to_string(),
    }) {
        AgentRpcResponse::CommandResult(outcome) => {
            outcome.pending_approval_id().unwrap().to_string()
        }
        other => panic!("expected gated CommandResult, got {other:?}"),
    };
    assert!(matches!(
        engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: ok_cmd_id,
            approve: true,
            switch_to_yolo: false,
        }),
        AgentRpcResponse::CommandResult(_)
    ));
    #[cfg(unix)]
    {
        let vanish_cmd_id: String = match engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
            command: "echo nope > nope.txt".to_string(),
            cwd: Some("vanish".to_string()),
            harness: AgentHarnessKind::Native,
            origin_device: "pc".to_string(),
        }) {
            AgentRpcResponse::CommandResult(outcome) => {
                outcome.pending_approval_id().unwrap().to_string()
            }
            other => panic!("expected gated CommandResult, got {other:?}"),
        };
        fs::remove_dir(ws.join("vanish")).unwrap();
        symlink(&outside, ws.join("vanish")).unwrap();
        assert!(matches!(
            engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
                approval_id: vanish_cmd_id,
                approve: true,
                switch_to_yolo: false,
            }),
            AgentRpcResponse::Error { .. }
        ));
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn execute_git_clone_with_sandbox_rejects_non_ascii_file_url_without_panicking() {
    let ws: PathBuf = make_temp_dir("git-clone-utf8");
    let mut sb_pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = sb_pol.set_require_os_isolation(false);
    }
    let sandbox: SandboxEngine = SandboxEngine::new(sb_pol);
    let res_cjk: Result<CommandExecutionOutcome, String> =
        execute_git_clone_with_sandbox(&sandbox, &ws, "file://今天天气真好/repo.git", None);
    assert!(res_cjk.is_err());
    let res_boundary: Result<CommandExecutionOutcome, String> =
        execute_git_clone_with_sandbox(&sandbox, &ws, "file://a今天天气真好/repo.git", None);
    assert!(res_boundary.is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
