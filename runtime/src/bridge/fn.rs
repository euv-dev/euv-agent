use super::*;

/// Compares two pairing token strings in constant time to avoid timing side-channel leaks.
///
/// # Arguments
///
/// - `&str` - Expected configured secret token.
/// - `&str` - Untrusted token supplied by a remote peer.
///
/// # Returns
///
/// - `bool` - `true` only when lengths and every byte match identically.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn constant_time_token_eq(expected: &str, provided: &str) -> bool {
    let left: &[u8] = expected.as_bytes();
    let right: &[u8] = provided.as_bytes();
    let max_len: usize = left.len().max(right.len());
    let mut diff: u8 = if left.len() == right.len() { 0 } else { 1 };
    for idx in 0..max_len {
        let a: u8 = left.get(idx).copied().unwrap_or(0);
        let b: u8 = right.get(idx).copied().unwrap_or(0);
        diff |= a ^ b;
    }
    diff == 0
}

/// Extracts `host:port` authority from a peer HTTP or HTTPS endpoint URL, applying default ports `80`/`443` when omitted.
///
/// # Arguments
///
/// - `&str` - Peer base URL (for example `"http://192.168.1.5:47890"`, `"https://peer.example.com"`, or `"127.0.0.1:47890"`).
///
/// # Returns
///
/// - `Result<String, String>` - Clean `host:port` socket authority or parse error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parse_peer_authority(endpoint_url: &str) -> Result<String, String> {
    let trimmed: &str = endpoint_url.trim().trim_end_matches('/');
    let lower: String = trimmed.to_ascii_lowercase();
    let (without_scheme, default_port): (&str, u16) = if lower.starts_with(HTTPS_SCHEME_PREFIX) {
        (
            &trimmed[HTTPS_SCHEME_PREFIX.len()..],
            BRIDGE_DEFAULT_HTTPS_PORT,
        )
    } else if lower.starts_with(HTTP_SCHEME_PREFIX) {
        (
            &trimmed[HTTP_SCHEME_PREFIX.len()..],
            BRIDGE_DEFAULT_HTTP_PORT,
        )
    } else {
        (trimmed, BRIDGE_DEFAULT_HTTP_PORT)
    };
    let authority: &str = without_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .trim();
    if authority.is_empty() || authority.chars().any(char::is_whitespace) {
        return Err(ERR_INVALID_PEER_ENDPOINT.to_string());
    }
    if authority.starts_with('[') {
        let Some(close_idx) = authority.find(']') else {
            return Err(ERR_INVALID_PEER_ENDPOINT.to_string());
        };
        let rest: &str = &authority[close_idx + 1..];
        if rest.is_empty() {
            return Ok(format!("{authority}:{default_port}"));
        }
        if let Some(port_str) = rest.strip_prefix(':')
            && !port_str.is_empty()
            && port_str.parse::<u16>().is_ok()
        {
            return Ok(authority.to_string());
        }
        return Err(ERR_INVALID_PEER_ENDPOINT.to_string());
    }
    if let Some((host, port_str)) = authority.rsplit_once(':') {
        if host.is_empty() || port_str.is_empty() || port_str.parse::<u16>().is_err() {
            return Err(ERR_INVALID_PEER_ENDPOINT.to_string());
        }
        return Ok(authority.to_string());
    }
    Ok(format!("{authority}:{default_port}"))
}

/// Resolves `authority` and opens a TCP stream using a bounded per-address connect timeout.
///
/// # Arguments
///
/// - `&str` - Socket `host:port` authority string.
/// - `Duration` - Maximum connect timeout per resolved socket address.
///
/// # Returns
///
/// - `Result<TcpStream, String>` - Connected TCP stream or descriptive connect error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn connect_peer_tcp(authority: &str, timeout: Duration) -> Result<TcpStream, String> {
    let addrs: Vec<SocketAddr> = authority
        .to_socket_addrs()
        .map_err(|err: io::Error| format!("resolve `{authority}` failed: {err}"))?
        .collect();
    let mut last_err: Option<io::Error> = None;
    for addr in addrs.iter() {
        match TcpStream::connect_timeout(addr, timeout) {
            Ok(connected) => return Ok(connected),
            Err(err) => {
                last_err = Some(err);
            }
        }
    }
    let detail: String = last_err
        .map(|err: io::Error| err.to_string())
        .unwrap_or_else(|| "no resolved socket address".to_string());
    Err(format!("connect `{authority}` failed: {detail}"))
}

/// Resolves the appropriate I/O read/write timeout in seconds for a peer [`AgentRpcRequest`].
///
/// # Arguments
///
/// - `&AgentRpcRequest` - Outgoing typed peer RPC request.
///
/// # Returns
///
/// - `u64` - Read/write timeout in seconds matched to the RPC's expected duration.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn rpc_io_timeout_secs(request: &AgentRpcRequest) -> u64 {
    match request {
        AgentRpcRequest::ExecuteCommand { .. } | AgentRpcRequest::GitClone { .. } => {
            BRIDGE_LONG_RPC_TIMEOUT_SECS
        }
        AgentRpcRequest::GetDeviceInfo | AgentRpcRequest::PollEvents { .. } => {
            BRIDGE_IO_TIMEOUT_SECS
        }
        _ => BRIDGE_STANDARD_RPC_TIMEOUT_SECS,
    }
}

/// Parses the three-digit HTTP status code from raw HTTP response header bytes.
///
/// # Arguments
///
/// - `&[u8]` - Raw HTTP response header bytes preceding `\r\n\r\n`.
///
/// # Returns
///
/// - `Option<u16>` - Parsed HTTP status code when the status line is valid.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_http_status_code(head: &[u8]) -> Option<u16> {
    let head_str: Cow<'_, str> = String::from_utf8_lossy(head);
    let first_line: &str = head_str.lines().next()?;
    first_line
        .split_whitespace()
        .nth(1)
        .and_then(|code: &str| code.parse::<u16>().ok())
}

/// Acquires a shared read guard on a `tokio::sync::RwLock` safely from both Tokio and OS threads.
///
/// # Arguments
///
/// - `&RwLock<T>` - Asynchronous read-write lock to read synchronously.
///
/// # Returns
///
/// - `RwLockReadGuard<'_, T>` - Shared read guard.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_bridge_lock<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    safe_rwlock_read(lock)
}

/// Acquires an exclusive write guard on a `tokio::sync::RwLock` safely from both Tokio and OS threads.
///
/// # Arguments
///
/// - `&RwLock<T>` - Asynchronous read-write lock to mutate synchronously.
///
/// # Returns
///
/// - `RwLockWriteGuard<'_, T>` - Exclusive write guard.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_bridge_lock<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    safe_rwlock_write(lock)
}

/// Builds a configured native `http-request` [`HttpClient`] for peer bridge control calls.
///
/// # Arguments
///
/// - `u64` - Overall request timeout in seconds.
///
/// # Returns
///
/// - `HttpClient` - Configured HTTP client instance.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn build_bridge_http_client(timeout_secs: u64) -> HttpClient {
    let timeout_ms: u64 = timeout_secs.saturating_mul(1000);
    let connect_ms: u64 = timeout_ms.min(5000);
    HttpClient::builder()
        .timeout(timeout_ms)
        .connect_timeout(connect_ms)
        .keep_alive(false)
        .decode(true)
        .no_redirect()
        .build()
}

/// Builds the retry policy for bridge control calls whose cancellation flag is private and never signalled.
///
/// # Returns
///
/// - `HttpRetryPolicy` - Default API retries with one sleep slice per bounded backoff.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn bridge_control_retry_policy() -> HttpRetryPolicy {
    let mut policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let _: &mut HttpRetryPolicy = policy.set_cancel_poll_ms(u64::MAX);
    policy
}

/// Extracts the pairing token from either `Authorization: Bearer <token>` or `X-Agent-Token`.
///
/// # Arguments
///
/// - `&BTreeMap<String, String>` - Lowercased HTTP request headers.
///
/// # Returns
///
/// - `&str` - Extracted token slice (empty when absent).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn extract_bridge_request_token(headers: &BTreeMap<String, String>) -> &str {
    if let Some(auth_val) = headers.get(HEADER_AUTHORIZATION_LOWER) {
        let trimmed: &str = auth_val.trim();
        let prefix_len: usize = BRIDGE_BEARER_PREFIX_LOWER.len();
        if trimmed.len() >= prefix_len
            && trimmed
                .get(..prefix_len)
                .is_some_and(|prefix: &str| prefix.eq_ignore_ascii_case(BRIDGE_BEARER_PREFIX_LOWER))
        {
            return trimmed.get(prefix_len..).unwrap_or("").trim();
        }
    }
    let header_key: String = RPC_TOKEN_HEADER.to_ascii_lowercase();
    headers
        .get(&header_key)
        .map(|val: &String| val.trim())
        .unwrap_or("")
}

/// Reads an HTTP/1.1 request head and bounded body from `stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
///
/// # Returns
///
/// - `Result<ParsedHttpRequest, String>` - Decoded `(method, path, lower_headers, body)` tuple.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_http_request(stream: &mut TcpStream) -> Result<ParsedHttpRequest, String> {
    let mut raw: Vec<u8> = Vec::with_capacity(1024);
    let mut chunk: [u8; 2048] = [0_u8; 2048];
    let mut header_end: Option<usize> = None;
    while header_end.is_none() {
        let count: usize = stream
            .read(&mut chunk)
            .map_err(|err: io::Error| format!("socket read error: {err}"))?;
        if count == 0 {
            break;
        }
        raw.extend_from_slice(&chunk[..count]);
        if raw.len() > MAX_BRIDGE_BODY_BYTES {
            return Err(ERR_BODY_TOO_LARGE.to_string());
        }
        header_end = find_header_delimiter(&raw, HTTP_HEADER_SEP.as_bytes());
    }
    let Some(sep_idx) = header_end else {
        return Err(ERR_MALFORMED_HTTP_RESPONSE.to_string());
    };
    let head_str: String = String::from_utf8_lossy(&raw[..sep_idx]).to_string();
    let mut lines: Lines<'_> = head_str.lines();
    let first_line: &str = lines.next().unwrap_or("");
    let mut parts: SplitWhitespace<'_> = first_line.split_whitespace();
    let method: String = parts.next().unwrap_or("").to_string();
    let path: String = parts.next().unwrap_or("").to_string();
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let _: Option<String> =
                headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let content_len: usize = headers
        .get(HEADER_CONTENT_LENGTH)
        .and_then(|val: &String| val.parse::<usize>().ok())
        .unwrap_or(0);
    if content_len > MAX_BRIDGE_BODY_BYTES {
        return Err(ERR_BODY_TOO_LARGE.to_string());
    }
    let body_start: usize = sep_idx + HTTP_HEADER_SEP.len();
    let mut body: Vec<u8> = raw.get(body_start..).unwrap_or(&[]).to_vec();
    while body.len() < content_len {
        let count: usize = stream
            .read(&mut chunk)
            .map_err(|err: io::Error| format!("body read error: {err}"))?;
        if count == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..count]);
    }
    body.truncate(content_len);
    Ok((method, path, headers, body))
}

/// Writes an HTTP/1.1 JSON response with CORS headers onto `stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&str` - HTTP status line suffix (for example `"200 OK"`).
/// - `&[u8]` - UTF-8 JSON body bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_http_response(stream: &mut TcpStream, status: &str, body: &[u8]) {
    write_http_response_with_etag(stream, status, None, body);
}

/// Writes an HTTP/1.1 response with optional `ETag` and CORS headers onto `stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&str` - HTTP status line suffix (for example `"200 OK"` or `"304 Not Modified"`).
/// - `Option<&str>` - Optional formatted `ETag` header value.
/// - `&[u8]` - UTF-8 JSON body bytes (empty for `204` or `304`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_http_response_with_etag(
    stream: &mut TcpStream,
    status: &str,
    etag: Option<&str>,
    body: &[u8],
) {
    let etag_line: String = match etag {
        Some(tag) => format!("{HEADER_BRIDGE_ETAG}: {tag}\r\n"),
        None => String::new(),
    };
    let header: String = format!(
        "HTTP/1.1 {status}\r\n{HEADER_BRIDGE_CONTENT_TYPE}: {BRIDGE_MIME_JSON}\r\nContent-Length: {}\r\n{etag_line}Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: {HEADER_BRIDGE_CONTENT_TYPE}, {HEADER_BRIDGE_AUTHORIZATION}, {RPC_TOKEN_HEADER}, {HEADER_BRIDGE_IF_NONE_MATCH}\r\nAccess-Control-Expose-Headers: {HEADER_BRIDGE_ETAG}\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _: Result<(), io::Error> = stream.write_all(header.as_bytes());
    if !body.is_empty() {
        let _: Result<(), io::Error> = stream.write_all(body);
    }
    let _: Result<(), io::Error> = stream.flush();
}

/// Parses a client-supplied remote model catalog version from `?since_version=<u64>` or `If-None-Match`.
///
/// # Arguments
///
/// - `&str` - Raw URL query string without leading `?`.
/// - `&BTreeMap<String, String>` - Lowercased HTTP request headers.
///
/// # Returns
///
/// - `Option<u64>` - Parsed catalog version if supplied by the client.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn parse_client_catalog_version(query: &str, headers: &BTreeMap<String, String>) -> Option<u64> {
    for pair in query.split('&') {
        if let Some((key, val)) = pair.split_once('=')
            && key.trim() == PAIR_MODELS_SINCE_VERSION_QUERY_KEY
            && let Ok(ver) = val.trim().parse::<u64>()
        {
            return Some(ver);
        }
    }
    if let Some(raw_etag) = headers.get(HEADER_IF_NONE_MATCH_LOWER) {
        let trimmed: &str = raw_etag.trim();
        let without_weak: &str = trimmed
            .strip_prefix(BRIDGE_ETAG_WEAK_PREFIX)
            .unwrap_or(trimmed);
        let unquoted: &str = without_weak.trim().trim_matches('"');
        if let Ok(ver) = unquoted.parse::<u64>() {
            return Some(ver);
        }
    }
    None
}

/// Writes an HTTP/1.1 Server-Sent Events (`text/event-stream`) response header onto `stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
///
/// # Returns
///
/// - `bool` - `true` when headers flushed cleanly to the peer socket.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_sse_response_headers(stream: &mut TcpStream) -> bool {
    let header: String = format!(
        "HTTP/1.1 {HTTP_STATUS_OK}\r\n{HEADER_BRIDGE_CONTENT_TYPE}: {BRIDGE_MIME_EVENT_STREAM}\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: {HEADER_BRIDGE_CONTENT_TYPE}, {HEADER_BRIDGE_AUTHORIZATION}, {RPC_TOKEN_HEADER}\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(header.as_bytes()).is_ok() && stream.flush().is_ok()
}

/// Serializes and flushes a single [`RemoteStreamEvent`] as an SSE `data: <json>\n\n` frame.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&RemoteStreamEvent` - Wire stream event to transmit.
///
/// # Returns
///
/// - `bool` - `true` when the frame was written and flushed without socket failure.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_sse_event_frame(stream: &mut TcpStream, event: &RemoteStreamEvent) -> bool {
    let Ok(json_line) = to_string(event) else {
        return false;
    };
    let frame: String = format!("{BRIDGE_SSE_DATA_PREFIX} {json_line}\n\n");
    stream.write_all(frame.as_bytes()).is_ok() && stream.flush().is_ok()
}

/// Writes an HTTP `401 Unauthorized` JSON error response onto `stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
#[cfg(not(target_arch = "wasm32"))]
fn write_unauthorized_response(stream: &mut TcpStream) {
    let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
        code: RPC_ERR_UNAUTHORIZED.to_string(),
        message: ERR_INVALID_PAIRING_TOKEN.to_string(),
    };
    let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
    write_http_response(stream, HTTP_STATUS_UNAUTHORIZED, &payload);
}

/// Handles `POST /api/v1/pair/claim` returning authenticated PC identity, workspace metadata, and sanitized remote model catalog.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_pair_claim_request(stream: &mut TcpStream, ctx: &BridgeRuntimeContext) {
    let device: PeerDeviceInfo = ctx.engine.device_info();
    let ws_root: PathBuf = ctx.engine.workspace_root();
    let ws_name: String = ws_root
        .file_name()
        .and_then(|name: &OsStr| name.to_str())
        .map(|name: &str| name.trim().to_string())
        .filter(|name: &String| !name.is_empty())
        .unwrap_or_else(|| FALLBACK_WORKSPACE_NAME.to_string());
    let model_label: String = read_bridge_lock(&ctx.active_model_label).clone();
    let (remote_models, catalog_ver, active_profile_id): (
        Vec<RemoteModelCatalogEntry>,
        u64,
        String,
    ) = {
        let guard: RwLockReadGuard<'_, HostModelCatalogState> =
            read_bridge_lock(&ctx.model_catalog);
        (
            guard.entries.clone(),
            guard.catalog_version,
            guard.active_profile_id.clone(),
        )
    };
    let mut resp: RemotePairClaimResponse = RemotePairClaimResponse::new(
        device.get_device_id().clone(),
        device.get_display_name().clone(),
        ws_name,
        ws_root.to_string_lossy().to_string(),
        model_label,
        PAIR_PROTOCOL_VERSION_LABEL.to_string(),
    );
    let _: &mut RemotePairClaimResponse = resp
        .set_remote_models(remote_models)
        .set_remote_model_catalog_version(catalog_ver)
        .set_active_profile_id(active_profile_id);
    let payload: Vec<u8> = to_vec(&resp).unwrap_or_default();
    write_http_response(stream, HTTP_STATUS_OK, &payload);
}

/// Handles authenticated `GET /api/v1/models` returning the sanitized host model catalog or `304 Not Modified`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&str` - Raw URL query string without leading `?`.
/// - `&BTreeMap<String, String>` - Lowercased HTTP request headers.
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_remote_models_request(
    stream: &mut TcpStream,
    query: &str,
    headers: &BTreeMap<String, String>,
    ctx: &BridgeRuntimeContext,
) {
    let (catalog_ver, active_profile_id, entries, updated_at_ms): (
        u64,
        String,
        Vec<RemoteModelCatalogEntry>,
        u64,
    ) = {
        let guard: RwLockReadGuard<'_, HostModelCatalogState> =
            read_bridge_lock(&ctx.model_catalog);
        (
            guard.catalog_version,
            guard.active_profile_id.clone(),
            guard.entries.clone(),
            guard.updated_at_ms,
        )
    };
    let etag: String = format!("\"{catalog_ver}\"");
    if parse_client_catalog_version(query, headers) == Some(catalog_ver) {
        write_http_response_with_etag(stream, HTTP_STATUS_NOT_MODIFIED, Some(etag.as_str()), &[]);
        return;
    }
    let resp: RemoteModelCatalogResponse =
        RemoteModelCatalogResponse::new(catalog_ver, active_profile_id, entries, updated_at_ms);
    let payload: Vec<u8> = to_vec(&resp).unwrap_or_default();
    write_http_response_with_etag(stream, HTTP_STATUS_OK, Some(etag.as_str()), &payload);
}

/// Handles authenticated `POST /api/v1/ephemeral-models/revoke` immediately purging and zeroizing the matching ephemeral lease.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&[u8]` - Raw JSON request body containing [`RemoteEphemeralRevokeRequest`].
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_ephemeral_revoke_request(
    stream: &mut TcpStream,
    body: &[u8],
    ctx: &BridgeRuntimeContext,
) {
    let decoded: Result<RemoteEphemeralRevokeRequest, Error> = from_slice(body);
    let req: RemoteEphemeralRevokeRequest = match decoded {
        Ok(parsed) => parsed,
        Err(err) => {
            let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                code: RPC_ERR_BAD_REQUEST.to_string(),
                message: format!("invalid ephemeral revoke JSON: {err}"),
            };
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_http_response(stream, HTTP_STATUS_BAD_REQUEST, &payload);
            return;
        }
    };
    let revoked: bool = ctx.ephemeral_vault.revoke(req.get_lease_id().trim());
    let resp: RemoteEphemeralRevokeResponse = RemoteEphemeralRevokeResponse::new(revoked);
    let payload: Vec<u8> = to_vec(&resp).unwrap_or_default();
    write_http_response(stream, HTTP_STATUS_OK, &payload);
}

/// Handles authenticated `GET /api/v1/config/export` returning the host's live [`FullConfigTransferEnvelope`].
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_config_export_request(stream: &mut TcpStream, ctx: &BridgeRuntimeContext) {
    let exporter_opt: Option<RemoteConfigExporter> = read_bridge_lock(&ctx.config_exporter).clone();
    let Some(exporter) = exporter_opt else {
        let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
            code: RPC_ERR_EXECUTION_FAILED.to_string(),
            message: ERR_CONFIG_EXPORTER_UNAVAILABLE.to_string(),
        };
        let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
        write_http_response(stream, HTTP_STATUS_SERVICE_UNAVAILABLE, &payload);
        return;
    };
    match exporter() {
        Ok(envelope) => {
            let payload: Vec<u8> = to_vec(&envelope.sanitized()).unwrap_or_default();
            write_http_response(stream, HTTP_STATUS_OK, &payload);
        }
        Err(message) => {
            let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            };
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_http_response(stream, HTTP_STATUS_SERVICE_UNAVAILABLE, &payload);
        }
    }
}

/// Handles authenticated `GET /api/v1/remote/state` returning live host execution metadata without exposing controller data.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_remote_state_request(stream: &mut TcpStream, ctx: &BridgeRuntimeContext) {
    let device: PeerDeviceInfo = ctx.engine.device_info();
    let ws_root: PathBuf = ctx.engine.workspace_root();
    let ws_name: String = ws_root
        .file_name()
        .and_then(|name: &OsStr| name.to_str())
        .map(|name: &str| name.trim().to_string())
        .filter(|name: &String| !name.is_empty())
        .unwrap_or_else(|| FALLBACK_WORKSPACE_NAME.to_string());
    let model_label: String = read_bridge_lock(&ctx.active_model_label).clone();
    let policy: PermissionPolicy = ctx.engine.permission_policy_snapshot();
    let perm_mode: PermissionMode = policy.get_mode();
    let pending_count: usize = policy.get_pending().len();
    let (remote_models, catalog_ver, active_profile_id): (
        Vec<RemoteModelCatalogEntry>,
        u64,
        String,
    ) = {
        let guard: RwLockReadGuard<'_, HostModelCatalogState> =
            read_bridge_lock(&ctx.model_catalog);
        (
            guard.entries.clone(),
            guard.catalog_version,
            guard.active_profile_id.clone(),
        )
    };
    let mut snap: RemoteHostStateSnapshot = RemoteHostStateSnapshot::default();
    let _: &mut RemoteHostStateSnapshot = snap
        .set_device_id(device.get_device_id().clone())
        .set_device_name(device.get_display_name().clone())
        .set_workspace_name(ws_name)
        .set_workspace_root(ws_root.to_string_lossy().to_string())
        .set_active_model_label(model_label)
        .set_permission_mode(perm_mode)
        .set_pending_approval_count(pending_count)
        .set_protocol_version(PAIR_PROTOCOL_VERSION_LABEL.to_string())
        .set_remote_models(remote_models)
        .set_remote_model_catalog_version(catalog_ver)
        .set_active_profile_id(active_profile_id);
    let payload: Vec<u8> = to_vec(&snap).unwrap_or_default();
    write_http_response(stream, HTTP_STATUS_OK, &payload);
}

/// Handles authenticated `POST /api/v1/approvals/resolve` executing gated approval resolution strictly on the controlled host engine.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&[u8]` - Raw JSON request body containing [`RemoteApprovalResolveRequest`].
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_approval_resolve_request(
    stream: &mut TcpStream,
    body: &[u8],
    ctx: &BridgeRuntimeContext,
) {
    let decoded: Result<RemoteApprovalResolveRequest, Error> = from_slice(body);
    let req: RemoteApprovalResolveRequest = match decoded {
        Ok(parsed) => parsed,
        Err(err) => {
            let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                code: RPC_ERR_BAD_REQUEST.to_string(),
                message: format!("invalid approval resolve JSON: {err}"),
            };
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_http_response(stream, HTTP_STATUS_BAD_REQUEST, &payload);
            return;
        }
    };
    let resp: AgentRpcResponse = ctx.engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
        approval_id: req.get_approval_id().clone(),
        approve: req.get_approve(),
        switch_to_yolo: req.get_switch_to_yolo(),
    });
    if req.get_approve() && req.get_switch_to_yolo() {
        let _: AgentRpcResponse = ctx.engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
            mode: PermissionMode::Yolo,
        });
    }
    let payload: Vec<u8> = to_vec(&resp).unwrap_or_default();
    write_http_response(stream, HTTP_STATUS_OK, &payload);
}

/// Handles `POST /api/v1/chat/cancel` signalling cancellation for an active remote thread turn.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&[u8]` - Raw JSON request body containing [`RemoteChatCancelRequest`].
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_chat_cancel_request(stream: &mut TcpStream, body: &[u8], ctx: &BridgeRuntimeContext) {
    let decoded: Result<RemoteChatCancelRequest, Error> = from_slice(body);
    let Ok(cancel_req) = decoded else {
        let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
            code: RPC_ERR_BAD_REQUEST.to_string(),
            message: ERR_MALFORMED_HTTP_RESPONSE.to_string(),
        };
        let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
        write_http_response(stream, HTTP_STATUS_BAD_REQUEST, &payload);
        return;
    };
    let thread_id: &str = cancel_req.get_thread_id().as_str();
    let cancelled: bool = {
        let guard: RwLockReadGuard<'_, BTreeMap<String, Arc<AtomicBool>>> =
            read_bridge_lock(&ctx.active_cancels);
        if let Some(flag) = guard.get(thread_id) {
            flag.store(true, Ordering::Release);
            true
        } else {
            false
        }
    };
    let json_text: String = format!("{{\"cancelled\":{cancelled}}}");
    write_http_response(stream, HTTP_STATUS_OK, json_text.as_bytes());
}

/// Handles `POST /api/v1/chat/stream` executing the PC agent turn and streaming SSE frames live.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected peer TCP stream.
/// - `&[u8]` - Raw JSON request body containing [`RemoteChatStreamRequest`].
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
fn handle_chat_stream_request(stream: &mut TcpStream, body: &[u8], ctx: &BridgeRuntimeContext) {
    let _: usize = ctx.ephemeral_vault.sweep_expired();
    let decoded: Result<RemoteChatStreamRequest, Error> = from_slice(body);
    let req: RemoteChatStreamRequest = match decoded {
        Ok(parsed) => parsed,
        Err(err) => {
            let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                code: RPC_ERR_BAD_REQUEST.to_string(),
                message: format!("invalid remote chat stream JSON: {err}"),
            };
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_http_response(stream, HTTP_STATUS_BAD_REQUEST, &payload);
            return;
        }
    };
    let executor_opt: Option<RemoteChatExecutor> = read_bridge_lock(&ctx.chat_executor).clone();
    let Some(executor) = executor_opt else {
        let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
            code: RPC_ERR_EXECUTION_FAILED.to_string(),
            message: ERR_CHAT_EXECUTOR_UNAVAILABLE.to_string(),
        };
        let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
        write_http_response(stream, HTTP_STATUS_SERVICE_UNAVAILABLE, &payload);
        return;
    };
    let (resolved_model, lease_guard, scrub_secrets, active_lease_id): (
        Option<ResolvedRemoteChatModel>,
        Option<EphemeralLeaseGuard>,
        Vec<String>,
        Option<String>,
    ) = match req.get_model_selection() {
        RemoteChatModelSelection::RemoteDefault => (None, None, Vec::new(), None),
        RemoteChatModelSelection::RemoteProfile { profile_id } => {
            let found_opt: Option<ModelProviderProfile> = {
                let guard: RwLockReadGuard<'_, HostModelCatalogState> =
                    read_bridge_lock(&ctx.model_catalog);
                guard.profiles_by_id.get(profile_id.as_str()).cloned()
            };
            let Some(profile) = found_opt else {
                let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                    code: BRIDGE_ERR_CODE_NOT_FOUND.to_string(),
                    message: ERR_REMOTE_PROFILE_NOT_FOUND.to_string(),
                };
                let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                write_http_response(stream, HTTP_STATUS_NOT_FOUND, &payload);
                return;
            };
            let display_label: String = if profile.get_name().trim().is_empty() {
                profile.get_model_id().clone()
            } else {
                profile.get_name().clone()
            };
            (
                Some(ResolvedRemoteChatModel::new(profile, false, display_label)),
                None,
                Vec::new(),
                None,
            )
        }
        RemoteChatModelSelection::EphemeralForwarded { envelope } => {
            if ctx.auth_token.trim().is_empty() {
                let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                    code: BRIDGE_ERR_CODE_FORBIDDEN.to_string(),
                    message: ERR_EPHEMERAL_FORWARDING_AUTH_REQUIRED.to_string(),
                };
                let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                write_http_response(stream, HTTP_STATUS_FORBIDDEN, &payload);
                return;
            }
            let payload: EphemeralModelForwardPayload = match envelope
                .decrypt_from_remote(ctx.auth_token.as_str(), req.get_thread_id().as_str())
            {
                Ok(decrypted) => decrypted,
                Err(err_msg) => {
                    let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                        code: BRIDGE_ERR_CODE_FORBIDDEN.to_string(),
                        message: err_msg,
                    };
                    let err_bytes: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                    write_http_response(stream, HTTP_STATUS_FORBIDDEN, &err_bytes);
                    return;
                }
            };
            let lease_id: String = envelope.get_lease_id().clone();
            let ttl_secs: u64 = envelope.get_ttl_secs();
            ctx.ephemeral_vault
                .insert(lease_id.clone(), payload, ttl_secs);
            let guard: EphemeralLeaseGuard = EphemeralLeaseGuard {
                vault: ctx.ephemeral_vault.clone(),
                lease_id: lease_id.clone(),
            };
            let Some((eph_profile, secrets, display_label)) =
                ctx.ephemeral_vault.resolve_profile(lease_id.as_str())
            else {
                drop(guard);
                let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                    code: BRIDGE_ERR_CODE_FORBIDDEN.to_string(),
                    message: ERR_EPHEMERAL_AUTH_FAILED.to_string(),
                };
                let err_bytes: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                write_http_response(stream, HTTP_STATUS_FORBIDDEN, &err_bytes);
                return;
            };
            (
                Some(ResolvedRemoteChatModel::new(
                    eph_profile,
                    true,
                    display_label,
                )),
                Some(guard),
                secrets,
                Some(lease_id),
            )
        }
    };
    let thread_id: String = req.get_thread_id().clone();
    let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    if !thread_id.is_empty() {
        let mut guard: RwLockWriteGuard<'_, BTreeMap<String, Arc<AtomicBool>>> =
            write_bridge_lock(&ctx.active_cancels);
        if let Some(prev) = guard.insert(thread_id.clone(), cancel_flag.clone()) {
            prev.store(true, Ordering::Release);
        }
    }
    let _: Result<(), io::Error> = stream.set_read_timeout(None);
    let _: Result<(), io::Error> =
        stream.set_write_timeout(Some(Duration::from_secs(BRIDGE_STREAM_WRITE_TIMEOUT_SECS)));
    if !write_sse_response_headers(stream) {
        drop(lease_guard);
        cleanup_active_cancel(&ctx.active_cancels, &thread_id, &cancel_flag);
        return;
    }
    let Ok(mut emit_stream) = stream.try_clone() else {
        drop(lease_guard);
        cleanup_active_cancel(&ctx.active_cancels, &thread_id, &cancel_flag);
        return;
    };
    let sent_completed: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let sent_completed_cb: Arc<AtomicBool> = sent_completed.clone();
    let cancel_cb: Arc<AtomicBool> = cancel_flag.clone();
    let cancel_exec: Arc<AtomicBool> = cancel_flag.clone();
    let scrubber: SecretScrubber = SecretScrubber {
        secrets: scrub_secrets,
    };
    let emit_vault: EphemeralModelVault = ctx.ephemeral_vault.clone();
    let emit_cb: Box<dyn FnMut(RemoteStreamEvent) -> bool + Send> =
        Box::new(move |mut wire: RemoteStreamEvent| -> bool {
            let is_completed: bool = matches!(wire, RemoteStreamEvent::Completed(_));
            scrubber.scrub_remote_stream_event(&mut wire);
            if is_completed {
                if let Some(ref lid) = active_lease_id {
                    let _: bool = emit_vault.revoke(lid.as_str());
                }
                sent_completed_cb.store(true, Ordering::Release);
            }
            let wrote: bool = write_sse_event_frame(&mut emit_stream, &wire);
            if !wrote {
                cancel_cb.store(true, Ordering::Release);
            }
            wrote
        });
    let exec_result: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(move || {
        executor(req, resolved_model, cancel_exec, emit_cb);
    }));
    drop(lease_guard);
    cleanup_active_cancel(&ctx.active_cancels, &thread_id, &cancel_flag);
    if !sent_completed.load(Ordering::Acquire) {
        let err_msg: String = match exec_result {
            Ok(()) => ERR_REMOTE_STREAM_INCOMPLETE.to_string(),
            Err(_) => ERR_REMOTE_EXECUTOR_PANICKED.to_string(),
        };
        let wire: RemoteStreamEvent = RemoteStreamEvent::Completed(Box::new(Err(err_msg)));
        let _: bool = write_sse_event_frame(stream, &wire);
    }
}

/// Removes `thread_id` from `active_cancels` only if the stored handle still points to `cancel_flag`.
///
/// # Arguments
///
/// - `&ActiveCancelMap` - Shared active cancellation registry.
/// - `&str` - Thread identifier to remove.
/// - `&Arc<AtomicBool>` - Turn-specific cancellation flag handle.
#[cfg(not(target_arch = "wasm32"))]
fn cleanup_active_cancel(
    active_cancels: &ActiveCancelMap,
    thread_id: &str,
    cancel_flag: &Arc<AtomicBool>,
) {
    if thread_id.is_empty() {
        return;
    }
    let mut guard: RwLockWriteGuard<'_, BTreeMap<String, Arc<AtomicBool>>> =
        write_bridge_lock(active_cancels);
    let should_remove: bool = guard
        .get(thread_id)
        .is_some_and(|existing: &Arc<AtomicBool>| Arc::ptr_eq(existing, cancel_flag));
    if should_remove {
        let _: Option<Arc<AtomicBool>> = guard.remove(thread_id);
    }
}

/// Handles a single incoming peer HTTP connection against `ctx`.
///
/// # Arguments
///
/// - `TcpStream` - Accepted client socket.
/// - `&BridgeRuntimeContext` - Shared bridge runtime context.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn handle_bridge_connection(mut stream: TcpStream, ctx: &BridgeRuntimeContext) {
    let _: usize = ctx.ephemeral_vault.sweep_expired();
    let timeout: Duration = Duration::from_secs(BRIDGE_IO_TIMEOUT_SECS);
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(timeout));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
    let Ok((method, raw_path, headers, body)) = read_http_request(&mut stream) else {
        write_http_response(&mut stream, HTTP_STATUS_BAD_REQUEST, &[]);
        return;
    };
    let (path, query): (&str, &str) = raw_path.split_once('?').unwrap_or((raw_path.as_str(), ""));
    if method == HTTP_METHOD_OPTIONS {
        write_http_response(&mut stream, HTTP_STATUS_NO_CONTENT, &[]);
        return;
    }
    if method == HTTP_METHOD_GET && path == RPC_HEALTH_PATH {
        write_http_response(&mut stream, HTTP_STATUS_OK, HEALTH_OK_JSON.as_bytes());
        return;
    }
    let is_known_get: bool = method == HTTP_METHOD_GET
        && (path == PAIR_CONFIG_EXPORT_HTTP_PATH
            || path == PAIR_REMOTE_STATE_HTTP_PATH
            || path == PAIR_MODELS_HTTP_PATH);
    let is_known_post: bool = method == HTTP_METHOD_POST
        && matches!(
            path,
            RPC_HTTP_PATH
                | PAIR_CLAIM_HTTP_PATH
                | PAIR_CHAT_STREAM_HTTP_PATH
                | PAIR_CHAT_CANCEL_HTTP_PATH
                | PAIR_APPROVALS_RESOLVE_HTTP_PATH
                | PAIR_EPHEMERAL_REVOKE_HTTP_PATH
        );
    if !is_known_get && !is_known_post {
        write_http_response(&mut stream, HTTP_STATUS_NOT_FOUND, &[]);
        return;
    }
    if !ctx.auth_token.is_empty() {
        let supplied: &str = extract_bridge_request_token(&headers);
        if !constant_time_token_eq(&ctx.auth_token, supplied) {
            write_unauthorized_response(&mut stream);
            return;
        }
    }
    match path {
        PAIR_CONFIG_EXPORT_HTTP_PATH => handle_config_export_request(&mut stream, ctx),
        PAIR_REMOTE_STATE_HTTP_PATH => handle_remote_state_request(&mut stream, ctx),
        PAIR_MODELS_HTTP_PATH => handle_remote_models_request(&mut stream, query, &headers, ctx),
        PAIR_APPROVALS_RESOLVE_HTTP_PATH => {
            handle_approval_resolve_request(&mut stream, &body, ctx)
        }
        PAIR_EPHEMERAL_REVOKE_HTTP_PATH => handle_ephemeral_revoke_request(&mut stream, &body, ctx),
        PAIR_CLAIM_HTTP_PATH => handle_pair_claim_request(&mut stream, ctx),
        PAIR_CHAT_CANCEL_HTTP_PATH => handle_chat_cancel_request(&mut stream, &body, ctx),
        PAIR_CHAT_STREAM_HTTP_PATH => handle_chat_stream_request(&mut stream, &body, ctx),
        _ => {
            let decoded: Result<AgentRpcRequest, Error> = from_slice(&body);
            let response: AgentRpcResponse = match decoded {
                Ok(req) => ctx.engine.dispatch_rpc(req),
                Err(err) => AgentRpcResponse::Error {
                    code: RPC_ERR_BAD_REQUEST.to_string(),
                    message: format!("invalid RPC JSON: {err}"),
                },
            };
            let payload: Vec<u8> = match to_vec(&response) {
                Ok(bytes) => bytes,
                Err(err) => {
                    let fallback: AgentRpcResponse = AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message: format!("encode response error: {err}"),
                    };
                    to_vec(&fallback).unwrap_or_default()
                }
            };
            write_http_response(&mut stream, HTTP_STATUS_OK, &payload);
        }
    }
}

/// Parses a single SSE line from `/api/v1/chat/stream`, forwarding incremental events to `on_event` and returning any terminal `Completed` outcome.
///
/// # Arguments
///
/// - `&str` - Single SSE line read from the remote bridge response.
/// - `&mut EventFn` - Live event callback for incremental streaming events.
///
/// # Returns
///
/// - `Result<Option<Result<LlmAgentTurnResult, String>>, String>` - `Some(outcome)` on terminal `Completed`, `None` for incremental or non-data lines, or decode error.
pub(crate) fn consume_remote_sse_line<EventFn>(
    line: &str,
    on_event: &mut EventFn,
) -> Result<Option<Result<LlmAgentTurnResult, String>>, String>
where
    EventFn: FnMut(LlmStreamEvent),
{
    let trimmed: &str = line.trim();
    let Some(raw_json) = trimmed.strip_prefix(BRIDGE_SSE_DATA_PREFIX) else {
        return Ok(None);
    };
    let payload: &str = raw_json.trim();
    if payload.is_empty() {
        return Ok(None);
    }
    let wire: RemoteStreamEvent = from_str::<RemoteStreamEvent>(payload)
        .map_err(|err: Error| format!("decode remote SSE event failed: {err}"))?;
    match wire.into_llm_event() {
        LlmStreamEvent::Completed(outcome) => Ok(Some(*outcome)),
        other => {
            on_event(other);
            Ok(None)
        }
    }
}

/// Finds the starting byte offset of `needle` inside `haystack`.
///
/// # Arguments
///
/// - `&[u8]` - Byte slice to search.
/// - `&[u8]` - Subslice pattern to locate.
///
/// # Returns
///
/// - `Option<usize>` - First matching byte index if found.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn find_header_delimiter(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window: &[u8]| window == needle)
}
