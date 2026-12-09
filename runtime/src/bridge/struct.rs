use super::*;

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
