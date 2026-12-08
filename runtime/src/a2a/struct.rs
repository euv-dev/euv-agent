use super::*;

/// Thread-safe in-memory task store backing the local A2A server (zero `std::sync::Mutex`).
#[derive(Clone, Debug, Default)]
pub struct A2aTaskStore {
    /// Synchronized map from task identifier to its latest [`A2aTask`] snapshot.
    pub(crate) tasks: Arc<RwLock<BTreeMap<String, A2aTask>>>,
}

/// Thread-safe persistent registry of remote A2A peers and local server config (`~/.euv-agent/a2a_peers.json`).
#[derive(Clone, Debug)]
pub struct A2aPeerRegistry {
    /// Shared backing filesystem path for atomic JSON persistence.
    pub(crate) path: Arc<RwLock<PathBuf>>,
    /// Synchronized persistent peer and server store (zero `std::sync::Mutex`).
    pub(crate) store: Arc<RwLock<A2aPeerStore>>,
}

/// Live local HTTP + JSON-RPC 2.0 + SSE A2A server handle with cooperative stop and automatic `Drop` cleanup.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct A2aServerHandle {
    /// Concrete local socket address bound by the TCP listener.
    pub(crate) local_addr: SocketAddr,
    /// Shared task store recording every task accepted by this A2A server.
    pub(crate) task_store: A2aTaskStore,
    /// Cooperative shutdown flag observed by the accept loop thread.
    pub(crate) shutdown: Arc<AtomicBool>,
    /// Join handle for the background accept loop thread.
    pub(crate) thread_handle: Option<JoinHandle<()>>,
}

/// WebAssembly stub representing an inactive local A2A server handle.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default)]
pub struct A2aServerHandle {
    /// Logical bind address label on WebAssembly.
    pub(crate) bind_label: String,
    /// Shared empty task store stub.
    pub(crate) task_store: A2aTaskStore,
}
