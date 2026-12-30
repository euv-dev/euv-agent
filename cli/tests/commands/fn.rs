use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn make_temp_cli_dirs(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-test-{tag}-{nanos}"));
    let cfg: PathBuf = root.join("config");
    let ws: PathBuf = root.join("workspace");
    fs::create_dir_all(&cfg).expect("create cfg dir");
    fs::create_dir_all(&ws).expect("create ws dir");
    (root, cfg, ws)
}

#[cfg(not(target_arch = "wasm32"))]
fn run_cli_cmd(args: Vec<String>) -> (i32, String, String) {
    let mut stdin: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let code: i32 = CliApp::run_with_io(args, &mut stdin, &mut stdout, &mut stderr);
    (
        code,
        String::from_utf8_lossy(&stdout).into_owned(),
        String::from_utf8_lossy(&stderr).into_owned(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn status_models_threads_sandbox_plugins_and_mcp_subcommands_share_config_dir() {
    let (root, cfg, ws): (PathBuf, PathBuf, PathBuf) = make_temp_cli_dirs("mgmt");
    let cfg_s: String = cfg.to_string_lossy().into_owned();
    let ws_s: String = ws.to_string_lossy().into_owned();
    let (st_code, st_out, st_err): (i32, String, String) = run_cli_cmd(vec![
        "status".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(st_code, EXIT_OK, "status stderr: {st_err}");
    let st_json: Value = from_str::<Value>(&st_out).expect("status json");
    assert_eq!(st_json["workspace_path"].as_str(), Some(ws_s.as_str()));
    assert!(st_json["active_thread_id"].as_str().is_some());
    let secret_key: &str = "sk-cli-secret-must-never-print-42";
    let (add_code, add_out, add_err): (i32, String, String) = run_cli_cmd(vec![
        "models".to_string(),
        "add".to_string(),
        "http://127.0.0.1:18080/v1".to_string(),
        "gpt-cli-test".to_string(),
        secret_key.to_string(),
        "--wire-api".to_string(),
        "openai_chat".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(add_code, EXIT_OK, "models add stderr: {add_err}");
    assert!(!add_out.contains(secret_key));
    assert!(!add_err.contains(secret_key));
    let (list_code, list_out, list_err): (i32, String, String) = run_cli_cmd(vec![
        "models".to_string(),
        "list".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(list_code, EXIT_OK, "models list stderr: {list_err}");
    assert!(!list_out.contains(secret_key));
    let cat_json: Value = from_str::<Value>(&list_out).expect("models list json");
    let local_arr: &Vec<Value> = cat_json["local_models"]
        .as_array()
        .expect("local_models array");
    assert_eq!(local_arr.len(), 1);
    let added_pid: String = local_arr[0]["profile_id"]
        .as_str()
        .expect("profile_id")
        .to_string();
    assert_eq!(local_arr[0]["model_id"].as_str(), Some("gpt-cli-test"));
    let (use_code, _, use_err): (i32, String, String) = run_cli_cmd(vec![
        "models".to_string(),
        "use".to_string(),
        added_pid.clone(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(use_code, EXIT_OK, "models use stderr: {use_err}");
    let (rm_code, _, rm_err): (i32, String, String) = run_cli_cmd(vec![
        "models".to_string(),
        "remove".to_string(),
        added_pid,
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(rm_code, EXIT_OK, "models remove stderr: {rm_err}");
    let (new_code, new_out, new_err): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "new".to_string(),
        "CLI Plan Thread".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(new_code, EXIT_OK, "threads new stderr: {new_err}");
    let new_json: Value = from_str::<Value>(&new_out).expect("threads new json");
    let created_tid: String = new_json["thread_id"]
        .as_str()
        .expect("created thread_id")
        .to_string();
    let (tl_code, tl_out, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "list".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(tl_code, EXIT_OK);
    let tl_json: Value = from_str::<Value>(&tl_out).expect("threads list json");
    assert!(tl_json["threads"].as_array().expect("threads").len() >= 2);
    let (show_code, show_out, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "show".to_string(),
        created_tid.clone(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(show_code, EXIT_OK);
    assert!(show_out.contains("CLI Plan Thread"));
    let (exp_code, exp_out, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "export".to_string(),
        created_tid.clone(),
        "--format".to_string(),
        "markdown".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(exp_code, EXIT_OK);
    assert!(exp_out.contains("CLI Plan Thread"));
    let (del_code, _, del_err): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "delete".to_string(),
        created_tid,
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(del_code, EXIT_OK, "threads delete stderr: {del_err}");
    let (sb_code, sb_out, _): (i32, String, String) = run_cli_cmd(vec![
        "sandbox".to_string(),
        "status".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(sb_code, EXIT_OK);
    let sb_json: Value = from_str::<Value>(&sb_out).expect("sandbox status json");
    assert_eq!(sb_json["policy"]["mode"].as_str(), Some("WorkspaceWrite"));
    let (sb_set_code, _, sb_set_err): (i32, String, String) = run_cli_cmd(vec![
        "sandbox".to_string(),
        "set".to_string(),
        "read_only".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(sb_set_code, EXIT_OK, "sandbox set stderr: {sb_set_err}");
    let (sb_check_code, sb_check_out, _): (i32, String, String) = run_cli_cmd(vec![
        "sandbox".to_string(),
        "status".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(sb_check_code, EXIT_OK);
    let sb_check_json: Value = from_str::<Value>(&sb_check_out).expect("sandbox check json");
    assert_eq!(sb_check_json["policy"]["mode"].as_str(), Some("ReadOnly"));
    let (pl_code, pl_out, _): (i32, String, String) = run_cli_cmd(vec![
        "plugins".to_string(),
        "list".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(pl_code, EXIT_OK);
    let pl_json: Value = from_str::<Value>(&pl_out).expect("plugins json");
    let plugins_arr: &Vec<Value> = pl_json["plugins"].as_array().expect("plugins array");
    assert!(!plugins_arr.is_empty());
    let toggle_id: String = plugins_arr
        .iter()
        .find(|p: &&Value| !p["locked"].as_bool().unwrap_or(true))
        .and_then(|p: &Value| p["id"].as_str())
        .expect("unlockable plugin")
        .to_string();
    let (dis_code, _, dis_err): (i32, String, String) = run_cli_cmd(vec![
        "plugins".to_string(),
        "disable".to_string(),
        toggle_id.clone(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(dis_code, EXIT_OK, "plugins disable stderr: {dis_err}");
    let (en_code, _, en_err): (i32, String, String) = run_cli_cmd(vec![
        "plugins".to_string(),
        "enable".to_string(),
        toggle_id,
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(en_code, EXIT_OK, "plugins enable stderr: {en_err}");
    let mcp_cfg: &str = r#"{"mcpServers":{"demo-local":{"command":"echo","args":["hi"]}}}"#;
    fs::write(ws.join(".mcp.json"), mcp_cfg).expect("write .mcp.json");
    let (mcp_code, mcp_out, _): (i32, String, String) = run_cli_cmd(vec![
        "mcp".to_string(),
        "status".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s,
        "--workspace".to_string(),
        ws_s,
    ]);
    assert_eq!(mcp_code, EXIT_OK);
    let mcp_json: Value = from_str::<Value>(&mcp_out).expect("mcp status json");
    assert!(mcp_json["count"].as_u64().unwrap_or(0) >= 1);
    assert!(mcp_out.contains("demo-local"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn slash_command_prefix_completion_uses_canonical_catalog() {
    let catalog: Vec<CommandCatalogItem> = SlashCommandRouter::catalog();
    let matches: Vec<CommandCatalogItem> =
        InteractiveTerminal::complete_slash_command("/mo ?", &catalog);
    assert!(
        matches
            .iter()
            .any(|item: &CommandCatalogItem| item.get_trigger() == "/mode")
    );
    assert!(matches.iter().any(|item: &CommandCatalogItem| {
        item.get_aliases()
            .iter()
            .any(|alias: &String| alias == "/model")
    }));
    let formatted: String = InteractiveTerminal::format_slash_completions("/mo ?", &catalog);
    assert!(formatted.contains("/mode"));
    assert!(formatted.contains("/model"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cli_human_mode_errors_approvals_repl_help_and_one_shot_slash_paths() {
    let (root, cfg, ws): (PathBuf, PathBuf, PathBuf) = make_temp_cli_dirs("human-err");
    let cfg_s: String = cfg.to_string_lossy().into_owned();
    let ws_s: String = ws.to_string_lossy().into_owned();
    let (st_h, st_out, _): (i32, String, String) = run_cli_cmd(vec![
        "status".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(st_h, EXIT_OK);
    assert!(st_out.contains("Thread:"));
    let (sb_h, sb_out, _): (i32, String, String) = run_cli_cmd(vec![
        "sandbox".to_string(),
        "status".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(sb_h, EXIT_OK);
    assert!(sb_out.contains("Sandbox mode:"));
    let (sb_bad, _, _): (i32, String, String) = run_cli_cmd(vec![
        "sandbox".to_string(),
        "set".to_string(),
        "not_a_mode".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(sb_bad, EXIT_USAGE_ERROR);
    let (sb_unconf, _, _): (i32, String, String) = run_cli_cmd(vec![
        "sandbox".to_string(),
        "set".to_string(),
        "full_access".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(sb_unconf, EXIT_RUNTIME_ERROR);
    let (sb_conf, _, _): (i32, String, String) = run_cli_cmd(vec![
        "sandbox".to_string(),
        "set".to_string(),
        "full_access".to_string(),
        "--confirm".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(sb_conf, EXIT_OK);
    let (mcp_empty, mcp_empty_out, _): (i32, String, String) = run_cli_cmd(vec![
        "mcp".to_string(),
        "list".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(mcp_empty, EXIT_OK);
    assert!(mcp_empty_out.contains("No local MCP servers discovered."));
    fs::write(
        ws.join(".mcp.json"),
        r#"{"mcpServers":{"cli-human-mcp":{"command":"echo","args":["ok"]}}}"#,
    )
    .expect("write .mcp.json");
    let (mcp_pop, mcp_pop_out, _): (i32, String, String) = run_cli_cmd(vec![
        "mcp".to_string(),
        "status".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(mcp_pop, EXIT_OK);
    assert!(mcp_pop_out.contains("cli-human-mcp"));
    let (pl_h, pl_out, _): (i32, String, String) = run_cli_cmd(vec![
        "plugins".to_string(),
        "list".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(pl_h, EXIT_OK);
    assert!(!pl_out.trim().is_empty());
    let (pl_en_err, _, _): (i32, String, String) = run_cli_cmd(vec![
        "plugins".to_string(),
        "enable".to_string(),
        "nonexistent.plugin".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(pl_en_err, EXIT_RUNTIME_ERROR);
    let (pl_dis_err, _, _): (i32, String, String) = run_cli_cmd(vec![
        "plugins".to_string(),
        "disable".to_string(),
        "nonexistent.plugin".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(pl_dis_err, EXIT_RUNTIME_ERROR);
    let (th_show_miss, _, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "show".to_string(),
        "missing-thread-id".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(th_show_miss, EXIT_RUNTIME_ERROR);
    let (th_del_miss, _, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "delete".to_string(),
        "missing-thread-id".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(th_del_miss, EXIT_RUNTIME_ERROR);
    let (th_exp_miss, _, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "export".to_string(),
        "missing-thread-id".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(th_exp_miss, EXIT_RUNTIME_ERROR);
    let (th_exp_bad, _, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "export".to_string(),
        "--format".to_string(),
        "yaml".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(th_exp_bad, EXIT_USAGE_ERROR);
    let (th_exp_json, th_exp_json_out, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "export".to_string(),
        "--format".to_string(),
        "json".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(th_exp_json, EXIT_OK);
    assert!(from_str::<Value>(&th_exp_json_out).is_ok());
    let (th_exp_md_json, th_exp_md_json_out, _): (i32, String, String) = run_cli_cmd(vec![
        "threads".to_string(),
        "export".to_string(),
        "--format".to_string(),
        "md".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(th_exp_md_json, EXIT_OK);
    assert!(from_str::<Value>(&th_exp_md_json_out).is_ok());
    let (appr_list, appr_list_out, _): (i32, String, String) = run_cli_cmd(vec![
        "approvals".to_string(),
        "list".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(appr_list, EXIT_OK);
    assert!(appr_list_out.contains("No pending"));
    let (appr_ok_miss, _, _): (i32, String, String) = run_cli_cmd(vec![
        "approvals".to_string(),
        "approve".to_string(),
        "apr-nonexistent".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(appr_ok_miss, EXIT_RUNTIME_ERROR);
    let (appr_deny_miss, _, _): (i32, String, String) = run_cli_cmd(vec![
        "approvals".to_string(),
        "deny".to_string(),
        "apr-nonexistent".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(appr_deny_miss, EXIT_RUNTIME_ERROR);
    let (empty_run, _, _): (i32, String, String) = run_cli_cmd(vec![
        "run".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(empty_run, EXIT_USAGE_ERROR);
    let (slash_json, slash_json_out, _): (i32, String, String) = run_cli_cmd(vec![
        "run".to_string(),
        "/status".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(slash_json, EXIT_OK);
    let slash_val: Value = from_str::<Value>(&slash_json_out).expect("slash json");
    assert_eq!(slash_val["ok"].as_bool(), Some(true));
    let mut repl_in: Cursor<Vec<u8>> =
        Cursor::new(b"\n/?\n/mo ?\n/modex\n/unknowncmdxyz\n".to_vec());
    let mut repl_out: Vec<u8> = Vec::new();
    let mut repl_err: Vec<u8> = Vec::new();
    let repl_code: i32 = CliApp::run_with_io(
        vec![
            "chat".to_string(),
            "--new".to_string(),
            "--config-dir".to_string(),
            cfg_s,
            "--workspace".to_string(),
            ws_s,
        ],
        &mut repl_in,
        &mut repl_out,
        &mut repl_err,
    );
    assert_eq!(repl_code, EXIT_OK);
    let repl_out_txt: String = String::from_utf8_lossy(&repl_out).into_owned();
    assert!(repl_out_txt.contains("/mode"));
    fs::write(
        ws.join(".mcp.json"),
        "{\"mcpServers\":{\"srv-on\":{\"command\":\"echo\",\"args\":[\"1\"]},\"srv-off\":{\"command\":\"echo\",\"args\":[\"2\"],\"disabled\":true}}}",
    )
    .expect("write mixed mcp");
    let mut tty_in: Cursor<Vec<u8>> = Cursor::new(b"/status\n".to_vec());
    let mut tty_out: Vec<u8> = Vec::new();
    let mut tty_err: Vec<u8> = Vec::new();
    let piped_code: i32 = run_cli_with_context(
        vec![
            "--config-dir".to_string(),
            cfg.to_string_lossy().into_owned(),
            "--workspace".to_string(),
            ws.to_string_lossy().into_owned(),
        ],
        (&mut tty_in, &mut tty_out, &mut tty_err),
        (false, true),
        None,
    );
    assert_eq!(piped_code, EXIT_OK);
    let mut mcp_out: Vec<u8> = Vec::new();
    let mut mcp_err: Vec<u8> = Vec::new();
    let mcp_code: i32 = run_cli_with_context(
        vec![
            "mcp".to_string(),
            "status".to_string(),
            "--config-dir".to_string(),
            cfg.to_string_lossy().into_owned(),
            "--workspace".to_string(),
            ws.to_string_lossy().into_owned(),
        ],
        (&mut Cursor::new(Vec::new()), &mut mcp_out, &mut mcp_err),
        (true, true),
        None,
    );
    assert_eq!(mcp_code, EXIT_OK);
    let mcp_txt: String = String::from_utf8_lossy(&mcp_out).into_owned();
    assert!(mcp_txt.contains("srv-on") && mcp_txt.contains("srv-off"));
    let mut boot_opts: SessionBootOptions =
        SessionBootOptions::new(PersistentStoragePaths::from_config_dir(&cfg), ws.clone());
    let _: &mut SessionBootOptions = boot_opts.set_user_home(None);
    let mut ctrl_cov: AgentSessionController =
        AgentSessionController::boot(boot_opts).expect("boot cli cov");
    let first_unlockable: Option<String> = ctrl_cov.plugin_registry().try_read().ok().and_then(
        |reg: RwLockReadGuard<'_, PluginRegistry>| {
            reg.snapshots()
                .into_iter()
                .find(|s: &PluginStatusSnapshot| !s.get_locked())
                .map(|s: PluginStatusSnapshot| s.get_manifest().get_id().clone())
        },
    );
    let rend_h: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, false, false, false);
    if let Some(pid) = first_unlockable {
        let mut p_out: Vec<u8> = Vec::new();
        let mut p_err: Vec<u8> = Vec::new();
        let dis_c: i32 = execute_plugins_command(
            &mut ctrl_cov,
            &PluginsSubcommand::Disable {
                plugin_id: pid.clone(),
            },
            &rend_h,
            &mut p_out,
            &mut p_err,
        );
        assert_eq!(dis_c, EXIT_OK);
        let en_c: i32 = execute_plugins_command(
            &mut ctrl_cov,
            &PluginsSubcommand::Enable { plugin_id: pid },
            &rend_h,
            &mut p_out,
            &mut p_err,
        );
        assert_eq!(en_c, EXIT_OK);
    }
    let _: Vec<SessionEvent> = ctrl_cov.set_permission_mode(PermissionMode::AskAlways);
    let _: AgentRpcResponse = ctrl_cov
        .engine()
        .dispatch_rpc(AgentRpcRequest::ExecuteCommand {
            command: "echo cli-appr-1".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "cli-test".to_string(),
        });
    let _: AgentRpcResponse = ctrl_cov
        .engine()
        .dispatch_rpc(AgentRpcRequest::ExecuteCommand {
            command: "echo cli-appr-2".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "cli-test".to_string(),
        });
    let pending_ids: Vec<String> = ctrl_cov
        .engine()
        .permission_policy_snapshot()
        .get_pending()
        .iter()
        .map(|p: &PendingApproval| p.get_id().clone())
        .collect();
    assert!(pending_ids.len() >= 2);
    let mut a_out: Vec<u8> = Vec::new();
    let mut a_err: Vec<u8> = Vec::new();
    assert_eq!(
        execute_approvals_command(
            &mut ctrl_cov,
            &ApprovalsSubcommand::List,
            &rend_h,
            &mut a_out,
            &mut a_err,
        ),
        EXIT_OK
    );
    assert_eq!(
        execute_approvals_command(
            &mut ctrl_cov,
            &ApprovalsSubcommand::Approve {
                approval_id: pending_ids[0].clone(),
                bypass_sandbox: true,
            },
            &rend_h,
            &mut a_out,
            &mut a_err,
        ),
        EXIT_OK
    );
    assert_eq!(
        execute_approvals_command(
            &mut ctrl_cov,
            &ApprovalsSubcommand::Deny {
                approval_id: pending_ids[1].clone(),
            },
            &rend_h,
            &mut a_out,
            &mut a_err,
        ),
        EXIT_OK
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
