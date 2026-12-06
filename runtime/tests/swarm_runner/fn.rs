use super::*;

#[test]
fn swarm_runner_creates_and_cleans_isolated_git_worktrees() {
    let repo: PathBuf = make_temp_dir("swarm-repo");
    init_sample_git_repo(&repo);
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SwarmDispatch {
        command: SwarmCommand::Title("Parallel Refactor".to_string()),
        actor: SWARM_COORDINATOR_NAME.to_string(),
    });
    let add_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SwarmDispatch {
        command: SwarmCommand::Add {
            name: "builder".to_string(),
            workspace: SwarmWorkspaceMode::Share,
            brief: "Build shared components".to_string(),
            count: 1,
            tasks: Vec::new(),
            fork: None,
        },
        actor: SWARM_COORDINATOR_NAME.to_string(),
    });
    let worker_ws: PathBuf = match add_resp {
        AgentRpcResponse::SwarmState(session) => {
            assert_eq!(session.get_title(), "Parallel Refactor");
            assert_eq!(session.get_members().len(), 1);
            PathBuf::from(session.get_members()[0].get_workspace_path())
        }
        other => panic!("expected SwarmState, got {other:?}"),
    };
    assert!(worker_ws.join("README.md").is_file());
    let kill_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SwarmDispatch {
        command: SwarmCommand::Kill("builder".to_string()),
        actor: SWARM_COORDINATOR_NAME.to_string(),
    });
    match kill_resp {
        AgentRpcResponse::SwarmState(session) => {
            assert_eq!(
                session.get_members()[0].get_state(),
                SwarmMemberState::Killed
            );
        }
        other => panic!("expected SwarmState after kill, got {other:?}"),
    }
    assert!(!worker_ws.exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo);
}
