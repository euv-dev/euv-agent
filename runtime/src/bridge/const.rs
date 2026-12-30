/// Maximum HTTP request body accepted by the peer RPC bridge (4 MiB).
pub const MAX_BRIDGE_BODY_BYTES: usize = 4 * 1024 * 1024;

/// TCP connect timeout in seconds preventing unreachable peer links from stalling the client.
pub const BRIDGE_CONNECT_TIMEOUT_SECS: u64 = 3;

/// Socket read and write timeout in seconds preventing stalled peer connections.
pub const BRIDGE_IO_TIMEOUT_SECS: u64 = 5;

/// Socket write timeout in seconds used while streaming long-running remote chat SSE turns.
pub const BRIDGE_STREAM_WRITE_TIMEOUT_SECS: u64 = 60;

/// HTTP client timeout in seconds for pairing claim and remote cancel control calls.
pub const BRIDGE_CONTROL_HTTP_TIMEOUT_SECS: u64 = 10;

/// HTTP client timeout in seconds for remote approval resolution calls (long-running approved commands, no retries).
pub const BRIDGE_APPROVAL_HTTP_TIMEOUT_SECS: u64 = 120;

/// HTTP client timeout in seconds for HTTPS remote chat SSE fallback requests.
pub const BRIDGE_HTTPS_STREAM_TIMEOUT_SECS: u64 = 300;

/// Polling read timeout in milliseconds used by `stream_remote_chat` to observe `cancel_flag` promptly.
pub const BRIDGE_SSE_POLL_TIMEOUT_MS: u64 = 200;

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

/// Lowercase Authorization header name checked for `Bearer <token>` credentials.
pub const HEADER_AUTHORIZATION_LOWER: &str = "authorization";

/// Outgoing Authorization HTTP header name.
pub const HEADER_BRIDGE_AUTHORIZATION: &str = "Authorization";

/// Outgoing Content-Type HTTP header name.
pub const HEADER_BRIDGE_CONTENT_TYPE: &str = "Content-Type";

/// Outgoing Accept HTTP header name.
pub const HEADER_BRIDGE_ACCEPT: &str = "Accept";

/// HTTP ETag response header name carrying the remote model catalog version.
pub const HEADER_BRIDGE_ETAG: &str = "ETag";

/// Outgoing HTTP If-None-Match conditional request header name.
pub const HEADER_BRIDGE_IF_NONE_MATCH: &str = "If-None-Match";

/// Lowercase HTTP If-None-Match request header lookup key.
pub const HEADER_IF_NONE_MATCH_LOWER: &str = "if-none-match";

/// Default client-side cache TTL in seconds for [`RemoteModelCatalogCache`].
pub const DEFAULT_REMOTE_MODEL_CATALOG_TTL_SECS: u64 = 30;

/// Lowercase Transfer-Encoding HTTP header name.
pub const HEADER_TRANSFER_ENCODING_LOWER: &str = "transfer-encoding";

/// Chunked transfer encoding marker token.
pub const TRANSFER_ENCODING_CHUNKED: &str = "chunked";

/// Bearer token prefix in `Authorization` headers.
pub const BRIDGE_BEARER_PREFIX: &str = "Bearer ";

/// Lowercase bearer prefix used for case-insensitive header parsing.
pub const BRIDGE_BEARER_PREFIX_LOWER: &str = "bearer ";

/// JSON MIME content type for peer control and RPC endpoints.
pub const BRIDGE_MIME_JSON: &str = "application/json";

/// Server-Sent Events MIME content type for remote chat streams.
pub const BRIDGE_MIME_EVENT_STREAM: &str = "text/event-stream";

/// SSE data line prefix emitted and parsed for remote chat stream frames.
pub const BRIDGE_SSE_DATA_PREFIX: &str = "data:";

/// HTTP header delimiter separating headers from body.
pub const HTTP_HEADER_SEP: &str = "\r\n\r\n";

/// HTTP status line for 200 OK responses.
pub const HTTP_STATUS_OK: &str = "200 OK";

/// HTTP status line for 204 No Content CORS preflight responses.
pub const HTTP_STATUS_NO_CONTENT: &str = "204 No Content";

/// HTTP status line for 304 Not Modified conditional catalog responses.
pub const HTTP_STATUS_NOT_MODIFIED: &str = "304 Not Modified";

/// HTTP status line for 400 Bad Request responses.
pub const HTTP_STATUS_BAD_REQUEST: &str = "400 Bad Request";

/// HTTP status line for 401 Unauthorized responses.
pub const HTTP_STATUS_UNAUTHORIZED: &str = "401 Unauthorized";

/// HTTP status line for 403 Forbidden responses.
pub const HTTP_STATUS_FORBIDDEN: &str = "403 Forbidden";

/// HTTP status line for 404 Not Found responses.
pub const HTTP_STATUS_NOT_FOUND: &str = "404 Not Found";

/// HTTP status line for 503 Service Unavailable responses when no remote chat executor is registered.
pub const HTTP_STATUS_SERVICE_UNAVAILABLE: &str = "503 Service Unavailable";

/// Health probe JSON payload returned by `GET /api/v1/health`.
pub const HEALTH_OK_JSON: &str = "{\"status\":\"ok\"}";

/// Empty JSON object literal sent on `POST /api/v1/pair/claim`.
pub const EMPTY_JSON_OBJECT: &str = "{}";

/// Fallback workspace display name when a workspace path has no trailing directory name.
pub const FALLBACK_WORKSPACE_NAME: &str = "workspace";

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

/// Error returned when a PC bridge receives `/api/v1/chat/stream` without a configured executor.
pub const ERR_CHAT_EXECUTOR_UNAVAILABLE: &str =
    "remote PC chat stream executor is not configured on this bridge";

/// Error returned when a remote chat stream ends without a terminal `Completed` event.
pub const ERR_REMOTE_STREAM_INCOMPLETE: &str =
    "remote PC chat stream closed before terminal completion event";

/// Error returned when a remote chat stream is cancelled by the mobile client.
pub const ERR_REMOTE_CHAT_CANCELLED: &str = "remote PC chat turn cancelled";

/// Error returned when the PC chat executor panics during a remote chat stream.
pub const ERR_REMOTE_EXECUTOR_PANICKED: &str =
    "remote PC chat stream executor panicked unexpectedly";

/// Error returned when `GET /api/v1/config/export` is requested without a registered config exporter.
pub const ERR_CONFIG_EXPORTER_UNAVAILABLE: &str =
    "full configuration export is not configured on this bridge";

/// Error returned when a client requests ephemeral model forwarding against an unauthenticated bridge server.
pub const ERR_EPHEMERAL_FORWARDING_AUTH_REQUIRED: &str =
    "Ephemeral model forwarding requires bridge token authentication";

/// Error returned when a requested `RemoteProfile` identifier is absent from the host's configured model catalog.
pub const ERR_REMOTE_PROFILE_NOT_FOUND: &str = "requested remote model profile not found on host";

/// HTTP status code constant for 304 Not Modified.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_HTTP_304_STATUS: usize = 304;

/// HTTP status code constant for 401 Unauthorized.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_HTTP_401_STATUS: usize = 401;

/// Weak ETag prefix stripped when comparing `If-None-Match` headers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_ETAG_WEAK_PREFIX: &str = "W/";

/// Fallback display label used for an ephemeral forwarded model whose `model_id` is empty.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_EPHEMERAL_FALLBACK_LABEL: &str = "Ephemeral Model";

/// RPC error code returned when a request is rejected with HTTP 403 Forbidden.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_ERR_CODE_FORBIDDEN: &str = "forbidden";

/// RPC error code returned when a requested remote resource is missing (HTTP 404).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_ERR_CODE_NOT_FOUND: &str = "not_found";

/// Debug struct label for [`PeerBridgeServer`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_SERVER_DEBUG_NAME: &str = "PeerBridgeServer";

/// Debug field label for bound local socket address.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_DEBUG_FIELD_ADDR: &str = "local_addr";

/// Debug field label indicating whether a chat stream executor is installed.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_DEBUG_FIELD_HAS_EXECUTOR: &str = "has_chat_executor";

/// Substring marker matching HTTP 401 unauthorized status codes in unified HTTP retry errors.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_HTTP_401_MARKER: &str = "HTTP 401";

/// Timeout in milliseconds used when dialing the loopback/bound socket to wake a stopping bridge listener.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_STOP_WAKE_TIMEOUT_MS: u64 = 200;

/// Maximum bounded time in milliseconds `PeerBridgeServer::stop` polls for accept-loop exit after waking the socket.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_STOP_JOIN_TIMEOUT_MS: u64 = 50;

/// Polling step in milliseconds used by `PeerBridgeServer::stop` during bounded accept-loop shutdown.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_STOP_JOIN_STEP_MS: u64 = 2;

/// Default TCP port assumed for portless `http://` peer endpoint URLs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_DEFAULT_HTTP_PORT: u16 = 80;

/// Default TCP port assumed for portless `https://` peer endpoint URLs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_DEFAULT_HTTPS_PORT: u16 = 443;

/// Socket read/write timeout in seconds for standard workspace peer RPC calls (`ReadFile`, `WriteFile`, `ListDirectory`, `ScanProgressiveRules`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_STANDARD_RPC_TIMEOUT_SECS: u64 = 15;

/// Socket read/write timeout in seconds for long-running remote peer RPC calls (`ExecuteCommand`, `GitClone`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BRIDGE_LONG_RPC_TIMEOUT_SECS: u64 = 120;
