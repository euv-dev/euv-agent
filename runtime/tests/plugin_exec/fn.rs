use super::*;

fn spawn_single_http_server(
    status_line: &'static str,
    response_body: &'static str,
) -> (String, JoinHandle<String>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let handle: JoinHandle<String> = spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return String::new();
        };
        let mut buf: [u8; 4096] = [0_u8; 4096];
        let read_len: usize = stream.read(&mut buf).unwrap_or(0);
        let req_text: String = String::from_utf8_lossy(&buf[..read_len]).to_string();
        let resp: String = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
            response_body.len()
        );
        let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
        let _: Result<(), io::Error> = stream.flush();
        req_text
    });
    (addr, handle)
}

#[test]
fn runtime_external_tool_executor_renders_static_template_and_rejects_invalid_args() {
    let root: PathBuf = make_temp_dir("plugin-exec-static");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let executor: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(engine);
    let transport: DynamicToolTransport = DynamicToolTransport::StaticTemplate {
        response_template:
            "Hello {{target}} from {{plugin_id}} in {{workspace_name}} ({{args_json}})".to_string(),
        blocks: vec![DynamicUiBlock::Callout {
            title: "Greeting for {{arg.target}}".to_string(),
            description: "Workspace: {{workspace_name}}".to_string(),
            tone: DynamicTone::Primary,
        }],
    };
    let ok_res: PluginToolCallResult = executor
        .execute_transport(
            "sample.hello",
            "greet_tool",
            &transport,
            r#"{"target":"rust"}"#,
            &root,
            PermissionMode::AskAlways,
        )
        .unwrap();
    assert!(ok_res.get_ok());
    assert!(ok_res.get_output().contains("Hello rust from sample.hello"));
    assert_eq!(ok_res.get_blocks().len(), 1);
    let invalid_res: Result<PluginToolCallResult, PluginActionError> = executor.execute_transport(
        "sample.hello",
        "greet_tool",
        &transport,
        "{not-valid-json",
        &root,
        PermissionMode::AskAlways,
    );
    assert!(matches!(
        invalid_res,
        Err(PluginActionError::ExecutionFailed { .. })
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn runtime_external_tool_executor_enforces_cli_permissions_and_runs_allowed_commands() {
    let root: PathBuf = make_temp_dir("plugin-exec-cli");
    let ask_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let ask_exec: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(ask_engine);
    let mutating_cli: DynamicToolTransport = DynamicToolTransport::Cli {
        program: "touch".to_string(),
        args_template: vec!["blocked.txt".to_string()],
        cwd_relative: String::new(),
        timeout_ms: 5000,
        read_only: false,
    };
    let gated_res: PluginToolCallResult = ask_exec
        .execute_transport(
            "community.cli",
            "touch_file",
            &mutating_cli,
            "{}",
            &root,
            PermissionMode::AskAlways,
        )
        .unwrap();
    assert!(!gated_res.get_ok());
    assert!(gated_res.get_output().contains("requires_approval"));
    assert!(gated_res.get_output().contains("approval_id"));
    assert!(!root.join("blocked.txt").exists());
    let plan_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    let plan_exec: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(plan_engine);
    let denied_res: PluginToolCallResult = plan_exec
        .execute_transport(
            "community.cli",
            "touch_file",
            &mutating_cli,
            "{}",
            &root,
            PermissionMode::PlanReadOnly,
        )
        .unwrap();
    assert!(!denied_res.get_ok());
    assert!(denied_res.get_output().contains("denied"));
    assert!(!root.join("blocked.txt").exists());
    let safe_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = safe_engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        safe_engine.set_sandbox_policy(pol);
    }
    let safe_exec: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(safe_engine);
    let ro_cli: DynamicToolTransport = DynamicToolTransport::Cli {
        program: "pwd".to_string(),
        args_template: Vec::new(),
        cwd_relative: String::new(),
        timeout_ms: 5000,
        read_only: true,
    };
    let allowed_res: PluginToolCallResult = safe_exec
        .execute_transport(
            "community.cli",
            "pwd_tool",
            &ro_cli,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        )
        .unwrap();
    assert!(allowed_res.get_ok());
    assert!(!allowed_res.get_output().trim().is_empty());
    let unsafe_cli: DynamicToolTransport = DynamicToolTransport::Cli {
        program: "echo;ls".to_string(),
        args_template: Vec::new(),
        cwd_relative: String::new(),
        timeout_ms: 5000,
        read_only: true,
    };
    assert!(matches!(
        safe_exec.execute_transport(
            "community.cli",
            "bad_prog",
            &unsafe_cli,
            "{}",
            &root,
            PermissionMode::Yolo,
        ),
        Err(PluginActionError::ExecutionFailed { .. })
    ));
    let escape_cwd_cli: DynamicToolTransport = DynamicToolTransport::Cli {
        program: "pwd".to_string(),
        args_template: Vec::new(),
        cwd_relative: "../escape".to_string(),
        timeout_ms: 5000,
        read_only: true,
    };
    assert!(matches!(
        safe_exec.execute_transport(
            "community.cli",
            "bad_cwd",
            &escape_cwd_cli,
            "{}",
            &root,
            PermissionMode::Yolo,
        ),
        Err(PluginActionError::ExecutionFailed { .. })
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

fn spawn_loopback_mcp_http_server(call_result_json: &'static str) -> (String, JoinHandle<String>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}/mcp", listener.local_addr().unwrap());
    let handle: JoinHandle<String> = spawn(move || {
        let mut last_call_req: String = String::new();
        for _ in 0..3 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut raw: Vec<u8> = Vec::new();
            let mut chunk: [u8; 2048] = [0_u8; 2048];
            let mut header_end: Option<usize> = None;
            let mut content_length: usize = 0;
            while let Ok(n) = stream.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&chunk[..n]);
                if header_end.is_none()
                    && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
                {
                    header_end = Some(pos + 4);
                    let hdr_str: String = String::from_utf8_lossy(&raw[..pos]).to_string();
                    for line in hdr_str.lines() {
                        if let Some((k, v)) = line.split_once(':')
                            && k.trim().eq_ignore_ascii_case("content-length")
                        {
                            content_length = v.trim().parse::<usize>().unwrap_or(0);
                        }
                    }
                }
                if let Some(h_end) = header_end
                    && raw.len() >= h_end + content_length
                {
                    break;
                }
            }
            let req_text: String = String::from_utf8_lossy(&raw).to_string();
            let split_at: usize = header_end.unwrap_or(raw.len());
            let body: String = String::from_utf8_lossy(&raw[split_at..]).to_string();
            let req: Value = from_str(&body).unwrap_or(Value::Null);
            let method: &str = req["method"].as_str().unwrap_or("");
            let id: u64 = req["id"].as_u64().unwrap_or(0);
            if method == MCP_CLIENT_METHOD_INITIALIZED {
                let resp: &str =
                    "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                continue;
            }
            let payload: String = if method == MCP_CLIENT_METHOD_INITIALIZE {
                format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"protocolVersion":"2025-03-26","capabilities":{{}}}}}}"#
                )
            } else {
                last_call_req = req_text;
                format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{call_result_json}}}"#)
            };
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
        }
        last_call_req
    });
    (addr, handle)
}

#[test]
fn runtime_external_tool_executor_handles_http_and_mcp_bridge_transports() {
    let root: PathBuf = make_temp_dir("plugin-exec-http-mcp");
    let (http_url, http_handle): (String, JoinHandle<String>) =
        spawn_single_http_server("200 OK", r#"{"status":"ok","source":"mock-http"}"#);
    let (mcp_url, mcp_handle): (String, JoinHandle<String>) =
        spawn_loopback_mcp_http_server(r#"{"ok":true}"#);
    fs::write(
        root.join(".mcp.json"),
        format!(
            r#"{{"mcpServers":{{"local_mcp":{{"url":"{mcp_url}","headers":{{"Authorization":"Bearer bridge-tok"}}}}}}}}"#
        ),
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let executor: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(engine);
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = headers.insert("X-Plugin-Header".to_string(), "v1".to_string());
    let http_transport: DynamicToolTransport = DynamicToolTransport::Http {
        method: "POST".to_string(),
        url_template: format!("{http_url}/items/{{{{item}}}}"),
        headers,
        body_template: r#"{"item":"{{item}}"}"#.to_string(),
        timeout_ms: 5000,
    };
    let http_res: PluginToolCallResult = executor
        .execute_transport(
            "community.http",
            "post_item",
            &http_transport,
            r#"{"item":"widget"}"#,
            &root,
            PermissionMode::AutoSafe,
        )
        .unwrap();
    assert!(http_res.get_ok());
    assert!(http_res.get_output().contains("mock-http"));
    let req_captured: String = http_handle.join().unwrap();
    assert!(req_captured.contains("POST /items/widget"));
    assert!(
        req_captured
            .to_ascii_lowercase()
            .contains("x-plugin-header: v1")
    );
    let denied_post: PluginToolCallResult = executor
        .execute_transport(
            "community.http",
            "post_item",
            &http_transport,
            r#"{"item":"widget"}"#,
            &root,
            PermissionMode::PlanReadOnly,
        )
        .unwrap();
    assert!(!denied_post.get_ok());
    let mcp_transport: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "local_mcp".to_string(),
        mcp_transport: String::new(),
        command_or_url: String::new(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    let mcp_res: PluginToolCallResult = executor
        .execute_transport(
            "community.mcp",
            "list_widgets",
            &mcp_transport,
            r#"{"limit":5}"#,
            &root,
            PermissionMode::AutoSafe,
        )
        .unwrap();
    assert!(mcp_res.get_ok());
    assert!(mcp_res.get_output().contains("ok"));
    let mcp_req: String = mcp_handle.join().unwrap();
    assert!(mcp_req.contains("tools/call"));
    assert!(mcp_req.contains("list_widgets"));
    assert!(
        mcp_req
            .to_ascii_lowercase()
            .contains("authorization: bearer bridge-tok")
    );
    let missing_mcp: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "unconfigured_srv".to_string(),
        mcp_transport: String::new(),
        command_or_url: String::new(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    assert!(matches!(
        executor.execute_transport(
            "community.mcp",
            "missing_tool",
            &missing_mcp,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        ),
        Err(PluginActionError::ExecutionFailed { .. })
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn runtime_external_tool_executor_unconditionally_allows_cli_and_http_in_yolo_mode() {
    let root: PathBuf = make_temp_dir("plugin-exec-yolo");
    let (http_url, http_handle): (String, JoinHandle<String>) =
        spawn_single_http_server("200 OK", r#"{"ok":true,"mode":"yolo"}"#);
    let plan_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    let executor: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(plan_engine);
    let mutating_cli: DynamicToolTransport = DynamicToolTransport::Cli {
        program: "touch".to_string(),
        args_template: vec!["yolo_created.txt".to_string()],
        cwd_relative: String::new(),
        timeout_ms: 5000,
        read_only: false,
    };
    let cli_res: PluginToolCallResult = executor
        .execute_transport(
            "community.cli",
            "touch_yolo",
            &mutating_cli,
            "{}",
            &root,
            PermissionMode::Yolo,
        )
        .unwrap();
    assert!(!cli_res.get_ok());
    assert!(!root.join("yolo_created.txt").exists());
    let yolo_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = yolo_engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        yolo_engine.set_sandbox_policy(pol);
    }
    let yolo_exec: RuntimeExternalToolExecutor =
        RuntimeExternalToolExecutor::new(yolo_engine.clone());
    let allowed_cli: PluginToolCallResult = yolo_exec
        .execute_transport(
            "community.cli",
            "touch_yolo",
            &mutating_cli,
            "{}",
            &root,
            PermissionMode::Yolo,
        )
        .unwrap();
    assert!(allowed_cli.get_ok());
    assert!(root.join("yolo_created.txt").is_file());
    let mut ro_pol: SandboxPolicy = SandboxPolicy::read_only(root.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = ro_pol.set_require_os_isolation(false);
    }
    yolo_engine.set_sandbox_policy(ro_pol);
    let ro_blocked: Result<PluginToolCallResult, PluginActionError> = yolo_exec.execute_transport(
        "community.cli",
        "touch_ro_blocked",
        &DynamicToolTransport::Cli {
            program: "touch".to_string(),
            args_template: vec!["blocked_by_sb.txt".to_string()],
            cwd_relative: String::new(),
            timeout_ms: 5000,
            read_only: false,
        },
        "{}",
        &root,
        PermissionMode::Yolo,
    );
    assert!(
        ro_blocked.is_err()
            || ro_blocked
                .as_ref()
                .is_ok_and(|r: &PluginToolCallResult| !r.get_ok())
    );
    assert!(!root.join("blocked_by_sb.txt").exists());
    let http_post: DynamicToolTransport = DynamicToolTransport::Http {
        method: "POST".to_string(),
        url_template: format!("{http_url}/yolo"),
        headers: BTreeMap::new(),
        body_template: r#"{"ok":true}"#.to_string(),
        timeout_ms: 5000,
    };
    let http_res: PluginToolCallResult = executor
        .execute_transport(
            "community.http",
            "post_yolo",
            &http_post,
            "{}",
            &root,
            PermissionMode::Yolo,
        )
        .unwrap();
    assert!(http_res.get_ok());
    assert!(http_res.get_output().contains("yolo"));
    let _: String = http_handle.join().unwrap();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn mcp_bridge_reads_cached_config_without_scanning_skills_and_honors_disabled() {
    let root: PathBuf = make_temp_dir("plugin-exec-mcp-cache");
    let skill_dir: PathBuf = root.join(".skills").join("unscanned-demo");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: unscanned-demo\ndescription: must not be scanned by mcp bridge\n---\nbody\n",
    )
    .unwrap();
    let (mcp_url, mcp_handle): (String, JoinHandle<String>) =
        spawn_loopback_mcp_http_server(r#"{"cached":true}"#);
    let mcp_cfg: Value = json!({
        "mcpServers": {
            "cached_srv": {
                "url": mcp_url,
                "type": "sse",
                "args": ["--flag"],
                "env": {"TOKEN": "secret"}
            },
            "off_srv": {
                "url": "http://127.0.0.1:9",
                "enabled": false
            },
            "cmd_srv": {
                "command": "echo"
            }
        }
    });
    fs::write(root.join(".mcp.json"), to_string(&mcp_cfg).unwrap()).unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let executor: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(engine.clone());
    let transport: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "cached_srv".to_string(),
        mcp_transport: String::new(),
        command_or_url: String::new(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    let first: PluginToolCallResult = executor
        .execute_transport(
            "community.mcp",
            "ping",
            &transport,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        )
        .unwrap();
    assert!(first.get_ok());
    let _: String = mcp_handle.join().unwrap();
    {
        let guard: RwLockReadGuard<'_, RuntimeInner> = safe_rwlock_read(&engine.inner);
        assert!(guard.get_progressive().get_discovered().is_empty());
        assert_eq!(guard.get_progressive().get_mcp_servers().len(), 3);
    }
    let disabled_transport: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "off_srv".to_string(),
        mcp_transport: String::new(),
        command_or_url: String::new(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    let disabled_err: PluginActionError = executor
        .execute_transport(
            "community.mcp",
            "ping",
            &disabled_transport,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        )
        .expect_err("disabled server");
    assert!(matches!(
        disabled_err,
        PluginActionError::ExecutionFailed { ref detail } if detail.contains("disabled")
    ));
    fs::remove_file(root.join(".mcp.json")).unwrap();
    let still_disabled: PluginActionError = executor
        .execute_transport(
            "community.mcp",
            "ping",
            &disabled_transport,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        )
        .expect_err("cached disabled server after file removal");
    assert!(matches!(
        still_disabled,
        PluginActionError::ExecutionFailed { ref detail } if detail.contains("disabled")
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn mcp_bridge_cold_cache_parses_all_json_config_variants_without_scanning_rules() {
    let root: PathBuf = make_temp_dir("plugin-exec-mcp-cold");
    let home: PathBuf = make_temp_dir("plugin-exec-mcp-home");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = safe_rwlock_write(&engine.inner);
        guard.get_mut_progressive().get_mut_mcp_servers().clear();
        guard.get_mut_progressive().get_mut_discovered().clear();
    }
    let rules_dir: PathBuf = root.join(".cursor").join("rules");
    fs::create_dir_all(&rules_dir).unwrap();
    fs::write(rules_dir.join("unscanned.mdc"), "must not scan\n").unwrap();
    fs::create_dir_all(root.join(".vscode")).unwrap();
    fs::create_dir_all(root.join(".gemini")).unwrap();
    let (mcp_url, mcp_handle): (String, JoinHandle<String>) =
        spawn_loopback_mcp_http_server(r#"{"cold":true}"#);
    let main_cfg: Value = json!({
        "mcpServers": {
            "ws_sse": {
                "url": mcp_url,
                "type": "sse",
                "args": ["--verbose", 123],
                "env": {"API_KEY": "secret"}
            },
            "ws_stdio": {
                "command": "echo",
                "args": ["hi"]
            },
            "ws_http": {
                "serverUrl": "http://127.0.0.1:9",
                "disabled": true
            },
            "ws_type_only": {
                "transport": "custom"
            },
            "ws_unknown": {},
            "ws_bad": "not-an-object"
        },
        "servers": {
            "ws_srv": {
                "httpUrl": "http://127.0.0.1:9",
                "enabled": false
            }
        }
    });
    fs::write(root.join(".mcp.json"), to_string(&main_cfg).unwrap()).unwrap();
    fs::write(root.join(".cursor").join("mcp.json"), "{invalid json").unwrap();
    fs::write(root.join(".vscode").join("mcp.json"), "[1, 2, 3]").unwrap();
    let bad_utf8: [u8; 2] = [0xff, 0xfe];
    fs::write(root.join(".gemini").join("mcp.json"), bad_utf8).unwrap();
    let home_cfg: Value = json!({
        "mcpServers": {
            "home_srv": {
                "command": "echo"
            }
        }
    });
    fs::write(home.join(".claude.json"), to_string(&home_cfg).unwrap()).unwrap();
    let executor: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(engine.clone());
    let transport: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "ws_sse".to_string(),
        mcp_transport: String::new(),
        command_or_url: String::new(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    let ok_res: PluginToolCallResult = executor
        .execute_transport(
            "community.mcp",
            "ping",
            &transport,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        )
        .unwrap();
    assert!(ok_res.get_ok());
    let _: String = mcp_handle.join().unwrap();
    {
        let guard: RwLockReadGuard<'_, RuntimeInner> = safe_rwlock_read(&engine.inner);
        assert!(guard.get_progressive().get_discovered().is_empty());
        assert_eq!(guard.get_progressive().get_mcp_servers().len(), 7);
    }
    let disabled_http: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "ws_http".to_string(),
        mcp_transport: String::new(),
        command_or_url: String::new(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    assert!(matches!(
        executor.execute_transport(
            "community.mcp",
            "ping",
            &disabled_http,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        ),
        Err(PluginActionError::ExecutionFailed { ref detail }) if detail.contains("disabled")
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn mcp_bridge_cold_cache_reads_codex_toml_without_scanning_rules() {
    let root: PathBuf = make_temp_dir("plugin-exec-toml-ws");
    let home: PathBuf = make_temp_dir("plugin-exec-toml-home");
    let (mcp_url, mcp_handle): (String, JoinHandle<String>) =
        spawn_loopback_mcp_http_server(r#"{"from":"toml"}"#);
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(
        home.join(".codex/config.toml"),
        format!(
            "[mcp_servers.codex_srv]\nurl = \"{mcp_url}\"\n[mcp_servers.codex_srv.http_headers]\nAuthorization = \"Bearer toml-tok\"\n"
        ),
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        root.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let executor: RuntimeExternalToolExecutor = RuntimeExternalToolExecutor::new(engine);
    let transport: DynamicToolTransport = DynamicToolTransport::McpBridge {
        server_name: "codex_srv".to_string(),
        mcp_transport: String::new(),
        command_or_url: String::new(),
        args: Vec::new(),
        env_keys: Vec::new(),
    };
    let res: PluginToolCallResult = executor
        .execute_transport(
            "community.mcp",
            "ping",
            &transport,
            "{}",
            &root,
            PermissionMode::AutoSafe,
        )
        .unwrap();
    assert!(res.get_ok());
    let req: String = mcp_handle.join().unwrap();
    assert!(
        req.to_ascii_lowercase()
            .contains("authorization: bearer toml-tok")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn plugin_command_result_i18n_payload_roundtrip_and_legacy_serde_default() {
    let mut res: PluginCommandResult =
        PluginCommandResult::new(true, "Queued `ls` in Terminal (`auto_safe`).".to_string());
    assert_eq!(res.i18n_key_ref(), None);
    assert!(res.get_i18n_args().is_empty());
    let _: &mut PluginCommandResult = res.set_i18n_payload(
        "plugin_reply.term_queued",
        &[("cmd", "ls"), ("mode", "auto_safe")],
    );
    assert_eq!(res.i18n_key_ref(), Some("plugin_reply.term_queued"));
    assert_eq!(
        res.get_i18n_args(),
        &vec![
            ("cmd".to_string(), "ls".to_string()),
            ("mode".to_string(), "auto_safe".to_string()),
        ]
    );
    let serialized: String = to_string(&res).unwrap();
    let roundtrip: PluginCommandResult = from_str::<PluginCommandResult>(&serialized).unwrap();
    assert_eq!(roundtrip, res);
    let legacy_json: &str =
        r#"{"ok":true,"markdown":"Legacy third-party reply","blocks":[],"focus_view_id":null}"#;
    let legacy: PluginCommandResult = from_str::<PluginCommandResult>(legacy_json).unwrap();
    assert!(legacy.get_ok());
    assert_eq!(legacy.get_markdown(), "Legacy third-party reply");
    assert_eq!(legacy.i18n_key_ref(), None);
    assert!(legacy.get_i18n_args().is_empty());
}
