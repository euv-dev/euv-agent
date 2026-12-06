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
#[must_use]
pub fn constant_time_token_eq(expected: &str, provided: &str) -> bool {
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

/// Extracts `host:port` authority from a peer HTTP endpoint URL.
///
/// # Arguments
///
/// - `&str` - Peer base URL (for example `"http://192.168.1.5:47890"` or `"127.0.0.1:47890"`).
///
/// # Returns
///
/// - `Result<String, String>` - Clean `host:port` socket authority or parse error.
pub fn parse_peer_authority(endpoint_url: &str) -> Result<String, String> {
    let trimmed: &str = endpoint_url.trim().trim_end_matches('/');
    let without_scheme: &str = trimmed
        .strip_prefix(HTTP_SCHEME_PREFIX)
        .or_else(|| trimmed.strip_prefix(HTTPS_SCHEME_PREFIX))
        .unwrap_or(trimmed);
    let authority: &str = without_scheme.split('/').next().unwrap_or("").trim();
    if authority.is_empty() || !authority.contains(':') {
        return Err(ERR_INVALID_PEER_ENDPOINT.to_string());
    }
    Ok(authority.to_string())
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
    let header: String = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type, {RPC_TOKEN_HEADER}\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _: Result<(), io::Error> = stream.write_all(header.as_bytes());
    if !body.is_empty() {
        let _: Result<(), io::Error> = stream.write_all(body);
    }
    let _: Result<(), io::Error> = stream.flush();
}

/// Handles a single incoming peer HTTP connection against `engine` and `auth_token`.
///
/// # Arguments
///
/// - `TcpStream` - Accepted client socket.
/// - `&AgentRuntimeEngine` - Unified runtime engine servicing RPC calls.
/// - `&str` - Expected pairing token (empty disables token authentication).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn handle_bridge_connection(
    mut stream: TcpStream,
    engine: &AgentRuntimeEngine,
    auth_token: &str,
) {
    let timeout: Duration = Duration::from_secs(BRIDGE_IO_TIMEOUT_SECS);
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(timeout));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
    let Ok((method, path, headers, body)) = read_http_request(&mut stream) else {
        write_http_response(&mut stream, HTTP_STATUS_BAD_REQUEST, &[]);
        return;
    };
    if method == HTTP_METHOD_OPTIONS {
        write_http_response(&mut stream, HTTP_STATUS_NO_CONTENT, &[]);
        return;
    }
    if method == HTTP_METHOD_GET && path == RPC_HEALTH_PATH {
        write_http_response(&mut stream, HTTP_STATUS_OK, HEALTH_OK_JSON.as_bytes());
        return;
    }
    if method != HTTP_METHOD_POST || path != RPC_HTTP_PATH {
        write_http_response(&mut stream, HTTP_STATUS_NOT_FOUND, &[]);
        return;
    }
    if !auth_token.is_empty() {
        let header_key: String = RPC_TOKEN_HEADER.to_ascii_lowercase();
        let supplied: &str = headers
            .get(&header_key)
            .map(|val: &String| val.as_str())
            .unwrap_or("");
        if !constant_time_token_eq(auth_token, supplied) {
            let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                code: RPC_ERR_UNAUTHORIZED.to_string(),
                message: ERR_INVALID_PAIRING_TOKEN.to_string(),
            };
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_http_response(&mut stream, HTTP_STATUS_UNAUTHORIZED, &payload);
            return;
        }
    }
    let decoded: Result<AgentRpcRequest, Error> = from_slice(&body);
    let response: AgentRpcResponse = match decoded {
        Ok(req) => engine.dispatch_rpc(req),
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
pub fn find_header_delimiter(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window: &[u8]| window == needle)
}
