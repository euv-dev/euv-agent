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
