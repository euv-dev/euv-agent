use super::*;

#[test]
fn permission_mode_cli_flags_and_harness_parsing_cover_full_matrix() {
    let harnesses: [AgentHarnessKind; 6] = [
        AgentHarnessKind::Native,
        AgentHarnessKind::ClaudeCode,
        AgentHarnessKind::Codex,
        AgentHarnessKind::GeminiCli,
        AgentHarnessKind::Antigravity,
        AgentHarnessKind::OpenCode,
    ];
    let modes: [PermissionMode; 5] = [
        PermissionMode::AskAlways,
        PermissionMode::AutoSafe,
        PermissionMode::AcceptEdits,
        PermissionMode::PlanReadOnly,
        PermissionMode::Yolo,
    ];
    for harness in harnesses {
        for mode in modes {
            let flags: Vec<String> = mode.to_cli_flags(harness);
            if mode == PermissionMode::Yolo && harness != AgentHarnessKind::Native {
                assert!(!flags.is_empty());
            }
            assert!(!mode.display_label().is_empty());
            assert_eq!(mode.is_yolo(), mode == PermissionMode::Yolo);
        }
    }
    assert_eq!(
        AgentHarnessKind::from_str_loose("native"),
        Some(AgentHarnessKind::Native)
    );
    assert_eq!(
        AgentHarnessKind::from_str_loose("claude"),
        Some(AgentHarnessKind::ClaudeCode)
    );
    assert_eq!(
        AgentHarnessKind::from_str_loose("codex"),
        Some(AgentHarnessKind::Codex)
    );
    assert_eq!(
        AgentHarnessKind::from_str_loose("gemini"),
        Some(AgentHarnessKind::GeminiCli)
    );
    assert_eq!(
        AgentHarnessKind::from_str_loose("agy"),
        Some(AgentHarnessKind::Antigravity)
    );
    assert_eq!(
        AgentHarnessKind::from_str_loose("opencode"),
        Some(AgentHarnessKind::OpenCode)
    );
    assert_eq!(AgentHarnessKind::from_str_loose("unknown-cli"), None);
    for harness in harnesses {
        assert!(!harness.binary_name().is_empty());
        assert!(!harness.display_label().is_empty());
        assert_eq!(
            AgentHarnessKind::from_str_loose(harness.binary_name()),
            Some(harness)
        );
    }
}

#[test]
fn device_platform_rpc_helpers_and_file_tree_lookup_behave_accurately() {
    let platforms: [DevicePlatform; 8] = [
        DevicePlatform::MacOs,
        DevicePlatform::Windows,
        DevicePlatform::Linux,
        DevicePlatform::Ios,
        DevicePlatform::IpadOs,
        DevicePlatform::Android,
        DevicePlatform::HarmonyOs,
        DevicePlatform::Web,
    ];
    let mut mobile_count: usize = 0;
    for platform in platforms {
        if platform.is_mobile() {
            mobile_count += 1;
        }
        assert!(!platform.display_label().is_empty());
    }
    assert_eq!(mobile_count, 4);
    let peer_cfg: PeerConnectionConfig = PeerConnectionConfig::default();
    assert!(peer_cfg.remote_device_ref().is_none());
    let write_out: FileWriteOutcome = FileWriteOutcome::default();
    assert!(write_out.pending_approval_id().is_none());
    let cmd_out: CommandExecutionOutcome = CommandExecutionOutcome::default();
    assert!(cmd_out.pending_approval_id().is_none());
    let mut root: FileTreeNode = FileTreeNode::default();
    let mut child_dir: FileTreeNode = FileTreeNode::default();
    let _: &mut FileTreeNode = child_dir
        .set_name("src".to_string())
        .set_rel_path("src".to_string())
        .set_is_dir(true);
    let mut child_file: FileTreeNode = FileTreeNode::default();
    let _: &mut FileTreeNode = child_file
        .set_name("lib.rs".to_string())
        .set_rel_path("src/lib.rs".to_string())
        .set_is_dir(false);
    let _: &mut FileTreeNode = child_dir.set_children(vec![child_file]);
    let _: &mut FileTreeNode = root
        .set_name("repo".to_string())
        .set_is_dir(true)
        .set_children(vec![child_dir]);
    assert!(root.is_directory_at("repo"));
    assert!(root.is_directory_at("src"));
    assert!(!root.is_directory_at("src/lib.rs"));
    assert!(!root.is_directory_at("nonexistent"));
}

#[test]
fn parse_agent_command_covers_all_slash_branches_and_validation_errors() {
    assert_eq!(
        parse_agent_command("   ").unwrap(),
        AgentCommand::Prompt(String::new())
    );
    assert!(parse_agent_command("!   ").is_err());
    assert_eq!(
        parse_agent_command("!echo hi").unwrap(),
        AgentCommand::ExecShell("echo hi".to_string())
    );
    assert_eq!(
        parse_agent_command("/yolo").unwrap(),
        AgentCommand::Yolo(None)
    );
    assert_eq!(
        parse_agent_command("/yolo on").unwrap(),
        AgentCommand::Yolo(Some(true))
    );
    assert_eq!(
        parse_agent_command("/yolo false").unwrap(),
        AgentCommand::Yolo(Some(false))
    );
    assert!(parse_agent_command("/yolo maybe").is_err());
    assert_eq!(
        parse_agent_command("/permissions").unwrap(),
        AgentCommand::Permissions(None)
    );
    assert_eq!(
        parse_agent_command("/mode auto").unwrap(),
        AgentCommand::Permissions(Some(PermissionMode::AutoSafe))
    );
    assert!(parse_agent_command("/mode bogus").is_err());
    assert_eq!(
        parse_agent_command("/ask").unwrap(),
        AgentCommand::Permissions(Some(PermissionMode::AskAlways))
    );
    assert_eq!(
        parse_agent_command("/auto").unwrap(),
        AgentCommand::Permissions(Some(PermissionMode::AutoSafe))
    );
    assert_eq!(parse_agent_command("/plan").unwrap(), AgentCommand::Plan);
    assert_eq!(
        parse_agent_command("/model").unwrap(),
        AgentCommand::Model(None)
    );
    assert_eq!(
        parse_agent_command("/model gpt-4.1").unwrap(),
        AgentCommand::Model(Some("gpt-4.1".to_string()))
    );
    assert!(parse_agent_command("/model set").is_err());
    assert!(parse_agent_command("/model set https://api.example.com").is_err());
    assert!(matches!(
        parse_agent_command("/model set https://api.example.com/v1 gpt-4.1 - openai").unwrap(),
        AgentCommand::ConfigureModel { api_key, .. } if api_key.is_empty()
    ));
    assert_eq!(
        parse_agent_command("/models").unwrap(),
        AgentCommand::Models
    );
    assert_eq!(
        parse_agent_command("/effort").unwrap(),
        AgentCommand::Effort(None)
    );
    assert_eq!(
        parse_agent_command("/effort high").unwrap(),
        AgentCommand::Effort(Some("high".to_string()))
    );
    assert_eq!(
        parse_agent_command("/harness").unwrap(),
        AgentCommand::Harness(None)
    );
    assert_eq!(
        parse_agent_command("/harness codex").unwrap(),
        AgentCommand::Harness(Some(AgentHarnessKind::Codex))
    );
    assert!(parse_agent_command("/harness invalid").is_err());
    assert_eq!(
        parse_agent_command("/compact").unwrap(),
        AgentCommand::Compact(None)
    );
    assert_eq!(
        parse_agent_command("/compact focus").unwrap(),
        AgentCommand::Compact(Some("focus".to_string()))
    );
    assert_eq!(
        parse_agent_command("/charter").unwrap(),
        AgentCommand::Charter(None)
    );
    assert_eq!(parse_agent_command("/clear").unwrap(), AgentCommand::Clear);
    assert_eq!(
        parse_agent_command("/status").unwrap(),
        AgentCommand::Status
    );
    assert_eq!(
        parse_agent_command("/diff").unwrap(),
        AgentCommand::Diff(None)
    );
    assert!(parse_agent_command("/clone").is_err());
    assert!(matches!(
        parse_agent_command("/clone https://example.com/r.git out").unwrap(),
        AgentCommand::CloneRepo {
            target_dir: Some(_),
            ..
        }
    ));
    assert_eq!(
        parse_agent_command("/ls").unwrap(),
        AgentCommand::ListDir(None)
    );
    assert!(parse_agent_command("/read").is_err());
    assert_eq!(
        parse_agent_command("/read src/lib.rs").unwrap(),
        AgentCommand::ReadFile("src/lib.rs".to_string())
    );
    assert!(parse_agent_command("/edit only_path").is_err());
    assert!(matches!(
        parse_agent_command("/edit a.txt hello world").unwrap(),
        AgentCommand::EditFile { path, content } if path == "a.txt" && content == "hello world"
    ));
    assert!(parse_agent_command("/exec").is_err());
    assert!(parse_agent_command("/git").is_err());
    assert_eq!(
        parse_agent_command("/git status").unwrap(),
        AgentCommand::Git("status".to_string())
    );
    assert!(parse_agent_command("/search").is_err());
    assert_eq!(
        parse_agent_command("/search needle").unwrap(),
        AgentCommand::Search("needle".to_string())
    );
    assert_eq!(parse_agent_command("/rules").unwrap(), AgentCommand::Rules);
    assert_eq!(
        parse_agent_command("/skills").unwrap(),
        AgentCommand::Skills
    );
    assert_eq!(parse_agent_command("/mcp").unwrap(), AgentCommand::Mcp);
    assert!(parse_agent_command("/skill").is_err());
    assert!(parse_agent_command("/skill load").is_err());
    assert_eq!(
        parse_agent_command("/skill load rust").unwrap(),
        AgentCommand::LoadSkill("rust".to_string())
    );
    assert_eq!(
        parse_agent_command("/skill unload rust").unwrap(),
        AgentCommand::UnloadSkill("rust".to_string())
    );
    assert!(parse_agent_command("/skill nope rust").is_err());
    assert_eq!(
        parse_agent_command("/reload").unwrap(),
        AgentCommand::ReloadRules
    );
}

#[test]
fn dynamic_expr_evaluator_handles_arithmetic_comparisons_boolean_logic_and_errors() {
    let mut state: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    let _: Option<serde_json::Value> = state.insert("a".to_string(), json!(10));
    let _: Option<serde_json::Value> = state.insert("b".to_string(), json!(3));
    let _: Option<serde_json::Value> = state.insert("flag".to_string(), json!(true));
    let _: Option<serde_json::Value> = state.insert("name".to_string(), json!("euv-agent"));
    let _: Option<serde_json::Value> = state.insert("items".to_string(), json!(["x", "y", "z"]));
    assert_eq!(
        evaluate_dynamic_expr("a + b * 2", &state).unwrap(),
        json!(16)
    );
    assert_eq!(
        evaluate_dynamic_expr("(a - b) * 2", &state).unwrap(),
        json!(14)
    );
    assert_eq!(evaluate_dynamic_expr("a % b", &state).unwrap(), json!(1));
    assert_eq!(evaluate_dynamic_expr("-b", &state).unwrap(), json!(-3));
    assert_eq!(
        evaluate_dynamic_expr("a > b && flag", &state).unwrap(),
        json!(true)
    );
    assert_eq!(
        evaluate_dynamic_expr("a < b || !flag", &state).unwrap(),
        json!(false)
    );
    assert_eq!(
        evaluate_dynamic_expr("a >= 10 && b <= 3", &state).unwrap(),
        json!(true)
    );
    assert_eq!(
        evaluate_dynamic_expr("a != b && a == 10", &state).unwrap(),
        json!(true)
    );
    assert_eq!(evaluate_dynamic_expr("a / 2", &state).unwrap(), json!(5));
    assert_eq!(
        evaluate_dynamic_expr("name + '!'", &state).unwrap(),
        json!("euv-agent!")
    );
    assert!(evaluate_dynamic_expr("a / 0", &state).is_err());
    assert!(evaluate_dynamic_expr("(", &state).is_err());
    assert_eq!(evaluate_dynamic_expr("", &state).unwrap(), json!(null));
    let tpl: String =
        interpolate_dynamic_template("Hi {{name}} ({{a}} + {{b}} = {{a + b}})", &state);
    assert_eq!(tpl, "Hi euv-agent (10 + 3 = 13)");
    let blocks: Vec<DynamicUiBlock> = vec![
        DynamicUiBlock::Callout {
            title: "T".to_string(),
            description: "D".to_string(),
            tone: DynamicTone::Primary,
        },
        DynamicUiBlock::MetricGrid {
            title: "M".to_string(),
            items: Vec::new(),
        },
        DynamicUiBlock::DataTable {
            title: "DT".to_string(),
            columns: Vec::new(),
            rows: Vec::new(),
        },
        DynamicUiBlock::CodePreview {
            title: "C".to_string(),
            filename: "a.rs".to_string(),
            language: "rust".to_string(),
            code: "fn a() {}".to_string(),
            highlight_lines: Vec::new(),
        },
        DynamicUiBlock::KeyValues {
            title: "KV".to_string(),
            items: Vec::new(),
        },
        DynamicUiBlock::WebViewSurface {
            title: "W".to_string(),
            url: "https://example.com".to_string(),
            height_px: 300.0,
            auto_open_sheet: false,
        },
    ];
    for blk in blocks.iter() {
        assert!(!blk.component_kind().is_empty());
    }
}
