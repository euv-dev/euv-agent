/// Canonical URI scheme prefix for PC-mobile QR pairing payloads.
pub const PAIR_URI_SCHEME: &str = "euv-pair://v1";

/// Unified QR protocol URI prefix for cross-device remote control pairing.
pub const UNIFIED_QR_PAIR_PREFIX: &str = "euv-agent://pair";

/// Unified QR protocol URI prefix for authenticated LAN full-configuration overwrite transfer.
pub const UNIFIED_QR_CONFIG_SYNC_PREFIX: &str = "euv-agent://config-sync";

/// Unified QR protocol URI prefix for self-contained compressed inline full-configuration overwrite transfer.
pub const UNIFIED_QR_CONFIG_INLINE_PREFIX: &str = "euv-agent://config-inline";

/// HTTP path accepting authenticated mobile pairing claim handshakes on the PC bridge.
pub const PAIR_CLAIM_HTTP_PATH: &str = "/api/v1/pair/claim";

/// HTTP path streaming live PC-executed agent chat turns over Server-Sent Events.
pub const PAIR_CHAT_STREAM_HTTP_PATH: &str = "/api/v1/chat/stream";

/// HTTP path cancelling an active PC-executed remote chat turn by thread identifier.
pub const PAIR_CHAT_CANCEL_HTTP_PATH: &str = "/api/v1/chat/cancel";

/// HTTP path exporting a host device's live [`FullConfigTransferEnvelope`] for authenticated LAN QR sync.
pub const PAIR_CONFIG_EXPORT_HTTP_PATH: &str = "/api/v1/config/export";

/// HTTP path resolving pending tool or write approvals strictly on the controlled remote host PC.
pub const PAIR_APPROVALS_RESOLVE_HTTP_PATH: &str = "/api/v1/approvals/resolve";

/// HTTP path returning live isolated state metadata from the controlled remote host PC.
pub const PAIR_REMOTE_STATE_HTTP_PATH: &str = "/api/v1/remote/state";

/// HTTP path returning the sanitized remote model catalog with ETag and `since_version` 304 support.
pub const PAIR_MODELS_HTTP_PATH: &str = "/api/v1/models";

/// HTTP path revoking and immediately zeroizing an active ephemeral forwarded model lease on the host PC.
pub const PAIR_EPHEMERAL_REVOKE_HTTP_PATH: &str = "/api/v1/ephemeral-models/revoke";

/// Query parameter key carrying the client's last observed remote model catalog version for `304 Not Modified`.
pub const PAIR_MODELS_SINCE_VERSION_QUERY_KEY: &str = "since_version";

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

/// Query parameter key carrying base64url-encoded zlib-compressed JSON for inline config QR payloads.
pub const PAIR_QUERY_KEY_INLINE_Z: &str = "z";

/// Maximum decompressed inline configuration payload size in bytes (2 MiB safety guard against zip bombs).
pub const MAX_INLINE_CONFIG_DECOMPRESSED_BYTES: usize = 2 * 1024 * 1024;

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

/// Error returned when a scanned QR code uses an unsupported or unknown protocol scheme.
pub const ERR_UNIFIED_QR_UNSUPPORTED_SCHEME: &str = "unsupported QR protocol; expected euv-agent://pair, euv-agent://config-sync, or euv-agent://config-inline";

/// Error returned when a scanned QR payload declares an unsupported schema version.
pub const ERR_UNIFIED_QR_UNSUPPORTED_VERSION: &str = "unsupported QR protocol version";

/// Error returned when an inline config QR payload omits its required compressed `z` parameter.
pub const ERR_UNIFIED_QR_MISSING_INLINE_DATA: &str =
    "inline config QR payload missing required `z` compressed data";

/// Error returned when base64url decoding of an inline config QR payload fails.
pub const ERR_UNIFIED_QR_INVALID_BASE64: &str = "corrupt base64url encoding in inline config QR";

/// Error returned when zlib decompression of an inline config QR payload fails or exceeds safety bounds.
pub const ERR_UNIFIED_QR_INVALID_ZLIB: &str =
    "corrupt or oversized zlib payload in inline config QR";

/// Uppercase hexadecimal digits used for RFC 3986 percent-encoding.
pub(crate) const PAIR_HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";

/// RFC 4648 URL-safe base64 alphabet without padding.
pub(crate) const BASE64URL_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
