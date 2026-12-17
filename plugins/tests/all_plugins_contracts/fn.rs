use super::*;

fn make_plugin_test_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n: u64 = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("euv-agent-plug-{tag}-{}-{n}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

fn create_full_plugin_registry(root: &Path) -> PluginRegistry {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut reg: PluginRegistry = PluginRegistry::create(
        root.to_path_buf(),
        PermissionMode::AutoSafe,
        root.join("plugins.json"),
        root.join("plugins"),
        exec,
    );
    register_all_first_party_plugins(&mut reg);
    reg
}

fn dispatch_cmd(registry: &mut PluginRegistry, trigger: &str, args: &str) -> PluginCommandResult {
    let raw: String = if args.is_empty() {
        trigger.to_string()
    } else {
        format!("{trigger} {args}")
    };
    let req: PluginCommandRequest =
        PluginCommandRequest::new(trigger.to_string(), args.to_string(), raw);
    registry
        .dispatch_command(&req)
        .unwrap_or_else(|| panic!("expected Some for {trigger} {args}"))
}

#[test]
fn core_chat_models_theme_plugins_and_palette_commands_fulfill_contracts() {
    let root: PathBuf = make_plugin_test_dir("core-cmds");
    let mut registry: PluginRegistry = create_full_plugin_registry(&root);
    let help_res: PluginCommandResult = dispatch_cmd(&mut registry, "/help", "");
    assert!(help_res.get_ok());
    assert_eq!(help_res.focus_view_id_ref(), Some(VIEW_ID_CORE_CHAT));
    let status_res: PluginCommandResult = dispatch_cmd(&mut registry, "/status", "");
    assert!(status_res.get_ok());
    assert!(!status_res.get_blocks().is_empty());
    let clear_res: PluginCommandResult = dispatch_cmd(&mut registry, "/clear", "");
    assert!(clear_res.get_ok());
    let new_default: PluginCommandResult = dispatch_cmd(&mut registry, "/new", "");
    assert!(new_default.get_ok());
    let new_named: PluginCommandResult = dispatch_cmd(&mut registry, "/new", "Sprint Planning");
    assert!(new_named.get_markdown().contains("Sprint Planning"));
    let compact_default: PluginCommandResult = dispatch_cmd(&mut registry, "/compact", "");
    assert!(compact_default.get_ok());
    let compact_focus: PluginCommandResult = dispatch_cmd(&mut registry, "/compact", "auth flow");
    assert!(compact_focus.get_markdown().contains("auth flow"));
    let model_default: PluginCommandResult = dispatch_cmd(&mut registry, "/model", "");
    assert!(model_default.get_ok());
    assert_eq!(
        model_default.focus_view_id_ref(),
        Some(VIEW_ID_CORE_MODELS_MODAL)
    );
    let models_named: PluginCommandResult = dispatch_cmd(&mut registry, "/models", "gpt-4.1");
    assert!(models_named.get_markdown().contains("gpt-4.1"));
    let effort_default: PluginCommandResult = dispatch_cmd(&mut registry, "/effort", "");
    assert!(effort_default.get_ok());
    let effort_high: PluginCommandResult = dispatch_cmd(&mut registry, "/effort", "high");
    assert!(effort_high.get_markdown().contains("high"));
    let harness_default: PluginCommandResult = dispatch_cmd(&mut registry, "/harness", "");
    assert!(harness_default.get_ok());
    let harness_custom: PluginCommandResult = dispatch_cmd(&mut registry, "/harness", "strict");
    assert!(harness_custom.get_markdown().contains("strict"));
    let theme_default: PluginCommandResult = dispatch_cmd(&mut registry, "/theme", "");
    assert_eq!(
        theme_default.focus_view_id_ref(),
        Some(VIEW_ID_CORE_THEME_SETTINGS)
    );
    let settings_dark: PluginCommandResult = dispatch_cmd(&mut registry, "/settings", "nord dark");
    assert!(settings_dark.get_markdown().contains("nord dark"));
    let plugins_res: PluginCommandResult = dispatch_cmd(&mut registry, "/plugins", "");
    assert_eq!(plugins_res.focus_view_id_ref(), Some(VIEW_ID_CORE_PLUGINS));
    let plugin_alias: PluginCommandResult = dispatch_cmd(&mut registry, "/plugin", "");
    assert!(plugin_alias.get_ok());
    let pal_default: PluginCommandResult = dispatch_cmd(&mut registry, "/palette", "");
    assert_eq!(
        pal_default.focus_view_id_ref(),
        Some(VIEW_ID_BUILTIN_COMMAND_PALETTE_MODAL)
    );
    let pal_query: PluginCommandResult = dispatch_cmd(&mut registry, "/palette", "export");
    assert!(pal_query.get_markdown().contains("export"));
    assert!(!registry.active_commands().is_empty());
    assert!(
        !registry
            .enabled_views_for_slot(PluginSlotKind::RightPane)
            .is_empty()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn explorer_terminal_skills_and_peer_bridge_commands_and_tools_fulfill_contracts() {
    let root: PathBuf = make_plugin_test_dir("ws-plugins");
    let mut registry: PluginRegistry = create_full_plugin_registry(&root);
    let diff_res: PluginCommandResult = dispatch_cmd(&mut registry, "/diff", "src/lib.rs");
    assert!(diff_res.get_ok());
    let ls_res: PluginCommandResult = dispatch_cmd(&mut registry, "/ls", "");
    assert!(ls_res.get_ok());
    let search_res: PluginCommandResult = dispatch_cmd(&mut registry, "/search", "PluginRegistry");
    assert!(search_res.get_ok());
    let read_res: PluginCommandResult = dispatch_cmd(&mut registry, "/read", "Cargo.toml");
    assert!(read_res.get_ok());
    assert_eq!(registry.get_host().active_file_ref(), Some("Cargo.toml"));
    let edit_res: PluginCommandResult = dispatch_cmd(&mut registry, "/edit", "src/lib.rs");
    assert!(edit_res.get_ok());
    for tool_name in ["list_directory", "read_file", "write_file", "git_diff"] {
        let req: PluginToolCallRequest = PluginToolCallRequest::new(
            tool_name.to_string(),
            r#"{"path":"src/lib.rs"}"#.to_string(),
        );
        let res: PluginToolCallResult = registry.dispatch_tool_call(&req).unwrap();
        assert!(res.get_ok());
        assert!(res.get_output().contains("src/lib.rs"));
    }
    let search_tool: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "search_workspace".to_string(),
            r#"{"query":"fn main"}"#.to_string(),
        ))
        .unwrap();
    assert!(search_tool.get_ok());
    assert!(search_tool.get_output().contains("fn main"));
    let run_empty: PluginCommandResult = dispatch_cmd(&mut registry, "/run", "");
    assert!(!run_empty.get_ok());
    let run_ok: PluginCommandResult = dispatch_cmd(&mut registry, "/run", "cargo check");
    assert!(run_ok.get_ok());
    let exec_ok: PluginCommandResult = dispatch_cmd(&mut registry, "/exec", "ls -la");
    assert!(exec_ok.get_ok());
    let clone_empty: PluginCommandResult = dispatch_cmd(&mut registry, "/clone", "");
    assert!(!clone_empty.get_ok());
    let clone_ok: PluginCommandResult =
        dispatch_cmd(&mut registry, "/clone", "https://example.com/repo.git");
    assert!(clone_ok.get_ok());
    let git_default: PluginCommandResult = dispatch_cmd(&mut registry, "/git", "");
    assert!(git_default.get_ok());
    let git_log: PluginCommandResult = dispatch_cmd(&mut registry, "/git", "log -n 3");
    assert!(git_log.get_markdown().contains("log -n 3"));
    let run_tool_empty: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "run_command".to_string(),
            "{}".to_string(),
        ))
        .unwrap();
    assert!(!run_tool_empty.get_ok());
    let run_tool_ok: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "run_command".to_string(),
            r#"{"command":"echo ok"}"#.to_string(),
        ))
        .unwrap();
    assert!(run_tool_ok.get_ok());
    let skills_res: PluginCommandResult = dispatch_cmd(&mut registry, "/skills", "");
    assert!(skills_res.get_ok());
    let mcp_res: PluginCommandResult = dispatch_cmd(&mut registry, "/mcp", "");
    assert!(mcp_res.get_ok());
    let rules_res: PluginCommandResult = dispatch_cmd(&mut registry, "/rules", "");
    assert!(rules_res.get_ok());
    let reload_res: PluginCommandResult = dispatch_cmd(&mut registry, "/reload", "");
    assert!(reload_res.get_ok());
    let load_empty: PluginCommandResult = dispatch_cmd(&mut registry, "/load", "");
    assert!(!load_empty.get_ok());
    let load_ok: PluginCommandResult = dispatch_cmd(&mut registry, "/load", "rust-standards");
    assert!(load_ok.get_ok());
    let unload_ok: PluginCommandResult = dispatch_cmd(&mut registry, "/unload", "rust-standards");
    assert!(unload_ok.get_ok());
    let peers_idle: PluginCommandResult = dispatch_cmd(&mut registry, "/peers", "");
    assert!(peers_idle.get_markdown().contains("disconnected"));
    let connect_empty: PluginCommandResult = dispatch_cmd(&mut registry, "/connect", "");
    assert!(!connect_empty.get_ok());
    let host_default: PluginCommandResult = dispatch_cmd(&mut registry, "/host", "");
    assert!(host_default.get_ok());
    assert!(registry.next_tick_delay_ms(1_000).is_some());
    let connect_ok: PluginCommandResult = dispatch_cmd(&mut registry, "/connect", "10.0.0.5:8787");
    assert!(connect_ok.get_ok());
    let peers_conn: PluginCommandResult = dispatch_cmd(&mut registry, "/peers", "");
    assert!(peers_conn.get_markdown().contains("10.0.0.5:8787"));
    let disc: PluginCommandResult = dispatch_cmd(&mut registry, "/disconnect", "");
    assert!(disc.get_ok());
    assert!(
        registry
            .set_plugin_enabled(PLUGIN_ID_BUILTIN_PEER_BRIDGE, false)
            .is_err()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn analytics_and_swarm_plugin_tools_cover_metrics_filtering_and_subagent_lifecycle() {
    let root: PathBuf = make_plugin_test_dir("analytics-swarm");
    let store_path: PathBuf = root.join("analytics.json");
    let store: AnalyticsStore = AnalyticsStore::open(store_path);
    let mut evt: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = evt
        .set_timestamp_epoch_secs(1_700_000_000)
        .set_thread_id("thread-1".to_string())
        .set_thread_title("Demo".to_string())
        .set_provider_name("openai".to_string())
        .set_model_id("gpt-4.1".to_string())
        .set_prompt_tokens(120)
        .set_completion_tokens(80)
        .set_total_tokens(200)
        .set_elapsed_ms(450)
        .set_tool_calls(2)
        .set_success(true);
    store.record_event(evt).unwrap();
    let mut plugin: AnalyticsPlugin = AnalyticsPlugin::with_store(store.clone());
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut host: PluginHostContext =
        PluginHostContext::create(root.clone(), PermissionMode::AutoSafe, exec);
    let cmd_default: PluginCommandResult = plugin
        .handle_command(
            &PluginCommandRequest::new(
                CMD_ANALYTICS.to_string(),
                String::new(),
                CMD_ANALYTICS.to_string(),
            ),
            &mut host,
        )
        .unwrap();
    assert!(cmd_default.get_ok());
    assert_eq!(cmd_default.focus_view_id_ref(), Some(VIEW_ID_ANALYTICS));
    for arg in [
        "min",
        "hour",
        "day",
        "month",
        "year",
        "gpt-4.1",
        "day gpt-4.1",
    ] {
        let res: PluginCommandResult = plugin
            .handle_command(
                &PluginCommandRequest::new(
                    CMD_STATS.to_string(),
                    arg.to_string(),
                    format!("{CMD_STATS} {arg}"),
                ),
                &mut host,
            )
            .unwrap();
        assert!(res.get_ok());
    }
    let tool_res: PluginToolCallResult = plugin
        .handle_tool_call(
            &PluginToolCallRequest::new(
                TOOL_ANALYTICS_SUMMARY.to_string(),
                r#"{"granularity":"year","model_id":"gpt-4.1"}"#.to_string(),
            ),
            &mut host,
        )
        .unwrap();
    assert!(tool_res.get_ok());
    let snap: AnalyticsDashboardSnapshot = from_str(tool_res.get_output()).unwrap();
    assert_eq!(snap.get_granularity(), AnalyticsGranularity::Year);
    let empty_blocks: Vec<DynamicUiBlock> =
        AnalyticsPlugin::build_summary_blocks(&AnalyticsDashboardSnapshot::default());
    assert_eq!(empty_blocks.len(), 1);
    let populated_snap: AnalyticsDashboardSnapshot =
        store.aggregate(AnalyticsGranularity::Year, 1_700_000_100, None);
    let full_blocks: Vec<DynamicUiBlock> = AnalyticsPlugin::build_summary_blocks(&populated_snap);
    assert_eq!(full_blocks.len(), 2);
    let mut registry: PluginRegistry = create_full_plugin_registry(&root);
    let swarm_status: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "swarm_status".to_string(),
            "{}".to_string(),
        ))
        .unwrap();
    assert!(swarm_status.get_ok());
    let swarm_add: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "swarm_add".to_string(),
            r#"{"name":"auditor"}"#.to_string(),
        ))
        .unwrap();
    assert!(swarm_add.get_output().contains("auditor"));
    let swarm_post: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "swarm_post".to_string(),
            r#"{"text":"hello board"}"#.to_string(),
        ))
        .unwrap();
    assert!(swarm_post.get_ok());
    let swarm_kill: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "swarm_kill".to_string(),
            r#"{"name":"auditor"}"#.to_string(),
        ))
        .unwrap();
    assert!(swarm_kill.get_ok());
    let spawn_adhoc: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "subagent_spawn".to_string(),
            r#"{"name":"planner","brief":"Outline steps","role":"reviewer","workspace_mode":"inherit","read_only":true}"#.to_string(),
        ))
        .unwrap();
    assert!(spawn_adhoc.get_ok());
    let async_adhoc: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "subagent_spawn_async".to_string(),
            r#"{"name":"checker","brief":"Run checks","role":"verifier","workspace_mode":"inherit","read_only":true}"#.to_string(),
        ))
        .unwrap();
    assert!(async_adhoc.get_ok());
    let msg_empty: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "subagent_message".to_string(),
            r#"{"to":"planner","text":"  "}"#.to_string(),
        ))
        .unwrap();
    assert!(!msg_empty.get_ok());
    let msg_ok: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "subagent_message".to_string(),
            r#"{"from":"coordinator","to":"planner","text":"Start audit"}"#.to_string(),
        ))
        .unwrap();
    assert!(msg_ok.get_ok());
    let board_read: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "subagent_board_read".to_string(),
            r#"{"since_seq":0,"limit":10}"#.to_string(),
        ))
        .unwrap();
    assert!(board_read.get_ok());
    assert!(board_read.get_output().contains("Start audit"));
    let cancel_missing: PluginToolCallResult = registry
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "subagent_cancel".to_string(),
            r#"{"task_id":"missing-task"}"#.to_string(),
        ))
        .unwrap();
    assert!(!cancel_missing.get_ok());
    let speak_empty: PluginCommandResult = dispatch_cmd(&mut registry, "/speak", "");
    assert!(!speak_empty.get_ok());
    let speak_async: PluginCommandResult = dispatch_cmd(&mut registry, "/speak", "hello async tts");
    assert!(speak_async.get_ok());
    assert!(!speak_async.get_blocks().is_empty());
    let tts_alias: PluginCommandResult = dispatch_cmd(&mut registry, "/tts", "alias async test");
    assert!(tts_alias.get_ok());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
