use super::*;

#[test]
fn parses_mainstream_agent_commands_yolo_shell_and_swarm() {
    assert_eq!(parse_agent_command("/yolo"), Ok(AgentCommand::Yolo(None)));
    assert_eq!(
        parse_agent_command("/yolo on"),
        Ok(AgentCommand::Yolo(Some(true)))
    );
    assert_eq!(
        parse_agent_command("/yolo off"),
        Ok(AgentCommand::Yolo(Some(false)))
    );
    assert_eq!(
        parse_agent_command("/permissions bypass-permissions"),
        Ok(AgentCommand::Permissions(Some(PermissionMode::Yolo)))
    );
    assert_eq!(
        parse_agent_command("!git status --short"),
        Ok(AgentCommand::ExecShell("git status --short".to_string()))
    );
    assert_eq!(
        parse_agent_command("/clone https://example.com/demo.git demo"),
        Ok(AgentCommand::CloneRepo {
            url: "https://example.com/demo.git".to_string(),
            target_dir: Some("demo".to_string()),
        })
    );
    assert_eq!(
        parse_agent_command("/skill load rust-standards"),
        Ok(AgentCommand::LoadSkill("rust-standards".to_string()))
    );
    assert_eq!(
        parse_agent_command(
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
    assert_eq!(parse_agent_command("/mcp"), Ok(AgentCommand::Mcp));
    assert_eq!(parse_agent_command("/settings"), Ok(AgentCommand::Settings));
    assert_eq!(
        parse_agent_command("/theme dark"),
        Ok(AgentCommand::Theme(Some("dark".to_string())))
    );
    assert_eq!(
        parse_agent_command("/model set https://api.example.com/v1 gpt-5 sk-test responses"),
        Ok(AgentCommand::ConfigureModel {
            base_url: "https://api.example.com/v1".to_string(),
            model_id: "gpt-5".to_string(),
            api_key: "sk-test".to_string(),
            wire_api: ProviderWireApi::OpenAiResponses,
        })
    );
    assert_eq!(
        parse_agent_command("Explain how to compile this project"),
        Ok(AgentCommand::Prompt(
            "Explain how to compile this project".to_string()
        ))
    );
    assert!(!default_command_catalog().is_empty());
}
