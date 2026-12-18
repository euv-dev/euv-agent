use super::*;

/// Constructs a JSON object [`Value`] from ordered key-value pairs.
///
/// # Arguments
///
/// - `Vec<(&str, Value)>` - Ordered field entries.
///
/// # Returns
///
/// - `Value` - Constructed JSON object value.
#[must_use]
fn mcp_json_obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::with_capacity(entries.len());
    for (key, val) in entries.into_iter() {
        let _: Option<Value> = map.insert(key.to_string(), val);
    }
    Value::Object(map)
}

/// Parses an HTTP MCP response body supporting both raw `application/json` objects and Server-Sent Events (`data: {...}`) streams.
///
/// # Arguments
///
/// - `&str` - Raw HTTP response body text.
///
/// # Returns
///
/// - `Result<Value, String>` - Parsed JSON-RPC response object or parse error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parse_mcp_sse_or_json_response(body: &str) -> Result<Value, String> {
    let trimmed: &str = body.trim();
    if trimmed.is_empty() {
        return Err(ERR_MCP_INVALID_RESPONSE.to_string());
    }
    if let Ok(direct) = from_str::<Value>(trimmed)
        && direct.is_object()
    {
        return Ok(direct);
    }
    let mut last_json: Option<Value> = None;
    let mut data_buf: String = String::new();
    for line in trimmed.lines() {
        let clean: &str = line.trim();
        if let Some(rest) = clean.strip_prefix(MCP_SSE_DATA_PREFIX) {
            let chunk: &str = rest.trim();
            if !data_buf.is_empty() {
                data_buf.push('\n');
            }
            data_buf.push_str(chunk);
            if let Ok(val) = from_str::<Value>(&data_buf)
                && val.is_object()
            {
                last_json = Some(val);
                data_buf.clear();
            }
        } else if clean.is_empty() && !data_buf.is_empty() {
            if let Ok(val) = from_str::<Value>(&data_buf)
                && val.is_object()
            {
                last_json = Some(val);
            }
            data_buf.clear();
        }
    }
    if !data_buf.is_empty()
        && let Ok(val) = from_str::<Value>(&data_buf)
        && val.is_object()
    {
        last_json = Some(val);
    }
    last_json.ok_or_else(|| ERR_MCP_INVALID_RESPONSE.to_string())
}

/// Converts a discovered [`McpDiscoveredTool`] into an OpenAI-format function tool schema [`Value`].
///
/// # Arguments
///
/// - `&McpDiscoveredTool` - Discovered MCP tool descriptor.
///
/// # Returns
///
/// - `Value` - OpenAI-compatible function tool schema JSON object.
#[must_use]
pub(crate) fn mcp_discovered_tool_to_openai_schema(tool: &McpDiscoveredTool) -> Value {
    let params_val: Value = from_str::<Value>(tool.get_input_schema_json())
        .ok()
        .filter(|v: &Value| v.is_object())
        .unwrap_or_else(|| {
            mcp_json_obj(vec![
                (
                    MCP_SCHEMA_KEY_TYPE,
                    Value::String(MCP_SCHEMA_VAL_OBJECT.to_string()),
                ),
                (MCP_SCHEMA_KEY_PROPERTIES, mcp_json_obj(Vec::new())),
            ])
        });
    mcp_json_obj(vec![
        (
            MCP_SCHEMA_KEY_TYPE,
            Value::String(MCP_SCHEMA_VAL_FUNCTION.to_string()),
        ),
        (
            MCP_SCHEMA_KEY_FUNCTION,
            mcp_json_obj(vec![
                (MCP_CLI_KEY_NAME, Value::String(tool.get_name().clone())),
                (
                    MCP_CLI_KEY_DESCRIPTION,
                    Value::String(tool.get_description().clone()),
                ),
                (MCP_SCHEMA_KEY_PARAMETERS, params_val),
            ]),
        ),
    ])
}

/// Builds a JSON-RPC 2.0 request envelope with `id`, `method`, and `params`.
///
/// # Arguments
///
/// - `u64` - JSON-RPC request identifier.
/// - `&str` - Method name.
/// - `Value` - Parameters JSON object.
///
/// # Returns
///
/// - `Value` - Complete JSON-RPC 2.0 request object.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_mcp_jsonrpc_request(id: u64, method: &str, params: Value) -> Value {
    mcp_json_obj(vec![
        (
            MCP_CLI_KEY_JSONRPC,
            Value::String(MCP_CLIENT_JSONRPC_VERSION.to_string()),
        ),
        (MCP_CLI_KEY_ID, Value::from(id)),
        (MCP_CLI_KEY_METHOD, Value::String(method.to_string())),
        (MCP_CLI_KEY_PARAMS, params),
    ])
}

/// Builds the JSON-RPC 2.0 `initialize` request parameters per MCP specification.
///
/// # Returns
///
/// - `Value` - MCP `initialize` params JSON object.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_mcp_initialize_params() -> Value {
    mcp_json_obj(vec![
        (
            MCP_CLI_KEY_PROTOCOL_VERSION,
            Value::String(MCP_PROTOCOL_VERSION.to_string()),
        ),
        (MCP_CLI_KEY_CAPABILITIES, mcp_json_obj(Vec::new())),
        (
            MCP_CLI_KEY_CLIENT_INFO,
            mcp_json_obj(vec![
                (MCP_CLI_KEY_NAME, Value::String(MCP_CLIENT_NAME.to_string())),
                (
                    MCP_CLI_KEY_VERSION,
                    Value::String(MCP_CLIENT_VERSION.to_string()),
                ),
            ]),
        ),
    ])
}

/// Builds the JSON-RPC 2.0 `notifications/initialized` notification payload.
///
/// # Returns
///
/// - `Value` - JSON-RPC 2.0 notification object.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_mcp_initialized_notification() -> Value {
    mcp_json_obj(vec![
        (
            MCP_CLI_KEY_JSONRPC,
            Value::String(MCP_CLIENT_JSONRPC_VERSION.to_string()),
        ),
        (
            MCP_CLI_KEY_METHOD,
            Value::String(MCP_CLIENT_METHOD_INITIALIZED.to_string()),
        ),
    ])
}

/// Extracts the `"result"` payload from a JSON-RPC 2.0 response, converting `"error"` fields into readable `Err(String)`.
///
/// # Arguments
///
/// - `&Value` - Parsed JSON-RPC 2.0 response object.
/// - `&str` - Context label (server name and method).
///
/// # Returns
///
/// - `Result<Value, String>` - Unwrapped `result` value or formatted JSON-RPC error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn unwrap_mcp_jsonrpc_result(resp: &Value, context: &str) -> Result<Value, String> {
    if let Some(err_obj) = resp.get(MCP_CLI_KEY_ERROR)
        && !err_obj.is_null()
    {
        let msg: String = err_obj
            .get(MCP_CLI_KEY_MESSAGE)
            .and_then(|v: &Value| v.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| err_obj.to_string());
        return Err(format!("MCP {context} returned JSON-RPC error: {msg}"));
    }
    resp.get(MCP_CLI_KEY_RESULT)
        .cloned()
        .ok_or_else(|| format!("MCP {context} response missing result field"))
}

/// Parses `tools/list` result JSON into structured [`McpDiscoveredTool`] descriptors.
///
/// # Arguments
///
/// - `&str` - Logical MCP server name.
/// - `&Value` - Unwrapped JSON-RPC `result` object from `tools/list`.
///
/// # Returns
///
/// - `Vec<McpDiscoveredTool>` - Discovered tool definitions.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn parse_mcp_tools_list_result(server_name: &str, result_val: &Value) -> Vec<McpDiscoveredTool> {
    let Some(tools_arr) = result_val
        .get(MCP_CLI_KEY_TOOLS)
        .and_then(|v: &Value| v.as_array())
    else {
        return Vec::new();
    };
    let mut out: Vec<McpDiscoveredTool> = Vec::with_capacity(tools_arr.len());
    for item in tools_arr.iter() {
        let name: String = item
            .get(MCP_CLI_KEY_NAME)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty() {
            continue;
        }
        let description: String = item
            .get(MCP_CLI_KEY_DESCRIPTION)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let schema_json: String = item
            .get(MCP_CLI_KEY_INPUT_SCHEMA)
            .and_then(|v: &Value| to_string(v).ok())
            .unwrap_or_else(|| MCP_DEFAULT_INPUT_SCHEMA_JSON.to_string());
        out.push(McpDiscoveredTool::new(
            server_name.to_string(),
            name,
            description,
            schema_json,
        ));
    }
    out
}

/// Formats a `tools/call` JSON-RPC `result` object into a clean text or JSON string, propagating `isError: true` as `Err`.
///
/// # Arguments
///
/// - `&str` - Server and tool context label.
/// - `&Value` - Unwrapped JSON-RPC `result` object from `tools/call`.
///
/// # Returns
///
/// - `Result<String, String>` - Concatenated text blocks or serialized JSON result.
#[cfg(not(target_arch = "wasm32"))]
fn format_mcp_tool_call_result(context: &str, result_val: &Value) -> Result<String, String> {
    let is_err: bool = result_val
        .get(MCP_CLI_KEY_IS_ERROR)
        .and_then(|v: &Value| v.as_bool())
        .unwrap_or(false);
    let rendered: String = if let Some(content_arr) = result_val
        .get(MCP_CLI_KEY_CONTENT)
        .and_then(|v: &Value| v.as_array())
    {
        let mut texts: Vec<String> = Vec::new();
        for item in content_arr.iter() {
            if let Some(txt) = item.get(MCP_CLI_KEY_TEXT).and_then(|v: &Value| v.as_str()) {
                texts.push(txt.to_string());
            } else if let Ok(raw_item) = to_string(item) {
                texts.push(raw_item);
            }
        }
        if texts.is_empty() {
            to_string(result_val).unwrap_or_default()
        } else {
            texts.join("\n")
        }
    } else {
        to_string(result_val).unwrap_or_default()
    };
    if is_err {
        Err(format!("MCP tool {context} reported error: {rendered}"))
    } else {
        Ok(rendered)
    }
}

/// Writes one newline-framed JSON-RPC 2.0 message to a stdio child process's `stdin`.
///
/// # Arguments
///
/// - `&mut ChildStdin` - Writable stdin pipe of the spawned MCP server.
/// - `&Value` - JSON-RPC request or notification object.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` after flushing or write error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_stdio_jsonrpc_line(
    stdin: &mut ChildStdin,
    payload: &Value,
) -> Result<(), String> {
    let encoded: String = to_string(payload)
        .map_err(|err: Error| format!("encode MCP stdio JSON-RPC failed: {err}"))?;
    stdin
        .write_all(encoded.as_bytes())
        .map_err(|err: io::Error| format!("write MCP stdio stdin failed: {err}"))?;
    stdin
        .write_all(b"\n")
        .map_err(|err: io::Error| format!("write MCP stdio newline failed: {err}"))?;
    stdin
        .flush()
        .map_err(|err: io::Error| format!("flush MCP stdio stdin failed: {err}"))
}

/// Reads newline-framed JSON-RPC lines from a stdio MCP child process until a response matching `expected_id` arrives.
///
/// # Arguments
///
/// - `&mut BufReader<ChildStdout>` - Buffered stdout reader of the spawned MCP server.
/// - `u64` - Expected JSON-RPC response `id`.
///
/// # Returns
///
/// - `Result<Value, String>` - Matching JSON-RPC response object or EOF/parse error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_stdio_jsonrpc_response(
    reader: &mut BufReader<ChildStdout>,
    expected_id: u64,
) -> Result<Value, String> {
    let mut line: String = String::new();
    for _ in 0..MCP_STDIO_MAX_LINES_PER_RPC {
        line.clear();
        let read_bytes: usize = reader
            .read_line(&mut line)
            .map_err(|err: io::Error| format!("read MCP stdio stdout failed: {err}"))?;
        if read_bytes == 0 {
            return Err(ERR_MCP_STDIO_EOF.to_string());
        }
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(parsed) = from_str::<Value>(trimmed) else {
            continue;
        };
        let matches_id: bool = parsed
            .get(MCP_CLI_KEY_ID)
            .and_then(|v: &Value| v.as_u64())
            .is_some_and(|got: u64| got == expected_id);
        if matches_id {
            return Ok(parsed);
        }
    }
    Err(ERR_MCP_INVALID_RESPONSE.to_string())
}

/// Returns the process-wide lazily initialized persistent `stdio` MCP connection pool.
///
/// # Returns
///
/// - `&'static McpStdioPool` - Shared persistent `stdio` MCP connection pool.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn shared_mcp_stdio_pool() -> &'static McpStdioPool {
    SHARED_MCP_STDIO_POOL.get_or_init(McpStdioPool::default)
}

/// Mixes `bytes` followed by [`MCP_HASH_SEP_BYTE`] into a running FNV-1a 64-bit hash.
///
/// # Arguments
///
/// - `&mut u64` - Running FNV-1a 64-bit digest.
/// - `&[u8]` - Input byte slice to absorb.
#[cfg(not(target_arch = "wasm32"))]
fn fnv1a_update_field(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes.iter() {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(MCP_HASH_FNV_PRIME);
    }
    *hash ^= u64::from(MCP_HASH_SEP_BYTE);
    *hash = hash.wrapping_mul(MCP_HASH_FNV_PRIME);
}

/// Computes a deterministic FNV-1a 64-bit fingerprint over `spec`'s name, command, arguments, and environment.
///
/// # Arguments
///
/// - `&McpServerSpec` - Stdio MCP server specification to hash.
///
/// # Returns
///
/// - `u64` - Deterministic configuration hash used to invalidate stale pooled sessions on spec change.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn compute_mcp_spec_hash(spec: &McpServerSpec) -> u64 {
    let mut hash: u64 = MCP_HASH_FNV_OFFSET;
    fnv1a_update_field(&mut hash, spec.get_name().trim().as_bytes());
    fnv1a_update_field(&mut hash, spec.get_command_or_url().trim().as_bytes());
    fnv1a_update_field(&mut hash, &(spec.get_args().len() as u64).to_le_bytes());
    for arg in spec.get_args().iter() {
        fnv1a_update_field(&mut hash, arg.as_bytes());
    }
    fnv1a_update_field(&mut hash, &(spec.get_env().len() as u64).to_le_bytes());
    for (env_key, env_val) in spec.get_env().iter() {
        fnv1a_update_field(&mut hash, env_key.as_bytes());
        fnv1a_update_field(&mut hash, env_val.as_bytes());
    }
    hash
}

/// Spawns a local `stdio` MCP server child process and completes the `initialize` -> `notifications/initialized` handshake.
///
/// # Arguments
///
/// - `&McpServerSpec` - Stdio MCP server command, args, and environment specification.
///
/// # Returns
///
/// - `Result<PooledStdioSession, String>` - Ready initialized session (whose `Drop` kills and reaps the child) or spawn/handshake error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_and_init_stdio_session(
    spec: &McpServerSpec,
) -> Result<PooledStdioSession, String> {
    let command: &str = spec.get_command_or_url().trim();
    if command.is_empty() {
        return Err(ERR_MCP_EMPTY_TARGET.to_string());
    }
    let mut cmd: Command = Command::new(command);
    let _: &mut Command = cmd
        .args(spec.get_args())
        .envs(spec.get_env())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child: Child = cmd.spawn().map_err(|err: io::Error| {
        format!(
            "spawn MCP stdio server `{}` (`{command}`) failed: {err}",
            spec.get_name()
        )
    })?;
    let pid: u32 = child.id();
    let Some(stdin) = child.stdin.take() else {
        let _: Result<(), io::Error> = child.kill();
        let _: Result<ExitStatus, io::Error> = child.wait();
        return Err(format!(
            "MCP stdio server `{}` missing stdin pipe",
            spec.get_name()
        ));
    };
    let Some(stdout) = child.stdout.take() else {
        let _: Result<(), io::Error> = child.kill();
        let _: Result<ExitStatus, io::Error> = child.wait();
        return Err(format!(
            "MCP stdio server `{}` missing stdout pipe",
            spec.get_name()
        ));
    };
    let mut session: PooledStdioSession = PooledStdioSession {
        child,
        stdin,
        reader: BufReader::new(stdout),
        next_req_id: MCP_REQ_ID_OPERATION,
        pid,
    };
    session.handshake(spec.get_name())?;
    Ok(session)
}

/// Sends a single HTTP JSON-RPC 2.0 POST request to an MCP HTTP endpoint, returning `(parsed_response_opt, optional_session_id)`.
///
/// # Arguments
///
/// - `&HttpClient` - Configured `http-request` client.
/// - `&McpServerSpec` - Target HTTP MCP server specification.
/// - `&Value` - JSON-RPC request or notification payload.
/// - `Option<&str>` - Optional `Mcp-Session-Id` header carried from `initialize`.
/// - `bool` - When `true`, expects a JSON or SSE response body; when `false` (notification), accepts empty 2xx bodies.
///
/// # Returns
///
/// - `Result<(Option<Value>, Option<String>), String>` - Parsed JSON-RPC response (when expected) and any returned `Mcp-Session-Id`.
#[cfg(not(target_arch = "wasm32"))]
fn send_http_mcp_post(
    client: &HttpClient,
    spec: &McpServerSpec,
    payload: &Value,
    session_id: Option<&str>,
    expect_body: bool,
) -> Result<(Option<Value>, Option<String>), String> {
    let endpoint: String = validate_http_url(spec.get_command_or_url())?;
    let body_bytes: Vec<u8> =
        to_vec(payload).map_err(|err: Error| format!("encode MCP HTTP JSON-RPC failed: {err}"))?;
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &endpoint, || {
        let mut req: RequestBuilder = client.post(&endpoint);
        let _: &mut RequestBuilder = req
            .header(MCP_HTTP_HEADER_CONTENT_TYPE, MCP_HTTP_MIME_JSON)
            .header(MCP_HTTP_HEADER_ACCEPT, MCP_HTTP_ACCEPT_BOTH);
        if let Some(sid) = session_id {
            let _: &mut RequestBuilder = req.header(MCP_HTTP_HEADER_SESSION_ID, sid);
        }
        for (k, v) in spec.get_headers().iter() {
            let _: &mut RequestBuilder = req.header(k, v);
        }
        let _: &mut RequestBuilder = req.body(body_bytes.clone());
        req.send()
    })
    .map_err(|err: String| format!("MCP HTTP request to `{}` failed: {err}", spec.get_name()))?;
    let returned_sid: Option<String> = resp
        .get_header(MCP_HTTP_HEADER_SESSION_ID)
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string);
    let text: String = resp.text();
    if !expect_body && text.trim().is_empty() {
        return Ok((None, returned_sid));
    }
    let parsed: Value = parse_mcp_sse_or_json_response(&text)?;
    Ok((Some(parsed), returned_sid))
}

/// Executes a full `initialize` -> `notifications/initialized` -> `<method>` JSON-RPC 2.0 session against an HTTP/SSE MCP server.
///
/// # Arguments
///
/// - `&McpServerSpec` - HTTP MCP server endpoint, headers, and timeout specification.
/// - `&str` - Post-handshake MCP method (`tools/list` or `tools/call`).
/// - `Value` - Method parameters JSON object.
///
/// # Returns
///
/// - `Result<Value, String>` - Unwrapped JSON-RPC `result` object from `<method>` or transport/protocol error.
#[cfg(not(target_arch = "wasm32"))]
fn run_http_mcp_session(
    spec: &McpServerSpec,
    method: &str,
    params: Value,
) -> Result<Value, String> {
    let timeout_ms: u64 = spec.effective_timeout_ms();
    let client: HttpClient = HttpClient::builder()
        .timeout(timeout_ms)
        .connect_timeout(timeout_ms)
        .decode(true)
        .build();
    let init_req: Value = build_mcp_jsonrpc_request(
        MCP_REQ_ID_INITIALIZE,
        MCP_CLIENT_METHOD_INITIALIZE,
        build_mcp_initialize_params(),
    );
    let (init_resp_opt, session_id): (Option<Value>, Option<String>) =
        send_http_mcp_post(&client, spec, &init_req, None, true)?;
    let init_resp: Value = init_resp_opt.ok_or_else(|| ERR_MCP_INVALID_RESPONSE.to_string())?;
    let _: Value =
        unwrap_mcp_jsonrpc_result(&init_resp, &format!("{} initialize", spec.get_name()))?;
    let notif: Value = build_mcp_initialized_notification();
    let _: Result<(Option<Value>, Option<String>), String> =
        send_http_mcp_post(&client, spec, &notif, session_id.as_deref(), false);
    let op_req: Value = build_mcp_jsonrpc_request(MCP_REQ_ID_OPERATION, method, params);
    let (op_resp_opt, _): (Option<Value>, Option<String>) =
        send_http_mcp_post(&client, spec, &op_req, session_id.as_deref(), true)?;
    let op_resp: Value = op_resp_opt.ok_or_else(|| ERR_MCP_INVALID_RESPONSE.to_string())?;
    unwrap_mcp_jsonrpc_result(&op_resp, &format!("{} {method}", spec.get_name()))
}

/// Discovers tools exposed by an MCP server (`stdio` via `pool` or `http`) using JSON-RPC 2.0 `tools/list`.
///
/// # Arguments
///
/// - `&McpServerSpec` - Target MCP server transport and connection specification.
/// - `&McpStdioPool` - Persistent `stdio` connection pool reused across calls on native targets.
///
/// # Returns
///
/// - `Result<Vec<McpDiscoveredTool>, String>` - List of discovered tools or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn discover_mcp_server_tools_with_pool(
    spec: &McpServerSpec,
    pool: &McpStdioPool,
) -> Result<Vec<McpDiscoveredTool>, String> {
    let result_val: Value = match spec.get_transport() {
        McpTransportKind::Stdio => {
            pool.call(spec, MCP_CLIENT_METHOD_TOOLS_LIST, mcp_json_obj(Vec::new()))?
        }
        McpTransportKind::Http => {
            run_http_mcp_session(spec, MCP_CLIENT_METHOD_TOOLS_LIST, mcp_json_obj(Vec::new()))?
        }
    };
    Ok(parse_mcp_tools_list_result(spec.get_name(), &result_val))
}

/// WebAssembly stub rejecting pooled MCP tool discovery cleanly.
///
/// # Arguments
///
/// - `&McpServerSpec` - Ignored MCP server specification on WebAssembly.
/// - `&McpStdioPool` - Ignored connection pool handle on WebAssembly.
///
/// # Returns
///
/// - `Result<Vec<McpDiscoveredTool>, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn discover_mcp_server_tools_with_pool(
    spec: &McpServerSpec,
    pool: &McpStdioPool,
) -> Result<Vec<McpDiscoveredTool>, String> {
    let _: (&McpServerSpec, &McpStdioPool) = (spec, pool);
    Err(ERR_MCP_WASM_UNSUPPORTED.to_string())
}

/// Invokes a named tool on an MCP server (`stdio` via `pool` or `http`) using JSON-RPC 2.0 `tools/call`.
///
/// # Arguments
///
/// - `&McpServerSpec` - Target MCP server transport and connection specification.
/// - `&str` - Tool function name exposed by the MCP server.
/// - `&Value` - JSON arguments object forwarded under `params.arguments`.
/// - `&McpStdioPool` - Persistent `stdio` connection pool reused across calls on native targets.
///
/// # Returns
///
/// - `Result<String, String>` - Rendered tool result text/JSON or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn call_mcp_server_tool_with_pool(
    spec: &McpServerSpec,
    tool_name: &str,
    args: &Value,
    pool: &McpStdioPool,
) -> Result<String, String> {
    let trimmed_tool: &str = tool_name.trim();
    if trimmed_tool.is_empty() {
        return Err(ERR_MCP_EMPTY_TOOL_NAME.to_string());
    }
    let normalized_args: Value = if args.is_object() {
        args.clone()
    } else {
        mcp_json_obj(Vec::new())
    };
    let params: Value = mcp_json_obj(vec![
        (MCP_CLI_KEY_NAME, Value::String(trimmed_tool.to_string())),
        (MCP_CLI_KEY_ARGUMENTS, normalized_args),
    ]);
    let result_val: Value = match spec.get_transport() {
        McpTransportKind::Stdio => pool.call(spec, MCP_CLIENT_METHOD_TOOLS_CALL, params)?,
        McpTransportKind::Http => run_http_mcp_session(spec, MCP_CLIENT_METHOD_TOOLS_CALL, params)?,
    };
    format_mcp_tool_call_result(&format!("{}:{trimmed_tool}", spec.get_name()), &result_val)
}

/// Invokes a named tool on an MCP server (`stdio` via the shared pool or `http`) using JSON-RPC 2.0 `tools/call`.
///
/// # Arguments
///
/// - `&McpServerSpec` - Target MCP server transport and connection specification.
/// - `&str` - Tool function name exposed by the MCP server.
/// - `&Value` - JSON arguments object forwarded under `params.arguments`.
///
/// # Returns
///
/// - `Result<String, String>` - Rendered tool result text/JSON or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn call_mcp_server_tool(
    spec: &McpServerSpec,
    tool_name: &str,
    args: &Value,
) -> Result<String, String> {
    call_mcp_server_tool_with_pool(spec, tool_name, args, shared_mcp_stdio_pool())
}

/// WebAssembly stub rejecting pooled MCP tool invocation cleanly.
///
/// # Arguments
///
/// - `&McpServerSpec` - Ignored MCP server specification on WebAssembly.
/// - `&str` - Ignored tool name on WebAssembly.
/// - `&Value` - Ignored arguments on WebAssembly.
/// - `&McpStdioPool` - Ignored connection pool handle on WebAssembly.
///
/// # Returns
///
/// - `Result<String, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn call_mcp_server_tool_with_pool(
    spec: &McpServerSpec,
    tool_name: &str,
    args: &Value,
    pool: &McpStdioPool,
) -> Result<String, String> {
    let _: (&McpServerSpec, &str, &Value, &McpStdioPool) = (spec, tool_name, args, pool);
    Err(ERR_MCP_WASM_UNSUPPORTED.to_string())
}
