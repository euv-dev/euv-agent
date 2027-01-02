use super::*;

#[test]
fn seatbelt_workspace_write_allows_common_developer_shell_constructs_and_abs_paths() {
    let base: PathBuf = make_temp_dir("sb-dev-shell");
    let ws: PathBuf = base.join("ws");
    fs::create_dir_all(&ws).unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    fs::write(canon_ws.join("hello.txt"), "world\n").unwrap();
    fs::write(
        canon_ws.join(".env.example"),
        "API_URL=https://example.com\n",
    )
    .unwrap();
    fs::write(canon_ws.join(".env.sample"), "SAMPLE=1\n").unwrap();
    fs::write(canon_ws.join(".env.template"), "TEMPLATE=1\n").unwrap();
    let mut pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    assert_eq!(pol.effective_network(), SandboxNetworkPolicy::AllowAll);
    assert_eq!(pol.get_limits().get_timeout_ms(), 120_000);
    assert_eq!(
        SandboxPolicy::read_only(canon_ws.clone()).effective_network(),
        SandboxNetworkPolicy::DenyAll
    );
    assert_eq!(
        SandboxPolicy::restricted(canon_ws.clone(), vec!["echo".to_string()]).effective_network(),
        SandboxNetworkPolicy::DenyAll
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
    }
    let sb: SandboxEngine = SandboxEngine::new(pol);
    assert!(
        sb.check_path(Path::new(".env.example"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        sb.check_path(Path::new(".env.sample"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        sb.check_path(Path::new(".env.template"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !sb.check_path(Path::new(".env"), SandboxAccessKind::Read)
            .is_allowed()
    );
    let abs_inside: String = canon_ws.join("hello.txt").to_string_lossy().into_owned();
    assert!(resolve_workspace_path(&canon_ws, &abs_inside).is_ok());
    let out_devnull: SandboxCommandOutput = sb
        .execute_blocking(&SandboxCommandRequest::shell(
            "echo hi > /dev/null && echo ok 2> /dev/null".to_string(),
        ))
        .expect("dev null redirect must succeed in WorkspaceWrite");
    assert_eq!(out_devnull.get_exit_code(), 0);
    assert_eq!(out_devnull.get_stdout().trim(), "ok");
    let out_semi: SandboxCommandOutput = sb
        .execute_blocking(&SandboxCommandRequest::shell("A=1; echo $A".to_string()))
        .expect("semicolon variable assignment must succeed in WorkspaceWrite");
    assert_eq!(out_semi.get_exit_code(), 0);
    assert_eq!(out_semi.get_stdout().trim(), "1");
    let out_subst: SandboxCommandOutput = sb
        .execute_blocking(&SandboxCommandRequest::shell("echo $(echo ok)".to_string()))
        .expect("command substitution must succeed in WorkspaceWrite");
    assert_eq!(out_subst.get_exit_code(), 0);
    assert_eq!(out_subst.get_stdout().trim(), "ok");
    let out_multiline: SandboxCommandOutput = sb
        .execute_blocking(&SandboxCommandRequest::shell(
            "X=multi\necho ${X}_line".to_string(),
        ))
        .expect("multi-line shell script must succeed in WorkspaceWrite");
    assert_eq!(out_multiline.get_exit_code(), 0);
    assert_eq!(out_multiline.get_stdout().trim(), "multi_line");
    let out_abs: SandboxCommandOutput = sb
        .execute_blocking(&SandboxCommandRequest::shell(format!(
            "cat \"{abs_inside}\""
        )))
        .expect("absolute path inside workspace must succeed");
    assert_eq!(out_abs.get_exit_code(), 0);
    assert_eq!(out_abs.get_stdout().trim(), "world");
    let out_sed: SandboxCommandOutput = sb
        .execute_blocking(&SandboxCommandRequest::shell(
            "echo foo | sed 's/foo/bar/g'".to_string(),
        ))
        .expect("sed substitution expression must not be blocked as a path");
    assert_eq!(out_sed.get_exit_code(), 0);
    assert_eq!(out_sed.get_stdout().trim(), "bar");
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn sandbox_denial_escalates_to_approval_and_approved_execution_succeeds() {
    let base: PathBuf = make_temp_dir("sb-escalate");
    let ws: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_outside: PathBuf = fs::canonicalize(&outside).unwrap();
    let outside_read_file: PathBuf = canon_outside.join("ext_read.txt");
    let outside_write_file: PathBuf = canon_outside.join("ext_write.txt");
    fs::write(&outside_read_file, "outside-content").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(pol);
    }
    let read_path_str: String = outside_read_file.to_string_lossy().into_owned();
    let read_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ReadFile {
        path: read_path_str.clone(),
        max_bytes: 4096,
    });
    let read_apr_id: String = match read_resp {
        AgentRpcResponse::CommandResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::RequireApproval);
            outcome
                .pending_approval_id()
                .expect("sandbox read denial must return pending approval id")
                .to_string()
        }
        other => panic!("expected escalated CommandResult for outside ReadFile, got {other:?}"),
    };
    let approved_read: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
        approval_id: read_apr_id,
        approve: true,
        switch_to_yolo: false,
    });
    match approved_read {
        AgentRpcResponse::FilePreview(preview) => {
            assert_eq!(preview.get_content(), "outside-content");
        }
        other => panic!("expected FilePreview after approving outside ReadFile, got {other:?}"),
    }
    let write_path_str: String = outside_write_file.to_string_lossy().into_owned();
    let write_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: write_path_str,
        content: "approved-write".to_string(),
        origin_device: "pc".to_string(),
    });
    let write_apr_id: String = match write_resp {
        AgentRpcResponse::FileWriteResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::RequireApproval);
            outcome
                .pending_approval_id()
                .expect("sandbox write denial must return pending approval id")
                .to_string()
        }
        other => panic!("expected escalated FileWriteResult for outside WriteFile, got {other:?}"),
    };
    assert!(!outside_write_file.exists());
    let approved_write: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
        approval_id: write_apr_id,
        approve: true,
        switch_to_yolo: false,
    });
    match approved_write {
        AgentRpcResponse::FileWriteResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::Allow);
            assert!(outcome.get_bytes_written() > 0);
        }
        other => {
            panic!("expected FileWriteResult after approving outside WriteFile, got {other:?}")
        }
    }
    assert_eq!(
        fs::read_to_string(&outside_write_file).unwrap(),
        "approved-write"
    );
    let mut deny_net_pol: SandboxPolicy = engine.sandbox_engine().policy();
    let _: &mut SandboxPolicy = deny_net_pol.set_network(SandboxNetworkPolicy::DenyAll);
    engine.set_sandbox_policy(deny_net_pol);
    let net_cmd_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: "curl --version".to_string(),
        cwd: None,
        harness: AgentHarnessKind::Native,
        origin_device: "pc".to_string(),
    });
    let net_apr_id: String = match net_cmd_resp {
        AgentRpcResponse::CommandResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::RequireApproval);
            outcome
                .pending_approval_id()
                .expect("denied network command must escalate to approval")
                .to_string()
        }
        other => panic!("expected escalated CommandResult for denied network cmd, got {other:?}"),
    };
    let approved_net: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
        approval_id: net_apr_id,
        approve: true,
        switch_to_yolo: false,
    });
    match approved_net {
        AgentRpcResponse::CommandResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::Allow);
            assert_eq!(outcome.get_exit_code(), 0);
        }
        other => panic!("expected CommandResult after approving denied network cmd, got {other:?}"),
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn yolo_mode_runs_unrestricted_and_toggling_off_restores_sandbox_policy() {
    let base: PathBuf = make_temp_dir("sb-yolo-toggle");
    let ws: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_outside: PathBuf = fs::canonicalize(&outside).unwrap();
    let ext_file: PathBuf = canon_outside.join("yolo_ext.txt");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut custom_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    let _: &mut SandboxPolicy = custom_pol.set_network(SandboxNetworkPolicy::DenyAll);
    engine.set_sandbox_policy(custom_pol.clone());
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::Yolo,
    });
    assert_eq!(
        engine.sandbox_engine().policy().get_mode(),
        SandboxMode::Disabled
    );
    assert!(engine.sandbox_engine().policy().get_disabled_override());
    let ext_path_str: String = ext_file.to_string_lossy().into_owned();
    let write_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: ext_path_str.clone(),
        content: "written-in-yolo".to_string(),
        origin_device: "pc".to_string(),
    });
    assert!(
        matches!(write_resp, AgentRpcResponse::FileWriteResult(ref res) if res.get_verdict() == PermissionVerdict::Allow)
    );
    let read_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ReadFile {
        path: ext_path_str,
        max_bytes: 4096,
    });
    match read_resp {
        AgentRpcResponse::FilePreview(preview) => {
            assert_eq!(preview.get_content(), "written-in-yolo");
        }
        other => panic!("expected outside FilePreview in YOLO mode, got {other:?}"),
    }
    let cmd_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: format!(
            "eval 'echo yolo_ok > \"{}/cmd_out.txt\"'",
            canon_outside.display()
        ),
        cwd: None,
        harness: AgentHarnessKind::Native,
        origin_device: "pc".to_string(),
    });
    match cmd_resp {
        AgentRpcResponse::CommandResult(outcome) => {
            assert_eq!(outcome.get_verdict(), PermissionVerdict::Allow);
            assert_eq!(outcome.get_exit_code(), 0);
        }
        other => panic!("expected unrestricted CommandResult in YOLO mode, got {other:?}"),
    }
    assert_eq!(
        fs::read_to_string(canon_outside.join("cmd_out.txt"))
            .unwrap()
            .trim(),
        "yolo_ok"
    );
    let net_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: "curl --version".to_string(),
        cwd: None,
        harness: AgentHarnessKind::Native,
        origin_device: "pc".to_string(),
    });
    assert!(
        matches!(net_resp, AgentRpcResponse::CommandResult(ref out) if out.get_verdict() == PermissionVerdict::Allow && out.get_exit_code() == 0)
    );
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::AutoSafe,
    });
    let restored: SandboxPolicy = engine.sandbox_engine().policy();
    assert_eq!(restored.get_mode(), SandboxMode::WorkspaceWrite);
    assert_eq!(restored.effective_network(), SandboxNetworkPolicy::DenyAll);
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn omni_delete_file_and_denied_network_escalate_and_succeed_upon_approval() {
    let base: PathBuf = make_temp_dir("sb-omni-escalate");
    let ws: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_outside: PathBuf = fs::canonicalize(&outside).unwrap();
    let inside_target: PathBuf = canon_ws.join("inside_del.txt");
    let outside_target: PathBuf = canon_outside.join("outside_del.txt");
    fs::write(&inside_target, "delete-me-inside").unwrap();
    fs::write(&outside_target, "delete-me-outside").unwrap();
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(base.join("mem.json"));
    let ask_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let (ask_out, ask_mut, ask_pending): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &ask_engine,
            &mem_store,
            TOOL_DELETE_FILE,
            &json!({"path": "inside_del.txt"}),
        )
        .unwrap();
    assert!(!ask_mut);
    assert!(ask_out.contains("require_approval"));
    let ask_apr: LlmPendingApproval =
        ask_pending.expect("AskAlways delete_file must escalate to LlmPendingApproval");
    assert!(inside_target.exists());
    let ask_resolved: AgentRpcResponse =
        ask_engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: ask_apr.get_approval_id().clone(),
            approve: true,
            switch_to_yolo: false,
        });
    assert!(matches!(
        ask_resolved,
        AgentRpcResponse::CommandResult(ref out) if out.get_exit_code() == 0
    ));
    assert!(!inside_target.exists());
    let auto_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let outside_str: String = outside_target.to_string_lossy().into_owned();
    let (_, ext_mut, ext_pending): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &auto_engine,
            &mem_store,
            TOOL_DELETE_FILE,
            &json!({"path": outside_str}),
        )
        .unwrap();
    assert!(!ext_mut);
    let ext_apr: LlmPendingApproval =
        ext_pending.expect("outside-workspace delete_file must escalate to LlmPendingApproval");
    assert!(outside_target.exists());
    let ext_resolved: AgentRpcResponse =
        auto_engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: ext_apr.get_approval_id().clone(),
            approve: true,
            switch_to_yolo: false,
        });
    assert!(matches!(
        ext_resolved,
        AgentRpcResponse::CommandResult(ref out) if out.get_exit_code() == 0
    ));
    assert!(!outside_target.exists());
    let mut deny_net: SandboxPolicy = auto_engine.sandbox_engine().policy();
    let _: &mut SandboxPolicy = deny_net.set_network(SandboxNetworkPolicy::DenyAll);
    auto_engine.set_sandbox_policy(deny_net);
    let (net_out, net_mut, net_pending): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(
            &auto_engine,
            &mem_store,
            TOOL_WEB_FETCH,
            &json!({"url": "http://127.0.0.1:9/test"}),
        )
        .unwrap();
    assert!(!net_mut);
    assert!(net_out.contains("network egress is denied by sandbox policy"));
    assert!(net_pending.is_some());
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn full_access_seatbelt_profile_and_progressive_sync_behave_cleanly() {
    let base: PathBuf = make_temp_dir("sb-full-seatbelt");
    let ws: PathBuf = base.join("ws");
    let ws2: PathBuf = base.join("ws2");
    let extra_read: PathBuf = base.join("extra-read");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&ws2).unwrap();
    fs::create_dir_all(&extra_read).unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_ws2: PathBuf = fs::canonicalize(&ws2).unwrap();
    let canon_extra: PathBuf = fs::canonicalize(&extra_read).unwrap();
    fs::write(canon_ws.join(".env"), "SECRET=1\n").unwrap();
    let mut ww_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    ww_pol
        .get_mut_allowed_read_paths()
        .push(canon_extra.clone());
    let ww_sb: SandboxEngine = SandboxEngine::new(ww_pol.clone());
    assert!(
        resolve_sandboxed_path(
            &ww_sb,
            &canon_ws,
            &canon_extra.join("a.txt").to_string_lossy(),
            SandboxAccessKind::Read,
            false,
        )
        .is_ok()
    );
    assert!(
        resolve_sandboxed_path(
            &ww_sb,
            &canon_ws,
            &canon_ws2.join("b.txt").to_string_lossy(),
            SandboxAccessKind::Write,
            true,
        )
        .is_ok()
    );
    let sbpl: String = SandboxEngine::generate_seatbelt_profile(&ww_pol, &canon_ws).unwrap();
    assert!(sbpl.contains("com.apple.SystemConfiguration.configd"));
    assert!(sbpl.contains("com.apple.networkd"));
    assert!(sbpl.contains("com.apple.trustd.agent"));
    assert!(sbpl.contains("com.apple.mDNSResponder"));
    assert!(sbpl.contains("com.apple.CoreServices.coreservicesd"));
    assert!(sbpl.contains("(allow ipc-posix-shm*)"));
    assert!(sbpl.contains("(subpath \"/tmp\")"));
    assert!(sbpl.contains("(subpath \"/private/tmp\")"));
    let full_pol: SandboxPolicy = SandboxPolicy::full_access_confirmed(canon_ws.clone());
    let full_sb: SandboxEngine = SandboxEngine::new(full_pol.clone());
    assert!(
        full_sb
            .check_path(Path::new(".env"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        full_sb
            .evaluate_command(&SandboxCommandRequest::shell(
                "eval 'echo ok' && sudo --version".to_string(),
            ))
            .is_allowed()
    );
    let mut host_env: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = host_env.insert("CUSTOM_SECRET_TOKEN".to_string(), "tok".to_string());
    let (clean_full, scrubbed_full): (BTreeMap<String, String>, Vec<String>) =
        SandboxEngine::sanitize_env_from(&full_pol, &host_env, &BTreeMap::new());
    assert_eq!(
        clean_full.get("CUSTOM_SECRET_TOKEN").map(String::as_str),
        Some("tok")
    );
    assert!(scrubbed_full.is_empty());
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
        workspace_root: Some(canon_ws2.to_string_lossy().into_owned()),
    });
    assert_eq!(
        engine.sandbox_engine().policy().get_workspace_root(),
        &canon_ws2
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn sandbox_enclosing_git_tokenizer_path_extractor_and_git_clone_escalation_cover_all_branches() {
    let base: PathBuf = make_temp_dir("sb-helpers-cov");
    let repo: PathBuf = base.join("repo");
    let sub: PathBuf = repo.join("nested").join("pkg");
    let git_dir: PathBuf = repo.join(".git");
    let common_dir: PathBuf = base.join("shared-common-git");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir_all(&git_dir).unwrap();
    fs::create_dir_all(&common_dir).unwrap();
    fs::write(
        git_dir.join("commondir"),
        common_dir.to_string_lossy().into_owned(),
    )
    .unwrap();
    let discovered_dir: Vec<PathBuf> = resolve_enclosing_git_dirs(&sub);
    assert!(discovered_dir.len() >= 2);
    let wt: PathBuf = base.join("linked-wt");
    let wt_gitdir: PathBuf = common_dir.join("worktrees").join("wt1");
    fs::create_dir_all(&wt).unwrap();
    fs::create_dir_all(&wt_gitdir).unwrap();
    fs::write(wt_gitdir.join("commondir"), "../..").unwrap();
    fs::write(
        wt.join(".git"),
        format!("gitdir: {}\n", wt_gitdir.to_string_lossy()),
    )
    .unwrap();
    let discovered_wt: Vec<PathBuf> = resolve_enclosing_git_dirs(&wt);
    assert!(discovered_wt.len() >= 2);
    assert!(resolve_enclosing_git_dirs(&base.join("nonexistent-dir")).is_empty());
    let toks: Vec<String> =
        split_shell_tokens("FOO=1 echo 'a b' \"c\\\"d\" e\\ f; cmd1 || cmd2 && cmd3 | cmd4\nlast");
    assert!(toks.contains(&";".to_string()));
    assert!(toks.contains(&"||".to_string()));
    assert!(toks.contains(&"&&".to_string()));
    assert!(toks.contains(&"|".to_string()));
    assert!(toks.contains(&"\n".to_string()));
    assert!(is_shell_env_assignment("RUST_LOG=debug"));
    assert!(!is_shell_env_assignment("=bad"));
    assert!(!is_shell_env_assignment("123=bad"));
    assert!(!is_shell_env_assignment("plain"));
    assert_eq!(extract_attached_redirection_target("2>&1"), Some(""));
    assert_eq!(
        extract_attached_redirection_target("2>/dev/null"),
        Some("/dev/null")
    );
    assert_eq!(
        extract_attached_redirection_target(">>/tmp/log"),
        Some("/tmp/log")
    );
    assert_eq!(extract_attached_redirection_target("echo"), None);
    assert_eq!(extract_path_like_arg("https://example.com/a/b"), None);
    assert_eq!(extract_path_like_arg("git@github.com:org/repo.git"), None);
    assert_eq!(extract_path_like_arg("1,5s/foo/bar/g"), None);
    assert_eq!(extract_path_like_arg("/start/s/old/new/g"), None);
    assert_eq!(extract_path_like_arg("foo|bar"), None);
    assert_eq!(extract_path_like_arg("foo\\d+bar"), None);
    assert_eq!(extract_path_like_arg("/not_a_root_dir_xyz/d"), None);
    assert_eq!(extract_path_like_arg("src/*.rs"), None);
    assert_eq!(extract_path_like_arg("--format=src/a.rs"), None);
    assert_eq!(extract_path_like_arg("--output=src/a.rs"), Some("src/a.rs"));
    assert_eq!(extract_path_like_arg("src/lib.rs"), Some("src/lib.rs"));
    let ws: PathBuf = base.join("clone-ws");
    let canon_ws: PathBuf = {
        fs::create_dir_all(&ws).unwrap();
        fs::canonicalize(&ws).unwrap()
    };
    let mut deny_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    let _: &mut SandboxPolicy = deny_pol.set_network(SandboxNetworkPolicy::DenyAll);
    let deny_sb: SandboxEngine = SandboxEngine::new(deny_pol);
    assert!(check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "", None).is_err());
    assert!(check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "-u=bad", None).is_err());
    assert!(check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "ext::sh -c id", None).is_err());
    assert!(
        check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "file://otherhost/tmp/repo", None)
            .is_err()
    );
    assert!(
        check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "file://localhost/etc/passwd", None)
            .is_err()
    );
    assert!(
        check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "https://github.com/a/b.git", None)
            .is_err()
    );
    assert!(check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "foo://", None).is_err());
    assert!(
        check_git_clone_sandbox_decision(&deny_sb, &canon_ws, "git@github.com:org/repo.git", None)
            .is_err()
    );
    assert!(check_git_clone_sandbox_decision(&deny_sb, &canon_ws, ":bad", None).is_err());
    let mut allow_host_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    let _: &mut SandboxPolicy = allow_host_pol.set_network(SandboxNetworkPolicy::AllowHosts(vec![
        "allowed.dev".to_string(),
    ]));
    let allow_host_sb: SandboxEngine = SandboxEngine::new(allow_host_pol);
    assert!(
        check_git_clone_sandbox_decision(
            &allow_host_sb,
            &canon_ws,
            "https://blocked.dev/a/b.git",
            None
        )
        .is_err()
    );
    assert!(
        check_git_clone_sandbox_decision(
            &allow_host_sb,
            &canon_ws,
            "git@blocked.dev:org/repo.git",
            None
        )
        .is_err()
    );
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut eng_deny: SandboxPolicy = engine.sandbox_engine().policy();
    let _: &mut SandboxPolicy = eng_deny.set_network(SandboxNetworkPolicy::DenyAll);
    engine.set_sandbox_policy(eng_deny);
    let clone_esc: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::GitClone {
        url: "https://github.com/org/repo.git".to_string(),
        target_dir: Some("sub-repo".to_string()),
        origin_device: "pc".to_string(),
    });
    assert!(matches!(
        clone_esc,
        AgentRpcResponse::CommandResult(ref out) if out.get_verdict() == PermissionVerdict::RequireApproval
    ));
    let outside_dir: PathBuf = base.join("outside-ls");
    fs::create_dir_all(&outside_dir).unwrap();
    let ls_esc: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ListDirectory {
        path: outside_dir.to_string_lossy().into_owned(),
        max_depth: 2,
    });
    if let AgentRpcResponse::CommandResult(outcome) = ls_esc
        && let Some(apr_id) = outcome.pending_approval_id()
    {
        let resolved: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: apr_id.to_string(),
            approve: true,
            switch_to_yolo: false,
        });
        assert!(matches!(resolved, AgentRpcResponse::DirectoryTree(_)));
    }
    let mem_store: OmniMemoryStore = OmniMemoryStore::open(base.join("omni-mem.json"));
    let outside_file_str: String = outside_dir
        .join("stat_target.txt")
        .to_string_lossy()
        .into_owned();
    let (_, _, stat_p): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_FILE_STAT,
        &json!({"path": outside_file_str}),
    )
    .unwrap();
    assert!(stat_p.is_some());
    let outside_newdir_str: String = outside_dir.join("sub").to_string_lossy().into_owned();
    let (_, _, mkdir_p): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_CREATE_DIRECTORY,
        &json!({"path": outside_newdir_str}),
    )
    .unwrap();
    assert!(mkdir_p.is_some());
    let (_, _, cp_p): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &engine,
        &mem_store,
        TOOL_COPY_FILE,
        &json!({"from": outside_file_str, "to": outside_newdir_str}),
    )
    .unwrap();
    assert!(cp_p.is_some());
    let git_denied_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut git_denied_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    git_denied_pol
        .get_mut_denied_commands()
        .push("git".to_string());
    git_denied_engine.set_sandbox_policy(git_denied_pol);
    let (_, _, gs_p): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&git_denied_engine, &mem_store, TOOL_GIT_STATUS, &json!({})).unwrap();
    assert!(gs_p.is_some());
    let (_, _, gd_p): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&git_denied_engine, &mem_store, TOOL_GIT_DIFF, &json!({})).unwrap();
    assert!(gd_p.is_some());
    let (_, _, gl_p): (String, bool, Option<LlmPendingApproval>) = try_execute_omni_tool(
        &git_denied_engine,
        &mem_store,
        TOOL_GIT_LOG,
        &json!({"limit": 3}),
    )
    .unwrap();
    assert!(gl_p.is_some());
    let restricted_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    restricted_engine.set_sandbox_policy(SandboxPolicy::restricted(
        canon_ws,
        vec!["echo".to_string()],
    ));
    let (_, _, gs_restr): (String, bool, Option<LlmPendingApproval>) =
        try_execute_omni_tool(&restricted_engine, &mem_store, TOOL_GIT_STATUS, &json!({})).unwrap();
    assert!(gs_restr.is_none());
    let nul_read: AgentRpcResponse = restricted_engine.dispatch_rpc(AgentRpcRequest::ReadFile {
        path: "bad\0file.txt".to_string(),
        max_bytes: 4096,
    });
    assert!(matches!(nul_read, AgentRpcResponse::Error { .. }));
    let ask_engine: AgentRuntimeEngine =
        AgentRuntimeEngine::create(ws, None, DevicePlatform::MacOs, PermissionMode::AskAlways);
    let nul_write: AgentRpcResponse = ask_engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: "bad\0out.txt".to_string(),
        content: "x".to_string(),
        origin_device: "test".to_string(),
    });
    assert!(matches!(nul_write, AgentRpcResponse::FileWriteResult(_)));
    let _: AgentRpcResponse = ask_engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::Yolo,
    });
    assert!(ask_engine.sandbox_engine().policy().is_unrestricted());
    let _: AgentRpcResponse = ask_engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::AutoSafe,
    });
    assert!(!ask_engine.sandbox_engine().policy().is_unrestricted());
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}
