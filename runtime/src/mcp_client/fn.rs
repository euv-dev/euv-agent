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
/// # Arguments
///
/// - `&str` - Advertised MCP protocol revision string.
///
/// # Returns
///
/// - `Value` - MCP `initialize` params JSON object.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_mcp_initialize_params(protocol_version: &str) -> Value {
    mcp_json_obj(vec![
        (
            MCP_CLI_KEY_PROTOCOL_VERSION,
            Value::String(protocol_version.to_string()),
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

/// Returns the platform `PATH` list separator character (`';'` on Windows, `':'` elsewhere).
///
/// # Returns
///
/// - `char` - Platform `PATH` separator.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn mcp_path_separator() -> char {
    #[cfg(windows)]
    {
        ';'
    }
    #[cfg(not(windows))]
    {
        ':'
    }
}

/// Builds a deduplicated `PATH` string starting with `base_paths` and appending standard system, user, and Node version-manager directories so GUI-launched apps locate `node`, `npx`, `uvx`, `docker`, `bun`, and `deno`.
///
/// # Arguments
///
/// - `&[&str]` - Higher-priority `PATH` strings (server-specific first, then inherited `PATH`).
/// - `Option<&Path>` - Optional user home directory for `~/.local/bin`, `~/.cargo/bin`, `~/.nvm`, and `~/.fnm`.
///
/// # Returns
///
/// - `String` - Deduplicated platform-separated `PATH` string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_augmented_mcp_path(base_paths: &[&str], home_dir: Option<&Path>) -> String {
    let sep: char = mcp_path_separator();
    let mut seen: HashSet<String> = HashSet::new();
    let mut ordered: Vec<String> = Vec::new();
    for base in base_paths.iter() {
        for raw_dir in base.split(sep) {
            let trimmed: &str = raw_dir.trim();
            if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
                ordered.push(trimmed.to_string());
            }
        }
    }
    #[cfg(unix)]
    for sys_dir in MCP_EXTRA_SYS_BIN_DIRS.iter() {
        if seen.insert((*sys_dir).to_string()) {
            ordered.push((*sys_dir).to_string());
        }
    }
    if let Some(home) = home_dir {
        for rel in MCP_EXTRA_HOME_BIN_DIRS.iter() {
            let joined: String = home.join(rel).to_string_lossy().into_owned();
            if seen.insert(joined.clone()) {
                ordered.push(joined);
            }
        }
        for (root_rel, suffix) in MCP_VERSIONED_BIN_ROOTS.iter() {
            let root_path: PathBuf = home.join(root_rel);
            let Ok(read_dir) = fs::read_dir(&root_path) else {
                continue;
            };
            let mut versions: Vec<String> = Vec::new();
            for entry_res in read_dir {
                if let Ok(entry) = entry_res
                    && entry.path().is_dir()
                    && let Some(name) = entry.file_name().to_str()
                {
                    versions.push(name.to_string());
                }
            }
            versions.sort_by(|lhs: &String, rhs: &String| rhs.cmp(lhs));
            for ver in versions.into_iter() {
                let bin_dir: PathBuf = root_path.join(ver).join(suffix);
                if bin_dir.is_dir() {
                    let rendered: String = bin_dir.to_string_lossy().into_owned();
                    if seen.insert(rendered.clone()) {
                        ordered.push(rendered);
                    }
                }
            }
        }
    }
    let sep_str: String = sep.to_string();
    ordered.join(&sep_str)
}

/// Resolves a bare executable name against `path_value`, preserving explicit or absolute paths unchanged.
///
/// # Arguments
///
/// - `&str` - Command name or explicit path.
/// - `&str` - Platform-separated search `PATH`.
///
/// # Returns
///
/// - `PathBuf` - Resolved executable path if found on disk, otherwise `PathBuf::from(command)`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_command_in_path(command: &str, path_value: &str) -> PathBuf {
    if command.contains('/') || command.contains('\\') || Path::new(command).is_absolute() {
        return PathBuf::from(command);
    }
    let sep: char = mcp_path_separator();
    for dir in path_value.split(sep) {
        if dir.is_empty() {
            continue;
        }
        let candidate: PathBuf = Path::new(dir).join(command);
        if candidate.is_file() {
            return candidate;
        }
        #[cfg(windows)]
        for ext in MCP_WIN_CMD_EXTS.iter() {
            let win_candidate: PathBuf = Path::new(dir).join(format!("{command}{ext}"));
            if win_candidate.is_file() {
                return win_candidate;
            }
        }
    }
    PathBuf::from(command)
}

/// Checks whether a parsed JSON-RPC response carries an `id` matching `expected_id` (integer or numeric string).
///
/// # Arguments
///
/// - `&Value` - Parsed JSON-RPC payload.
/// - `u64` - Expected request identifier.
///
/// # Returns
///
/// - `bool` - `true` when `id` matches `expected_id`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn jsonrpc_id_matches(parsed: &Value, expected_id: u64) -> bool {
    match parsed.get(MCP_CLI_KEY_ID) {
        Some(Value::Number(num)) => num.as_u64() == Some(expected_id),
        Some(Value::String(text)) => text.trim().parse::<u64>().ok() == Some(expected_id),
        _ => false,
    }
}

/// Reads the next JSON-RPC message from a stdio stream supporting both `Content-Length` framing and NDJSON while skipping non-JSON stdout banner lines.
///
/// # Arguments
///
/// - `&mut R` - Buffered stdout reader.
///
/// # Returns
///
/// - `Option<Result<Value, String>>` - `None` on clean EOF, `Some(Ok(val))` on valid JSON object/value, or `Some(Err(msg))` on read/framing error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_next_stdio_jsonrpc_message<R>(reader: &mut R) -> Option<Result<Value, String>>
where
    R: BufRead,
{
    let mut line: String = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => return None,
            Ok(_) => {}
            Err(err) => return Some(Err(format!("read MCP stdio stdout failed: {err}"))),
        }
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((hdr_k, hdr_v)) = trimmed.split_once(':')
            && hdr_k.trim().eq_ignore_ascii_case(MCP_HEADER_CONTENT_LENGTH)
            && let Ok(content_len) = hdr_v.trim().parse::<usize>()
        {
            if content_len > MCP_STDIO_MAX_CONTENT_LENGTH {
                return Some(Err(ERR_MCP_STDIO_FRAME_TOO_LARGE.to_string()));
            }
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) => return None,
                    Ok(_) => {
                        if line.trim().is_empty() {
                            break;
                        }
                    }
                    Err(err) => return Some(Err(format!("read MCP stdio header failed: {err}"))),
                }
            }
            let mut body: Vec<u8> = vec![0_u8; content_len];
            if let Err(err) = reader.read_exact(&mut body) {
                return Some(Err(format!("read MCP stdio frame body failed: {err}")));
            }
            if let Ok(parsed) = from_slice::<Value>(&body) {
                return Some(Ok(parsed));
            }
            continue;
        }
        if let Ok(parsed) = from_str::<Value>(trimmed) {
            return Some(Ok(parsed));
        }
    }
}

/// Waits up to `rpc_timeout` for a JSON-RPC response matching `expected_id` from the stdio reader channel.
///
/// # Arguments
///
/// - `&mut UnboundedReceiver<Result<Value, String>>` - Channel fed by the child process stdout reader thread.
/// - `u64` - Expected JSON-RPC response `id`.
/// - `Duration` - Maximum cumulative wait duration.
///
/// # Returns
///
/// - `Result<Value, String>` - Matching JSON-RPC response object or timeout/EOF/framing error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn recv_stdio_jsonrpc_response(
    responses: &mut UnboundedReceiver<Result<Value, String>>,
    expected_id: u64,
    rpc_timeout: Duration,
) -> Result<Value, String> {
    let deadline: Instant = Instant::now() + rpc_timeout;
    let mut received: usize = 0;
    let mut poll_ms: u64 = 1;
    while received < MCP_STDIO_MAX_LINES_PER_RPC {
        match responses.try_recv() {
            Ok(Ok(parsed)) => {
                received += 1;
                poll_ms = 1;
                if jsonrpc_id_matches(&parsed, expected_id) {
                    return Ok(parsed);
                }
            }
            Ok(Err(err)) => return Err(err),
            Err(TryRecvError::Disconnected) => {
                return Err(ERR_MCP_STDIO_EOF.to_string());
            }
            Err(TryRecvError::Empty) => {
                let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                    return Err(ERR_MCP_STDIO_TIMEOUT.to_string());
                };
                sleep(remaining.min(Duration::from_millis(poll_ms)));
                if poll_ms < 5 {
                    poll_ms += 1;
                }
            }
        }
    }
    Err(ERR_MCP_INVALID_RESPONSE.to_string())
}

/// Appends the captured trailing stderr snippet (if non-empty) to a stdio MCP diagnostic error.
///
/// # Arguments
///
/// - `String` - Base error message.
/// - `&Arc<RwLock<Vec<u8>>>` - Shared bounded stderr tail buffer.
///
/// # Returns
///
/// - `String` - Error message enriched with trailing stderr when available.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn format_mcp_err_with_stderr(
    base: String,
    stderr_tail: &Arc<RwLock<Vec<u8>>>,
) -> String {
    let snippet: String = {
        let Some(guard) = try_safe_rwlock_read(stderr_tail) else {
            return base;
        };
        String::from_utf8_lossy(&guard).trim().to_string()
    };
    if snippet.is_empty() {
        base
    } else {
        format!("{base} (stderr: {snippet})")
    }
}

/// Extracts the non-empty `nextCursor` pagination token from a `tools/list` result object.
///
/// # Arguments
///
/// - `&Value` - Unwrapped JSON-RPC `result` object from `tools/list`.
///
/// # Returns
///
/// - `Option<String>` - Trimmed cursor token when another page is advertised.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn extract_mcp_next_cursor(result_val: &Value) -> Option<String> {
    result_val
        .get(MCP_CLI_KEY_NEXT_CURSOR)
        .and_then(|val: &Value| val.as_str())
        .map(str::trim)
        .filter(|text: &&str| !text.is_empty())
        .map(str::to_string)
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

/// Builds the scrubbed environment map for a local `stdio` MCP server (`env_clear()` + safe allowlist + explicit non-loader `spec.env` + augmented `PATH`).
///
/// # Arguments
///
/// - `&BTreeMap<String, String>` - Host environment key/value map.
/// - `&BTreeMap<String, String>` - Explicit per-server environment entries configured on [`McpServerSpec`].
/// - `&str` - Augmented executable `PATH` string.
///
/// # Returns
///
/// - `BTreeMap<String, String>` - Sanitized environment applied after `Command::env_clear()`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_mcp_stdio_env(
    host_env: &BTreeMap<String, String>,
    spec_env: &BTreeMap<String, String>,
    augmented_path: &str,
) -> BTreeMap<String, String> {
    let suffixes: Vec<String> = to_owned_list(&SB_DEFAULT_SECRET_SUFFIXES);
    let mut clean: BTreeMap<String, String> = BTreeMap::new();
    for (key, val) in host_env {
        if key.is_empty()
            || key.contains('=')
            || key.as_bytes().contains(&SB_NUL_BYTE)
            || val.as_bytes().contains(&SB_NUL_BYTE)
            || is_scrubbed_env_key(key, &suffixes)
        {
            continue;
        }
        let allowed: bool = MCP_STDIO_INHERITED_ENV_ALLOWLIST
            .iter()
            .any(|name: &&str| name.eq_ignore_ascii_case(key));
        if allowed {
            let _: Option<String> = clean.insert(key.clone(), val.clone());
        }
    }
    for (key, val) in spec_env {
        if key.is_empty()
            || key.contains('=')
            || key.as_bytes().contains(&SB_NUL_BYTE)
            || val.as_bytes().contains(&SB_NUL_BYTE)
        {
            continue;
        }
        let upper: String = key.trim().to_ascii_uppercase();
        if SB_DANGEROUS_ENV_KEYS.contains(&upper.as_str()) {
            continue;
        }
        let _: Option<String> = clean.insert(key.clone(), val.clone());
    }
    let _: Option<String> = clean.insert(MCP_ENV_PATH.to_string(), augmented_path.to_string());
    clean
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
    if command.is_empty() || command.contains('\0') {
        return Err(ERR_MCP_EMPTY_TARGET.to_string());
    }
    let host_env: BTreeMap<String, String> = env::vars().collect();
    let inherited_path: String = host_env.get(MCP_ENV_PATH).cloned().unwrap_or_default();
    let home_dir: Option<PathBuf> = host_env
        .get(MCP_ENV_HOME)
        .or_else(|| host_env.get(MCP_ENV_USERPROFILE))
        .filter(|val: &&String| !val.trim().is_empty())
        .map(PathBuf::from);
    let mut base_paths: Vec<&str> = Vec::new();
    if let Some(spec_path) = spec.get_env().get(MCP_ENV_PATH) {
        base_paths.push(spec_path.as_str());
    }
    base_paths.push(inherited_path.as_str());
    let augmented_path: String = build_augmented_mcp_path(&base_paths, home_dir.as_deref());
    let resolved_program: PathBuf = resolve_command_in_path(command, &augmented_path);
    let clean_env: BTreeMap<String, String> =
        build_mcp_stdio_env(&host_env, spec.get_env(), &augmented_path);
    let mut cmd: Command = Command::new(&resolved_program);
    let _: &mut Command = cmd
        .args(spec.get_args())
        .env_clear()
        .envs(&clean_env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        let _: &mut Command = CommandExt::process_group(&mut cmd, 0);
    }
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
    let stderr_tail: Arc<RwLock<Vec<u8>>> = Arc::new(RwLock::new(Vec::new()));
    if let Some(mut stderr_pipe) = child.stderr.take() {
        let tail_clone: Arc<RwLock<Vec<u8>>> = Arc::clone(&stderr_tail);
        let _: JoinHandle<()> = spawn(move || {
            let mut chunk: [u8; 512] = [0_u8; 512];
            while let Ok(read_len) = stderr_pipe.read(&mut chunk) {
                if read_len == 0 {
                    break;
                }
                let mut guard: RwLockWriteGuard<'_, Vec<u8>> = safe_rwlock_write(&tail_clone);
                guard.extend_from_slice(&chunk[..read_len]);
                if guard.len() > MCP_STDIO_STDERR_TAIL_BYTES {
                    let excess: usize = guard.len() - MCP_STDIO_STDERR_TAIL_BYTES;
                    let _: Drain<'_, u8> = guard.drain(..excess);
                }
            }
        });
    }
    let (tx, rx): McpStdioResponseChannel = unbounded_channel();
    let _: JoinHandle<()> = spawn(move || {
        let mut reader: BufReader<ChildStdout> = BufReader::new(stdout);
        while let Some(msg) = read_next_stdio_jsonrpc_message(&mut reader) {
            if tx.send(msg).is_err() {
                break;
            }
        }
    });
    let mut session: PooledStdioSession = PooledStdioSession {
        child,
        stdin,
        responses: rx,
        stderr_tail,
        next_req_id: MCP_REQ_ID_OPERATION,
        pid,
    };
    let rpc_timeout: Duration = Duration::from_millis(spec.effective_timeout_ms());
    session.handshake(spec.get_name(), rpc_timeout)?;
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
/// - `Option<&str>` - Optional negotiated `MCP-Protocol-Version` header value.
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
    protocol_version: Option<&str>,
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
        if let Some(proto_ver) = protocol_version {
            let _: &mut RequestBuilder = req.header(MCP_HTTP_HEADER_PROTOCOL_VERSION, proto_ver);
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

/// Runs `initialize` (with protocol-version negotiation) and `notifications/initialized` against an HTTP/SSE MCP server.
///
/// # Arguments
///
/// - `&HttpClient` - Configured `http-request` client.
/// - `&McpServerSpec` - HTTP MCP server specification.
///
/// # Returns
///
/// - `Result<(Option<String>, String), String>` - `(optional_session_id, negotiated_protocol_version)`.
#[cfg(not(target_arch = "wasm32"))]
fn init_http_mcp_session(
    client: &HttpClient,
    spec: &McpServerSpec,
) -> Result<(Option<String>, String), String> {
    let mut last_err: String = ERR_MCP_INVALID_RESPONSE.to_string();
    for (idx, proto) in MCP_PROTO_VERSIONS.iter().enumerate() {
        let req_id: u64 = MCP_REQ_ID_INITIALIZE.wrapping_add(idx as u64);
        let init_req: Value = build_mcp_jsonrpc_request(
            req_id,
            MCP_CLIENT_METHOD_INITIALIZE,
            build_mcp_initialize_params(proto),
        );
        let (init_resp_opt, session_id): (Option<Value>, Option<String>) =
            send_http_mcp_post(client, spec, &init_req, None, None, true)?;
        let init_resp: Value = init_resp_opt.ok_or_else(|| ERR_MCP_INVALID_RESPONSE.to_string())?;
        match unwrap_mcp_jsonrpc_result(&init_resp, &format!("{} initialize", spec.get_name())) {
            Ok(init_result) => {
                let negotiated: String = init_result
                    .get(MCP_CLI_KEY_PROTOCOL_VERSION)
                    .and_then(|val: &Value| val.as_str())
                    .map(str::trim)
                    .filter(|text: &&str| !text.is_empty())
                    .unwrap_or(proto)
                    .to_string();
                let notif: Value = build_mcp_initialized_notification();
                let _: Result<(Option<Value>, Option<String>), String> = send_http_mcp_post(
                    client,
                    spec,
                    &notif,
                    session_id.as_deref(),
                    Some(negotiated.as_str()),
                    false,
                );
                return Ok((session_id, negotiated));
            }
            Err(err) => {
                last_err = err;
            }
        }
    }
    Err(last_err)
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
    let (session_id, negotiated): (Option<String>, String) = init_http_mcp_session(&client, spec)?;
    let op_req: Value = build_mcp_jsonrpc_request(MCP_REQ_ID_OPERATION, method, params);
    let (op_resp_opt, _): (Option<Value>, Option<String>) = send_http_mcp_post(
        &client,
        spec,
        &op_req,
        session_id.as_deref(),
        Some(negotiated.as_str()),
        true,
    )?;
    let op_resp: Value = op_resp_opt.ok_or_else(|| ERR_MCP_INVALID_RESPONSE.to_string())?;
    unwrap_mcp_jsonrpc_result(&op_resp, &format!("{} {method}", spec.get_name()))
}

/// Lists all tools exposed by an HTTP/SSE MCP server, reusing one initialized session across `nextCursor` pages.
///
/// # Arguments
///
/// - `&McpServerSpec` - HTTP MCP server endpoint, headers, and timeout specification.
///
/// # Returns
///
/// - `Result<Vec<McpDiscoveredTool>, String>` - Complete paginated list of discovered tools or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn run_http_mcp_list_tools(spec: &McpServerSpec) -> Result<Vec<McpDiscoveredTool>, String> {
    let timeout_ms: u64 = spec.effective_timeout_ms();
    let client: HttpClient = HttpClient::builder()
        .timeout(timeout_ms)
        .connect_timeout(timeout_ms)
        .decode(true)
        .build();
    let (session_id, negotiated): (Option<String>, String) = init_http_mcp_session(&client, spec)?;
    let mut all_tools: Vec<McpDiscoveredTool> = Vec::new();
    let mut seen_cursors: HashSet<String> = HashSet::new();
    let mut cursor: Option<String> = None;
    for page in 0..MCP_TOOLS_LIST_MAX_PAGES {
        let params: Value = match cursor.take() {
            Some(tok) => mcp_json_obj(vec![(MCP_CLI_KEY_CURSOR, Value::String(tok))]),
            None => mcp_json_obj(Vec::new()),
        };
        let req_id: u64 = MCP_REQ_ID_OPERATION.wrapping_add(page as u64);
        let op_req: Value = build_mcp_jsonrpc_request(req_id, MCP_CLIENT_METHOD_TOOLS_LIST, params);
        let (op_resp_opt, _): (Option<Value>, Option<String>) = send_http_mcp_post(
            &client,
            spec,
            &op_req,
            session_id.as_deref(),
            Some(negotiated.as_str()),
            true,
        )?;
        let op_resp: Value = op_resp_opt.ok_or_else(|| ERR_MCP_INVALID_RESPONSE.to_string())?;
        let result_val: Value = unwrap_mcp_jsonrpc_result(
            &op_resp,
            &format!("{} {MCP_CLIENT_METHOD_TOOLS_LIST}", spec.get_name()),
        )?;
        all_tools.extend(parse_mcp_tools_list_result(spec.get_name(), &result_val));
        let Some(next_cursor) = extract_mcp_next_cursor(&result_val) else {
            break;
        };
        if !seen_cursors.insert(next_cursor.clone()) {
            break;
        }
        cursor = Some(next_cursor);
    }
    Ok(all_tools)
}

/// Discovers tools exposed by an MCP server (`stdio` via `pool` or `http`) using paginated JSON-RPC 2.0 `tools/list`.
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
    match spec.get_transport() {
        McpTransportKind::Stdio => {
            let mut all_tools: Vec<McpDiscoveredTool> = Vec::new();
            let mut seen_cursors: HashSet<String> = HashSet::new();
            let mut cursor: Option<String> = None;
            for _ in 0..MCP_TOOLS_LIST_MAX_PAGES {
                let params: Value = match cursor.take() {
                    Some(tok) => mcp_json_obj(vec![(MCP_CLI_KEY_CURSOR, Value::String(tok))]),
                    None => mcp_json_obj(Vec::new()),
                };
                let result_val: Value = pool.call(spec, MCP_CLIENT_METHOD_TOOLS_LIST, params)?;
                all_tools.extend(parse_mcp_tools_list_result(spec.get_name(), &result_val));
                let Some(next_cursor) = extract_mcp_next_cursor(&result_val) else {
                    break;
                };
                if !seen_cursors.insert(next_cursor.clone()) {
                    break;
                }
                cursor = Some(next_cursor);
            }
            Ok(all_tools)
        }
        McpTransportKind::Http => run_http_mcp_list_tools(spec),
    }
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
