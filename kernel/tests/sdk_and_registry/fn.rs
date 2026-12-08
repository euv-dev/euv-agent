use super::*;

fn make_kernel_test_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n: u64 = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("euv-agent-kern-{tag}-{}-{n}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

#[test]
fn host_context_kv_logs_blocks_and_noop_executor_cover_all_transports() {
    let root: PathBuf = make_kernel_test_dir("host-ctx");
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut ctx: PluginHostContext =
        PluginHostContext::create(root.clone(), PermissionMode::AutoSafe, exec.clone());
    assert!(!ctx.workspace_name().is_empty());
    assert!(ctx.active_file_ref().is_none());
    let _: &mut PluginHostContext = ctx.set_active_file(Some("src/main.rs".to_string()));
    assert_eq!(ctx.active_file_ref(), Some("src/main.rs"));
    let seq: u64 = ctx.publish_event(
        "ext.demo",
        PluginEventKind::CommandDispatched,
        "ok".to_string(),
    );
    assert!(seq >= 1);
    ctx.push_log("ext.demo", "boot complete".to_string());
    let logs: Vec<(String, String)> = ctx.drain_logs();
    assert_eq!(logs.len(), 1);
    assert!(ctx.drain_logs().is_empty());
    ctx.emit_block(DynamicUiBlock::Callout {
        title: "Notice".to_string(),
        description: "Emitted".to_string(),
        tone: DynamicTone::Primary,
    });
    let blocks: Vec<DynamicUiBlock> = ctx.drain_emitted_blocks();
    assert_eq!(blocks.len(), 1);
    assert!(ctx.drain_emitted_blocks().is_empty());
    ctx.kv_set("ext.demo", "token".to_string(), "abc".to_string());
    assert_eq!(ctx.kv_get("ext.demo", "token"), Some("abc"));
    assert_eq!(ctx.kv_get("ext.demo", "missing"), None);
    let static_tp: DynamicToolTransport = DynamicToolTransport::StaticTemplate {
        response_template: "plugin={{plugin_id}} ws={{workspace_name}} args={{args}}".to_string(),
        blocks: vec![DynamicUiBlock::Callout {
            title: "Hello {{plugin_id}}".to_string(),
            description: "In {{workspace}}".to_string(),
            tone: DynamicTone::Success,
        }],
    };
    let static_res: PluginToolCallResult = exec
        .execute_transport(
            "ext.demo",
            "ping",
            &static_tp,
            "{\"x\":1}",
            &root,
            PermissionMode::AutoSafe,
        )
        .unwrap();
    assert!(static_res.get_ok());
    assert!(static_res.get_output().contains("plugin=ext.demo"));
    assert_eq!(static_res.get_blocks().len(), 1);
    let cli_tp: DynamicToolTransport = DynamicToolTransport::Cli {
        program: "echo".to_string(),
        args_template: vec!["hi".to_string()],
        cwd_relative: String::new(),
        timeout_ms: 5_000,
        read_only: true,
    };
    assert!(
        exec.execute_transport(
            "ext.demo",
            "cli",
            &cli_tp,
            "{}",
            &root,
            PermissionMode::AutoSafe
        )
        .is_err()
    );
    let http_tp: DynamicToolTransport = DynamicToolTransport::Http {
        method: "GET".to_string(),
        url_template: "https://example.com".to_string(),
        headers: Default::default(),
        body_template: String::new(),
        timeout_ms: 5_000,
    };
    assert!(
        exec.execute_transport(
            "ext.demo",
            "http",
            &http_tp,
            "{}",
            &root,
            PermissionMode::AutoSafe
        )
        .is_err()
    );
    let mcp_tp: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "gh".to_string(),
        mcp_transport: "http".to_string(),
        command_or_url: "https://example.com/mcp".to_string(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    assert!(
        exec.execute_transport(
            "ext.demo",
            "mcp",
            &mcp_tp,
            "{}",
            &root,
            PermissionMode::AutoSafe
        )
        .is_err()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn registry_config_helpers_queries_and_error_paths_work_deterministically() {
    let root: PathBuf = make_kernel_test_dir("reg-cfg");
    assert!(
        default_plugins_config_path()
            .to_string_lossy()
            .contains("plugins.json")
    );
    assert!(
        default_plugins_dir_path()
            .to_string_lossy()
            .contains("plugins")
    );
    let missing_cfg: PluginRegistryConfig = load_plugin_registry_config(&root.join("absent.json"));
    assert!(missing_cfg.get_enabled_overrides().is_empty());
    let bad_path: PathBuf = root.join("bad.json");
    fs::write(&bad_path, "{not-json").unwrap();
    let bad_cfg: PluginRegistryConfig = load_plugin_registry_config(&bad_path);
    assert!(bad_cfg.get_enabled_overrides().is_empty());
    let cfg_path: PathBuf = root.join("nested/plugins.json");
    let mut cfg: PluginRegistryConfig = PluginRegistryConfig::default();
    let _: Option<bool> = cfg
        .get_mut_enabled_overrides()
        .insert("opt.one".to_string(), false);
    save_plugin_registry_config(&cfg_path, &cfg).unwrap();
    let reloaded: PluginRegistryConfig = load_plugin_registry_config(&cfg_path);
    assert_eq!(
        reloaded.get_enabled_overrides().get("opt.one"),
        Some(&false)
    );
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut registry: PluginRegistry = PluginRegistry::create(
        root.clone(),
        PermissionMode::AutoSafe,
        root.join("reg.json"),
        root.join("plugs"),
        exec,
    );
    assert!(registry.active_commands().is_empty());
    assert!(registry.active_theme_packs().is_empty());
    assert!(
        registry
            .enabled_views_for_slot(PluginSlotKind::CenterView)
            .is_empty()
    );
    assert!(
        registry
            .set_plugin_enabled("nonexistent.plugin", false)
            .is_err()
    );
    assert!(registry.uninstall_plugin("nonexistent.plugin").is_err());
    assert!(
        registry
            .dispatch_command(&PluginCommandRequest::new(
                "/nope".to_string(),
                String::new(),
                "/nope".to_string(),
            ))
            .is_none()
    );
    assert!(
        registry
            .dispatch_tool_call(&PluginToolCallRequest::new(
                "nope".to_string(),
                "{}".to_string()
            ))
            .is_none()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
