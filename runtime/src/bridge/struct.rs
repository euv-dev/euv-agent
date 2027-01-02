use super::*;

/// Resolved per-turn model profile supplied by [`PeerBridgeServer`] to its [`RemoteChatExecutor`].
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct ResolvedRemoteChatModel {
    /// Resolved provider profile used for this turn (zeroized on drop when `is_ephemeral` is `true`).
    pub(crate) profile: ModelProviderProfile,
    /// `true` when this profile was decrypted from a RAM-only ephemeral envelope rather than loaded from host config.
    #[get(type(copy))]
    pub(crate) is_ephemeral: bool,
    /// Concise human-readable model label for diagnostics and mirror headers.
    pub(crate) display_label: String,
}

/// RAM-only ephemeral model lease stored in [`EphemeralModelVault`] until turn completion, revocation, or TTL expiry.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct EphemeralModelLease {
    /// Decrypted ephemeral payload (automatically zeroized on drop).
    pub(crate) payload: EphemeralModelForwardPayload,
    /// Monotonic expiration instant enforcing hard lease TTL bounds.
    pub(crate) expires_at: Instant,
}

/// Host-side RAM-only vault storing active ephemeral forwarded model leases with zero disk persistence.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Default)]
pub(crate) struct EphemeralModelVault {
    /// Concurrent lease table keyed by `lease_id`.
    pub(crate) leases: Arc<RwLock<HashMap<String, EphemeralModelLease>>>,
}

/// RAII drop guard revoking and zeroizing an active ephemeral lease on normal exit, cancellation, disconnect, or panic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct EphemeralLeaseGuard {
    /// Shared host ephemeral model vault handle.
    pub(crate) vault: EphemeralModelVault,
    /// Active lease identifier to purge on drop.
    pub(crate) lease_id: String,
}

/// Zeroizing collection of ephemeral secret strings scrubbed from outbound SSE error messages.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct SecretScrubber {
    /// Non-empty API key and sensitive header values extracted from the active ephemeral lease.
    pub(crate) secrets: Vec<String>,
}

/// Host-side configured model catalog separating sanitized public entries from internal host profiles.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Default)]
pub(crate) struct HostModelCatalogState {
    /// Monotonic version incremented whenever the advertised sanitized catalog changes.
    pub(crate) catalog_version: u64,
    /// Active host profile identifier.
    pub(crate) active_profile_id: String,
    /// Sanitized public model entries served on `GET /api/v1/models`, `POST /api/v1/pair/claim`, and `GET /api/v1/remote/state`.
    pub(crate) entries: Vec<RemoteModelCatalogEntry>,
    /// Internal host profiles resolved on `RemoteProfile { profile_id }` turns (never contains ephemeral leases or exported via catalog APIs).
    pub(crate) profiles_by_id: HashMap<String, ModelProviderProfile>,
    /// Unix epoch timestamp in milliseconds when `catalog_version` was last updated.
    pub(crate) updated_at_ms: u64,
}

/// Shared immutable/lock-guarded runtime context cloned into each accepted bridge worker thread.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub(crate) struct BridgeRuntimeContext {
    /// Unified runtime engine servicing RPC and workspace metadata requests.
    pub(crate) engine: AgentRuntimeEngine,
    /// Shared pairing secret token required via `Authorization: Bearer` or `X-Agent-Token`.
    pub(crate) auth_token: String,
    /// Optional pluggable PC chat stream executor callback.
    pub(crate) chat_executor: Arc<RwLock<Option<RemoteChatExecutor>>>,
    /// Optional pluggable full-config exporter callback for `GET /api/v1/config/export`.
    pub(crate) config_exporter: Arc<RwLock<Option<RemoteConfigExporter>>>,
    /// Dynamic active LLM model display label reported by `POST /api/v1/pair/claim`.
    pub(crate) active_model_label: Arc<RwLock<String>>,
    /// Active remote turn cancellation flags indexed by `thread_id`.
    pub(crate) active_cancels: ActiveCancelMap,
    /// Host-side sanitized remote model catalog and internal configured profile map.
    pub(crate) model_catalog: Arc<RwLock<HostModelCatalogState>>,
    /// RAM-only ephemeral forwarded model lease vault.
    pub(crate) ephemeral_vault: EphemeralModelVault,
}

/// Running local HTTP/JSON/SSE peer bridge server allowing PC and Mobile devices to interoperate bidirectionally.
#[cfg(not(target_arch = "wasm32"))]
pub struct PeerBridgeServer {
    /// Concrete bound socket address (useful when binding ephemeral port `0`).
    pub(crate) local_addr: SocketAddr,
    /// Shared pairing token required in `Authorization: Bearer` or `X-Agent-Token` when non-empty.
    pub(crate) auth_token: String,
    /// Cooperative shutdown flag observed by the accept loop thread.
    pub(crate) shutdown: Arc<AtomicBool>,
    /// Join handle for the background accept loop thread.
    pub(crate) thread_handle: Option<JoinHandle<()>>,
    /// Optional pluggable PC chat stream executor wired for `POST /api/v1/chat/stream`.
    pub(crate) chat_executor: Arc<RwLock<Option<RemoteChatExecutor>>>,
    /// Optional pluggable full-config exporter wired for `GET /api/v1/config/export`.
    pub(crate) config_exporter: Arc<RwLock<Option<RemoteConfigExporter>>>,
    /// Active PC model label reported by `POST /api/v1/pair/claim`.
    pub(crate) active_model_label: Arc<RwLock<String>>,
    /// Active remote chat cancellation map keyed by `thread_id`.
    pub(crate) active_cancels: ActiveCancelMap,
    /// Host-side sanitized remote model catalog and internal configured profile map.
    pub(crate) model_catalog: Arc<RwLock<HostModelCatalogState>>,
    /// RAM-only ephemeral forwarded model lease vault.
    pub(crate) ephemeral_vault: EphemeralModelVault,
}

/// WebAssembly stub representing an inactive local TCP bridge host.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default)]
pub struct PeerBridgeServer {
    /// Configured logical bind address label.
    pub(crate) bind_label: String,
    /// Configured pairing token label.
    pub(crate) auth_token: String,
}

/// Stateless synchronous HTTP/JSON/SSE peer client connecting Mobile and PC peers bidirectionally.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct PeerBridgeClient {
    /// Target remote peer HTTP base URL (for example `"http://127.0.0.1:47890"`).
    pub(crate) endpoint_url: String,
    /// Shared secret pairing token transmitted via `Authorization: Bearer` and `X-Agent-Token`.
    pub(crate) auth_token: String,
}

/// Cached remote model catalog entry paired with its last validation timestamp.
#[derive(Clone, Debug)]
pub(crate) struct RemoteModelCatalogCacheEntry {
    /// Cached sanitized catalog snapshot returned by the paired PC.
    pub(crate) response: RemoteModelCatalogResponse,
    /// Monotonic refresh timestamp on native targets.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fetched_at: Instant,
    /// Wall-clock refresh timestamp in milliseconds on WebAssembly targets.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fetched_at_ms: u64,
}

/// Client-side TTL cache storing sanitized remote model catalogs keyed by paired `pc_id`.
#[derive(Clone, Debug)]
pub struct RemoteModelCatalogCache {
    /// Cache freshness duration before [`Self::needs_refresh`] prompts revalidation (`30s` default).
    pub(crate) ttl: Duration,
    /// Cached catalog entries keyed by paired PC device identifier.
    pub(crate) entries: HashMap<String, RemoteModelCatalogCacheEntry>,
}
