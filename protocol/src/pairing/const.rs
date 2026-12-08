/// Canonical URI scheme prefix for PC-mobile QR pairing payloads.
pub const PAIR_URI_SCHEME: &str = "euv-pair://v1";

/// HTTP path accepting authenticated mobile pairing claim handshakes on the PC bridge.
pub const PAIR_CLAIM_HTTP_PATH: &str = "/api/v1/pair/claim";

/// HTTP path streaming live PC-executed agent chat turns over Server-Sent Events.
pub const PAIR_CHAT_STREAM_HTTP_PATH: &str = "/api/v1/chat/stream";

/// HTTP path cancelling an active PC-executed remote chat turn by thread identifier.
pub const PAIR_CHAT_CANCEL_HTTP_PATH: &str = "/api/v1/chat/cancel";

/// Wire protocol version identifier returned by `POST /api/v1/pair/claim`.
pub const PAIR_PROTOCOL_VERSION_LABEL: &str = "euv-pair/v1";

/// Default numeric schema version for [`PeerPairingPayload`].
pub const PAIR_PAYLOAD_VERSION: u8 = 1;

/// Default numeric schema version for [`PairedPcStore`].
pub const PAIRED_PC_STORE_VERSION: u32 = 1;

/// Display label returned for [`ThreadExecutionTarget::Local`].
pub const PAIR_LOCAL_TARGET_LABEL: &str = "Local";

/// Fallback display label used when a paired PC has no explicit name.
pub const PAIR_DEFAULT_PC_NAME: &str = "Remote PC";

/// Query parameter key carrying the paired PC device identifier.
pub const PAIR_QUERY_KEY_ID: &str = "id";

/// Query parameter key carrying the paired PC human-readable display name.
pub const PAIR_QUERY_KEY_NAME: &str = "name";

/// Query parameter key carrying the paired PC HTTP endpoint URL.
pub const PAIR_QUERY_KEY_URL: &str = "url";

/// Query parameter key carrying the shared pairing bearer token.
pub const PAIR_QUERY_KEY_TOKEN: &str = "token";

/// Query parameter key carrying the active PC workspace name.
pub const PAIR_QUERY_KEY_WS: &str = "ws";

/// Query parameter key carrying an optional numeric payload version override.
pub const PAIR_QUERY_KEY_VERSION: &str = "v";

/// Error returned when parsing an empty pairing URI or JSON payload.
pub const ERR_PAIR_URI_EMPTY: &str = "pairing URI or JSON payload is empty";

/// Error returned when input matches neither `euv-pair://v1?...` nor valid JSON.
pub const ERR_PAIR_URI_INVALID: &str = "invalid pairing URI; expected euv-pair://v1?... or JSON";

/// Error returned when a pairing payload omits its required device identifier.
pub const ERR_PAIR_URI_MISSING_ID: &str = "pairing payload missing required device id";

/// Error returned when a pairing payload omits its required endpoint URL.
pub const ERR_PAIR_URI_MISSING_URL: &str = "pairing payload missing required endpoint url";

/// Error returned when a pairing payload omits its required pairing token.
pub const ERR_PAIR_URI_MISSING_TOKEN: &str = "pairing payload missing required pairing token";

/// Error returned when a pairing URI contains malformed percent-encoding.
pub const ERR_PAIR_PERCENT_DECODE: &str = "malformed percent-encoding in pairing URI";

/// Uppercase hexadecimal digits used for RFC 3986 percent-encoding.
pub(crate) const PAIR_HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";
