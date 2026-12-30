/// Wire schema version for [`EncryptedEphemeralModelEnvelope`].
pub const EPHEMERAL_ENVELOPE_VERSION: u8 = 1;

/// Default lease lifetime in seconds for host-side RAM-only ephemeral model forwarding (`120s`).
pub const EPHEMERAL_DEFAULT_TTL_SECS: u64 = 120;

/// Minimum allowed lease lifetime in seconds for ephemeral model forwarding (`10s`).
pub const EPHEMERAL_MIN_TTL_SECS: u64 = 10;

/// Maximum allowed lease lifetime in seconds for ephemeral model forwarding (`600s`).
pub const EPHEMERAL_MAX_TTL_SECS: u64 = 600;

/// Synthetic profile identifier prefix marking RAM-only ephemeral model profiles (`__ephemeral_<lease_id>`).
pub const EPHEMERAL_PROFILE_ID_PREFIX: &str = "__ephemeral_";

/// Canonical redaction placeholder emitted by custom `Debug` implementations and error scrubbers.
pub const SECRET_REDACTED_PLACEHOLDER: &str = "[REDACTED]";

/// Error returned when encrypting or decrypting an ephemeral model envelope with an empty bridge auth token.
pub const ERR_EPHEMERAL_AUTH_REQUIRED: &str =
    "ephemeral model forwarding requires non-empty bridge auth token";

/// Error returned when encrypting an ephemeral model envelope with an empty lease identifier.
pub const ERR_EPHEMERAL_EMPTY_LEASE_ID: &str = "ephemeral model lease_id must not be empty";

/// Error returned when an ephemeral model envelope declares an unsupported wire schema version.
pub const ERR_EPHEMERAL_UNSUPPORTED_VERSION: &str = "unsupported ephemeral model envelope version";

/// Error returned when an ephemeral model envelope nonce does not decode to 12 bytes.
pub const ERR_EPHEMERAL_INVALID_NONCE: &str =
    "invalid ephemeral envelope nonce length; expected 12 bytes";

/// Error returned when an ephemeral model envelope MAC tag does not decode to 32 bytes.
pub const ERR_EPHEMERAL_INVALID_TAG: &str =
    "invalid ephemeral envelope tag length; expected 32 bytes";

/// Error returned when constant-time HMAC-SHA256 verification fails on an ephemeral model envelope.
pub const ERR_EPHEMERAL_AUTH_FAILED: &str = "ephemeral envelope authentication failed";

/// Error returned when HKDF-SHA256 expansion requests more than `255 * 32` bytes.
pub const ERR_HKDF_OUTPUT_TOO_LONG: &str = "HKDF-SHA256 output length exceeds 255 hash blocks";

/// Lowercase header name substring markers classified as secret credentials across redaction and vaulting.
pub const SENSITIVE_HEADER_MARKERS: &[&str] = &[
    "authorization",
    "api-key",
    "apikey",
    "token",
    "secret",
    "cookie",
    "key",
];

/// SHA-256 input block size in bytes (FIPS 180-4).
pub(crate) const SHA256_BLOCK_LEN: usize = 64;

/// SHA-256 digest length in bytes (FIPS 180-4).
pub(crate) const SHA256_DIGEST_LEN: usize = 32;

/// Maximum HKDF-SHA256 output length in bytes (RFC 5869 Section 2.3).
pub(crate) const HKDF_MAX_OUTPUT_LEN: usize = 255 * SHA256_DIGEST_LEN;

/// ChaCha20 keystream block size in bytes (RFC 8439 Section 2.3).
pub(crate) const CHACHA20_BLOCK_LEN: usize = 64;

/// ChaCha20 nonce length in bytes (RFC 8439 Section 2.3).
pub(crate) const CHACHA20_NONCE_LEN: usize = 12;

/// Initial block counter used for ChaCha20 payload encryption (RFC 8439 Section 2.4).
pub(crate) const CHACHA20_INITIAL_COUNTER: u32 = 1;

/// HMAC inner pad XOR constant byte (RFC 2104).
pub(crate) const HMAC_IPAD_BYTE: u8 = 0x36;

/// HMAC outer pad XOR constant byte (RFC 2104).
pub(crate) const HMAC_OPAD_BYTE: u8 = 0x5c;

/// Domain-separation salt prefix mixed with the per-envelope nonce during HKDF-SHA256 extraction.
pub(crate) const EPHEMERAL_SALT_PREFIX: &[u8] = b"euv-agent-ephemeral-model-v1:";

/// Domain-separation info label used during HKDF-SHA256 expansion into `(enc_key, mac_key)`.
pub(crate) const EPHEMERAL_HKDF_INFO: &[u8] = b"euv-agent/ephemeral-model/v1/chacha20-hmac-sha256";

/// FIPS 180-4 SHA-256 initial hash constants `H0..H7`.
pub(crate) const SHA256_INIT_STATE: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

/// FIPS 180-4 SHA-256 round constants `K[0..64]`.
pub(crate) const SHA256_ROUND_K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// RFC 8439 ChaCha20 constant words (`"expand 32-byte k"` in little-endian).
pub(crate) const CHACHA20_SIGMA: [u32; 4] = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];

/// Standalone sensitive header token matched on hyphen/underscore boundaries (for example `X-Canary-Auth`).
pub(crate) const SENSITIVE_HEADER_AUTH_TOKEN: &str = "auth";

/// Vault secret identifier infix for redacted custom model headers (`model.<id>.header.<key>`).
pub(crate) const MODEL_HEADER_SECRET_SEGMENT: &str = ".header.";

/// Fallback header slug used when a custom header key normalizes to empty.
pub(crate) const MODEL_HEADER_FALLBACK_KEY: &str = "header";

/// Fallback display label assigned to an ephemeral model profile when `model_id` is empty.
pub(crate) const EPHEMERAL_FALLBACK_DISPLAY_NAME: &str = "Ephemeral Model";

/// Debug struct label for [`ModelProviderProfile`].
pub(crate) const DBG_STRUCT_MODEL_PROFILE: &str = "ModelProviderProfile";

/// Debug struct label for [`SecretVaultStore`].
pub(crate) const DBG_STRUCT_SECRET_VAULT: &str = "SecretVaultStore";

/// Debug struct label for [`FullConfigTransferEnvelope`].
pub(crate) const DBG_STRUCT_FULL_CONFIG_ENVELOPE: &str = "FullConfigTransferEnvelope";

/// Debug struct label for [`PairedPcProfile`].
pub(crate) const DBG_STRUCT_PAIRED_PC_PROFILE: &str = "PairedPcProfile";

/// Debug struct label for [`EphemeralModelForwardPayload`].
pub(crate) const DBG_STRUCT_EPHEMERAL_PAYLOAD: &str = "EphemeralModelForwardPayload";

/// Debug struct label for [`EncryptedEphemeralModelEnvelope`].
pub(crate) const DBG_STRUCT_ENCRYPTED_ENVELOPE: &str = "EncryptedEphemeralModelEnvelope";

/// Debug struct label for [`RemoteChatStreamRequest`].
pub(crate) const DBG_STRUCT_REMOTE_CHAT_REQ: &str = "RemoteChatStreamRequest";

/// Debug variant label for [`RemoteChatModelSelection::RemoteDefault`].
pub(crate) const DBG_VARIANT_REMOTE_DEFAULT: &str = "RemoteDefault";

/// Debug variant label for [`RemoteChatModelSelection::RemoteProfile`].
pub(crate) const DBG_VARIANT_REMOTE_PROFILE: &str = "RemoteProfile";

/// Debug variant label for [`RemoteChatModelSelection::EphemeralForwarded`].
pub(crate) const DBG_VARIANT_EPHEMERAL_FORWARDED: &str = "EphemeralForwarded";

/// Debug field name `version`.
pub(crate) const DBG_FIELD_VERSION: &str = "version";

/// Debug field name `secrets`.
pub(crate) const DBG_FIELD_SECRETS: &str = "secrets";

/// Debug field name `schema_version`.
pub(crate) const DBG_FIELD_SCHEMA_VERSION: &str = "schema_version";

/// Debug field name `exported_at`.
pub(crate) const DBG_FIELD_EXPORTED_AT: &str = "exported_at";

/// Debug field name `source_device`.
pub(crate) const DBG_FIELD_SOURCE_DEVICE: &str = "source_device";

/// Debug field name `models`.
pub(crate) const DBG_FIELD_MODELS: &str = "models";

/// Debug field name `schedules_count`.
pub(crate) const DBG_FIELD_SCHEDULES_COUNT: &str = "schedules_count";

/// Debug field name `paired_pcs`.
pub(crate) const DBG_FIELD_PAIRED_PCS: &str = "paired_pcs";

/// Debug field name `permission_mode`.
pub(crate) const DBG_FIELD_PERMISSION_MODE: &str = "permission_mode";

/// Debug field name `a2a_peers_count`.
pub(crate) const DBG_FIELD_A2A_PEERS_COUNT: &str = "a2a_peers_count";

/// Debug field name `mcp_servers_count`.
pub(crate) const DBG_FIELD_MCP_SERVERS_COUNT: &str = "mcp_servers_count";

/// Debug field name `endpoint_url`.
pub(crate) const DBG_FIELD_ENDPOINT_URL: &str = "endpoint_url";

/// Debug field name `token`.
pub(crate) const DBG_FIELD_TOKEN: &str = "token";

/// Debug field name `workspace_name`.
pub(crate) const DBG_FIELD_WORKSPACE_NAME: &str = "workspace_name";

/// Debug field name `model_label`.
pub(crate) const DBG_FIELD_MODEL_LABEL: &str = "model_label";

/// Debug field name `paired_at_epoch_secs`.
pub(crate) const DBG_FIELD_PAIRED_AT: &str = "paired_at_epoch_secs";

/// Debug field name `last_seen_epoch_secs`.
pub(crate) const DBG_FIELD_LAST_SEEN: &str = "last_seen_epoch_secs";

/// Debug field name `online`.
pub(crate) const DBG_FIELD_ONLINE: &str = "online";

/// Debug field name `lease_id`.
pub(crate) const DBG_FIELD_LEASE_ID: &str = "lease_id";

/// Debug field name `ttl_secs`.
pub(crate) const DBG_FIELD_TTL_SECS: &str = "ttl_secs";

/// Debug field name `payload`.
pub(crate) const DBG_FIELD_PAYLOAD: &str = "payload";

/// Debug field name `profile_id`.
pub(crate) const DBG_FIELD_PROFILE_ID: &str = "profile_id";

/// Debug field name `envelope`.
pub(crate) const DBG_FIELD_ENVELOPE: &str = "envelope";

/// Debug field name `thread_id`.
pub(crate) const DBG_FIELD_THREAD_ID: &str = "thread_id";

/// Debug field name `messages_count`.
pub(crate) const DBG_FIELD_MESSAGES_COUNT: &str = "messages_count";

/// Debug field name `has_custom_system_persona`.
pub(crate) const DBG_FIELD_HAS_PERSONA: &str = "has_custom_system_persona";

/// Debug field name `occupancy_pct`.
pub(crate) const DBG_FIELD_OCCUPANCY_PCT: &str = "occupancy_pct";

/// Debug field name `compact_threshold_pct`.
pub(crate) const DBG_FIELD_COMPACT_THRESHOLD_PCT: &str = "compact_threshold_pct";

/// Debug field name `model_selection`.
pub(crate) const DBG_FIELD_MODEL_SELECTION: &str = "model_selection";
