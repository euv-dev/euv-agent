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
