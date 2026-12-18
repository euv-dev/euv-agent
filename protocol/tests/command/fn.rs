use super::*;

#[test]
fn parses_mainstream_agent_commands_yolo_shell_and_swarm() {
    assert_eq!(AgentCommand::parse("/yolo"), Ok(AgentCommand::Yolo(None)));
    assert_eq!(
        AgentCommand::parse("/yolo on"),
        Ok(AgentCommand::Yolo(Some(true)))
    );
    assert_eq!(
        AgentCommand::parse("/yolo off"),
        Ok(AgentCommand::Yolo(Some(false)))
    );
    assert_eq!(
        AgentCommand::parse("/permissions bypass-permissions"),
        Ok(AgentCommand::Permissions(Some(PermissionMode::Yolo)))
    );
    assert_eq!(
        AgentCommand::parse("!git status --short"),
        Ok(AgentCommand::ExecShell("git status --short".to_string()))
    );
    assert_eq!(
        AgentCommand::parse("/clone https://example.com/demo.git demo"),
        Ok(AgentCommand::CloneRepo {
            url: "https://example.com/demo.git".to_string(),
            target_dir: Some("demo".to_string()),
        })
    );
    assert_eq!(
        AgentCommand::parse("/skill load rust-standards"),
        Ok(AgentCommand::LoadSkill("rust-standards".to_string()))
    );
    assert_eq!(
        AgentCommand::parse(
            "/swarm add coder --workspace share --tasks ui,api --brief Implement modules"
        ),
        Ok(AgentCommand::Swarm(SwarmCommand::Add {
            name: "coder".to_string(),
            workspace: SwarmWorkspaceMode::Share,
            brief: "Implement modules".to_string(),
            count: 1,
            tasks: vec!["ui".to_string(), "api".to_string()],
            fork: None,
        }))
    );
    assert_eq!(AgentCommand::parse("/mcp"), Ok(AgentCommand::Mcp));
    assert_eq!(AgentCommand::parse("/settings"), Ok(AgentCommand::Settings));
    assert_eq!(
        AgentCommand::parse("/theme dark"),
        Ok(AgentCommand::Theme(Some("dark".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/model set https://api.example.com/v1 gpt-5 sk-test responses"),
        Ok(AgentCommand::ConfigureModel {
            base_url: "https://api.example.com/v1".to_string(),
            model_id: "gpt-5".to_string(),
            api_key: "sk-test".to_string(),
            wire_api: ProviderWireApi::OpenAiResponses,
        })
    );
    assert_eq!(
        AgentCommand::parse("Explain how to compile this project"),
        Ok(AgentCommand::Prompt(
            "Explain how to compile this project".to_string()
        ))
    );
    assert!(!AgentCommand::default_catalog().is_empty());
}

#[test]
fn model_and_harness_commands_cover_optional_missing_and_invalid_arguments() {
    let cases: [(&str, Result<AgentCommand, String>); 15] = [
        ("/model", Ok(AgentCommand::Model(None))),
        (
            "/model gpt-5",
            Ok(AgentCommand::Model(Some("gpt-5".to_string()))),
        ),
        ("/MODEL SET", Err(ERR_CMD_MISSING_ARG.to_string())),
        (
            "/model set https://api.example.com/v1",
            Err(ERR_CMD_MISSING_ARG.to_string()),
        ),
        (
            "/model set https://api.example.com/v1 gpt-5",
            Ok(AgentCommand::ConfigureModel {
                base_url: "https://api.example.com/v1".to_string(),
                model_id: "gpt-5".to_string(),
                api_key: String::new(),
                wire_api: ProviderWireApi::OpenAiChat,
            }),
        ),
        (
            "/model set https://api.example.com/v1 claude - anthropic",
            Ok(AgentCommand::ConfigureModel {
                base_url: "https://api.example.com/v1".to_string(),
                model_id: "claude".to_string(),
                api_key: String::new(),
                wire_api: ProviderWireApi::AnthropicMessages,
            }),
        ),
        (
            "/model set https://api.example.com/v1 gemini secret google",
            Ok(AgentCommand::ConfigureModel {
                base_url: "https://api.example.com/v1".to_string(),
                model_id: "gemini".to_string(),
                api_key: "secret".to_string(),
                wire_api: ProviderWireApi::GeminiGenerateContent,
            }),
        ),
        ("/harness", Ok(AgentCommand::Harness(None))),
        (
            "/harness native",
            Ok(AgentCommand::Harness(Some(AgentHarnessKind::Native))),
        ),
        (
            "/harness claude",
            Ok(AgentCommand::Harness(Some(AgentHarnessKind::ClaudeCode))),
        ),
        (
            "/harness codex",
            Ok(AgentCommand::Harness(Some(AgentHarnessKind::Codex))),
        ),
        (
            "/harness gemini",
            Ok(AgentCommand::Harness(Some(AgentHarnessKind::GeminiCli))),
        ),
        (
            "/harness agy",
            Ok(AgentCommand::Harness(Some(AgentHarnessKind::Antigravity))),
        ),
        (
            "/harness opencode",
            Ok(AgentCommand::Harness(Some(AgentHarnessKind::OpenCode))),
        ),
        ("/harness unknown", Err(ERR_CMD_INVALID_HARNESS.to_string())),
    ];
    for (raw, expected) in cases {
        assert_eq!(AgentCommand::parse(raw), expected, "{raw}");
    }
}

#[test]
fn workspace_commands_cover_required_arguments_and_aliases() {
    let cases: [(&str, Result<AgentCommand, String>); 17] = [
        ("!", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/edit", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/edit src/main.rs", Err(ERR_CMD_MISSING_ARG.to_string())),
        (
            "/edit src/main.rs let value = 1;",
            Ok(AgentCommand::EditFile {
                path: "src/main.rs".to_string(),
                content: "let value = 1;".to_string(),
            }),
        ),
        ("/exec", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/run", Ok(AgentCommand::RunWorkflow(None))),
        ("/git", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/search", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/read", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/open", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/preview", Err(ERR_CMD_MISSING_ARG.to_string())),
        (
            "/exec cargo test",
            Ok(AgentCommand::ExecShell("cargo test".to_string())),
        ),
        (
            "/run cargo check",
            Ok(AgentCommand::ExecShell("cargo check".to_string())),
        ),
        (
            "/git status --short",
            Ok(AgentCommand::Git("status --short".to_string())),
        ),
        ("/search TODO", Ok(AgentCommand::Search("TODO".to_string()))),
        (
            "/read src/lib.rs",
            Ok(AgentCommand::ReadFile("src/lib.rs".to_string())),
        ),
        (
            "/open README.md",
            Ok(AgentCommand::ReadFile("README.md".to_string())),
        ),
    ];
    for (raw, expected) in cases {
        assert_eq!(AgentCommand::parse(raw), expected, "{raw}");
    }
    assert_eq!(
        AgentCommand::parse("/preview NOTES.md"),
        Ok(AgentCommand::ReadFile("NOTES.md".to_string()))
    );
}

#[test]
fn skill_and_connect_commands_cover_missing_and_invalid_arguments() {
    let cases: [(&str, Result<AgentCommand, String>); 9] = [
        ("/skill", Err(ERR_CMD_INVALID_SKILL_OP.to_string())),
        ("/skill load", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/skill unload", Err(ERR_CMD_MISSING_ARG.to_string())),
        (
            "/skill remove rust",
            Err(ERR_CMD_INVALID_SKILL_OP.to_string()),
        ),
        (
            "/skill LOAD rust-standards",
            Ok(AgentCommand::LoadSkill("rust-standards".to_string())),
        ),
        (
            "/skill unload rust-standards",
            Ok(AgentCommand::UnloadSkill("rust-standards".to_string())),
        ),
        ("/connect", Err(ERR_CMD_MISSING_ARG.to_string())),
        (
            "/connect http://localhost:8080",
            Ok(AgentCommand::ConnectPeer {
                endpoint: "http://localhost:8080".to_string(),
                token: None,
            }),
        ),
        (
            "/connect http://localhost:8080 secret",
            Ok(AgentCommand::ConnectPeer {
                endpoint: "http://localhost:8080".to_string(),
                token: Some("secret".to_string()),
            }),
        ),
    ];
    for (raw, expected) in cases {
        assert_eq!(AgentCommand::parse(raw), expected, "{raw}");
    }
}

#[test]
fn swarm_commands_reject_missing_and_invalid_flag_arguments() {
    let cases: [(&str, Result<AgentCommand, String>); 17] = [
        ("/swarm unknown", Err(ERR_CMD_INVALID_SWARM.to_string())),
        ("/swarm title", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/swarm kill", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/swarm post", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/swarm add", Err(ERR_CMD_MISSING_ARG.to_string())),
        (
            "/swarm add worker --workspace",
            Err(ERR_CMD_INVALID_SWARM.to_string()),
        ),
        (
            "/swarm add worker --workspace invalid brief",
            Err(ERR_CMD_INVALID_SWARM.to_string()),
        ),
        (
            "/swarm add worker --count",
            Err(ERR_CMD_INVALID_SWARM.to_string()),
        ),
        (
            "/swarm add worker --count nope brief",
            Err(ERR_CMD_INVALID_SWARM.to_string()),
        ),
        (
            "/swarm add worker --tasks",
            Err(ERR_CMD_INVALID_SWARM.to_string()),
        ),
        (
            "/swarm add worker --fork",
            Err(ERR_CMD_INVALID_SWARM.to_string()),
        ),
        (
            "/swarm add worker --brief",
            Err(ERR_CMD_MISSING_ARG.to_string()),
        ),
        ("/swarm add worker", Err(ERR_CMD_MISSING_ARG.to_string())),
        (
            "/swarm status",
            Ok(AgentCommand::Swarm(SwarmCommand::Status)),
        ),
        (
            "/swarm models",
            Ok(AgentCommand::Swarm(SwarmCommand::Models)),
        ),
        (
            "/swarm title Release audit",
            Ok(AgentCommand::Swarm(SwarmCommand::Title(
                "Release audit".to_string(),
            ))),
        ),
        (
            "/swarm kill worker-1",
            Ok(AgentCommand::Swarm(SwarmCommand::Kill(
                "worker-1".to_string(),
            ))),
        ),
    ];
    for (raw, expected) in cases {
        assert_eq!(AgentCommand::parse(raw), expected, "{raw}");
    }
}

#[test]
fn swarm_add_parses_all_flags_and_normalizes_count_and_tasks() {
    let cases: [(&str, SwarmCommand); 3] = [
        (
            "/swarm add worker Review protocol",
            SwarmCommand::Add {
                name: "worker".to_string(),
                workspace: SwarmWorkspaceMode::Inherit,
                brief: "Review protocol".to_string(),
                count: 1,
                tasks: Vec::new(),
                fork: None,
            },
        ),
        (
            "/swarm add worker --workspace branch --count 0 --tasks ui,,api --fork lead --brief Build all modules",
            SwarmCommand::Add {
                name: "worker".to_string(),
                workspace: SwarmWorkspaceMode::Branch,
                brief: "Build all modules".to_string(),
                count: 1,
                tasks: vec!["ui".to_string(), "api".to_string()],
                fork: Some("lead".to_string()),
            },
        ),
        (
            "/swarm add worker --workspace share --count 4 --fork coordinator Split the work",
            SwarmCommand::Add {
                name: "worker".to_string(),
                workspace: SwarmWorkspaceMode::Share,
                brief: "Split the work".to_string(),
                count: 4,
                tasks: Vec::new(),
                fork: Some("coordinator".to_string()),
            },
        ),
    ];
    for (raw, expected) in cases {
        assert_eq!(
            AgentCommand::parse(raw),
            Ok(AgentCommand::Swarm(expected)),
            "{raw}"
        );
    }
    assert_eq!(
        AgentCommand::parse("/swarm post Ship the release"),
        Ok(AgentCommand::Swarm(SwarmCommand::Post {
            sender: SWARM_COORDINATOR_NAME.to_string(),
            message: "Ship the release".to_string(),
        }))
    );
}

#[test]
fn remaining_commands_cover_aliases_optional_arguments_and_errors() {
    let cases: [(&str, Result<AgentCommand, String>); 36] = [
        ("", Ok(AgentCommand::Prompt(String::new()))),
        ("   ", Ok(AgentCommand::Prompt(String::new()))),
        (
            "  hello world  ",
            Ok(AgentCommand::Prompt("hello world".to_string())),
        ),
        ("/yolo maybe", Err(ERR_CMD_INVALID_YOLO_ARG.to_string())),
        ("/permissions", Ok(AgentCommand::Permissions(None))),
        (
            "/permissions invalid",
            Err(ERR_CMD_INVALID_PERM.to_string()),
        ),
        (
            "/ask",
            Ok(AgentCommand::Permissions(Some(PermissionMode::AskAlways))),
        ),
        (
            "/auto",
            Ok(AgentCommand::Permissions(Some(PermissionMode::AutoSafe))),
        ),
        ("/plan", Ok(AgentCommand::Plan(None))),
        ("/models", Ok(AgentCommand::Models)),
        ("/effort", Ok(AgentCommand::Effort(None))),
        (
            "/effort high",
            Ok(AgentCommand::Effort(Some("high".to_string()))),
        ),
        ("/compact", Ok(AgentCommand::Compact(None))),
        (
            "/compact recent",
            Ok(AgentCommand::Compact(Some("recent".to_string()))),
        ),
        ("/charter", Ok(AgentCommand::Charter(None))),
        (
            "/coord focus",
            Ok(AgentCommand::Charter(Some("focus".to_string()))),
        ),
        ("/clear", Ok(AgentCommand::Clear)),
        ("/reset", Ok(AgentCommand::Clear)),
        ("/new", Ok(AgentCommand::NewSession)),
        ("/status", Ok(AgentCommand::Status)),
        ("/context", Ok(AgentCommand::Status)),
        ("/cost", Ok(AgentCommand::Status)),
        ("/usage", Ok(AgentCommand::Status)),
        ("/diff", Ok(AgentCommand::Diff(None))),
        ("/diff src", Ok(AgentCommand::Diff(Some("src".to_string())))),
        ("/clone", Err(ERR_CMD_MISSING_ARG.to_string())),
        ("/ls", Ok(AgentCommand::ListDir(None))),
        (
            "/tree src",
            Ok(AgentCommand::ListDir(Some("src".to_string()))),
        ),
        ("/rules", Ok(AgentCommand::Rules)),
        ("/memory", Ok(AgentCommand::Memory(None))),
        ("/skills", Ok(AgentCommand::Skills)),
        ("/mcp", Ok(AgentCommand::Mcp)),
        ("/reload", Ok(AgentCommand::ReloadRules)),
        ("/disconnect", Ok(AgentCommand::DisconnectPeer)),
        (
            "/host",
            Ok(AgentCommand::HostPeer {
                bind_addr: None,
                token: None,
            }),
        ),
        ("/help", Ok(AgentCommand::Help)),
    ];
    for (raw, expected) in cases {
        assert_eq!(AgentCommand::parse(raw), expected, "{raw}");
    }
    assert_eq!(
        AgentCommand::parse("/clone https://example.com/repo.git"),
        Ok(AgentCommand::CloneRepo {
            url: "https://example.com/repo.git".to_string(),
            target_dir: None,
        })
    );
    assert_eq!(
        AgentCommand::parse("/host 127.0.0.1:9000 secret"),
        Ok(AgentCommand::HostPeer {
            bind_addr: Some("127.0.0.1:9000".to_string()),
            token: Some("secret".to_string()),
        })
    );
    for raw in ["/peers", "/sync"] {
        assert_eq!(AgentCommand::parse(raw), Ok(AgentCommand::Peers), "{raw}");
    }
    assert_eq!(AgentCommand::parse("/settings"), Ok(AgentCommand::Settings));
    assert_eq!(AgentCommand::parse("/theme"), Ok(AgentCommand::Theme(None)));
    assert_eq!(
        AgentCommand::parse("/does-not-exist"),
        Err(ERR_CMD_UNKNOWN.to_string())
    );
}

#[test]
fn parses_round8_commands_escaping_batches_and_fuzzy_suggestions() {
    assert_eq!(
        AgentCommand::parse("/lang zh-CN"),
        Ok(AgentCommand::Lang(Some("zh-CN".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/language"),
        Ok(AgentCommand::Lang(None))
    );
    assert_eq!(
        AgentCommand::parse("/workspace /tmp/demo"),
        Ok(AgentCommand::Workspace(Some("/tmp/demo".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/cd"),
        Ok(AgentCommand::Workspace(None))
    );
    assert_eq!(
        AgentCommand::parse("/snapshot before edit"),
        Ok(AgentCommand::Snapshot(Some("before edit".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/snapshots"),
        Ok(AgentCommand::Snapshots)
    );
    assert_eq!(
        AgentCommand::parse("/rollback latest"),
        Ok(AgentCommand::Rollback(Some("latest".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/sandbox mode readonly"),
        Ok(AgentCommand::Sandbox(Some("mode readonly".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/plan step-a -> step-b"),
        Ok(AgentCommand::Plan(Some("step-a -> step-b".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/run workflow demo"),
        Ok(AgentCommand::RunWorkflow(Some("demo".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/cancel"),
        Ok(AgentCommand::Cancel(None))
    );
    assert_eq!(
        AgentCommand::parse("/stop node-1"),
        Ok(AgentCommand::Cancel(Some("node-1".to_string())))
    );
    assert_eq!(AgentCommand::parse("/retry"), Ok(AgentCommand::Retry(None)));
    assert_eq!(
        AgentCommand::parse("/export md"),
        Ok(AgentCommand::Export(Some("md".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/plugins list"),
        Ok(AgentCommand::Plugins(Some("list".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("/update check"),
        Ok(AgentCommand::Update(Some("check".to_string())))
    );
    assert_eq!(
        AgentCommand::parse("//help"),
        Ok(AgentCommand::Prompt("/help".to_string()))
    );
    assert_eq!(
        AgentCommand::parse("\\/status"),
        Ok(AgentCommand::Prompt("/status".to_string()))
    );
    assert_eq!(
        AgentCommand::parse("\\!ls -la"),
        Ok(AgentCommand::Prompt("!ls -la".to_string()))
    );
    assert_eq!(
        AgentCommand::split_batch("/snapshot v1 && /theme dark; /status"),
        vec![
            "/snapshot v1".to_string(),
            "/theme dark".to_string(),
            "/status".to_string(),
        ]
    );
    assert_eq!(
        AgentCommand::split_batch("/exec echo a && echo /b; ls"),
        vec!["/exec echo a && echo /b; ls".to_string()]
    );
    assert_eq!(
        AgentCommand::split_batch("/snapshot \"a; /b && /c\" && /status"),
        vec![
            "/snapshot \"a; /b && /c\"".to_string(),
            "/status".to_string(),
        ]
    );
    assert_eq!(
        AgentCommand::split_batch("/theme dark\n/lang en\nhello world\nline two"),
        vec![
            "/theme dark".to_string(),
            "/lang en".to_string(),
            "hello world\nline two".to_string(),
        ]
    );
    assert_eq!(
        AgentCommand::split_batch("plain line\n/not-a-command"),
        vec!["plain line\n/not-a-command".to_string()]
    );
    let typo_err: String = AgentCommand::parse("/snapsht").unwrap_err();
    assert!(typo_err.contains("/snapshot"), "{typo_err}");
    let plugin_err: String =
        AgentCommand::format_unknown_error("/memry", &["/memory-add".to_string()]);
    assert!(plugin_err.contains("/memory"), "{plugin_err}");
    assert!(AgentCommand::Status.is_safe_while_busy());
    assert!(AgentCommand::Cancel(None).is_safe_while_busy());
    assert!(AgentCommand::Snapshot(None).is_safe_while_busy());
    assert!(!AgentCommand::Clear.is_safe_while_busy());
    assert!(!AgentCommand::Rollback(None).is_safe_while_busy());
    assert!(!AgentCommand::Prompt("hi".to_string()).is_safe_while_busy());
}

#[test]
fn command_batch_and_snapshot_protocol_edge_cases() {
    assert!(AgentCommand::split_batch("   ").is_empty());
    assert_eq!(
        AgentCommand::split_batch("//escaped\n/help"),
        vec!["//escaped\n/help".to_string()]
    );
    assert_eq!(
        AgentCommand::split_batch("/edit foo\nline2"),
        vec!["/edit foo\nline2".to_string()]
    );
    assert_eq!(
        AgentCommand::split_batch("/help\n\n/status\n```\n/not-cmd\n```\n\ntail"),
        vec![
            "/help".to_string(),
            "/status".to_string(),
            "```\n/not-cmd\n```\n\ntail".to_string(),
        ]
    );
    assert_eq!(
        AgentCommand::split_batch("!echo a\n/status"),
        vec!["!echo a".to_string(), "/status".to_string()]
    );
    assert_eq!(
        AgentCommand::split_batch("/snapshot \"a\\; /b\" && /snapshot 'c && /d' ; /status"),
        vec![
            "/snapshot \"a\\; /b\"".to_string(),
            "/snapshot 'c && /d'".to_string(),
            "/status".to_string(),
        ]
    );
    assert_eq!(
        AgentCommand::split_batch("/snapshot \\; \\& && /run echo x && /status"),
        vec![
            "/snapshot ; &".to_string(),
            "/run echo x && /status".to_string(),
        ]
    );
    let empty_err: String = AgentCommand::format_unknown_error("", &[]);
    assert!(!empty_err.is_empty());
    let slash_err: String = AgentCommand::format_unknown_error("/zzz", &["/".to_string()]);
    assert!(!slash_err.is_empty());
    assert!(!SessionSnapshotTrigger::Manual.is_automatic());
    assert!(!SessionSnapshotTrigger::Manual.display_label().is_empty());
    assert!(SessionSnapshotTrigger::AutoBeforeClear.is_automatic());
    assert!(
        !SessionSnapshotTrigger::AutoBeforeClear
            .display_label()
            .is_empty()
    );
    assert!(SessionSnapshotTrigger::AutoBeforeCompact.is_automatic());
    assert!(
        !SessionSnapshotTrigger::AutoBeforeCompact
            .display_label()
            .is_empty()
    );
    assert!(SessionSnapshotTrigger::AutoBeforeRollback.is_automatic());
    assert!(
        !SessionSnapshotTrigger::AutoBeforeRollback
            .display_label()
            .is_empty()
    );
    assert!(ScheduledAgentTask::compute_retry_backoff_secs(5, 1) >= 5);
    let mut rec: SessionSnapshotRecord = SessionSnapshotRecord::new(
        SESSION_SNAPSHOT_SCHEMA_VERSION,
        "s-proto".to_string(),
        "t-proto".to_string(),
        "Proto".to_string(),
        "Label".to_string(),
        SessionSnapshotTrigger::Manual,
    );
    let _: &mut SessionSnapshotRecord = rec
        .set_messages(vec![AgentMessageRecord::default()])
        .set_memory_checkpoint_id(Some("mem-9".to_string()))
        .set_orchestrator_checkpoint_json(Some("{\"v\":1}".to_string()));
    let summary: SessionSnapshotSummary = rec.to_summary();
    assert_eq!(summary.get_message_count(), 1);
    assert!(summary.get_has_orchestrator_checkpoint());
    assert_eq!(summary.memory_checkpoint_id_str(), Some("mem-9"));
    let _: &mut SessionSnapshotRecord = rec
        .set_memory_checkpoint_id(None)
        .set_orchestrator_checkpoint_json(Some("   ".to_string()));
    let summary2: SessionSnapshotSummary = rec.to_summary();
    assert_eq!(summary2.memory_checkpoint_id_str(), None);
    assert!(!summary2.get_has_orchestrator_checkpoint());
    let empty_map: BTreeMap<String, Value> = BTreeMap::new();
    let empty_handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    let ops: Vec<DynamicLogicOp> = vec![
        DynamicLogicOp::CloseWebView,
        DynamicLogicOp::CopyText {
            text_expr: "'hello'".to_string(),
        },
        DynamicLogicOp::SendPrompt {
            prompt_expr: "'hi'".to_string(),
        },
    ];
    let mut seen: usize = 0;
    let _: DynamicLogicExecutionReport = DynamicUiBlock::execute_logic_pipeline_with_effects(
        &ops,
        &empty_map,
        &empty_handlers,
        &empty_map,
        &empty_map,
        ("app", 0),
        &mut |_effect: DynamicLogicSideEffect| {
            seen = seen.saturating_add(1);
        },
    );
    assert_eq!(seen, 3);
}
