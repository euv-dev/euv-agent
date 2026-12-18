use super::*;

/// Creates a shared [`SharedToolExecutor`] backed by `engine` for injection into [`PluginHostContext`].
///
/// # Arguments
///
/// - `AgentRuntimeEngine` - Active runtime engine enforcing workspace bounds and Permission/YOLO policy.
///
/// # Returns
///
/// - `SharedToolExecutor` - Shared reference-counted external tool executor handle.
#[must_use]
pub(crate) fn create_shared_tool_executor(engine: AgentRuntimeEngine) -> SharedToolExecutor {
    Arc::new(RuntimeExternalToolExecutor::new(engine))
}

/// Parses and validates raw JSON tool arguments supplied to an external plugin transport.
///
/// # Arguments
///
/// - `&str` - Invoked tool identifier for error diagnostics.
/// - `&str` - Raw JSON arguments payload (empty string defaults to `{}`).
///
/// # Returns
///
/// - `Result<Value, PluginActionError>` - Parsed JSON [`Value`] or [`PluginActionError::ExecutionFailed`].
pub(crate) fn parse_tool_args_json(
    tool_name: &str,
    args_json: &str,
) -> Result<Value, PluginActionError> {
    let trimmed: &str = args_json.trim();
    if trimmed.is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    from_str::<Value>(trimmed).map_err(|err: Error| PluginActionError::ExecutionFailed {
        detail: format!("invalid JSON arguments for tool '{tool_name}': {err}"),
    })
}

/// Builds ordered `(placeholder, replacement)` pairs combining standard host placeholders and top-level JSON argument keys.
///
/// # Arguments
///
/// - `&str` - Owning plugin identifier.
/// - `&str` - Raw serialized JSON arguments string.
/// - `&Value` - Parsed JSON arguments value.
/// - `&Path` - Active workspace root path.
///
/// # Returns
///
/// - `Vec<(String, String)>` - Ordered template placeholder bindings.
pub(crate) fn build_template_var_pairs(
    plugin_id: &str,
    args_json: &str,
    parsed_args: &Value,
    workspace_root: &Path,
) -> Vec<(String, String)> {
    let ws_text: String = workspace_root.to_string_lossy().to_string();
    let ws_name: String = workspace_root
        .file_name()
        .map(|name: &OsStr| name.to_string_lossy().to_string())
        .filter(|s: &String| !s.is_empty())
        .unwrap_or_else(|| PLUGIN_EXEC_DEFAULT_WORKSPACE.to_string());
    let mut pairs: Vec<(String, String)> = vec![
        (VAR_ARGS_JSON.to_string(), args_json.to_string()),
        (VAR_ARGS.to_string(), args_json.to_string()),
        (VAR_WORKSPACE.to_string(), ws_text),
        (VAR_WORKSPACE_NAME.to_string(), ws_name),
        (VAR_PLUGIN_ID.to_string(), plugin_id.to_string()),
    ];
    if let Some(obj) = parsed_args.as_object() {
        for (key, val) in obj.iter() {
            let val_text: String = match val {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                Value::Bool(b) => b.to_string(),
                Value::Number(n) => n.to_string(),
                other => to_string(other).unwrap_or_default(),
            };
            pairs.push((format!("{{{{arg.{key}}}}}"), val_text.clone()));
            pairs.push((format!("{{{{{key}}}}}"), val_text));
        }
    }
    pairs
}

/// Renders template placeholders in `template` using owned `(placeholder, replacement)` pairs.
///
/// # Arguments
///
/// - `&str` - Source template string.
/// - `&[(String, String)]` - Owned placeholder replacement pairs.
///
/// # Returns
///
/// - `String` - Interpolated string.
pub(crate) fn render_template_owned(template: &str, vars: &[(String, String)]) -> String {
    let refs: Vec<(&str, &str)> = vars
        .iter()
        .map(|(k, v): &(String, String)| (k.as_str(), v.as_str()))
        .collect();
    ExternalDynamicPlugin::render_template_vars(template, &refs)
}

/// Renders template placeholders inside a declarative [`DynamicUiBlock`] using owned pairs.
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Source declarative UI block template.
/// - `&[(String, String)]` - Owned placeholder replacement pairs.
///
/// # Returns
///
/// - `DynamicUiBlock` - Interpolated native UI block.
pub(crate) fn render_block_owned(
    block: &DynamicUiBlock,
    vars: &[(String, String)],
) -> DynamicUiBlock {
    let refs: Vec<(&str, &str)> = vars
        .iter()
        .map(|(k, v): &(String, String)| (k.as_str(), v.as_str()))
        .collect();
    ExternalDynamicPlugin::render_block_template_vars(block, &refs)
}

/// Executes a pure declarative [`DynamicToolTransport::StaticTemplate`] transport cleanly on all platforms.
///
/// # Arguments
///
/// - `&str` - Declarative response template.
/// - `&[DynamicUiBlock]` - Optional declarative UI blocks.
/// - `&[(String, String)]` - Template placeholder bindings.
///
/// # Returns
///
/// - `Result<PluginToolCallResult, PluginActionError>` - Rendered tool output and native UI blocks.
pub(crate) fn execute_static_template_tool(
    response_template: &str,
    blocks: &[DynamicUiBlock],
    vars: &[(String, String)],
) -> Result<PluginToolCallResult, PluginActionError> {
    let rendered: String = render_template_owned(response_template, vars);
    let rendered_blocks: Vec<DynamicUiBlock> = blocks
        .iter()
        .map(|blk: &DynamicUiBlock| render_block_owned(blk, vars))
        .collect();
    let mut res: PluginToolCallResult = PluginToolCallResult::new(true, rendered);
    let _: &mut PluginToolCallResult = res.set_blocks(rendered_blocks);
    Ok(res)
}

/// Quotes a single CLI argument safely for native shell dispatch while keeping simple flags unquoted.
///
/// # Arguments
///
/// - `&str` - Rendered argument token.
///
/// # Returns
///
/// - `String` - Shell-safe argument representation.
#[cfg(not(target_arch = "wasm32"))]
fn quote_cli_arg(arg: &str) -> String {
    if !arg.is_empty()
        && arg.chars().all(|ch: char| {
            ch.is_ascii_alphanumeric()
                || ch == '-'
                || ch == '_'
                || ch == '.'
                || ch == '/'
                || ch == ':'
                || ch == '='
        })
    {
        return arg.to_string();
    }
    let escaped: String = arg.replace('\'', PLUGIN_SHELL_SINGLE_QUOTE_ESC);
    format!("'{escaped}'")
}

/// Formats a structured JSON status payload for permission-gated CLI tool outcomes.
///
/// # Arguments
///
/// - `&str` - Status keyword (`requires_approval` or `denied`).
/// - `&str` - Command line string.
/// - `&str` - Human-readable policy reason.
/// - `Option<&str>` - Optional pending approval identifier.
///
/// # Returns
///
/// - `String` - Serialized JSON diagnostic object.
#[cfg(not(target_arch = "wasm32"))]
fn format_cli_gate_json(
    status: &str,
    command: &str,
    reason: &str,
    approval_id: Option<&str>,
) -> String {
    let mut map: Map<String, Value> = Map::new();
    let _: Option<Value> = map.insert(
        PLUGIN_CLI_STATUS_KEY.to_string(),
        Value::String(status.to_string()),
    );
    let _: Option<Value> = map.insert(
        PLUGIN_CLI_COMMAND_KEY.to_string(),
        Value::String(command.to_string()),
    );
    let _: Option<Value> = map.insert(
        PLUGIN_CLI_REASON_KEY.to_string(),
        Value::String(reason.to_string()),
    );
    if let Some(aid) = approval_id {
        let _: Option<Value> = map.insert(
            PLUGIN_CLI_APPROVAL_ID_KEY.to_string(),
            Value::String(aid.to_string()),
        );
    }
    to_string(&Value::Object(map)).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Executes a [`DynamicToolTransport::Cli`] tool strictly through [`AgentRuntimeEngine`] permission/YOLO gating.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Backing runtime engine enforcing Permission/YOLO policy.
/// - `&str` - Owning plugin identifier.
/// - `&str` - Invoked tool name.
/// - `&DynamicToolTransport` - CLI transport specification.
/// - `&[(String, String)]` - Template placeholder bindings.
/// - `PermissionMode` - Host permission posture.
///
/// # Returns
///
/// - `Result<PluginToolCallResult, PluginActionError>` - Execution output, permission gate payload, or error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_cli_tool(
    engine: &AgentRuntimeEngine,
    plugin_id: &str,
    tool_name: &str,
    transport: &DynamicToolTransport,
    vars: &[(String, String)],
    permission_mode: PermissionMode,
) -> Result<PluginToolCallResult, PluginActionError> {
    let DynamicToolTransport::Cli {
        program,
        args_template,
        cwd_relative,
        timeout_ms,
        read_only,
    } = transport
    else {
        return Err(PluginActionError::ExecutionFailed {
            detail: format!("expected CLI transport for tool '{tool_name}'"),
        });
    };
    let _: u64 = *timeout_ms;
    let clean_prog: &str = program.trim();
    if clean_prog.is_empty()
        || clean_prog.chars().any(char::is_whitespace)
        || PLUGIN_UNSAFE_PROGRAM_TOKENS
            .iter()
            .any(|tok: &&str| clean_prog.contains(tok))
    {
        return Err(PluginActionError::ExecutionFailed {
            detail: format!("invalid CLI program '{clean_prog}' for tool '{tool_name}'"),
        });
    }
    let cwd_opt: Option<String> = if cwd_relative.trim().is_empty() {
        None
    } else {
        let safe_rel: String =
            PluginManifest::sanitize_rel_path(cwd_relative).map_err(|err: PluginActionError| {
                PluginActionError::ExecutionFailed {
                    detail: format!(
                        "unsafe cwd_relative for tool '{tool_name}': {}",
                        err.summary()
                    ),
                }
            })?;
        Some(safe_rel)
    };
    let mut parts: Vec<String> = Vec::with_capacity(args_template.len() + 1);
    parts.push(clean_prog.to_string());
    for arg_tpl in args_template.iter() {
        let rendered_arg: String = render_template_owned(arg_tpl, vars);
        parts.push(quote_cli_arg(&rendered_arg));
    }
    let cmd_line: String = parts.join(" ");
    let effective_mode: PermissionMode = engine.device_info().get_permission_mode();
    let is_yolo: bool = permission_mode.is_yolo() || effective_mode.is_yolo();
    if !is_yolo && permission_mode == PermissionMode::PlanReadOnly && !*read_only {
        let payload: String = format_cli_gate_json(
            PLUGIN_CLI_STATUS_DENIED,
            &cmd_line,
            MSG_DENIED_BY_POLICY,
            None,
        );
        return Ok(PluginToolCallResult::new(false, payload));
    }
    if permission_mode.is_yolo() && !effective_mode.is_yolo() {
        let ws_root: PathBuf = engine.workspace_root();
        let resolved_cwd: PathBuf = match cwd_opt.as_deref() {
            Some(rel) => resolve_workspace_path(&ws_root, rel)
                .map_err(|detail: String| PluginActionError::ExecutionFailed { detail })?,
            None => ws_root,
        };
        let outcome: CommandExecutionOutcome = execute_shell_command(
            &resolved_cwd,
            &cmd_line,
            AgentHarnessKind::Native,
            PermissionMode::Yolo,
        )
        .map_err(|detail: String| PluginActionError::ExecutionFailed { detail })?;
        let mut combined: String = outcome.get_stdout().clone();
        if !outcome.get_stderr().trim().is_empty() {
            if !combined.is_empty() && !combined.ends_with('\n') {
                combined.push('\n');
            }
            combined.push_str(outcome.get_stderr());
        }
        return Ok(PluginToolCallResult::new(
            outcome.get_exit_code() == 0,
            combined,
        ));
    }
    let resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: cmd_line.clone(),
        cwd: cwd_opt,
        harness: AgentHarnessKind::Native,
        origin_device: format!("{PLUGIN_ORIGIN_PREFIX}{plugin_id}"),
    });
    match resp {
        AgentRpcResponse::CommandResult(outcome) => match outcome.get_verdict() {
            PermissionVerdict::Allow => {
                let mut combined: String = outcome.get_stdout().clone();
                if !outcome.get_stderr().trim().is_empty() {
                    if !combined.is_empty() && !combined.ends_with('\n') {
                        combined.push('\n');
                    }
                    combined.push_str(outcome.get_stderr());
                }
                Ok(PluginToolCallResult::new(
                    outcome.get_exit_code() == 0,
                    combined,
                ))
            }
            PermissionVerdict::RequireApproval => {
                let reason: &str = if outcome.get_stderr().trim().is_empty() {
                    MSG_AWAITING_APPROVAL
                } else {
                    outcome.get_stderr().as_str()
                };
                let payload: String = format_cli_gate_json(
                    PLUGIN_CLI_STATUS_APPROVAL,
                    outcome.get_command(),
                    reason,
                    outcome.pending_approval_id(),
                );
                Ok(PluginToolCallResult::new(false, payload))
            }
            PermissionVerdict::Deny => {
                let reason: &str = if outcome.get_stderr().trim().is_empty() {
                    MSG_DENIED_BY_POLICY
                } else {
                    outcome.get_stderr().as_str()
                };
                let payload: String = format_cli_gate_json(
                    PLUGIN_CLI_STATUS_DENIED,
                    outcome.get_command(),
                    reason,
                    None,
                );
                Ok(PluginToolCallResult::new(false, payload))
            }
        },
        AgentRpcResponse::Error { message, .. } => {
            Err(PluginActionError::ExecutionFailed { detail: message })
        }
        _ => Err(PluginActionError::ExecutionFailed {
            detail: format!("unexpected runtime RPC response while executing tool '{tool_name}'"),
        }),
    }
}

/// WebAssembly stub returning [`PluginActionError::UnsupportedOnWasm`] for CLI tool bridges.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Unused runtime engine on WebAssembly.
/// - `&str` - Unused plugin identifier.
/// - `&str` - Unused tool name.
/// - `&DynamicToolTransport` - Unused CLI transport spec.
/// - `&[(String, String)]` - Unused template vars.
/// - `PermissionMode` - Unused permission mode.
///
/// # Returns
///
/// - `Result<PluginToolCallResult, PluginActionError>` - Always returns `Err(UnsupportedOnWasm)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_cli_tool(
    engine: &AgentRuntimeEngine,
    plugin_id: &str,
    tool_name: &str,
    transport: &DynamicToolTransport,
    vars: &[(String, String)],
    permission_mode: PermissionMode,
) -> Result<PluginToolCallResult, PluginActionError> {
    let _: (
        &AgentRuntimeEngine,
        &str,
        &str,
        &DynamicToolTransport,
        &[(String, String)],
        PermissionMode,
    ) = (
        engine,
        plugin_id,
        tool_name,
        transport,
        vars,
        permission_mode,
    );
    Err(PluginActionError::UnsupportedOnWasm {
        feature: FEATURE_NAME_RUNTIME_CLI.to_string(),
    })
}

/// Executes a native HTTP [`DynamicToolTransport::Http`] request supporting `GET`, `POST`, `PUT`, and `DELETE`.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Backing runtime engine consulted for active permission posture.
/// - `&str` - Invoked tool name.
/// - `&DynamicToolTransport` - HTTP transport specification.
/// - `&[(String, String)]` - Template placeholder bindings.
/// - `PermissionMode` - Host permission posture.
///
/// # Returns
///
/// - `Result<PluginToolCallResult, PluginActionError>` - HTTP status-derived tool result or transport error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_http_tool(
    engine: &AgentRuntimeEngine,
    tool_name: &str,
    transport: &DynamicToolTransport,
    vars: &[(String, String)],
    permission_mode: PermissionMode,
) -> Result<PluginToolCallResult, PluginActionError> {
    let DynamicToolTransport::Http {
        method,
        url_template,
        headers,
        body_template,
        timeout_ms,
    } = transport
    else {
        return Err(PluginActionError::ExecutionFailed {
            detail: format!("expected HTTP transport for tool '{tool_name}'"),
        });
    };
    let method_upper: String = method.trim().to_ascii_uppercase();
    let is_mutating: bool = match method_upper.as_str() {
        PLUGIN_HTTP_METHOD_GET => false,
        PLUGIN_HTTP_METHOD_POST | PLUGIN_HTTP_METHOD_PUT | PLUGIN_HTTP_METHOD_DELETE => true,
        other => {
            return Err(PluginActionError::ExecutionFailed {
                detail: format!("unsupported HTTP method '{other}' for tool '{tool_name}'"),
            });
        }
    };
    let effective_mode: PermissionMode = engine.device_info().get_permission_mode();
    let is_yolo: bool = permission_mode.is_yolo() || effective_mode.is_yolo();
    if is_mutating
        && !is_yolo
        && (permission_mode == PermissionMode::PlanReadOnly
            || effective_mode == PermissionMode::PlanReadOnly)
    {
        return Ok(PluginToolCallResult::new(
            false,
            format!("HTTP {method_upper} for tool '{tool_name}' denied in PlanReadOnly mode"),
        ));
    }
    let rendered_url: String = render_template_owned(url_template, vars).trim().to_string();
    if !rendered_url.starts_with(PLUGIN_HTTP_SCHEME_PREFIX)
        && !rendered_url.starts_with(PLUGIN_HTTPS_SCHEME_PREFIX)
    {
        return Err(PluginActionError::ExecutionFailed {
            detail: format!(
                "invalid HTTP URL '{rendered_url}' for tool '{tool_name}'; expected http:// or https://"
            ),
        });
    }
    let effective_timeout_ms: u64 = if *timeout_ms == 0 {
        DEFAULT_HTTP_TOOL_TIMEOUT_MS
    } else {
        (*timeout_ms).clamp(MIN_HTTP_TOOL_TIMEOUT_MS, MAX_HTTP_TOOL_TIMEOUT_MS)
    };
    let client: HttpClient = HttpClient::builder()
        .timeout(effective_timeout_ms)
        .connect_timeout(effective_timeout_ms)
        .build();
    let has_content_type: bool = headers
        .keys()
        .any(|k: &String| k.eq_ignore_ascii_case(PLUGIN_HEADER_CONTENT_TYPE_LOWER));
    let mut req: RequestBuilder = match method_upper.as_str() {
        PLUGIN_HTTP_METHOD_GET => client.get(&rendered_url),
        PLUGIN_HTTP_METHOD_DELETE => client.delete(&rendered_url),
        PLUGIN_HTTP_METHOD_POST => {
            let body_text: String = render_template_owned(body_template, vars);
            let mut builder: RequestBuilder = client.post(&rendered_url);
            if !has_content_type && !body_text.is_empty() {
                let _: &mut RequestBuilder = builder.header(HEADER_CONTENT_TYPE, MIME_JSON);
            }
            let _: &mut RequestBuilder = builder.body(body_text.into_bytes());
            builder
        }
        PLUGIN_HTTP_METHOD_PUT => {
            let body_text: String = render_template_owned(body_template, vars);
            let mut builder: RequestBuilder = client.put(&rendered_url);
            if !has_content_type && !body_text.is_empty() {
                let _: &mut RequestBuilder = builder.header(HEADER_CONTENT_TYPE, MIME_JSON);
            }
            let _: &mut RequestBuilder = builder.body(body_text.into_bytes());
            builder
        }
        _ => {
            return Err(PluginActionError::ExecutionFailed {
                detail: format!("unsupported HTTP method '{method_upper}'"),
            });
        }
    };
    for (hk, hv) in headers.iter() {
        let rendered_hv: String = render_template_owned(hv, vars);
        let _: &mut RequestBuilder = req.header(hk.as_str(), rendered_hv.as_str());
    }
    let resp: HttpResponse = match req.send() {
        Ok(r) => r,
        Err(err) => {
            return Err(PluginActionError::ExecutionFailed {
                detail: format!("HTTP {method_upper} '{rendered_url}' failed: {err}"),
            });
        }
    };
    let status: usize = resp.get_status_code();
    let raw_body: String = resp.text();
    let bounded_body: String = raw_body
        .chars()
        .take(MAX_HTTP_TOOL_RESPONSE_CHARS)
        .collect();
    let ok: bool = resp.is_success();
    let output: String = if ok {
        bounded_body
    } else {
        format!("HTTP {status}: {bounded_body}")
    };
    Ok(PluginToolCallResult::new(ok, output))
}

/// WebAssembly stub returning [`PluginActionError::UnsupportedOnWasm`] for native HTTP tool bridges.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Unused runtime engine on WebAssembly.
/// - `&str` - Unused tool name.
/// - `&DynamicToolTransport` - Unused HTTP transport spec.
/// - `&[(String, String)]` - Unused template vars.
/// - `PermissionMode` - Unused permission mode.
///
/// # Returns
///
/// - `Result<PluginToolCallResult, PluginActionError>` - Always returns `Err(UnsupportedOnWasm)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_http_tool(
    engine: &AgentRuntimeEngine,
    tool_name: &str,
    transport: &DynamicToolTransport,
    vars: &[(String, String)],
    permission_mode: PermissionMode,
) -> Result<PluginToolCallResult, PluginActionError> {
    let _: (
        &AgentRuntimeEngine,
        &str,
        &DynamicToolTransport,
        &[(String, String)],
        PermissionMode,
    ) = (engine, tool_name, transport, vars, permission_mode);
    Err(PluginActionError::UnsupportedOnWasm {
        feature: FEATURE_NAME_RUNTIME_HTTP.to_string(),
    })
}

/// Parses `mcpServers` or `servers` entries from a single JSON MCP configuration file without retaining secret env values.
///
/// # Arguments
///
/// - `&Path` - Path to the MCP JSON configuration file on disk.
/// - `RuleScope` - Scope where the configuration file was discovered.
/// - `&mut Vec<DiscoveredMcpServer>` - Output collection receiving parsed MCP server entries.
#[cfg(not(target_arch = "wasm32"))]
fn parse_local_mcp_json_file(path: &Path, scope: RuleScope, out: &mut Vec<DiscoveredMcpServer>) {
    let Ok(raw) = fs::read_to_string(path) else {
        return;
    };
    let Ok(root) = from_str::<Value>(&raw) else {
        return;
    };
    let Some(obj) = root.as_object() else {
        return;
    };
    let source_path: String = path.to_string_lossy().to_string();
    for key in MCP_CFG_ROOT_KEYS.iter() {
        let Some(map) = obj.get(*key).and_then(|val: &Value| val.as_object()) else {
            continue;
        };
        let mut names: Vec<&String> = map.keys().collect();
        names.sort();
        for name in names.into_iter() {
            let Some(entry) = map.get(name).and_then(|val: &Value| val.as_object()) else {
                continue;
            };
            let command: String = entry
                .get(MCP_CONFIG_KEY_COMMAND)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let url: String = entry
                .get(JKEY_URL)
                .or_else(|| entry.get(MCP_CFG_KEY_SERVER_URL))
                .or_else(|| entry.get(MCP_CFG_KEY_HTTP_URL))
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let explicit_type: String = entry
                .get(JKEY_TYPE)
                .or_else(|| entry.get(MCP_CFG_KEY_TRANSPORT))
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let (transport, command_or_url): (String, String) = if !command.is_empty() {
                (MCP_TRANSPORT_STDIO.to_string(), command)
            } else if !url.is_empty() {
                let tr: &str = if explicit_type == MCP_TRANSPORT_SSE {
                    MCP_TRANSPORT_SSE
                } else {
                    MCP_TRANSPORT_HTTP
                };
                (tr.to_string(), url)
            } else if !explicit_type.is_empty() {
                (explicit_type, String::new())
            } else {
                (MCP_TRANSPORT_UNKNOWN.to_string(), String::new())
            };
            let args: Vec<String> = entry
                .get(MCP_CONFIG_KEY_ARGS)
                .and_then(|v: &Value| v.as_array())
                .map(|arr: &Vec<Value>| {
                    arr.iter()
                        .filter_map(|item: &Value| item.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let mut env_keys: Vec<String> = entry
                .get(MCP_CFG_KEY_ENV)
                .and_then(|v: &Value| v.as_object())
                .map(|env_map: &Map<String, Value>| env_map.keys().cloned().collect())
                .unwrap_or_default();
            env_keys.sort();
            let is_disabled_flag: bool = entry
                .get(MCP_CONFIG_KEY_DISABLED)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            let is_enabled_false: bool = entry
                .get(MCP_CONFIG_KEY_ENABLED)
                .and_then(|v: &Value| v.as_bool())
                .is_some_and(|en: bool| !en);
            let mut server: DiscoveredMcpServer = DiscoveredMcpServer::new(
                name.clone(),
                scope,
                transport,
                command_or_url,
                source_path.clone(),
            );
            let _: &mut DiscoveredMcpServer = server
                .set_args(args)
                .set_env_keys(env_keys)
                .set_disabled(is_disabled_flag || is_enabled_false);
            out.push(server);
        }
    }
}

/// Resolves `server_name` from `engine`'s cached `progressive.mcp_servers` without invoking `ScanProgressiveRules`; on a completely empty cold cache, lazily reads only local MCP JSON config files and caches them.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Backing runtime engine holding cached progressive MCP state.
/// - `&str` - Logical MCP server identifier to resolve.
///
/// # Returns
///
/// - `Option<DiscoveredMcpServer>` - Matching cached or lazily loaded MCP server metadata.
#[cfg(not(target_arch = "wasm32"))]
fn resolve_cached_mcp_server(
    engine: &AgentRuntimeEngine,
    server_name: &str,
) -> Option<DiscoveredMcpServer> {
    let (ws_root, user_home): (PathBuf, Option<PathBuf>) = {
        let guard: RwLockReadGuard<'_, RuntimeInner> = safe_rwlock_read(&engine.inner);
        let cached: &[DiscoveredMcpServer] = guard.get_progressive().get_mcp_servers();
        if !cached.is_empty() {
            return cached
                .iter()
                .find(|srv: &&DiscoveredMcpServer| srv.get_name() == server_name)
                .cloned();
        }
        (guard.get_workspace_root().clone(), guard.user_home.clone())
    };
    let mut seen_files: HashSet<PathBuf> = HashSet::new();
    let mut discovered: Vec<DiscoveredMcpServer> = Vec::new();
    let mut candidates: Vec<(PathBuf, RuleScope)> = Vec::new();
    for rel_file in WORKSPACE_MCP_CONFIG_FILES.iter() {
        candidates.push((ws_root.join(rel_file), RuleScope::WorkspaceRoot));
    }
    if let Some(home_dir) = user_home {
        for rel_file in USER_MCP_CONFIG_FILES.iter() {
            candidates.push((home_dir.join(rel_file), RuleScope::GlobalUser));
        }
    }
    for (full, scope) in candidates.into_iter() {
        let is_json: bool = full
            .extension()
            .and_then(|ext: &OsStr| ext.to_str())
            .is_some_and(|ext: &str| ext.eq_ignore_ascii_case(MCP_CFG_EXT_JSON));
        if is_json && full.is_file() && seen_files.insert(canonical_or_lexical_path(&full)) {
            parse_local_mcp_json_file(&full, scope, &mut discovered);
        }
    }
    if !discovered.is_empty() {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = safe_rwlock_write(&engine.inner);
        let prog: &mut ProgressiveContextState = guard.get_mut_progressive();
        for srv in discovered.iter().cloned() {
            prog.register_mcp_server(srv);
        }
    }
    discovered
        .into_iter()
        .find(|srv: &DiscoveredMcpServer| srv.get_name() == server_name)
}

/// Resolves workspace MCP server configuration and dispatches a JSON-RPC `tools/call` or returns a clear diagnostic.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Backing runtime engine providing workspace MCP server discovery.
/// - `&str` - Invoked tool name.
/// - `&DynamicToolTransport` - MCP bridge transport specification.
/// - `&Value` - Validated JSON arguments payload.
///
/// # Returns
///
/// - `Result<PluginToolCallResult, PluginActionError>` - MCP server response or reachability diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_mcp_bridge_tool(
    engine: &AgentRuntimeEngine,
    tool_name: &str,
    transport: &DynamicToolTransport,
    parsed_args: &Value,
) -> Result<PluginToolCallResult, PluginActionError> {
    let DynamicToolTransport::McpBridge {
        server_name,
        mcp_transport,
        command_or_url,
        args,
        env_keys,
    } = transport
    else {
        return Err(PluginActionError::ExecutionFailed {
            detail: format!("expected MCP bridge transport for tool '{tool_name}'"),
        });
    };
    let mut effective_transport: String = mcp_transport.trim().to_ascii_lowercase();
    let mut effective_target: String = command_or_url.trim().to_string();
    let mut effective_args: Vec<String> = args.clone();
    if let Some(configured) = resolve_cached_mcp_server(engine, server_name) {
        if configured.get_disabled() {
            return Err(PluginActionError::ExecutionFailed {
                detail: format!("MCP server '{server_name}' is disabled in workspace config"),
            });
        }
        if effective_target.is_empty() {
            effective_target = configured.get_command_or_url().clone();
        }
        if effective_transport.is_empty() {
            effective_transport = configured.get_transport().to_ascii_lowercase();
        }
        if effective_args.is_empty() {
            effective_args = configured.get_args().clone();
        }
    }
    if effective_target.is_empty() {
        return Err(PluginActionError::ExecutionFailed {
            detail: format!(
                "MCP server '{server_name}' is not configured in workspace MCP settings or plugin manifest"
            ),
        });
    }
    let is_http_endpoint: bool = effective_transport == MCP_TRANSPORT_HTTP
        || effective_transport == MCP_TRANSPORT_SSE_TAG
        || effective_target.starts_with(PLUGIN_HTTP_SCHEME_PREFIX)
        || effective_target.starts_with(PLUGIN_HTTPS_SCHEME_PREFIX);
    if !is_http_endpoint {
        let mut spec: McpServerSpec =
            McpServerSpec::stdio(server_name.clone(), effective_target, effective_args);
        let mut env_map: BTreeMap<String, String> = BTreeMap::new();
        for key in env_keys.iter() {
            if let Ok(val) = env::var(key) {
                let _: Option<String> = env_map.insert(key.clone(), val);
            }
        }
        let _: &mut McpServerSpec = spec.set_env(env_map);
        let output: String = call_mcp_server_tool(&spec, tool_name, parsed_args)
            .map_err(|detail: String| PluginActionError::ExecutionFailed { detail })?;
        let bounded: String = output.chars().take(MAX_HTTP_TOOL_RESPONSE_CHARS).collect();
        return Ok(PluginToolCallResult::new(true, bounded));
    }
    let mut params_map: Map<String, Value> = Map::new();
    let _: Option<Value> =
        params_map.insert(JKEY_NAME.to_string(), Value::String(tool_name.to_string()));
    let _: Option<Value> = params_map.insert(JKEY_ARGUMENTS.to_string(), parsed_args.clone());
    let mut rpc_map: Map<String, Value> = Map::new();
    let _: Option<Value> = rpc_map.insert(
        MCP_KEY_JSONRPC.to_string(),
        Value::String(MCP_JSONRPC_VERSION.to_string()),
    );
    let _: Option<Value> = rpc_map.insert(JKEY_ID.to_string(), Value::from(1_u64));
    let _: Option<Value> = rpc_map.insert(
        MCP_KEY_METHOD.to_string(),
        Value::String(MCP_METHOD_TOOLS_CALL.to_string()),
    );
    let _: Option<Value> = rpc_map.insert(MCP_KEY_PARAMS.to_string(), Value::Object(params_map));
    let payload_bytes: Vec<u8> = to_vec(&Value::Object(rpc_map)).map_err(|err: Error| {
        PluginActionError::ExecutionFailed {
            detail: format!("encode MCP request for '{server_name}' failed: {err}"),
        }
    })?;
    let client: HttpClient = HttpClient::builder()
        .timeout(DEFAULT_MCP_HTTP_TIMEOUT_MS)
        .connect_timeout(DEFAULT_MCP_HTTP_TIMEOUT_MS)
        .build();
    let mut req: RequestBuilder = client.post(&effective_target);
    let _: &mut RequestBuilder = req
        .header(HEADER_CONTENT_TYPE, MIME_JSON)
        .body(payload_bytes);
    let resp: HttpResponse = match req.send() {
        Ok(r) => r,
        Err(err) => {
            return Err(PluginActionError::ExecutionFailed {
                detail: format!(
                    "MCP server '{server_name}' at '{effective_target}' is unreachable: {err}"
                ),
            });
        }
    };
    let status: usize = resp.get_status_code();
    let body_text: String = resp.text();
    let bounded: String = body_text
        .chars()
        .take(MAX_HTTP_TOOL_RESPONSE_CHARS)
        .collect();
    let ok: bool = resp.is_success();
    let output: String = if ok {
        bounded
    } else {
        format!("MCP HTTP {status} from '{server_name}': {bounded}")
    };
    Ok(PluginToolCallResult::new(ok, output))
}

/// WebAssembly stub returning [`PluginActionError::UnsupportedOnWasm`] for MCP bridge tools.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Unused runtime engine on WebAssembly.
/// - `&str` - Unused tool name.
/// - `&DynamicToolTransport` - Unused MCP transport spec.
/// - `&Value` - Unused parsed JSON arguments.
///
/// # Returns
///
/// - `Result<PluginToolCallResult, PluginActionError>` - Always returns `Err(UnsupportedOnWasm)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_mcp_bridge_tool(
    engine: &AgentRuntimeEngine,
    tool_name: &str,
    transport: &DynamicToolTransport,
    parsed_args: &Value,
) -> Result<PluginToolCallResult, PluginActionError> {
    let _: (&AgentRuntimeEngine, &str, &DynamicToolTransport, &Value) =
        (engine, tool_name, transport, parsed_args);
    Err(PluginActionError::UnsupportedOnWasm {
        feature: FEATURE_NAME_RUNTIME_MCP.to_string(),
    })
}
