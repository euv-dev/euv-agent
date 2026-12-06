/// Maximum HTTP request body accepted by the peer RPC bridge (4 MiB).
pub const MAX_BRIDGE_BODY_BYTES: usize = 4 * 1024 * 1024;

/// Socket read and write timeout in seconds preventing stalled peer connections.
pub const BRIDGE_IO_TIMEOUT_SECS: u64 = 5;

/// HTTP scheme prefix stripped when parsing peer endpoint URLs.
pub const HTTP_SCHEME_PREFIX: &str = "http://";

/// HTTPS scheme prefix recognized when parsing peer endpoint URLs.
pub const HTTPS_SCHEME_PREFIX: &str = "https://";

/// HTTP method verb for JSON RPC invocation.
pub const HTTP_METHOD_POST: &str = "POST";

/// HTTP method verb for health probes.
pub const HTTP_METHOD_GET: &str = "GET";

/// HTTP method verb for browser CORS preflight checks.
pub const HTTP_METHOD_OPTIONS: &str = "OPTIONS";

/// Lowercase Content-Length header name.
pub const HEADER_CONTENT_LENGTH: &str = "content-length";

/// HTTP header delimiter separating headers from body.
pub const HTTP_HEADER_SEP: &str = "\r\n\r\n";

/// HTTP status line for 200 OK responses.
pub const HTTP_STATUS_OK: &str = "200 OK";

/// HTTP status line for 204 No Content CORS preflight responses.
pub const HTTP_STATUS_NO_CONTENT: &str = "204 No Content";

/// HTTP status line for 400 Bad Request responses.
pub const HTTP_STATUS_BAD_REQUEST: &str = "400 Bad Request";

/// HTTP status line for 401 Unauthorized responses.
pub const HTTP_STATUS_UNAUTHORIZED: &str = "401 Unauthorized";

/// HTTP status line for 404 Not Found responses.
pub const HTTP_STATUS_NOT_FOUND: &str = "404 Not Found";

/// Health probe JSON payload returned by `GET /api/v1/health`.
pub const HEALTH_OK_JSON: &str = "{\"status\":\"ok\"}";

/// Error returned when a peer endpoint URL cannot be parsed into `host:port`.
pub const ERR_INVALID_PEER_ENDPOINT: &str = "invalid peer endpoint URL; expected http://host:port";

/// Error returned when the bridge receives an invalid or missing pairing token.
pub const ERR_INVALID_PAIRING_TOKEN: &str = "missing or invalid X-Agent-Token pairing token";

/// Error returned when HTTP request body exceeds `MAX_BRIDGE_BODY_BYTES`.
pub const ERR_BODY_TOO_LARGE: &str = "RPC request body exceeds 4 MiB limit";

/// Error returned when the client receives a malformed HTTP response from a peer.
pub const ERR_MALFORMED_HTTP_RESPONSE: &str = "malformed HTTP response from peer node";

/// Error returned on WebAssembly when attempting synchronous TCP peer calls directly.
pub const ERR_WASM_TCP_UNSUPPORTED: &str = "synchronous TCP bridge requires native host runtime";
