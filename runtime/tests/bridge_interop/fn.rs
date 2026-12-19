use super::*;

#[test]
fn constant_time_token_comparison_covers_equal_unequal_and_diff_length() {
    assert!(constant_time_token_eq(
        "secret-token-123",
        "secret-token-123"
    ));
    assert!(!constant_time_token_eq(
        "secret-token-123",
        "secret-token-124"
    ));
    assert!(!constant_time_token_eq("secret-token-123", "short"));
    assert!(!constant_time_token_eq("short", "secret-token-123"));
}

#[test]
fn bidirectional_pc_and_mobile_interop_runs_commands_edits_and_clones_both_ways() {
    let pc_ws: PathBuf = make_temp_dir("pc-node");
    let mobile_ws: PathBuf = make_temp_dir("mobile-node");
    let bare_src: PathBuf = make_temp_dir("interop-git");
    init_sample_git_repo(&bare_src);
    fs::write(pc_ws.join("lib.rs"), "pub fn pc_value() -> u32 { 1 }\n").unwrap();
    fs::write(mobile_ws.join("note.md"), "# Mobile Draft\n").unwrap();
    let pc_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        pc_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let mobile_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        mobile_ws.clone(),
        None,
        DevicePlatform::Ios,
        PermissionMode::Yolo,
    );
    let has_os_iso: bool = SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced();
    let mut pc_pol: SandboxPolicy = pc_engine.sandbox_engine().policy();
    pc_pol.get_mut_allowed_read_paths().push(bare_src.clone());
    if !has_os_iso {
        let _: &mut SandboxPolicy = pc_pol.set_require_os_isolation(false);
        let mut mob_pol: SandboxPolicy = mobile_engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = mob_pol.set_require_os_isolation(false);
        mobile_engine.set_sandbox_policy(mob_pol);
    }
    pc_engine.set_sandbox_policy(pc_pol);
    let mut pc_server: PeerBridgeServer =
        PeerBridgeServer::start("127.0.0.1:0", "pair-secret".to_string(), pc_engine.clone())
            .unwrap();
    let mut mobile_server: PeerBridgeServer = PeerBridgeServer::start(
        "127.0.0.1:0",
        "pair-secret".to_string(),
        mobile_engine.clone(),
    )
    .unwrap();
    let bad_client: PeerBridgeClient =
        PeerBridgeClient::new(pc_server.endpoint_url(), "wrong-secret".to_string());
    let unauth_resp: AgentRpcResponse = bad_client.call(&AgentRpcRequest::Ping).unwrap();
    match unauth_resp {
        AgentRpcResponse::Error { code, .. } => assert_eq!(code, RPC_ERR_UNAUTHORIZED),
        other => panic!("expected unauthorized error, got {other:?}"),
    }
    let mobile_to_pc: PeerBridgeClient =
        PeerBridgeClient::new(pc_server.endpoint_url(), "pair-secret".to_string());
    let pc_tree: AgentRpcResponse = mobile_to_pc
        .call(&AgentRpcRequest::ListDirectory {
            path: String::new(),
            max_depth: 3,
        })
        .unwrap();
    match pc_tree {
        AgentRpcResponse::DirectoryTree(node) => {
            assert!(
                node.get_children()
                    .iter()
                    .any(|c: &FileTreeNode| c.get_name() == "lib.rs")
            );
        }
        other => panic!("expected DirectoryTree, got {other:?}"),
    }
    let pc_write: AgentRpcResponse = mobile_to_pc
        .call(&AgentRpcRequest::WriteFile {
            path: "lib.rs".to_string(),
            content: "pub fn pc_value() -> u32 { 42 }\n".to_string(),
            origin_device: "ios-mobile".to_string(),
        })
        .unwrap();
    match pc_write {
        AgentRpcResponse::FileWriteResult(out) => {
            assert_eq!(out.get_verdict(), PermissionVerdict::Allow);
            assert_eq!(out.get_diff().get_added_lines(), 1);
        }
        other => panic!("expected FileWriteResult, got {other:?}"),
    }
    let pc_clone: AgentRpcResponse = mobile_to_pc
        .call(&AgentRpcRequest::GitClone {
            url: bare_src.to_string_lossy().to_string(),
            target_dir: Some("from-mobile".to_string()),
            origin_device: "ios-mobile".to_string(),
        })
        .unwrap();
    match pc_clone {
        AgentRpcResponse::CommandResult(out) => assert_eq!(out.get_exit_code(), 0),
        other => panic!("expected CommandResult, got {other:?}"),
    }
    assert!(pc_ws.join("from-mobile/README.md").is_file());
    let pc_to_mobile: PeerBridgeClient =
        PeerBridgeClient::new(mobile_server.endpoint_url(), "pair-secret".to_string());
    let mobile_preview: AgentRpcResponse = pc_to_mobile
        .call(&AgentRpcRequest::ReadFile {
            path: "note.md".to_string(),
            max_bytes: 4096,
        })
        .unwrap();
    match mobile_preview {
        AgentRpcResponse::FilePreview(file) => {
            assert_eq!(file.get_language(), "markdown");
            assert!(file.get_content().contains("Mobile Draft"));
        }
        other => panic!("expected FilePreview, got {other:?}"),
    }
    let mobile_cmd: AgentRpcResponse = pc_to_mobile
        .call(&AgentRpcRequest::ExecuteCommand {
            command: "echo pc-driving-mobile".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "macos-pc".to_string(),
        })
        .unwrap();
    match mobile_cmd {
        AgentRpcResponse::CommandResult(out) => {
            assert_eq!(out.get_exit_code(), 0);
            assert!(out.get_stdout().contains("pc-driving-mobile"));
        }
        other => panic!("expected CommandResult, got {other:?}"),
    }
    let events_resp: AgentRpcResponse = mobile_to_pc
        .call(&AgentRpcRequest::PollEvents { after_seq: 0 })
        .unwrap();
    match events_resp {
        AgentRpcResponse::Events { items } => assert!(items.len() >= 2),
        other => panic!("expected Events, got {other:?}"),
    }
    pc_server.stop();
    mobile_server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&pc_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&mobile_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&bare_src);
}
