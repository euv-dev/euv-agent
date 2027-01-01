use super::*;

/// Zero-sized namespace for distributed signaling cryptography, REST, and persistence helpers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SignalMeshClient;

/// Thread-safe snapshot of an active [`SignalMeshSession`] readable without blocking the UI thread.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct SignalSessionSnapshot {
    /// Signaling server HTTP/HTTPS base URL.
    pub(crate) server_url: String,
    /// Bound 128-bit network identifier (empty prior to handshake completion).
    pub(crate) network_id: String,
    /// Human-readable network display name.
    pub(crate) network_name: String,
    /// Active network topology mode.
    #[get(type(copy))]
    pub(crate) topology_mode: SignalTopologyMode,
    /// Bound 128-bit local member node identifier.
    pub(crate) node_id: String,
    /// Bound 256-bit local member node secret.
    pub(crate) node_secret: String,
    /// Bound member role inside the network.
    #[get(type(copy))]
    pub(crate) role: SignalNodeRole,
    /// Most recently minted invite code (`XXXX-XXXX`), if available.
    pub(crate) last_join_code: String,
    /// Most recently minted invite secret, if available.
    pub(crate) last_join_secret: String,
    /// Whether the background WebSocket connection is currently live and authenticated.
    #[get(type(copy))]
    pub(crate) connected: bool,
    /// Latest live topology graph received from the signaling server.
    pub(crate) topology: Option<SignalTopologySnapshot>,
    /// Most recent transport or protocol error message, if any.
    pub(crate) last_error: String,
}

/// Live background WebSocket session connecting this device to a `commerce-suite` `euv-signal/v2` network.
#[cfg(not(target_arch = "wasm32"))]
pub struct SignalMeshSession {
    /// Outbound command sender delivering [`SignalClientMessage`] frames to the worker thread.
    pub(crate) cmd_tx: Sender<SignalClientMessage>,
    /// Inbound event receiver drained non-blockingly by the host app.
    pub(crate) event_rx: Receiver<SignalClientEvent>,
    /// Shared latest session snapshot updated atomically by the background worker.
    pub(crate) state: Arc<Mutex<SignalSessionSnapshot>>,
    /// Cooperative shutdown flag observed by the background WebSocket worker.
    pub(crate) shutdown: Arc<AtomicBool>,
    /// Background worker thread handle joined on explicit `stop()`.
    pub(crate) worker: Option<JoinHandle<()>>,
}

/// WebAssembly placeholder handle for [`SignalMeshSession`] (browser WebSocket runs via `web_runtime`).
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default)]
pub struct SignalMeshSession {
    /// Latest snapshot mirrored from the browser WebSocket bridge.
    pub(crate) state: SignalSessionSnapshot,
}

/// Parsed WebSocket target URL components `(is_tls, host, port, path_and_query)`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) struct ParsedWsUrl {
    /// `true` for `wss://`, `false` for `ws://`.
    pub(crate) is_tls: bool,
    /// Target DNS host or IP literal.
    pub(crate) host: String,
    /// Target TCP port.
    pub(crate) port: u16,
    /// Request path and optional query string starting with `/`.
    pub(crate) path: String,
}

/// Cursor-indexed WebSocket receive buffer amortizing compaction instead of draining per frame.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Default)]
pub(crate) struct WsRxBuffer {
    /// Backing receive byte storage.
    pub(crate) data: Vec<u8>,
    /// Start index of the unread byte slice inside `data`.
    pub(crate) cursor: usize,
}
