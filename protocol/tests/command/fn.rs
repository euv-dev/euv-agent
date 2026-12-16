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
        ("/run", Err(ERR_CMD_MISSING_ARG.to_string())),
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
        ("/plan", Ok(AgentCommand::Plan)),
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
        ("/new", Ok(AgentCommand::Clear)),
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
        ("/memory", Ok(AgentCommand::Rules)),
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
