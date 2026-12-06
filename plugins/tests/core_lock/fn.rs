use super::*;

static LOCK_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn make_lock_tmp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = LOCK_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("{prefix}-{}-{seq}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

fn create_lock_registry(base: &Path) -> PluginRegistry {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut reg: PluginRegistry = PluginRegistry::create(
        base.to_path_buf(),
        PermissionMode::default(),
        base.join(PLUGINS_CONFIG_FILE_NAME),
        base.join(PLUGINS_DIR_NAME),
        exec,
    );
    register_all_first_party_plugins(&mut reg);
    reg
}

#[test]
fn disabling_or_uninstalling_any_core_plugin_returns_core_plugin_locked() {
    let tmp: PathBuf = make_lock_tmp_dir("euv-plugins-core-lock");
    let mut reg: PluginRegistry = create_lock_registry(&tmp);
    let core_ids: [&str; 5] = [
        PLUGIN_ID_CORE_CHAT,
        PLUGIN_ID_CORE_MODELS,
        PLUGIN_ID_CORE_PERMISSIONS,
        PLUGIN_ID_CORE_THEME,
        PLUGIN_ID_CORE_PLUGINS,
    ];
    for core_id in core_ids.iter() {
        assert!(reg.is_enabled(core_id));
        assert!(reg.is_locked(core_id));
        assert_eq!(
            reg.disable_plugin(core_id),
            Err(PluginActionError::CorePluginLocked {
                plugin_id: (*core_id).to_string(),
            })
        );
        assert_eq!(
            reg.set_plugin_enabled(core_id, false),
            Err(PluginActionError::CorePluginLocked {
                plugin_id: (*core_id).to_string(),
            })
        );
        assert_eq!(
            reg.uninstall_plugin(core_id),
            Err(PluginActionError::CorePluginLocked {
                plugin_id: (*core_id).to_string(),
            })
        );
        assert!(reg.is_enabled(core_id));
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn tampered_persisted_config_cannot_disable_any_mandatory_core_plugin() {
    let tmp: PathBuf = make_lock_tmp_dir("euv-plugins-tamper");
    let mut reg: PluginRegistry = create_lock_registry(&tmp);
    let core_ids: [&str; 5] = [
        PLUGIN_ID_CORE_CHAT,
        PLUGIN_ID_CORE_MODELS,
        PLUGIN_ID_CORE_PERMISSIONS,
        PLUGIN_ID_CORE_THEME,
        PLUGIN_ID_CORE_PLUGINS,
    ];
    let mut overrides: BTreeMap<String, bool> = BTreeMap::new();
    for core_id in core_ids.iter() {
        let _: Option<bool> = overrides.insert((*core_id).to_string(), false);
    }
    let _: Option<bool> = overrides.insert(PLUGIN_ID_BUILTIN_SWARM.to_string(), false);
    let mut cfg: PluginRegistryConfig = PluginRegistryConfig::default();
    let _: &mut PluginRegistryConfig = cfg.set_enabled_overrides(overrides);
    reg.apply_persisted_config(&cfg);
    for core_id in core_ids.iter() {
        assert!(reg.is_enabled(core_id));
    }
    assert!(!reg.is_enabled(PLUGIN_ID_BUILTIN_SWARM));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn core_permissions_commands_switch_modes_and_plan_mode_blocks_mutating_tools() {
    let tmp: PathBuf = make_lock_tmp_dir("euv-plugins-perms");
    let mut reg: PluginRegistry = create_lock_registry(&tmp);
    let plan_req: PluginCommandRequest =
        PluginCommandRequest::new("/plan".to_string(), String::new(), "/plan".to_string());
    let plan_res: PluginCommandResult = reg.dispatch_command(&plan_req).unwrap();
    assert!(plan_res.get_ok());
    assert_eq!(
        reg.get_host().get_permission_mode(),
        PermissionMode::PlanReadOnly
    );
    let mutating_call: PluginToolCallRequest = PluginToolCallRequest::new(
        "run_command".to_string(),
        r#"{"command":"echo hi"}"#.to_string(),
    );
    let blocked: PluginToolCallResult = reg.dispatch_tool_call(&mutating_call).unwrap();
    assert!(!blocked.get_ok());
    let yolo_req: PluginCommandRequest =
        PluginCommandRequest::new("/yolo".to_string(), String::new(), "/yolo".to_string());
    let yolo_res: PluginCommandResult = reg.dispatch_command(&yolo_req).unwrap();
    assert!(yolo_res.get_ok());
    assert_eq!(reg.get_host().get_permission_mode(), PermissionMode::Yolo);
    let allowed: PluginToolCallResult = reg.dispatch_tool_call(&mutating_call).unwrap();
    assert!(allowed.get_ok());
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}
