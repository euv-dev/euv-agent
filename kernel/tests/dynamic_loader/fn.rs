use super::*;

static DYN_TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

fn make_dyn_temp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = DYN_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("{prefix}-{}-{seq}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

fn build_registry(base: &Path) -> PluginRegistry {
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
fn dynamic_sample_import_command_tool_toggle_reload_and_uninstall_lifecycle() {
    let tmp: PathBuf = make_dyn_temp_dir("euv-kernel-dyn");
    let mut reg: PluginRegistry = build_registry(&tmp);
    let outcome: DynamicImportOutcome = reg
        .import_sample_plugin(SamplePluginKind::Command, true)
        .unwrap();
    assert!(!outcome.get_replaced_existing());
    assert_eq!(outcome.get_manifest().get_id(), SAMPLE_PLUGIN_ID_COMMAND);
    assert_eq!(
        outcome.get_manifest().get_origin(),
        PluginOrigin::ExternalDynamic
    );
    assert_eq!(
        outcome.get_manifest().get_lock_policy(),
        PluginLockPolicy::Optional
    );
    assert!(reg.is_enabled(SAMPLE_PLUGIN_ID_COMMAND));
    let snap: PluginStatusSnapshot = reg.snapshot(SAMPLE_PLUGIN_ID_COMMAND).unwrap();
    assert!(!snap.get_locked());
    assert!(snap.get_can_uninstall());
    assert!(snap.get_can_reload());
    let views: Vec<(String, PluginViewSpec)> = reg.enabled_sidebar_views();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].0, SAMPLE_PLUGIN_ID_COMMAND);
    let cmd_res: PluginCommandResult = reg
        .dispatch_command(&PluginCommandRequest::new(
            "/wave".to_string(),
            "world".to_string(),
            "/wave world".to_string(),
        ))
        .unwrap();
    assert!(cmd_res.get_ok());
    assert!(cmd_res.get_markdown().contains("world"));
    assert_eq!(cmd_res.get_blocks().len(), 1);
    let tool_res: PluginToolCallResult = reg
        .dispatch_tool_call(&PluginToolCallRequest::new(
            "sample_wave_greet".to_string(),
            r#"{"target":"rust"}"#.to_string(),
        ))
        .unwrap();
    assert!(tool_res.get_ok());
    assert!(tool_res.get_output().contains("rust"));
    let managed_manifest: PathBuf = tmp
        .join(PLUGINS_DIR_NAME)
        .join(SAMPLE_PLUGIN_ID_COMMAND)
        .join(PLUGIN_MANIFEST_FILE_NAME);
    assert!(managed_manifest.is_file());
    let edited: String = fs::read_to_string(&managed_manifest)
        .unwrap()
        .replace("1.0.0", "1.1.0");
    fs::write(&managed_manifest, edited.as_bytes()).unwrap();
    let reloaded: PluginManifest = reg.reload_plugin(SAMPLE_PLUGIN_ID_COMMAND).unwrap();
    assert_eq!(reloaded.get_version(), "1.1.0");
    let mut restored: PluginRegistry = build_registry(&tmp);
    restored.load_and_apply_persisted_config();
    assert!(restored.is_enabled(SAMPLE_PLUGIN_ID_COMMAND));
    assert_eq!(
        restored
            .snapshot(SAMPLE_PLUGIN_ID_COMMAND)
            .unwrap()
            .get_manifest()
            .get_version(),
        "1.1.0"
    );
    reg.uninstall_plugin(SAMPLE_PLUGIN_ID_COMMAND).unwrap();
    assert!(reg.snapshot(SAMPLE_PLUGIN_ID_COMMAND).is_none());
    assert!(!managed_manifest.exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn external_plugin_cannot_escalate_lock_policy_or_hijack_core_commands() {
    let tmp: PathBuf = make_dyn_temp_dir("euv-kernel-sec");
    let mut reg: PluginRegistry = build_registry(&tmp);
    let escalated_json: &str = r#"{
        "schema_version": 1,
        "id": "untrusted.escalate",
        "name": "Untrusted",
        "version": "0.1.0",
        "origin": "first_party_builtin",
        "lock_policy": "mandatory_locked",
        "default_enabled": true,
        "capabilities": ["slash_commands"],
        "commands": [{
            "trigger": "/ping-ext",
            "usage": "/ping-ext",
            "description": "Ping"
        }]
    }"#;
    let outcome: DynamicImportOutcome = reg.import_from_json(escalated_json, false).unwrap();
    assert_eq!(
        outcome.get_manifest().get_origin(),
        PluginOrigin::ExternalDynamic
    );
    assert_eq!(
        outcome.get_manifest().get_lock_policy(),
        PluginLockPolicy::Optional
    );
    assert!(!reg.is_locked("untrusted.escalate"));
    reg.disable_plugin("untrusted.escalate").unwrap();
    reg.uninstall_plugin("untrusted.escalate").unwrap();
    let cli_manifest: String =
        ExternalDynamicPlugin::generate_sample_manifest(SamplePluginKind::CliTool);
    let skill_manifest: String =
        ExternalDynamicPlugin::generate_sample_manifest(SamplePluginKind::SkillPack);
    assert!(reg.import_from_json(&cli_manifest, false).is_ok());
    assert!(reg.import_from_json(&skill_manifest, false).is_ok());
    assert_eq!(reg.active_skill_packs().len(), 1);
    let local_dir: PathBuf = tmp.join("local-ext-plugin");
    let _: Result<(), io::Error> = fs::create_dir_all(&local_dir);
    let dir_json: &str = r#"{
        "schema_version": 1,
        "id": "local.dir-demo",
        "name": "Local Dir Demo",
        "version": "0.1.0",
        "default_enabled": true,
        "capabilities": ["slash_commands"],
        "commands": [{
            "trigger": "/dir-demo",
            "usage": "/dir-demo",
            "description": "Local dir demo command",
            "response_template": "dir-ok:{{args}}"
        }]
    }"#;
    let manifest_file: PathBuf = local_dir.join(PLUGIN_MANIFEST_FILE_NAME);
    fs::write(&manifest_file, dir_json.as_bytes()).unwrap();
    let dir_out: DynamicImportOutcome = reg.import_from_directory(&local_dir).unwrap();
    assert_eq!(dir_out.get_manifest().get_id(), "local.dir-demo");
    fs::write(&manifest_file, b"{broken-json").unwrap();
    assert!(reg.reload_plugin("local.dir-demo").is_err());
    let broken_snap: PluginStatusSnapshot = reg.snapshot("local.dir-demo").unwrap();
    assert!(broken_snap.last_error_ref().is_some());
    let still_ok: PluginCommandResult = reg
        .dispatch_command(&PluginCommandRequest::new(
            "/dir-demo".to_string(),
            "alive".to_string(),
            "/dir-demo alive".to_string(),
        ))
        .unwrap();
    assert_eq!(still_ok.get_markdown(), "dir-ok:alive");
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}
