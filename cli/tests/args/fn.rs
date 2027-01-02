use super::*;

#[test]
fn parse_global_flags_and_all_subcommands() {
    let ver: CliArgs = CliArgs::parse_from_iter(["--version"]).expect("parse version");
    assert_eq!(*ver.get_command(), CliCommand::Version);
    let ver_short: CliArgs = CliArgs::parse_from_iter(["-V"]).expect("parse short version");
    assert_eq!(*ver_short.get_command(), CliCommand::Version);
    let help: CliArgs = CliArgs::parse_from_iter(["--help"]).expect("parse help");
    assert_eq!(*help.get_command(), CliCommand::Help);
    let help_short: CliArgs = CliArgs::parse_from_iter(["-h"]).expect("parse short help");
    assert_eq!(*help_short.get_command(), CliCommand::Help);
    let default_chat: CliArgs = CliArgs::parse_from_iter(Vec::<String>::new()).expect("chat");
    assert_eq!(*default_chat.get_command(), CliCommand::Chat);
    let positional: CliArgs = CliArgs::parse_from_iter([
        "--workspace",
        "/tmp/ws",
        "-m",
        "gpt-5",
        "--mode",
        "plan",
        "--json",
        "--non-interactive",
        "--no-color",
        "--quiet",
        "--verbose",
        "--config-dir",
        "/tmp/cfg",
        "Summarize repository",
    ])
    .expect("parse positional prompt");
    assert_eq!(
        *positional.get_command(),
        CliCommand::Run {
            prompt: Some("Summarize repository".to_string()),
            stdin: false,
        }
    );
    assert_eq!(
        positional
            .try_get_workspace()
            .and_then(|p: &Path| p.to_str()),
        Some("/tmp/ws")
    );
    assert_eq!(positional.try_get_model(), Some("gpt-5"));
    assert_eq!(
        positional.try_get_permission_mode(),
        Some(PermissionMode::PlanReadOnly)
    );
    assert_eq!(positional.get_output_format(), CliOutputFormat::Json);
    assert!(positional.get_non_interactive());
    assert!(positional.get_no_color());
    assert!(positional.get_quiet());
    assert!(positional.get_verbose());
    assert_eq!(
        positional
            .try_get_config_dir()
            .and_then(|p: &Path| p.to_str()),
        Some("/tmp/cfg")
    );
    let stdin_prompt: CliArgs = CliArgs::parse_from_iter(["-p", "-", "--stream-json", "--yolo"])
        .expect("parse stdin prompt");
    assert_eq!(
        *stdin_prompt.get_command(),
        CliCommand::Run {
            prompt: None,
            stdin: true,
        }
    );
    assert_eq!(
        stdin_prompt.get_output_format(),
        CliOutputFormat::StreamJson
    );
    assert!(stdin_prompt.get_yolo());
    assert_eq!(
        stdin_prompt.try_get_permission_mode(),
        Some(PermissionMode::Yolo)
    );
    let host: CliArgs =
        CliArgs::parse_from_iter(["host", "--bind", "127.0.0.1:0", "--token", "tok1", "--qr"])
            .expect("parse host");
    assert_eq!(
        *host.get_command(),
        CliCommand::Host {
            bind_addr: Some("127.0.0.1:0".to_string()),
            token: Some("tok1".to_string()),
            show_qr: true,
        }
    );
    let th_exp: CliArgs =
        CliArgs::parse_from_iter(["threads", "export", "thread-2", "--format", "json"])
            .expect("parse threads export");
    assert_eq!(
        *th_exp.get_command(),
        CliCommand::Threads(ThreadsSubcommand::Export {
            thread_id: Some("thread-2".to_string()),
            format: "json".to_string(),
        })
    );
    let mod_add: CliArgs = CliArgs::parse_from_iter([
        "models",
        "add",
        "http://127.0.0.1:8080/v1",
        "mock-gpt",
        "sk-123",
        "--wire-api",
        "openai_chat",
    ])
    .expect("parse models add");
    assert_eq!(
        *mod_add.get_command(),
        CliCommand::Models(ModelsSubcommand::Add {
            base_url: "http://127.0.0.1:8080/v1".to_string(),
            model_id: "mock-gpt".to_string(),
            api_key: "sk-123".to_string(),
            wire_api: Some("openai_chat".to_string()),
        })
    );
    let mod_rem: CliArgs = CliArgs::parse_from_iter(["models", "use-remote", "pc-1", "prof-1"])
        .expect("parse models use-remote");
    assert_eq!(
        *mod_rem.get_command(),
        CliCommand::Models(ModelsSubcommand::UseRemote {
            peer_id: "pc-1".to_string(),
            profile_id: "prof-1".to_string(),
        })
    );
    let peer_pair: CliArgs =
        CliArgs::parse_from_iter(["peers", "pair", "euv-agent://pair?token=abc"])
            .expect("parse peers pair");
    assert_eq!(
        *peer_pair.get_command(),
        CliCommand::Peers(PeersSubcommand::Pair {
            uri: "euv-agent://pair?token=abc".to_string(),
        })
    );
    let appr: CliArgs =
        CliArgs::parse_from_iter(["approvals", "approve", "apr-7", "--bypass-sandbox"])
            .expect("parse approvals approve");
    assert_eq!(
        *appr.get_command(),
        CliCommand::Approvals(ApprovalsSubcommand::Approve {
            approval_id: "apr-7".to_string(),
            bypass_sandbox: true,
        })
    );
    let sb: CliArgs =
        CliArgs::parse_from_iter(["sandbox", "set", "read_only"]).expect("parse sandbox set");
    assert_eq!(
        *sb.get_command(),
        CliCommand::Sandbox(SandboxSubcommand::Set {
            mode: "read_only".to_string(),
        })
    );
    let plug: CliArgs = CliArgs::parse_from_iter(["plugins", "disable", "builtin.voice"])
        .expect("parse plugins disable");
    assert_eq!(
        *plug.get_command(),
        CliCommand::Plugins(PluginsSubcommand::Disable {
            plugin_id: "builtin.voice".to_string(),
        })
    );
    let mcp: CliArgs = CliArgs::parse_from_iter(["mcp", "status"]).expect("parse mcp status");
    assert_eq!(*mcp.get_command(), CliCommand::Mcp(McpSubcommand::Status));
    let help_text: String = CliArgs::render_help();
    assert!(help_text.contains("euv-agent-cli"));
    assert!(help_text.contains("--workspace"));
    assert!(help_text.contains("--stream-json"));
    assert!(help_text.contains("approvals"));
}

#[test]
fn invalid_flags_and_missing_values_exit_with_usage_error_code_two() {
    assert!(CliArgs::parse_from_iter(["--definitely-unknown"]).is_err());
    assert!(CliArgs::parse_from_iter(["--workspace"]).is_err());
    assert!(CliArgs::parse_from_iter(["--mode", "invalid_mode"]).is_err());
    assert!(CliArgs::parse_from_iter(["threads", "unknown-sub"]).is_err());
    assert!(CliArgs::parse_from_iter(["models", "remove"]).is_err());
    let mut stdin: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let code: i32 = CliApp::run_with_io(
        vec!["--nonexistent-flag".to_string()],
        &mut stdin,
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(code, EXIT_USAGE_ERROR);
    let err_txt: String = String::from_utf8_lossy(&stderr).into_owned();
    assert!(!err_txt.trim().is_empty());
    let mut stdout_ver: Vec<u8> = Vec::new();
    let mut stderr_ver: Vec<u8> = Vec::new();
    let ver_code: i32 = CliApp::run_with_io(
        vec!["--version".to_string()],
        &mut stdin,
        &mut stdout_ver,
        &mut stderr_ver,
    );
    assert_eq!(ver_code, EXIT_OK);
    let ver_txt: String = String::from_utf8_lossy(&stdout_ver).into_owned();
    assert!(ver_txt.contains("euv-agent-cli"));
    let mut stdout_help: Vec<u8> = Vec::new();
    let mut stderr_help: Vec<u8> = Vec::new();
    let help_code: i32 = CliApp::run_with_io(
        vec!["--help".to_string()],
        &mut stdin,
        &mut stdout_help,
        &mut stderr_help,
    );
    assert_eq!(help_code, EXIT_OK);
    let help_out: String = String::from_utf8_lossy(&stdout_help).into_owned();
    assert!(help_out.contains("USAGE"));
}

#[test]
fn parse_inline_flags_double_dash_and_every_subcommand_branch_and_error() {
    let inline: CliArgs = CliArgs::parse_from_iter([
        "--workspace=/tmp/w1",
        "--model=gpt-inline",
        "--mode=yolo",
        "--thread=t-42",
        "--continue",
        "--new",
        "--confirm",
        "--config-dir=/tmp/c1",
        "-p",
        "Inline prompt",
    ])
    .expect("inline flags");
    assert!(inline.get_yolo());
    assert!(inline.get_continue_session());
    assert!(inline.get_new_session());
    assert!(inline.get_confirm());
    assert_eq!(inline.try_get_thread_id(), Some("t-42"));
    assert_eq!(
        *inline.get_command(),
        CliCommand::Run {
            prompt: Some("Inline prompt".to_string()),
            stdin: false,
        }
    );
    assert!(CliArgs::parse_from_iter(["-p", "hi", "extra"]).is_err());
    let lit: CliArgs = CliArgs::parse_from_iter(["--", "--not-a-flag", "tail"]).expect("literal");
    assert_eq!(
        *lit.get_command(),
        CliCommand::Run {
            prompt: Some("--not-a-flag tail".to_string()),
            stdin: false,
        }
    );
    assert!(CliArgs::parse_from_iter(["hello", "--bad-trailing"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["version"])
            .expect("ver sub")
            .get_command(),
        CliCommand::Version
    );
    assert_eq!(
        *CliArgs::parse_from_iter(["help"])
            .expect("help sub")
            .get_command(),
        CliCommand::Help
    );
    assert!(CliArgs::parse_from_iter(["chat", "extra"]).is_err());
    assert!(CliArgs::parse_from_iter(["status", "extra"]).is_err());
    assert!(CliArgs::parse_from_iter(["version", "extra"]).is_err());
    assert!(CliArgs::parse_from_iter(["help", "extra"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["run"])
            .expect("run empty")
            .get_command(),
        CliCommand::Run {
            prompt: None,
            stdin: true,
        }
    );
    assert_eq!(
        *CliArgs::parse_from_iter(["run", "--stdin"])
            .expect("run stdin")
            .get_command(),
        CliCommand::Run {
            prompt: None,
            stdin: true,
        }
    );
    assert_eq!(
        *CliArgs::parse_from_iter(["run", "Hello", "world"])
            .expect("run words")
            .get_command(),
        CliCommand::Run {
            prompt: Some("Hello world".to_string()),
            stdin: false,
        }
    );
    assert!(CliArgs::parse_from_iter(["run", "--bogus"]).is_err());
    let host_pos: CliArgs =
        CliArgs::parse_from_iter(["host", "127.0.0.1:8080", "tok2", "--show-qr"])
            .expect("host pos");
    assert_eq!(
        *host_pos.get_command(),
        CliCommand::Host {
            bind_addr: Some("127.0.0.1:8080".to_string()),
            token: Some("tok2".to_string()),
            show_qr: true,
        }
    );
    assert!(CliArgs::parse_from_iter(["host", "--unknown"]).is_err());
    assert!(CliArgs::parse_from_iter(["host", "a", "b", "c"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["threads"])
            .expect("threads def")
            .get_command(),
        CliCommand::Threads(ThreadsSubcommand::List)
    );
    assert!(CliArgs::parse_from_iter(["threads", "show"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["threads", "new", "--title", "Custom"])
            .expect("threads new flag")
            .get_command(),
        CliCommand::Threads(ThreadsSubcommand::New {
            title: Some("Custom".to_string())
        })
    );
    assert_eq!(
        *CliArgs::parse_from_iter(["threads", "new"])
            .expect("threads new none")
            .get_command(),
        CliCommand::Threads(ThreadsSubcommand::New { title: None })
    );
    assert!(CliArgs::parse_from_iter(["threads", "new", "--bad"]).is_err());
    assert!(CliArgs::parse_from_iter(["threads", "delete"]).is_err());
    assert!(CliArgs::parse_from_iter(["threads", "export", "--bad"]).is_err());
    assert!(CliArgs::parse_from_iter(["threads", "export", "t1", "t2"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["models"])
            .expect("models def")
            .get_command(),
        CliCommand::Models(ModelsSubcommand::List)
    );
    assert!(CliArgs::parse_from_iter(["models", "use"]).is_err());
    assert!(CliArgs::parse_from_iter(["models", "use-remote", "only-one"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["models", "refresh-remote"])
            .expect("models refresh")
            .get_command(),
        CliCommand::Models(ModelsSubcommand::RefreshRemote)
    );
    assert!(CliArgs::parse_from_iter(["models", "bogus"]).is_err());
    let mod_flags: CliArgs = CliArgs::parse_from_iter([
        "models",
        "add",
        "--base-url=http://127.0.0.1:9/v1",
        "--model-id=m1",
        "--api-key=k1",
        "--wire-api=openai_chat",
    ])
    .expect("models add flags");
    assert!(matches!(
        *mod_flags.get_command(),
        CliCommand::Models(ModelsSubcommand::Add { .. })
    ));
    let mod_pos4: CliArgs = CliArgs::parse_from_iter([
        "models",
        "add",
        "http://127.0.0.1:9/v1",
        "m2",
        "k2",
        "openai_chat",
    ])
    .expect("models add 4 pos");
    assert!(matches!(
        *mod_pos4.get_command(),
        CliCommand::Models(ModelsSubcommand::Add { .. })
    ));
    assert!(CliArgs::parse_from_iter(["models", "add", "--bad"]).is_err());
    assert!(CliArgs::parse_from_iter(["models", "add", "u", "m", "k", "w", "extra"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["peers"])
            .expect("peers def")
            .get_command(),
        CliCommand::Peers(PeersSubcommand::List)
    );
    assert!(CliArgs::parse_from_iter(["peers", "pair"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["peers", "connect", "pc-1"])
            .expect("peers connect")
            .get_command(),
        CliCommand::Peers(PeersSubcommand::Connect {
            peer_id: "pc-1".to_string()
        })
    );
    assert!(CliArgs::parse_from_iter(["peers", "connect"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["peers", "disconnect"])
            .expect("peers disc")
            .get_command(),
        CliCommand::Peers(PeersSubcommand::Disconnect)
    );
    assert_eq!(
        *CliArgs::parse_from_iter(["peers", "models", "pc-1"])
            .expect("peers models")
            .get_command(),
        CliCommand::Peers(PeersSubcommand::Models {
            peer_id: Some("pc-1".to_string())
        })
    );
    assert!(CliArgs::parse_from_iter(["peers", "models", "pc-1", "extra"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["peers", "revoke-lease"])
            .expect("peers revoke")
            .get_command(),
        CliCommand::Peers(PeersSubcommand::RevokeLease)
    );
    assert!(CliArgs::parse_from_iter(["peers", "bogus"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["approvals"])
            .expect("approvals def")
            .get_command(),
        CliCommand::Approvals(ApprovalsSubcommand::List)
    );
    assert_eq!(
        *CliArgs::parse_from_iter(["approvals", "list"])
            .expect("approvals list")
            .get_command(),
        CliCommand::Approvals(ApprovalsSubcommand::List)
    );
    assert!(CliArgs::parse_from_iter(["approvals", "approve"]).is_err());
    assert!(CliArgs::parse_from_iter(["approvals", "approve", "--bad"]).is_err());
    assert!(CliArgs::parse_from_iter(["approvals", "approve", "a1", "a2"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["approvals", "deny", "apr-9"])
            .expect("approvals deny")
            .get_command(),
        CliCommand::Approvals(ApprovalsSubcommand::Deny {
            approval_id: "apr-9".to_string()
        })
    );
    assert!(CliArgs::parse_from_iter(["approvals", "deny"]).is_err());
    assert!(CliArgs::parse_from_iter(["approvals", "bogus"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["sandbox"])
            .expect("sandbox def")
            .get_command(),
        CliCommand::Sandbox(SandboxSubcommand::Status)
    );
    assert!(CliArgs::parse_from_iter(["sandbox", "set"]).is_err());
    assert!(CliArgs::parse_from_iter(["sandbox", "bogus"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["plugins"])
            .expect("plugins def")
            .get_command(),
        CliCommand::Plugins(PluginsSubcommand::List)
    );
    assert!(CliArgs::parse_from_iter(["plugins", "enable"]).is_err());
    assert!(CliArgs::parse_from_iter(["plugins", "disable"]).is_err());
    assert!(CliArgs::parse_from_iter(["plugins", "bogus"]).is_err());
    assert_eq!(
        *CliArgs::parse_from_iter(["mcp"])
            .expect("mcp def")
            .get_command(),
        CliCommand::Mcp(McpSubcommand::Status)
    );
    assert_eq!(
        *CliArgs::parse_from_iter(["mcp", "list"])
            .expect("mcp list")
            .get_command(),
        CliCommand::Mcp(McpSubcommand::List)
    );
    assert!(CliArgs::parse_from_iter(["mcp", "bogus"]).is_err());
}
