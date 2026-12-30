/// Prefix for pairing URIs accepted by `peers connect` fallback.
pub(crate) const PREFIX_PAIR_URI_UNIFIED: &str = "euv-agent://";

/// Legacy pairing URI prefix accepted by `peers connect` fallback.
pub(crate) const PREFIX_PAIR_URI_LEGACY: &str = "euv-pair://";

/// Prefix for auto-generated local host pairing tokens when none is configured.
pub(crate) const GENERATED_HOST_TOKEN_PREFIX: &str = "euv-host-";

/// Model source label for local profiles.
pub(crate) const MODEL_SOURCE_LOCAL: &str = "local";

/// Model source label for remote profiles.
pub(crate) const MODEL_SOURCE_REMOTE: &str = "remote";

/// Diagnostic returned when `models remove` cannot find the specified profile.
pub(crate) const ERR_MODEL_PROFILE_NOT_FOUND: &str = "local model profile not found";

/// Diagnostic returned when `models refresh-remote` has no paired peers configured.
pub(crate) const ERR_NO_PAIRED_PEERS: &str = "no paired remote PCs configured";

/// Diagnostic returned when `peers models` cannot resolve a target peer.
pub(crate) const ERR_NO_TARGET_PEER: &str = "no active or paired remote PC selected";

/// Diagnostic returned when `host` fails to initialize the signal runtime.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_HOST_SIGNAL_RUNTIME: &str = "failed to initialize host signal runtime";

/// Notice printed when `peers list` finds zero paired PCs.
pub(crate) const MSG_NO_PAIRED_PEERS: &str = "No paired remote PCs configured.";

/// Notice printed when `peers disconnect` has no active peer.
pub(crate) const MSG_NO_ACTIVE_PEER: &str = "No active remote peer connected.";

/// Notice printed when `peers models` finds zero cached remote models.
pub(crate) const MSG_NO_REMOTE_MODELS: &str = "No remote models cached for this peer.";

/// Notice printed while the local host bridge daemon waits for Ctrl-C.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MSG_HOST_AWAIT_CTRL_C: &str = "Press Ctrl-C to stop the remote peer bridge host.";

/// Notice printed once the local host bridge daemon shuts down cleanly.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MSG_HOST_STOPPED: &str = "Remote peer bridge host stopped cleanly.";

/// Status label for an ETag `304 Not Modified` catalog revalidation.
pub(crate) const LABEL_CATALOG_NOT_MODIFIED: &str = "not_modified";

/// Status label for an ETag `200 OK` catalog update.
pub(crate) const LABEL_CATALOG_UPDATED: &str = "updated";

/// Diagnostic prefix when JSON encoding fails in remote flow handlers.
pub(crate) const ERR_REMOTE_JSON_ENCODE: &str = "failed to encode remote JSON payload";
