use super::*;

/// Running local HTTP/JSON peer bridge server allowing PC and Mobile devices to interoperate bidirectionally.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct PeerBridgeServer {
    /// Concrete bound socket address (useful when binding ephemeral port `0`).
    pub(crate) local_addr: SocketAddr,
    /// Shared pairing token required in `X-Agent-Token` when non-empty.
    pub(crate) auth_token: String,
    /// Cooperative shutdown flag observed by the accept loop thread.
    pub(crate) shutdown: Arc<AtomicBool>,
    /// Join handle for the background accept loop thread.
    pub(crate) thread_handle: Option<JoinHandle<()>>,
}

/// WebAssembly stub representing an inactive local TCP bridge host.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default)]
pub struct PeerBridgeServer {
    /// Configured logical bind address label.
    pub(crate) bind_label: String,
}

/// Stateless synchronous HTTP/JSON RPC client connecting PC and Mobile peers bidirectionally.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct PeerBridgeClient {
    /// Target remote peer HTTP base URL (for example `"http://127.0.0.1:47890"`).
    pub(crate) endpoint_url: String,
    /// Shared secret pairing token transmitted via `X-Agent-Token`.
    pub(crate) auth_token: String,
}
