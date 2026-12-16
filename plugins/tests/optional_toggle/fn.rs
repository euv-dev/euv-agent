use super::*;

static TOGGLE_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn make_toggle_tmp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = TOGGLE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("{prefix}-{}-{seq}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

fn create_toggle_registry(base: &Path) -> PluginRegistry {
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
fn toggling_every_optional_plugin_off_and_on_updates_views_commands_and_tools() {
    let tmp: PathBuf = make_toggle_tmp_dir("euv-plugins-toggle");
    let mut reg: PluginRegistry = create_toggle_registry(&tmp);
    let optional_cases: [(&str, &str, &str, Option<&str>); 12] = [
        (
            PLUGIN_ID_BUILTIN_EXPLORER,
            VIEW_ID_BUILTIN_EXPLORER_PANE,
            "/diff",
            Some("git_diff"),
        ),
        (
            PLUGIN_ID_BUILTIN_SCHEDULES,
            VIEW_ID_BUILTIN_SCHEDULES,
            "/schedule",
            None,
        ),
        (
            PLUGIN_ID_BUILTIN_SKILLS,
            VIEW_ID_BUILTIN_SKILLS,
            "/skills",
            None,
        ),
        (
            PLUGIN_ID_BUILTIN_TERMINAL,
            VIEW_ID_BUILTIN_TERMINAL,
            "/run",
            Some("run_command"),
        ),
        (
            PLUGIN_ID_BUILTIN_SWARM,
            VIEW_ID_BUILTIN_SWARM,
            "/swarm",
            Some("swarm_status"),
        ),
        (
            PLUGIN_ID_BUILTIN_PEER_BRIDGE,
            VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS,
            "/host",
            None,
        ),
        (
            PLUGIN_ID_BUILTIN_COMMAND_PALETTE,
            VIEW_ID_BUILTIN_COMMAND_PALETTE_MODAL,
            "/palette",
            None,
        ),
        (
            PLUGIN_ID_BUILTIN_MEMORY,
            VIEW_ID_MEMORY,
            "/memory",
            Some("memory_recall"),
        ),
        (
            PLUGIN_ID_BUILTIN_DEEPSEARCH,
            VIEW_ID_DEEPSEARCH,
            "/deepsearch",
            Some("deepsearch_workspace"),
        ),
        (
            PLUGIN_ID_BUILTIN_REPLAY,
            VIEW_ID_REPLAY,
            "/replay",
            Some("replay_summary"),
        ),
        (
            PLUGIN_ID_BUILTIN_VOICE,
            VIEW_ID_VOICE,
            "/voice",
            Some(TOOL_TEXT_TO_SPEECH),
        ),
        (
            PLUGIN_ID_BUILTIN_COMPUTER_USE,
            VIEW_ID_COMPUTER_USE,
            CMD_COMPUTER_USE,
            Some(TOOL_COMPUTER_USE_LIST_APPS),
        ),
    ];
    for (plugin_id, view_id, trigger, maybe_tool) in optional_cases.iter() {
        assert!(reg.is_enabled(plugin_id));
        assert!(reg.find_enabled_view(view_id).is_some());
        assert_eq!(
            reg.lookup_command(trigger),
            CommandLookupOutcome::Enabled {
                plugin_id: (*plugin_id).to_string(),
            }
        );
        if let Some(tool_name) = maybe_tool {
            assert!(
                reg.active_tools()
                    .iter()
                    .any(|(_, t): &(String, PluginToolSpec)| t.get_name() == tool_name)
            );
        }
        assert_eq!(
            reg.uninstall_plugin(plugin_id),
            Err(PluginActionError::CannotUninstallBuiltin {
                plugin_id: (*plugin_id).to_string(),
            })
        );
        reg.disable_plugin(plugin_id).unwrap();
        assert!(!reg.is_enabled(plugin_id));
        assert!(reg.find_enabled_view(view_id).is_none());
        let cmd_req: PluginCommandRequest = PluginCommandRequest::new(
            (*trigger).to_string(),
            String::new(),
            (*trigger).to_string(),
        );
        assert!(reg.dispatch_command(&cmd_req).is_none());
        assert!(matches!(
            reg.lookup_command(trigger),
            CommandLookupOutcome::Disabled { .. }
        ));
        if let Some(tool_name) = maybe_tool {
            assert!(
                !reg.active_tools()
                    .iter()
                    .any(|(_, t): &(String, PluginToolSpec)| t.get_name() == tool_name)
            );
            let tool_req: PluginToolCallRequest =
                PluginToolCallRequest::new((*tool_name).to_string(), "{}".to_string());
            assert!(reg.dispatch_tool_call(&tool_req).is_none());
        }
        reg.enable_plugin(plugin_id).unwrap();
        assert!(reg.is_enabled(plugin_id));
        assert!(reg.find_enabled_view(view_id).is_some());
        assert_eq!(
            reg.lookup_command(trigger),
            CommandLookupOutcome::Enabled {
                plugin_id: (*plugin_id).to_string(),
            }
        );
        if let Some(tool_name) = maybe_tool {
            assert!(
                reg.active_tools()
                    .iter()
                    .any(|(_, t): &(String, PluginToolSpec)| t.get_name() == tool_name)
            );
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn schedules_plugin_ticks_when_armed_and_stops_when_disabled() {
    let tmp: PathBuf = make_toggle_tmp_dir("euv-plugins-sched-tick");
    let mut reg: PluginRegistry = create_toggle_registry(&tmp);
    assert_eq!(reg.next_tick_delay_ms(10_000), None);
    let add_req: PluginCommandRequest = PluginCommandRequest::new(
        "/schedule".to_string(),
        "add 5 check repository health".to_string(),
        "/schedule add 5 check repository health".to_string(),
    );
    let res: PluginCommandResult = reg.dispatch_command(&add_req).unwrap();
    assert!(res.get_ok());
    assert!(reg.next_tick_delay_ms(0).is_some());
    assert!(reg.poll_background_ticks(u64::MAX - 10_000));
    reg.disable_plugin(PLUGIN_ID_BUILTIN_SCHEDULES).unwrap();
    assert_eq!(reg.next_tick_delay_ms(0), None);
    assert!(!reg.poll_background_ticks(u64::MAX - 5_000));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}
