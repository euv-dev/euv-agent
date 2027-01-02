use super::*;

/// Active RAM-only ephemeral model forwarding lease tracked on the client for automatic post-turn revocation (NEVER stores plaintext API keys).
#[derive(Clone, Data, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ActiveEphemeralLease {
    /// Unique lease identifier bound into the AEAD envelope and sent to `/api/v1/ephemeral-models/revoke`.
    pub(crate) lease_id: String,
    /// Paired remote PC device identifier hosting the ephemeral RAM lease.
    pub(crate) peer_id: String,
    /// Reachable remote PC bridge endpoint URL used to send revocation requests.
    pub(crate) peer_endpoint: String,
    /// Shared bearer pairing token for authenticating revocation (redacted in `Debug`).
    pub(crate) peer_token: String,
    /// Originating local model profile identifier on this client.
    pub(crate) local_profile_id: String,
    /// Upstream model identifier forwarded on this lease.
    pub(crate) local_model_id: String,
    /// Estimated Unix epoch expiration timestamp in seconds.
    #[get(type(copy))]
    pub(crate) expires_at_epoch_secs: u64,
}

/// Cached ETag-revalidated sanitized remote model catalog entry for a single paired PC.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct RemoteCatalogCacheEntry {
    /// Paired remote PC device identifier.
    pub(crate) peer_id: String,
    /// HTTP ETag value corresponding to `catalog_version` (for example `"3"`).
    pub(crate) etag: String,
    /// Monotonic catalog version counter sent via `If-None-Match` and `?since_version=`.
    #[get(type(copy))]
    pub(crate) catalog_version: u64,
    /// Host PC's currently active remote model profile identifier.
    pub(crate) active_profile_id: String,
    /// Sanitized remote model entries advertised by the host PC (zero secrets).
    pub(crate) models: Vec<RemoteModelCatalogEntry>,
    /// Unix epoch timestamp in seconds when this entry was seeded or revalidated.
    #[get(type(copy))]
    pub(crate) last_refreshed_epoch_secs: u64,
}

/// Configuration parameters required to start the local PC peer bridge listener via [`RemotePeerCoordinator::start_local_host`].
#[derive(Clone, Data, Debug, Default, New)]
pub struct LocalHostStartConfig {
    /// TCP bind address (for example `"127.0.0.1:0"` or `"0.0.0.0:47890"`).
    pub(crate) bind_addr: String,
    /// Shared pairing bearer token authorizing remote clients.
    pub(crate) token: String,
    /// Active host model profile identifier advertised as the default remote model.
    pub(crate) active_model_id: String,
    /// Baseline host execution permission mode.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
}

/// Headless coordinator managing paired remote PCs, ETag model catalog caching, AEAD ephemeral local-model forwarding leases, and optional local peer bridge hosting.
pub struct RemotePeerCoordinator {
    /// Ordered collection of paired remote PC profiles.
    pub(crate) peers: Vec<PairedPcProfile>,
    /// Currently selected active paired remote PC device identifier, if any.
    pub(crate) active_peer_id: Option<String>,
    /// Per-peer ETag-revalidated sanitized remote model catalog cache.
    pub(crate) catalog_cache: BTreeMap<String, RemoteCatalogCacheEntry>,
    /// Active RAM-only ephemeral model leases keyed by conversation thread ID for auto-revocation.
    pub(crate) active_ephemeral_leases: BTreeMap<String, ActiveEphemeralLease>,
    /// Monotonic sequence counter mixed into ephemeral lease IDs and AEAD nonces.
    pub(crate) next_lease_seq: u64,
    /// Active local `PeerBridgeServer` listener handle when acting as a remote host on native targets.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) local_host: Option<PeerBridgeServer>,
    /// Thread-safe fallback active host model profile slot read by incoming remote chat turns.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) host_model_slot: Arc<RwLock<Option<ModelProviderProfile>>>,
    /// Local host device identifier used when building pairing URIs.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) local_host_device_id: String,
    /// Local host display name used when building pairing URIs.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) local_host_device_name: String,
    /// Local host workspace display name used when building pairing URIs.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) local_host_workspace_name: String,
}
