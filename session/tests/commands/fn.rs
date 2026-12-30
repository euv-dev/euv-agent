use super::*;

#[test]
fn slash_command_router_handles_modes_yolo_restore_threads_snapshots_and_plugins() {
    let ws: PathBuf = PathBuf::from(".");
    let mut opts: SessionBootOptions = SessionBootOptions::isolated_memory(ws);
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AutoSafe));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot controller");
    let catalog: Vec<CommandCatalogItem> = SlashCommandRouter::catalog();
    assert!(
        catalog
            .iter()
            .any(|c: &CommandCatalogItem| c.get_trigger() == "/help")
    );
    assert!(
        catalog
            .iter()
            .any(|c: &CommandCatalogItem| c.get_trigger() == "/yolo")
    );
    assert!(
        catalog
            .iter()
            .any(|c: &CommandCatalogItem| c.get_trigger() == "/threads")
    );
    let help_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/help").expect("help");
    assert!(matches!(
        help_out,
        SlashDispatchOutcome::Handled {
            should_exit: false,
            ..
        }
    ));
    let status_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/status").expect("status");
    assert!(matches!(status_out, SlashDispatchOutcome::Handled { .. }));
    let pre_yolo_mode: SandboxMode = ctrl.engine().sandbox_engine().policy().get_mode();
    assert_eq!(pre_yolo_mode, SandboxMode::WorkspaceWrite);
    let yolo_on: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/yolo on").expect("yolo on");
    assert!(matches!(yolo_on, SlashDispatchOutcome::Handled { .. }));
    assert_eq!(
        ctrl.status_snapshot().get_permission_mode(),
        PermissionMode::Yolo
    );
    assert_eq!(
        ctrl.engine().sandbox_engine().policy().get_mode(),
        SandboxMode::FullAccess
    );
    let yolo_off: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/yolo off").expect("yolo off");
    assert!(matches!(yolo_off, SlashDispatchOutcome::Handled { .. }));
    assert_ne!(
        ctrl.status_snapshot().get_permission_mode(),
        PermissionMode::Yolo
    );
    assert_eq!(
        ctrl.engine().sandbox_engine().policy().get_mode(),
        pre_yolo_mode
    );
    let mode_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/mode ask").expect("mode ask");
    assert!(matches!(mode_out, SlashDispatchOutcome::Handled { .. }));
    assert_eq!(
        ctrl.status_snapshot().get_permission_mode(),
        PermissionMode::AskAlways
    );
    let plan_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/plan design refactor").expect("plan");
    assert!(matches!(plan_out, SlashDispatchOutcome::Handled { .. }));
    assert_eq!(
        ctrl.status_snapshot().get_permission_mode(),
        PermissionMode::PlanReadOnly
    );
    let swarm_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/swarm status").expect("swarm");
    assert!(matches!(swarm_out, SlashDispatchOutcome::Handled { .. }));
    let new_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/new").expect("new");
    assert!(matches!(new_out, SlashDispatchOutcome::Handled { .. }));
    assert_eq!(ctrl.threads().len(), 2);
    let clear_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/clear").expect("clear");
    assert!(matches!(clear_out, SlashDispatchOutcome::Handled { .. }));
    let sb_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox status").expect("sandbox");
    assert!(matches!(sb_out, SlashDispatchOutcome::Handled { .. }));
    let plugins_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/plugins").expect("plugins");
    assert!(matches!(plugins_out, SlashDispatchOutcome::Handled { .. }));
    let mcp_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/mcp").expect("mcp");
    assert!(matches!(mcp_out, SlashDispatchOutcome::Handled { .. }));
    let ws_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/workspace").expect("workspace");
    assert!(matches!(ws_out, SlashDispatchOutcome::Handled { .. }));
    let plain_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "Explain async Rust").expect("prompt");
    assert_eq!(
        plain_out,
        SlashDispatchOutcome::DispatchPrompt {
            prompt: "Explain async Rust".to_string()
        }
    );
    let exit_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/exit").expect("exit");
    assert!(matches!(
        exit_out,
        SlashDispatchOutcome::Handled {
            should_exit: true,
            ..
        }
    ));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn slash_commands_snapshot_rollback_threads_models_and_json_snapshots() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-session-cmd-persist-{nanos}"));
    let data_dir: PathBuf = root.join("data");
    let ws: PathBuf = root.join("ws");
    fs::create_dir_all(&ws).expect("create ws");
    fs::write(ws.join("note.txt"), "before-snapshot").expect("write initial");
    let paths: PersistentStoragePaths = PersistentStoragePaths::from_config_dir(&data_dir);
    let mut opts: SessionBootOptions = SessionBootOptions::new(paths, ws.clone());
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AutoSafe));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot persistent controller");
    let first_tid: String = ctrl.active_thread_id().to_string();
    let charter_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/charter Ship headless engine")
            .expect("charter");
    assert!(matches!(charter_out, SlashDispatchOutcome::Handled { .. }));
    let snap_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/snapshot checkpoint-1")
            .expect("snapshot");
    assert!(matches!(snap_out, SlashDispatchOutcome::Handled { .. }));
    let list_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/snapshots").expect("snapshots");
    assert!(matches!(list_out, SlashDispatchOutcome::Handled { .. }));
    let _: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/charter clear").expect("clear charter");
    assert!(
        !ctrl
            .active_thread()
            .expect("active thread")
            .get_task_charter()
            .has_active_content()
    );
    let rb_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/rollback latest --confirm")
            .expect("rollback");
    assert!(matches!(rb_out, SlashDispatchOutcome::Handled { .. }));
    assert!(
        ctrl.active_thread()
            .expect("active thread after rollback")
            .get_task_charter()
            .has_active_content()
    );
    let exp_md: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/export markdown").expect("export md");
    assert!(matches!(exp_md, SlashDispatchOutcome::Handled { .. }));
    let exp_json: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/export json").expect("export json");
    assert!(matches!(exp_json, SlashDispatchOutcome::Handled { .. }));
    let _: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/new").expect("new thread");
    assert_ne!(ctrl.active_thread_id(), first_tid.as_str());
    let switch_cmd: String = format!("/threads switch {first_tid}");
    let switch_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, &switch_cmd).expect("switch thread");
    assert!(matches!(switch_out, SlashDispatchOutcome::Handled { .. }));
    assert_eq!(ctrl.active_thread_id(), first_tid.as_str());
    let models_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/models").expect("models");
    assert!(matches!(models_out, SlashDispatchOutcome::Handled { .. }));
    let snap: SessionStatusSnapshot = ctrl.status_snapshot();
    let snap_json: String = to_string(&snap).expect("serialize status snapshot");
    let snap_back: SessionStatusSnapshot =
        from_str(&snap_json).expect("deserialize status snapshot");
    assert_eq!(snap_back, snap);
    let sample_ev: SessionEvent = SessionEvent::Notice {
        thread_id: first_tid,
        message: "ok".to_string(),
    };
    let ev_json: String = to_string(&sample_ev).expect("serialize session event");
    let ev_back: SessionEvent = from_str(&ev_json).expect("deserialize session event");
    assert_eq!(ev_back, sample_ev);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn slash_commands_cover_chat_modes_workspace_tools_sandbox_plugins_peers_and_errors() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-session-cmd-full-{nanos}"));
    let data_dir: PathBuf = root.join("data");
    let ws: PathBuf = root.join("ws");
    let ws2: PathBuf = root.join("ws2");
    fs::create_dir_all(&ws).expect("create ws");
    fs::create_dir_all(&ws2).expect("create ws2");
    fs::write(ws.join("sample.txt"), "alpha beta gamma\nsecond line\n").expect("write sample");
    let mem_opts: SessionBootOptions = SessionBootOptions::isolated_memory(ws.clone());
    let mut mem_ctrl: AgentSessionController =
        AgentSessionController::boot(mem_opts).expect("boot memory ctrl");
    assert!(SlashCommandRouter::parse_and_execute(&mut mem_ctrl, "/snapshot s1").is_err());
    assert!(SlashCommandRouter::parse_and_execute(&mut mem_ctrl, "/rollback").is_err());
    let empty_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut mem_ctrl, "   ").expect("empty");
    assert!(matches!(
        empty_out,
        SlashDispatchOutcome::Handled {
            events,
            should_exit: false
        } if events.is_empty()
    ));
    let unesc_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut mem_ctrl, "//literal command")
            .expect("unescape");
    assert_eq!(
        unesc_out,
        SlashDispatchOutcome::DispatchPrompt {
            prompt: "/literal command".to_string()
        }
    );
    let native_opts: SessionBootOptions = SessionBootOptions::default_native(ws.clone());
    assert!(!native_opts.get_storage_paths().get_memory_only());
    let paths: PersistentStoragePaths = PersistentStoragePaths::from_config_dir(&data_dir);
    let mut opts: SessionBootOptions = SessionBootOptions::new(paths, ws.clone());
    let _: &mut SessionBootOptions =
        opts.set_permission_mode_override(Some(PermissionMode::AutoSafe));
    let mut ctrl: AgentSessionController =
        AgentSessionController::boot(opts).expect("boot persistent controller");
    let first_tid: String = ctrl.active_thread_id().to_string();
    let _: &AsyncSubAgentScheduler = ctrl.subagent_scheduler();
    let _: &VoiceEngineHandle = ctrl.voice_engine();
    let _: &mut ApprovalCoordinator = ctrl.approval_coordinator_mut();
    let _: &SubagentTreeCoordinator = ctrl.subagent_coordinator();
    assert!(ctrl.set_workspace_path(Path::new("   ")).is_err());
    let second_tid: String = ctrl.create_thread(Some("Secondary"));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/threads").expect("threads default"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/threads list").expect("threads list"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/threads switch").is_err());
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/threads delete").is_err());
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/threads bogus").is_err());
    let del_cmd: String = format!("/threads delete {second_tid}");
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, &del_cmd).expect("threads delete"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert_eq!(ctrl.active_thread_id(), first_tid.as_str());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/plan").expect("plan empty"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/plan exit").expect("plan exit"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert_eq!(
        *ctrl
            .active_thread()
            .expect("active thread")
            .get_chat_execution_mode(),
        ChatExecutionMode::Standard
    );
    let swarm_dispatch: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/swarm Coordinate audit")
            .expect("swarm start");
    assert_eq!(
        swarm_dispatch,
        SlashDispatchOutcome::DispatchPrompt {
            prompt: "Coordinate audit".to_string()
        }
    );
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/swarm board").expect("swarm board"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/swarm title Release Team")
            .expect("swarm title"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/swarm status").expect("swarm status"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/swarm stop").expect("swarm stop"),
        SlashDispatchOutcome::Handled { .. }
    ));
    let goal_dispatch: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/goal Ship release v2")
            .expect("goal start");
    assert_eq!(
        goal_dispatch,
        SlashDispatchOutcome::DispatchPrompt {
            prompt: "Ship release v2".to_string()
        }
    );
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/goal status").expect("goal status"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/goal cancel").expect("goal cancel"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/loop 30s Check CI").expect("loop start"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/loop status").expect("loop status"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/loop stop").expect("loop stop"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox audit")
            .expect("sandbox audit empty"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox check sample.txt")
            .expect("sandbox check"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox check").is_err());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox audit")
            .expect("sandbox audit populated"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox mode").is_err());
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox mode bogus").is_err());
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox mode full_access").is_err());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox mode full_access --confirm")
            .expect("sandbox full access confirmed"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox workspace_write")
            .expect("sandbox direct mode"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/sandbox unknownsub").is_err());
    let unlockable_id: String = {
        let snaps: Vec<PluginStatusSnapshot> =
            AgentSafeSync::rwlock_read(ctrl.plugin_registry()).snapshots();
        snaps
            .iter()
            .find(|s: &&PluginStatusSnapshot| !s.get_locked())
            .map(|s: &PluginStatusSnapshot| s.get_manifest().get_id().clone())
            .expect("unlockable plugin")
    };
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/plugins enable").is_err());
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/plugins disable").is_err());
    assert!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/plugins enable missing.id").is_err()
    );
    assert!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/plugins disable missing.id").is_err()
    );
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/plugins bogus").is_err());
    let dis_cmd: String = format!("/plugins disable {unlockable_id}");
    let en_cmd: String = format!("/plugins enable {unlockable_id}");
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, &dis_cmd).expect("plugin disable"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, &en_cmd).expect("plugin enable"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/snapshot list")
            .expect("snapshot list empty"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/snapshot save cp-one")
            .expect("snapshot save"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/snapshot delete").is_err());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/snapshot delete latest")
            .expect("snapshot delete"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/charter").expect("charter empty"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/charter goal Deliver full parity")
            .expect("charter goal"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/charter status")
            .expect("charter status"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/mode").expect("mode show"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/model").expect("model show"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(
            &mut ctrl,
            "/model set http://127.0.0.1:18080/v1 gpt-cmd-test sk-cmd-secret openai_chat"
        )
        .expect("model set"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/model gpt-cmd-test")
            .expect("model select local"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/model nonexistent-model").is_err());
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/model remote:host-gpt").is_err());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/models").expect("models local"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/compact").is_err());
    if let Some(thread) = ctrl.active_thread_mut() {
        for idx in 0..4_usize {
            thread.get_mut_messages().push(ConversationMessage::new(
                format!("m-compact-{idx}"),
                if idx % 2 == 0 {
                    ConversationRole::User
                } else {
                    ConversationRole::Assistant
                },
                "author".to_string(),
                "10:00".to_string(),
                format!("turn body {idx}"),
            ));
        }
    }
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/compact").expect("compact"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/diff").expect("diff none"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/diff sample.txt").expect("diff path"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/exec echo ok").expect("exec"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/git --version").expect("git"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/search alpha").expect("search hit"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/search zzz_missing_999")
            .expect("search miss"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/list").expect("list"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/ls").expect("ls"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/read sample.txt").expect("read ok"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/read missing.txt").expect("read miss"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/edit created.txt written-body")
            .expect("edit"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/rules").expect("rules"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/skills").expect("skills"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/skill load missing-skill")
            .expect("load skill"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/skill unload missing-skill")
            .expect("unload skill"),
        SlashDispatchOutcome::Handled { .. }
    ));
    fs::write(
        ws.join(".mcp.json"),
        r#"{"mcpServers":{"cmd-mcp":{"command":"echo","args":["ok"]}}}"#,
    )
    .expect("write .mcp.json");
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/reload").expect("reload rules"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/mcp").expect("mcp populated"),
        SlashDispatchOutcome::Handled { .. }
    ));
    let ws2_cmd: String = format!("/workspace {}", ws2.display());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, &ws2_cmd).expect("workspace set"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/cancel").expect("cancel"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/export xml").is_err());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/export md").expect("export md"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/effort high").expect("effort"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/harness native").expect("harness"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/run workflow demo").expect("workflow"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/settings").expect("settings"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/host status").expect("host stopped"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/host uri").is_err());
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/host stop").expect("host stop idle"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/peers").expect("peers empty"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/disconnect").expect("disconnect empty"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/host 127.0.0.1:0 host-pair-tok-42")
            .expect("host start"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/host status").expect("host running"),
        SlashDispatchOutcome::Handled { .. }
    ));
    let uri_out: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/host uri").expect("host uri");
    assert!(matches!(uri_out, SlashDispatchOutcome::Handled { .. }));
    let endpoint: String = ctrl
        .remote_coordinator()
        .local_host_endpoint()
        .expect("host endpoint");
    let pair_uri: String = PeerPairingPayload::new(
        1,
        "cmd-peer-1".to_string(),
        "Cmd Peer".to_string(),
        endpoint,
        "host-pair-tok-42".to_string(),
        "ws".to_string(),
    )
    .to_unified_pair_uri();
    let connect_cmd: String = format!("/connect {pair_uri}");
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, &connect_cmd).expect("connect uri"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/peers").expect("peers populated"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/models").expect("models with remote"),
        SlashDispatchOutcome::Handled { .. }
    ));
    let remote_model_cmd: String = "/model remote:gpt-cmd-test".to_string();
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, &remote_model_cmd)
            .expect("select remote model"),
        SlashDispatchOutcome::Handled { .. }
    ));
    let secrets: Vec<String> = ctrl.collect_known_secrets();
    assert!(secrets.iter().any(|s: &String| s == "sk-cmd-secret"));
    assert!(secrets.iter().any(|s: &String| s == "host-pair-tok-42"));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/revoke").expect("revoke"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/disconnect").expect("disconnect active"),
        SlashDispatchOutcome::Handled { .. }
    ));
    assert!(matches!(
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/host stop").expect("host stop active"),
        SlashDispatchOutcome::Handled { .. }
    ));
    let _: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/new").expect("fresh empty thread");
    assert!(SlashCommandRouter::parse_and_execute(&mut ctrl, "/retry").is_err());
    let skill_dir: PathBuf = ws.join(".claude").join("skills").join("demo-cov");
    fs::create_dir_all(&skill_dir).expect("skill dir");
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: demo-cov\ndescription: Coverage demo skill\n---\nBody\n",
    )
    .expect("write skill");
    fs::write(
        ws.join(".mcp.json"),
        "{\"mcpServers\":{\"cov-srv\":{\"command\":\"echo\",\"args\":[\"ok\"]}}}",
    )
    .expect("write mcp");
    let _: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/reload").expect("reload rules");
    let rules_pop: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/rules").expect("rules populated");
    assert!(matches!(rules_pop, SlashDispatchOutcome::Handled { .. }));
    let skills_pop: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/skills").expect("skills populated");
    assert!(matches!(skills_pop, SlashDispatchOutcome::Handled { .. }));
    let mcp_pop: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/mcp").expect("mcp populated");
    assert!(matches!(mcp_pop, SlashDispatchOutcome::Handled { .. }));
    let read_miss: SlashDispatchOutcome =
        SlashCommandRouter::parse_and_execute(&mut ctrl, "/read missing_cov_file.rs")
            .expect("read missing");
    assert!(matches!(read_miss, SlashDispatchOutcome::Handled { .. }));
    let clone_cmd: SlashDispatchOutcome = SlashCommandRouter::parse_and_execute(
        &mut ctrl,
        "/clone https://invalid.local/repo.git cloned_cov",
    )
    .expect("clone dispatch");
    assert!(matches!(clone_cmd, SlashDispatchOutcome::Handled { .. }));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
