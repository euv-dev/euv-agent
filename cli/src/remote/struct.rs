use super::*;

/// Zero-sized namespace struct providing CLI handlers for `models`, `peers`, and `host` powered by [`AgentSessionController`].
#[derive(Clone, Copy, Debug, Default)]
pub struct CliRemoteFlow;

/// Secret-free JSON projection of a [`PairedPcProfile`] guaranteeing pairing tokens are never emitted to CLI output.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq, Serialize)]
pub(crate) struct SanitizedPeerView {
    /// Stable paired PC device identifier.
    pub(crate) id: String,
    /// Human-readable paired PC display name.
    pub(crate) name: String,
    /// Reachable HTTP/HTTPS bridge endpoint URL.
    pub(crate) endpoint_url: String,
    /// Remote host workspace display name.
    pub(crate) workspace_name: String,
    /// Advertised remote host active model display label.
    pub(crate) model_label: String,
    /// Whether the most recent handshake observed this peer online.
    #[get(type(copy))]
    pub(crate) online: bool,
    /// Whether this peer is currently selected as active.
    #[get(type(copy))]
    pub(crate) is_active: bool,
    /// Count of cached sanitized remote model entries for this peer.
    #[get(type(copy))]
    pub(crate) cached_models_count: usize,
}

/// Structured error response payload emitted in `--json` mode.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RemoteErrorPayload {
    /// Always `false` for error responses.
    pub(crate) ok: bool,
    /// Human-readable diagnostic error message.
    pub(crate) error: String,
}

/// Structured response payload for `models use`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ModelSelectedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Selected model profile identifier.
    pub(crate) profile_id: String,
    /// Model origin (`local` or `remote`).
    pub(crate) source: String,
    /// Optional paired peer identifier when selecting a remote model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) peer_id: Option<String>,
}

/// Structured secret-free response payload for `models add`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ModelAddedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Created or updated profile identifier.
    pub(crate) profile_id: String,
    /// Configured upstream model identifier.
    pub(crate) model_id: String,
    /// Configured wire protocol identifier.
    pub(crate) wire_api: String,
    /// `true` when an API key or env reference was stored in the vault.
    pub(crate) has_api_key: bool,
}

/// Structured response payload for `models remove`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ModelRemovedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Removed profile identifier.
    pub(crate) removed_profile_id: String,
    /// Remaining active profile identifier (empty when none left).
    pub(crate) active_profile_id: String,
}

/// Per-peer revalidation result row for `models refresh-remote`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RemoteRefreshItem {
    /// Paired remote PC device identifier.
    pub(crate) peer_id: String,
    /// ETag status label (`not_modified` or `updated`).
    pub(crate) status: String,
    /// Optional updated catalog version counter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) catalog_version: Option<u64>,
    /// Number of cached remote models for this peer.
    pub(crate) model_count: usize,
}

/// Structured response payload for `models refresh-remote`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct RemoteRefreshPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Ordered per-peer revalidation outcomes.
    pub(crate) refreshed: Vec<RemoteRefreshItem>,
}

/// Structured response payload for `peers list`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PeersListPayload {
    /// Currently active paired peer identifier, if any.
    pub(crate) active_peer_id: Option<String>,
    /// Secret-free paired peer summaries.
    pub(crate) peers: Vec<SanitizedPeerView>,
}

/// Structured response payload for `peers pair`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PeerPairedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Newly paired secret-free peer view.
    pub(crate) peer: SanitizedPeerView,
}

/// Structured response payload for `peers connect`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PeerConnectedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Activated peer identifier.
    pub(crate) active_peer_id: String,
    /// Count of cached sanitized remote models.
    pub(crate) cached_models_count: usize,
}

/// Structured response payload for `peers disconnect`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PeerDisconnectedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Previously active peer identifier when one was connected.
    pub(crate) disconnected_peer_id: Option<String>,
}

/// Structured response payload for `peers models`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct PeerModelsPayload {
    /// Paired remote PC device identifier.
    pub(crate) peer_id: String,
    /// Cached sanitized remote model entries.
    pub(crate) models: Vec<RemoteModelCatalogEntry>,
}

/// Structured response payload for `peers revoke-lease`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LeaseRevokedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Revoked ephemeral lease identifier (empty when none was active).
    pub(crate) lease_id: String,
    /// `true` when the remote host confirmed immediate lease purge.
    pub(crate) revoked: bool,
}

/// Structured startup response payload for `host`.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct HostStartedPayload {
    /// Always `true` on success.
    pub(crate) ok: bool,
    /// Bound HTTP bridge endpoint URL.
    pub(crate) endpoint: String,
    /// Unified `euv-agent://pair?...` pairing URI.
    pub(crate) pairing_uri: String,
    /// Active host model identifier label.
    pub(crate) active_model: String,
    /// Optional Unicode half-block ASCII QR code when `--qr` was enabled.
    pub(crate) qr_ascii: Option<String>,
}
