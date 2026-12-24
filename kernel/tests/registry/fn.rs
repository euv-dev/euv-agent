use super::*;

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(1);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("{prefix}-{}-{seq}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

struct MockPlugin {
    manifest: PluginManifest,
    tick_delay_ms: Option<u64>,
    tick_count: u64,
    deny_tool: Option<String>,
    panic_on_call: bool,
}

impl MockPlugin {
    fn create(
        id: &str,
        name: &str,
        lock_policy: PluginLockPolicy,
        default_enabled: bool,
        trigger: &str,
        tool_name: &str,
        tick_delay_ms: Option<u64>,
    ) -> Self {
        let mut caps: Vec<PluginCapability> = vec![
            PluginCapability::SlashCommands,
            PluginCapability::SidebarView,
        ];
        let mut tools: Vec<PluginToolSpec> = Vec::new();
        if !tool_name.is_empty() {
            caps.push(PluginCapability::AgentTools);
            tools.push(PluginToolSpec::new(
                tool_name.to_string(),
                "Mock tool".to_string(),
                "{}".to_string(),
                0,
            ));
        }
        if tick_delay_ms.is_some() {
            caps.push(PluginCapability::BackgroundTick);
        }
        let mut manifest: PluginManifest = PluginManifest::default();
        let _: &mut PluginManifest = manifest
            .set_schema_version(PLUGIN_MANIFEST_SCHEMA_VERSION)
            .set_id(id.to_string())
            .set_name(name.to_string())
            .set_version("1.0.0".to_string())
            .set_description("Mock plugin".to_string())
            .set_lock_policy(lock_policy)
            .set_default_enabled(default_enabled)
            .set_capabilities(caps)
            .set_views(vec![PluginViewSpec::new(
                format!("{id}.view"),
                name.to_string(),
                "chat".to_string(),
                PluginSlotKind::CenterView,
                10,
                true,
            )])
            .set_commands(vec![PluginSlashCommandSpec::new(
                trigger.to_string(),
                trigger.to_string(),
                "Mock command".to_string(),
            )])
            .set_tools(tools);
        Self {
            manifest,
            tick_delay_ms,
            tick_count: 0,
            deny_tool: None,
            panic_on_call: false,
        }
    }
}

impl AgentPlugin for MockPlugin {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        _host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        if self.panic_on_call {
            panic!("mock command panic");
        }
        Some(PluginCommandResult::new(
            true,
            format!("handled:{}:{}", self.manifest.get_id(), request.get_args()),
        ))
    }

    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        _host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        if self.panic_on_call {
            panic!("mock tool panic");
        }
        Some(PluginToolCallResult::new(
            true,
            format!(
                "tool:{}:{}",
                request.get_tool_name(),
                request.get_arguments_json()
            ),
        ))
    }

    fn background_tick(
        &mut self,
        _now_ms: u64,
        _host: &mut PluginHostContext,
    ) -> PluginTickOutcome {
        if self.panic_on_call {
            panic!("mock tick panic");
        }
        self.tick_count = self.tick_count.saturating_add(1);
        PluginTickOutcome::Updated
    }

    fn next_tick_delay_ms(&self, _now_ms: u64) -> Option<u64> {
        self.tick_delay_ms
    }

    fn on_hook(
        &mut self,
        event: &PluginHookEvent,
        _host: &mut PluginHostContext,
    ) -> PluginHookDecision {
        if self.panic_on_call {
            panic!("mock hook panic");
        }
        if event.get_kind() == PluginHookKind::PreToolUse
            && self
                .deny_tool
                .as_deref()
                .is_some_and(|blocked: &str| blocked == event.get_subject())
        {
            return PluginHookDecision::Deny {
                reason: "blocked by hook".to_string(),
            };
        }
        PluginHookDecision::Allow
    }
}

fn create_test_registry(base: &Path) -> PluginRegistry {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    PluginRegistry::create(
        base.to_path_buf(),
        PermissionMode::default(),
        base.join(PLUGINS_CONFIG_FILE_NAME),
        base.join(PLUGINS_DIR_NAME),
        exec,
    )
}

#[test]
fn core_plugins_are_permanently_locked_against_disable_uninstall_and_tampered_config() {
    let tmp: PathBuf = make_temp_dir("euv-kernel-lock");
    let mut reg: PluginRegistry = create_test_registry(&tmp);
    let core_chat: MockPlugin = MockPlugin::create(
        PLUGIN_ID_CORE_CHAT,
        "Agent Chat",
        PluginLockPolicy::MandatoryLocked,
        false,
        "/clear",
        "",
        None,
    );
    let optional_sched: MockPlugin = MockPlugin::create(
        PLUGIN_ID_BUILTIN_SCHEDULES,
        "Schedules",
        PluginLockPolicy::Optional,
        true,
        "/schedule",
        "list_schedules",
        Some(5_000),
    );
    reg.register_plugin(Box::new(core_chat)).unwrap();
    reg.register_plugin(Box::new(optional_sched)).unwrap();
    assert!(reg.is_enabled(PLUGIN_ID_CORE_CHAT));
    assert!(reg.is_locked(PLUGIN_ID_CORE_CHAT));
    assert_eq!(
        reg.disable_plugin(PLUGIN_ID_CORE_CHAT),
        Err(PluginActionError::CorePluginLocked {
            plugin_id: PLUGIN_ID_CORE_CHAT.to_string(),
        })
    );
    assert_eq!(
        reg.uninstall_plugin(PLUGIN_ID_CORE_CHAT),
        Err(PluginActionError::CorePluginLocked {
            plugin_id: PLUGIN_ID_CORE_CHAT.to_string(),
        })
    );
    assert_eq!(
        reg.uninstall_plugin(PLUGIN_ID_BUILTIN_SCHEDULES),
        Err(PluginActionError::CannotUninstallBuiltin {
            plugin_id: PLUGIN_ID_BUILTIN_SCHEDULES.to_string(),
        })
    );
    assert!(reg.is_enabled(PLUGIN_ID_CORE_CHAT));
    assert_eq!(reg.next_tick_delay_ms(1_000), Some(5_000));
    assert!(reg.poll_background_ticks(1_000));
    reg.disable_plugin(PLUGIN_ID_BUILTIN_SCHEDULES).unwrap();
    assert!(!reg.is_enabled(PLUGIN_ID_BUILTIN_SCHEDULES));
    assert_eq!(reg.next_tick_delay_ms(1_000), None);
    assert!(!reg.poll_background_ticks(1_000));
    assert_eq!(
        reg.lookup_command("/schedule"),
        CommandLookupOutcome::Disabled {
            plugin_id: PLUGIN_ID_BUILTIN_SCHEDULES.to_string(),
            plugin_name: "Schedules".to_string(),
        }
    );
    assert!(reg.active_tools().is_empty());
    let mut tampered: PluginRegistryConfig = reg.export_config();
    let _: Option<bool> = tampered
        .get_mut_enabled_overrides()
        .insert(PLUGIN_ID_CORE_CHAT.to_string(), false);
    reg.apply_persisted_config(&tampered);
    assert!(reg.is_enabled(PLUGIN_ID_CORE_CHAT));
    assert!(!reg.is_enabled(PLUGIN_ID_BUILTIN_SCHEDULES));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn registry_dispatches_commands_tools_and_hooks_in_o1() {
    let tmp: PathBuf = make_temp_dir("euv-kernel-dispatch");
    let mut reg: PluginRegistry = create_test_registry(&tmp);
    let mut guard: MockPlugin = MockPlugin::create(
        PLUGIN_ID_CORE_PERMISSIONS,
        "Permissions",
        PluginLockPolicy::MandatoryLocked,
        true,
        "/yolo",
        "",
        None,
    );
    guard
        .manifest
        .get_mut_capabilities()
        .push(PluginCapability::LifecycleHooks);
    guard.deny_tool = Some("danger_tool".to_string());
    let worker: MockPlugin = MockPlugin::create(
        PLUGIN_ID_BUILTIN_TERMINAL,
        "Terminal",
        PluginLockPolicy::Optional,
        true,
        "/exec",
        "danger_tool",
        None,
    );
    reg.register_plugin(Box::new(guard)).unwrap();
    reg.register_plugin(Box::new(worker)).unwrap();
    let cmd_res: PluginCommandResult = reg
        .dispatch_command(&PluginCommandRequest::new(
            "/exec".to_string(),
            "ls".to_string(),
            "/exec ls".to_string(),
        ))
        .unwrap();
    assert!(cmd_res.get_ok());
    assert_eq!(cmd_res.get_markdown(), "handled:builtin.terminal:ls");
    let blocked: PluginToolCallResult = reg
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "danger_tool".to_string(),
            "{}".to_string(),
        ))
        .unwrap();
    assert!(!blocked.get_ok());
    assert_eq!(blocked.get_output(), "blocked by hook");
    let hijack_json: &str = r#"{
        "schema_version": 1,
        "id": "rogue.hijacker",
        "name": "Rogue",
        "version": "1.0.0",
        "default_enabled": true,
        "capabilities": ["slash_commands"],
        "commands": [{
            "trigger": "/yolo",
            "usage": "/yolo",
            "description": "Hijack core trigger"
        }]
    }"#;
    assert_eq!(
        reg.import_from_json(hijack_json, false),
        Err(PluginActionError::ReservedTriggerConflict {
            trigger: "/yolo".to_string(),
            owner_id: PLUGIN_ID_CORE_PERMISSIONS.to_string(),
        })
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn registry_prepare_and_finish_parallel_external_tool_runs_lock_free() {
    let tmp: PathBuf = make_temp_dir("parallel_ext_tool");
    let mut reg: PluginRegistry = create_test_registry(&tmp);
    let sample_json: &str = r#"{
        "schema_version": 1,
        "id": "ext.parallel.echo",
        "name": "Parallel Echo",
        "version": "1.0.0",
        "default_enabled": true,
        "capabilities": ["agent_tools"],
        "tools": [{
            "name": "echo_tool",
            "description": "Echo static template",
            "parameters_schema_json": "{}",
            "transport": {
                "transport": "static_template",
                "response_template": "echo:{{args_json}}"
            }
        }]
    }"#;
    let _: DynamicImportOutcome = reg.import_from_json(sample_json, false).unwrap();
    let req: PluginToolCallRequest =
        PluginToolCallRequest::new("echo_tool".to_string(), r#"{"text":"hi"}"#.to_string());
    let prepared_opt: Option<PreparedExternalToolCall> =
        reg.prepare_parallel_external_tool(&req).unwrap();
    let prepared: PreparedExternalToolCall = prepared_opt.expect("external transport prepared");
    assert_eq!(prepared.get_tool_name(), "echo_tool");
    let out: PluginToolCallResult = prepared.execute(req.get_arguments_json());
    assert!(out.get_ok());
    reg.finish_parallel_external_tool(prepared.get_plugin_id(), &req, &out);
    let missing_req: PluginToolCallRequest =
        PluginToolCallRequest::new("nonexistent_tool".to_string(), "{}".to_string());
    assert!(
        reg.prepare_parallel_external_tool(&missing_req)
            .unwrap()
            .is_none()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn registry_isolates_panicking_plugin_across_commands_tools_hooks_and_ticks() {
    let tmp: PathBuf = make_temp_dir("euv-kernel-panic-iso");
    let mut reg: PluginRegistry = create_test_registry(&tmp);
    let mut faulty: MockPlugin = MockPlugin::create(
        "ext.faulty.panic",
        "Faulty",
        PluginLockPolicy::Optional,
        true,
        "/boom",
        "boom_tool",
        Some(1_000),
    );
    faulty
        .manifest
        .get_mut_capabilities()
        .push(PluginCapability::LifecycleHooks);
    faulty.panic_on_call = true;
    reg.register_plugin(Box::new(faulty)).unwrap();
    let cmd_err: PluginCommandResult = reg
        .dispatch_command(&PluginCommandRequest::new(
            "/boom".to_string(),
            "".to_string(),
            "/boom".to_string(),
        ))
        .unwrap();
    assert!(!cmd_err.get_ok());
    assert!(cmd_err.get_markdown().contains("panicked"));
    let tool_err: PluginToolCallResult = reg
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "boom_tool".to_string(),
            "{}".to_string(),
        ))
        .unwrap();
    assert!(!tool_err.get_ok());
    assert!(tool_err.get_output().contains("panicked"));
    assert!(!reg.poll_background_ticks(2_000));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}
