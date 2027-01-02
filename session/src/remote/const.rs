/// Default ephemeral model forwarding RAM lease TTL in seconds (`120s`).
pub const DEFAULT_EPHEMERAL_LEASE_TTL_SECS: u64 = 120;

/// Default local host bind address when none is specified by `/host`.
pub const DEFAULT_LOCAL_HOST_BIND_ADDR: &str = "127.0.0.1:47890";

/// Prefix for locally minted ephemeral model lease identifiers.
pub(crate) const EPHEMERAL_LEASE_ID_PREFIX: &str = "eph-";

/// Domain-separation prefix mixed into SHA-256 nonce derivation for AEAD ephemeral envelopes.
pub(crate) const EPHEMERAL_NONCE_DOMAIN: &str = "euv-agent-session/ephemeral-nonce/v1";

/// Debug struct name for [`ActiveEphemeralLease`].
pub(crate) const DBG_ACTIVE_EPHEMERAL_LEASE: &str = "ActiveEphemeralLease";

/// Debug field name `lease_id`.
pub(crate) const DBG_FIELD_LEASE_ID: &str = "lease_id";

/// Debug field name `peer_id`.
pub(crate) const DBG_FIELD_PEER_ID: &str = "peer_id";

/// Debug field name `peer_endpoint`.
pub(crate) const DBG_FIELD_PEER_ENDPOINT: &str = "peer_endpoint";

/// Debug field name `peer_token`.
pub(crate) const DBG_FIELD_PEER_TOKEN: &str = "peer_token";

/// Debug field name `local_profile_id`.
pub(crate) const DBG_FIELD_LOCAL_PROFILE_ID: &str = "local_profile_id";

/// Debug field name `local_model_id`.
pub(crate) const DBG_FIELD_LOCAL_MODEL_ID: &str = "local_model_id";

/// Debug field name `expires_at_epoch_secs`.
pub(crate) const DBG_FIELD_EXPIRES_AT: &str = "expires_at_epoch_secs";

/// Redaction placeholder emitted in `Debug` output for sensitive tokens.
pub(crate) const REMOTE_REDACTED_MASK: &str = "[REDACTED]";

/// Default main agent coordination role name passed to remote host turns.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const REMOTE_HOST_MAIN_ROLE: &str = "coordinator";

/// Diagnostic returned when a host bridge has no active model profile configured.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_REMOTE_HOST_NO_MODEL: &str =
    "Remote host has no active model profile configured";

/// Diagnostic returned when pairing URI is not a remote-control pairing payload.
pub(crate) const ERR_EXPECTED_PAIRING_URI: &str = "Input is not a valid remote-control pairing URI";

/// Diagnostic returned when local host hosting is attempted on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_WASM_HOST_UNSUPPORTED: &str =
    "Local peer host TCP server is unavailable on WebAssembly targets";

/// Diagnostic returned when synchronous remote HTTP calls are attempted on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_WASM_REMOTE_IO_UNSUPPORTED: &str =
    "Synchronous remote peer HTTP calls are unavailable on WebAssembly targets";
