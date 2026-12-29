/// Default HTTP/WebSocket dial timeout in seconds for distributed signaling connections.
pub const SIGNAL_CONNECT_TIMEOUT_SECS: u64 = 12;

/// Polling slice in milliseconds on native WebSocket sockets so outbound frames flush promptly.
pub const SIGNAL_WS_POLL_SLICE_MS: u64 = 20;

/// Interval in seconds between application-level heartbeat pings on live signaling sockets.
pub const SIGNAL_CLIENT_PING_INTERVAL_SECS: u64 = 20;

/// RFC 6455 Section 1.3 globally unique WebSocket handshake GUID concatenated before SHA-1.
pub(crate) const WS_HANDSHAKE_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// RFC 4648 standard base64 alphabet used for WebSocket handshake keys.
pub(crate) const WS_BASE64_STD_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Owner-only Unix file mode (`0600`) applied to `signal_networks.json` because it stores `node_secret`.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SIGNAL_STORE_UNIX_MODE: u32 = 0o600;

/// Lowercase `ws://` scheme prefix.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_SCHEME_PLAIN: &str = "ws://";

/// Lowercase `wss://` scheme prefix.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_SCHEME_TLS: &str = "wss://";

/// Default plain TCP port for `ws://` URLs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_DEFAULT_PLAIN_PORT: u16 = 80;

/// Default TLS TCP port for `wss://` URLs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_DEFAULT_TLS_PORT: u16 = 443;

/// Expected HTTP status prefix confirming WebSocket upgrade success.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_HTTP_101_TOKEN: &str = "101";

/// Lowercase `sec-websocket-accept` response header name.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_HDR_ACCEPT_LOWER: &str = "sec-websocket-accept";

/// RFC 6455 continuation opcode.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_OPCODE_CONT: u8 = 0x0;

/// RFC 6455 UTF-8 text frame opcode.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_OPCODE_TEXT: u8 = 0x1;

/// RFC 6455 close control frame opcode.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_OPCODE_CLOSE: u8 = 0x8;

/// RFC 6455 ping control frame opcode.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_OPCODE_PING: u8 = 0x9;

/// RFC 6455 pong control frame opcode.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WS_OPCODE_PONG: u8 = 0xA;

/// Error returned when a WebSocket URL cannot be parsed or lacks a valid host.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WS_INVALID_URL: &str = "invalid WebSocket signaling URL";

/// Error returned when the signaling server rejects the HTTP 101 WebSocket upgrade.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WS_HANDSHAKE_FAILED: &str = "WebSocket signaling upgrade failed";

/// Error returned when `Sec-WebSocket-Accept` fails RFC 6455 validation.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WS_BAD_ACCEPT: &str = "invalid Sec-WebSocket-Accept header";

/// Error returned when a received WebSocket frame exceeds `SIGNAL_MAX_FRAME_BYTES`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WS_FRAME_TOO_LARGE: &str = "signaling WebSocket frame exceeds 256 KiB limit";

/// Error returned when a signaling REST call fails on WebAssembly native stub.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_SIGNAL_WASM_USE_WEB_RUNTIME: &str =
    "use browser WebSocket signaling bridge on WebAssembly";

/// Header name carrying bearer node secret on authenticated REST calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_AUTHORIZATION: &str = "Authorization";

/// Header name carrying JSON content type on REST calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_CONTENT_TYPE: &str = "Content-Type";

/// JSON MIME type sent on signaling REST requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MIME_APPLICATION_JSON: &str = "application/json";

/// Temporary file suffix used during atomic persistence of `signal_networks.json`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_STORE_TMP_SUFFIX: &str = ".tmp";

/// Fallback default reason emitted on clean explicit client close.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_REASON_CLIENT_DISCONNECT: &str = "client_disconnect";

/// Maximum seconds allowed to finish reading a partially received WebSocket frame before treating the peer as half-open.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_FRAME_READ_TIMEOUT_SECS: u64 = 15;

/// Maximum seconds to await a pong or inbound frame after sending a heartbeat ping before closing a dead connection.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_CLIENT_PONG_TIMEOUT_SECS: u64 = 45;

/// Overall HTTP timeout in milliseconds for signaling REST requests such as `/api/signal/v1/health`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_HTTP_TIMEOUT_MS: u64 = 15_000;

/// TCP connect timeout in milliseconds for signaling REST requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_HTTP_CONNECT_TIMEOUT_MS: u64 = 10_000;

/// Error returned when a half-open signaling WebSocket connection stalls mid-frame past its deadline.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WS_FRAME_TIMEOUT: &str = "signaling WebSocket frame read timed out";

/// Error returned internally when cooperative shutdown interrupts a partial WebSocket frame read.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WS_SHUTDOWN: &str = "signaling WebSocket shutdown requested";

/// Error emitted when a live signaling connection receives no pong or inbound traffic within the heartbeat timeout window.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WS_HEARTBEAT_TIMEOUT: &str = "signaling heartbeat pong timed out";
