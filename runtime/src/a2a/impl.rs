use super::*;

/// Thread-safe CRUD operations for [`A2aTaskStore`].
impl A2aTaskStore {
    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, BTreeMap<String, A2aTask>>` - Shared read guard.
    fn read_tasks(&self) -> RwLockReadGuard<'_, BTreeMap<String, A2aTask>> {
        let Self { tasks } = self;
        safe_rwlock_read(tasks)
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, BTreeMap<String, A2aTask>>` - Exclusive write guard.
    fn write_tasks(&self) -> RwLockWriteGuard<'_, BTreeMap<String, A2aTask>> {
        let Self { tasks } = self;
        safe_rwlock_write(tasks)
    }

    /// Inserts or replaces a task snapshot keyed by its task ID.
    ///
    /// # Arguments
    ///
    /// - `A2aTask` - Task snapshot to persist in memory.
    pub fn upsert_task(&self, task: A2aTask) {
        let key: String = task.get_id().clone();
        let mut guard: RwLockWriteGuard<'_, BTreeMap<String, A2aTask>> = self.write_tasks();
        let _: Option<A2aTask> = guard.insert(key, task);
    }

    /// Looks up a task snapshot by `task_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Task identifier.
    ///
    /// # Returns
    ///
    /// - `Option<A2aTask>` - Cloned task snapshot when found.
    #[must_use]
    pub fn get_task(&self, task_id: &str) -> Option<A2aTask> {
        let guard: RwLockReadGuard<'_, BTreeMap<String, A2aTask>> = self.read_tasks();
        guard.get(task_id).cloned()
    }

    /// Lists all tasks currently tracked by this store in deterministic ID order.
    ///
    /// # Returns
    ///
    /// - `Vec<A2aTask>` - Ordered list of stored tasks.
    #[must_use]
    pub fn list_tasks(&self) -> Vec<A2aTask> {
        let guard: RwLockReadGuard<'_, BTreeMap<String, A2aTask>> = self.read_tasks();
        guard.values().cloned().collect()
    }

    /// Transitions a non-terminal task to [`A2aTaskState::Canceled`] and returns the updated snapshot.
    ///
    /// # Arguments
    ///
    /// - `&str` - Task identifier to cancel.
    /// - `String` - Timestamp recorded on the canceled status.
    ///
    /// # Returns
    ///
    /// - `Result<A2aTask, (i32, String)>` - Updated canceled task or `(jsonrpc_code, error_message)`.
    pub fn cancel_task(&self, task_id: &str, timestamp: String) -> Result<A2aTask, (i32, String)> {
        let mut guard: RwLockWriteGuard<'_, BTreeMap<String, A2aTask>> = self.write_tasks();
        let Some(task) = guard.get_mut(task_id) else {
            return Err((
                A2A_RPC_ERR_TASK_NOT_FOUND,
                format!("task `{task_id}` not found"),
            ));
        };
        if task.get_status().get_state().is_terminal() {
            return Err((
                A2A_RPC_ERR_TASK_NOT_CANCELABLE,
                format!(
                    "task `{task_id}` is already `{}`",
                    task.get_status().get_state().as_str()
                ),
            ));
        }
        let canceled_status: A2aTaskStatus =
            A2aTaskStatus::create(A2aTaskState::Canceled, None, timestamp);
        let _: &mut A2aTask = task.set_status(canceled_status);
        Ok(task.clone())
    }

    /// Returns the total number of tracked tasks.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stored tasks.
    #[must_use]
    pub fn count(&self) -> usize {
        let guard: RwLockReadGuard<'_, BTreeMap<String, A2aTask>> = self.read_tasks();
        guard.len()
    }
}

/// Persistent A2A peer and server configuration registry operations for [`A2aPeerRegistry`].
impl A2aPeerRegistry {
    /// Opens or initializes an [`A2aPeerRegistry`] persisted at `path`.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Destination JSON path (`~/.euv-agent/a2a_peers.json`).
    ///
    /// # Returns
    ///
    /// - `Self` - Loaded or default registry handle.
    #[must_use]
    pub fn open(path: PathBuf) -> Self {
        let loaded: A2aPeerStore = load_a2a_peer_store(&path);
        Self {
            path: Arc::new(RwLock::new(path)),
            store: Arc::new(RwLock::new(loaded)),
        }
    }

    /// Opens the default user-level A2A peer registry (`~/.euv-agent/a2a_peers.json`).
    ///
    /// # Returns
    ///
    /// - `Self` - Default user registry handle.
    #[must_use]
    pub fn open_default() -> Self {
        Self::open(default_a2a_peers_path())
    }

    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, A2aPeerStore>` - Shared read guard.
    fn read_store(&self) -> RwLockReadGuard<'_, A2aPeerStore> {
        let Self { store, .. } = self;
        safe_rwlock_read(store)
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, A2aPeerStore>` - Exclusive write guard.
    fn write_store(&self) -> RwLockWriteGuard<'_, A2aPeerStore> {
        let Self { store, .. } = self;
        safe_rwlock_write(store)
    }

    /// Returns the filesystem path backing this registry.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Backing JSON file path.
    #[must_use]
    pub fn path(&self) -> PathBuf {
        let Self { path, .. } = self;
        try_safe_rwlock_read(path)
            .map(|guard: RwLockReadGuard<'_, PathBuf>| guard.clone())
            .unwrap_or_default()
    }

    /// Rebinds this registry to `new_path` across all cloned handles and reloads persisted peers and server settings from disk.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Relocated `a2a_peers.json` file path.
    ///
    /// # Returns
    ///
    /// - `A2aPeerStore` - Reloaded A2A peer and server configuration store.
    pub fn rebind_and_reload(&self, new_path: PathBuf) -> A2aPeerStore {
        let loaded: A2aPeerStore = load_a2a_peer_store(&new_path);
        {
            let Self { path, .. } = self;
            if let Some(mut pguard) = try_safe_rwlock_write(path) {
                *pguard = new_path;
            }
        }
        let mut guard: RwLockWriteGuard<'_, A2aPeerStore> = self.write_store();
        *guard = loaded.clone();
        loaded
    }

    /// Returns a cloned snapshot of all registered remote A2A peers.
    ///
    /// # Returns
    ///
    /// - `Vec<A2aPeerProfile>` - Ordered list of registered peers.
    #[must_use]
    pub fn list_peers(&self) -> Vec<A2aPeerProfile> {
        let guard: RwLockReadGuard<'_, A2aPeerStore> = self.read_store();
        guard.get_peers().clone()
    }

    /// Finds a registered peer by case-insensitive `id`, `name`, or normalized `url`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Peer identifier, display name, or URL.
    ///
    /// # Returns
    ///
    /// - `Option<A2aPeerProfile>` - Matching peer profile when registered.
    #[must_use]
    pub fn find_peer(&self, query: &str) -> Option<A2aPeerProfile> {
        let needle: String = query.trim().trim_end_matches('/').to_ascii_lowercase();
        if needle.is_empty() {
            return None;
        }
        let guard: RwLockReadGuard<'_, A2aPeerStore> = self.read_store();
        guard
            .get_peers()
            .iter()
            .find(|peer: &&A2aPeerProfile| {
                peer.get_id().eq_ignore_ascii_case(&needle)
                    || peer.get_name().eq_ignore_ascii_case(&needle)
                    || peer
                        .get_url()
                        .trim()
                        .trim_end_matches('/')
                        .eq_ignore_ascii_case(&needle)
            })
            .cloned()
    }

    /// Inserts or updates a remote peer profile by `id` (or matching URL) and persists atomically to disk.
    ///
    /// # Arguments
    ///
    /// - `A2aPeerProfile` - Peer profile to save.
    ///
    /// # Returns
    ///
    /// - `Result<A2aPeerProfile, String>` - Saved normalized peer profile or persistence error.
    pub fn upsert_peer(&self, mut profile: A2aPeerProfile) -> Result<A2aPeerProfile, String> {
        let clean_url: String = normalize_a2a_url(profile.get_url())?;
        let clean_name: String = if profile.get_name().trim().is_empty() {
            profile
                .try_get_card()
                .map(|c: &A2aAgentCard| c.get_name().trim().to_string())
                .filter(|s: &String| !s.is_empty())
                .unwrap_or_else(|| clean_url.clone())
        } else {
            profile.get_name().trim().to_string()
        };
        let clean_id: String = if profile.get_id().trim().is_empty() {
            slugify_a2a_peer_id(&clean_name)
        } else {
            slugify_a2a_peer_id(profile.get_id())
        };
        let _: &mut A2aPeerProfile = profile
            .set_id(clean_id)
            .set_name(clean_name)
            .set_url(clean_url);
        let snapshot: A2aPeerStore = {
            let mut guard: RwLockWriteGuard<'_, A2aPeerStore> = self.write_store();
            let peers: &mut Vec<A2aPeerProfile> = guard.get_mut_peers();
            if let Some(existing) = peers.iter_mut().find(|item: &&mut A2aPeerProfile| {
                item.get_id().eq_ignore_ascii_case(profile.get_id())
                    || item.get_url().eq_ignore_ascii_case(profile.get_url())
            }) {
                *existing = profile.clone();
            } else {
                peers.push(profile.clone());
            }
            guard.clone()
        };
        let target: PathBuf = self.path();
        save_a2a_peer_store(&target, &snapshot)?;
        Ok(profile)
    }

    /// Removes a peer matching `id_or_name` and persists the updated registry atomically.
    ///
    /// # Arguments
    ///
    /// - `&str` - Peer ID, display name, or URL to remove.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - `Ok(true)` if a peer was removed, `Ok(false)` if not found.
    pub fn remove_peer(&self, id_or_name: &str) -> Result<bool, String> {
        let needle: String = id_or_name.trim().trim_end_matches('/').to_ascii_lowercase();
        let (removed, snapshot): (bool, A2aPeerStore) = {
            let mut guard: RwLockWriteGuard<'_, A2aPeerStore> = self.write_store();
            let before: usize = guard.get_peers().len();
            guard.get_mut_peers().retain(|peer: &A2aPeerProfile| {
                !(peer.get_id().eq_ignore_ascii_case(&needle)
                    || peer.get_name().eq_ignore_ascii_case(&needle)
                    || peer
                        .get_url()
                        .trim()
                        .trim_end_matches('/')
                        .eq_ignore_ascii_case(&needle))
            });
            let changed: bool = guard.get_peers().len() < before;
            (changed, guard.clone())
        };
        if removed {
            let target: PathBuf = self.path();
            save_a2a_peer_store(&target, &snapshot)?;
        }
        Ok(removed)
    }

    /// Returns the persisted local [`A2aServerConfig`].
    ///
    /// # Returns
    ///
    /// - `A2aServerConfig` - Cloned server configuration.
    #[must_use]
    pub fn server_config(&self) -> A2aServerConfig {
        let guard: RwLockReadGuard<'_, A2aPeerStore> = self.read_store();
        guard.get_server().clone()
    }

    /// Updates and persists the local [`A2aServerConfig`].
    ///
    /// # Arguments
    ///
    /// - `A2aServerConfig` - Updated local server configuration.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on successful persistence.
    pub fn set_server_config(&self, config: A2aServerConfig) -> Result<(), String> {
        let snapshot: A2aPeerStore = {
            let mut guard: RwLockWriteGuard<'_, A2aPeerStore> = self.write_store();
            let _: &mut A2aPeerStore = guard.set_server(config);
            guard.clone()
        };
        let target: PathBuf = self.path();
        save_a2a_peer_store(&target, &snapshot)
    }
}

/// Lifecycle accessors and cooperative shutdown for native [`A2aServerHandle`].
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`A2aServerHandle`].
impl A2aServerHandle {
    /// Returns the concrete bound socket address of the local A2A server.
    ///
    /// # Returns
    ///
    /// - `SocketAddr` - Bound local socket address.
    #[must_use]
    pub fn bound_addr(&self) -> SocketAddr {
        let Self { local_addr, .. } = self;
        *local_addr
    }

    /// Returns the base HTTP origin URL (`http://host:port`) of this A2A server.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted HTTP origin URL.
    #[must_use]
    pub fn base_url(&self) -> String {
        format!("{A2A_HTTP_SCHEME}{}", self.bound_addr())
    }

    /// Returns the JSON-RPC POST endpoint URL (`http://host:port/a2a`) of this A2A server.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted JSON-RPC endpoint URL.
    #[must_use]
    pub fn endpoint_url(&self) -> String {
        format!("{}{A2A_DEFAULT_RPC_PATH}", self.base_url())
    }

    /// Returns the public well-known Agent Card URL (`http://host:port/.well-known/agent.json`).
    ///
    /// # Returns
    ///
    /// - `String` - Formatted Agent Card discovery URL.
    #[must_use]
    pub fn agent_card_url(&self) -> String {
        format!("{}{A2A_WELL_KNOWN_AGENT_PATH}", self.base_url())
    }

    /// Returns a cloned handle to the server's thread-safe [`A2aTaskStore`].
    ///
    /// # Returns
    ///
    /// - `A2aTaskStore` - Shared in-memory task store handle.
    #[must_use]
    pub fn task_store(&self) -> A2aTaskStore {
        let Self { task_store, .. } = self;
        task_store.clone()
    }

    /// Cooperatively stops the accept loop via a loopback wake socket and joins its worker thread.
    pub fn stop(&mut self) {
        let Self {
            local_addr,
            shutdown,
            thread_handle,
            ..
        } = self;
        shutdown.store(true, Ordering::Release);
        let wake_addr: SocketAddr = if local_addr.ip().is_unspecified() {
            let loopback: IpAddr = if local_addr.is_ipv6() {
                IpAddr::V6(Ipv6Addr::LOCALHOST)
            } else {
                IpAddr::V4(Ipv4Addr::LOCALHOST)
            };
            SocketAddr::new(loopback, local_addr.port())
        } else {
            *local_addr
        };
        let _: Result<TcpStream, io::Error> = TcpStream::connect(wake_addr);
        if let Some(handle) = thread_handle.take() {
            let _: Result<(), Box<dyn Any + Send>> = handle.join();
        }
    }
}

/// Automatic graceful shutdown on drop guaranteeing zero leaked sockets or threads.
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Drop`] for [`A2aServerHandle`].
impl Drop for A2aServerHandle {
    /// Signals shutdown and joins the accept thread when dropped.
    fn drop(&mut self) {
        self.stop();
    }
}

/// WebAssembly stub lifecycle methods for [`A2aServerHandle`].
#[cfg(target_arch = "wasm32")]
/// Inherent implementation of [`A2aServerHandle`].
impl A2aServerHandle {
    /// Returns the configured logical base URL label on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `String` - Logical bind label.
    #[must_use]
    pub fn base_url(&self) -> String {
        let Self { bind_label, .. } = self;
        bind_label.clone()
    }

    /// Returns the logical JSON-RPC endpoint label on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `String` - Logical endpoint label.
    #[must_use]
    pub fn endpoint_url(&self) -> String {
        self.base_url()
    }

    /// Returns the logical Agent Card URL label on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `String` - Logical Agent Card URL label.
    #[must_use]
    pub fn agent_card_url(&self) -> String {
        self.base_url()
    }

    /// Returns the shared empty [`A2aTaskStore`] stub.
    ///
    /// # Returns
    ///
    /// - `A2aTaskStore` - Task store handle.
    #[must_use]
    pub fn task_store(&self) -> A2aTaskStore {
        let Self { task_store, .. } = self;
        task_store.clone()
    }

    /// Clears the logical bind label cleanly on shutdown.
    pub fn stop(&mut self) {
        let Self { bind_label, .. } = self;
        bind_label.clear();
    }
}

/// Static associated API wrappers on `A2aServerHandle`.
impl A2aServerHandle {
    /// Resolves the scoped [`A2aPeerRegistry`] for `engine` (user home `~/.euv-agent/a2a_peers.json` when available, otherwise isolated workspace session storage).
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active workspace runtime engine.
    ///
    /// # Returns
    ///
    /// - `A2aPeerRegistry` - Loaded peer registry scoped to the engine's persistence posture.
    #[must_use]
    pub fn registry_for_engine(engine: &AgentRuntimeEngine) -> A2aPeerRegistry {
        a2a_registry_for_engine(engine)
    }

    /// Builds a default local [`A2aTaskExecutor`] bound to `engine` returning workspace-aware status and echo responses.
    ///
    /// # Arguments
    ///
    /// - `AgentRuntimeEngine` - Active runtime engine owning the workspace context.
    ///
    /// # Returns
    ///
    /// - `A2aTaskExecutor` - Shared thread-safe task execution handler.
    #[must_use]
    pub fn build_default_executor(engine: AgentRuntimeEngine) -> A2aTaskExecutor {
        build_default_a2a_executor(engine)
    }

    /// Dynamically builds an [`A2aAgentCard`] for the local `euv-agent` workspace including all live discovered `.agents` skills.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active workspace runtime engine.
    /// - `&str` - Advertised JSON-RPC endpoint URL (for example `"http://127.0.0.1:9420/a2a"`).
    /// - `Option<&str>` - Optional custom agent display name override.
    /// - `Option<&str>` - Optional custom agent description override.
    ///
    /// # Returns
    ///
    /// - `A2aAgentCard` - Populated standards-compliant A2A v0.3 Agent Card.
    #[must_use]
    pub fn build_local_agent_card(
        engine: &AgentRuntimeEngine,
        endpoint_url: &str,
        custom_name: Option<&str>,
        custom_desc: Option<&str>,
    ) -> A2aAgentCard {
        build_local_a2a_agent_card(engine, endpoint_url, custom_name, custom_desc)
    }

    /// Returns the current formatted ISO-8601 UTC/local timestamp string for A2A status payloads.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted timestamp string.
    #[must_use]
    pub fn current_timestamp() -> String {
        current_a2a_timestamp()
    }

    /// Discovers a remote A2A agent's [`A2aAgentCard`] from `/.well-known/agent.json` with automatic fallback to `/.well-known/agent-card.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Remote A2A agent base URL or RPC URL.
    /// - `Option<&str>` - Optional Bearer token attached via `Authorization: Bearer <token>`.
    ///
    /// # Returns
    ///
    /// - `Result<A2aAgentCard, String>` - Decoded [`A2aAgentCard`] or descriptive network/decode error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn discover_agent_card(
        base_url: &str,
        bearer_token: Option<&str>,
    ) -> Result<A2aAgentCard, String> {
        discover_a2a_agent_card(base_url, bearer_token)
    }

    /// WebAssembly stub for `discover_a2a_agent_card`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored base URL on WebAssembly.
    /// - `Option<&str>` - Ignored Bearer token on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<A2aAgentCard, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn discover_agent_card(
        base_url: &str,
        bearer_token: Option<&str>,
    ) -> Result<A2aAgentCard, String> {
        discover_a2a_agent_card(base_url, bearer_token)
    }

    /// Validates and normalizes an A2A base or endpoint URL (`http://` or `https://`, trimming trailing `/`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw URL string supplied by user or tool arguments.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Normalized URL string or validation error.
    pub fn normalize_url(raw: &str) -> Result<String, String> {
        normalize_a2a_url(raw)
    }

    /// Produces a clean lowercase slug identifier from a peer display name or URL.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw peer name or URL.
    ///
    /// # Returns
    ///
    /// - `String` - Deterministic lowercase slug.
    #[must_use]
    pub fn slugify_peer_id(raw: &str) -> String {
        slugify_a2a_peer_id(raw)
    }

    /// Starts a live native HTTP + JSON-RPC 2.0 + SSE A2A server bound to `bind_addr`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Socket bind address (for example `"127.0.0.1:0"` or `"127.0.0.1:9420"`).
    /// - `A2aAgentCard` - Local Agent Card served on well-known discovery routes.
    /// - `Option<String>` - Optional shared Bearer authentication token protecting JSON-RPC calls.
    /// - `A2aTaskExecutor` - Pluggable task execution callback invoked for incoming tasks.
    ///
    /// # Returns
    ///
    /// - `Result<A2aServerHandle, String>` - Active server handle or bind error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_server(
        bind_addr: &str,
        card: A2aAgentCard,
        auth_token: Option<String>,
        executor: A2aTaskExecutor,
    ) -> Result<A2aServerHandle, String> {
        start_a2a_server(bind_addr, card, auth_token, executor)
    }

    /// WebAssembly stub for `start_a2a_server`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored bind address on WebAssembly.
    /// - `A2aAgentCard` - Ignored Agent Card on WebAssembly.
    /// - `Option<String>` - Ignored auth token on WebAssembly.
    /// - `A2aTaskExecutor` - Ignored executor on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<A2aServerHandle, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn start_server(
        bind_addr: &str,
        card: A2aAgentCard,
        auth_token: Option<String>,
        executor: A2aTaskExecutor,
    ) -> Result<A2aServerHandle, String> {
        start_a2a_server(bind_addr, card, auth_token, executor)
    }

    /// Sends a streaming A2A `message/stream` JSON-RPC request over `text/event-stream` SSE, invoking `on_event` for every live status and artifact event.
    ///
    /// # Arguments
    ///
    /// - `&A2aPeerProfile` - Target remote A2A peer.
    /// - `&str` - User message text to delegate.
    /// - `Option<&str>` - Optional existing task identifier.
    /// - `Option<&str>` - Optional conversation context identifier.
    /// - `EventFn` - Callback invoked for each streamed [`A2aStreamEvent`].
    ///
    /// # Returns
    ///
    /// - `Result<A2aTask, String>` - Final accumulated [`A2aTask`] snapshot.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn stream_message<EventFn>(
        peer: &A2aPeerProfile,
        text: &str,
        task_id: Option<&str>,
        context_id: Option<&str>,
        on_event: EventFn,
    ) -> Result<A2aTask, String>
    where
        EventFn: FnMut(&A2aStreamEvent),
    {
        stream_a2a_message(peer, text, task_id, context_id, on_event)
    }

    /// WebAssembly stub for `stream_a2a_message`.
    ///
    /// # Arguments
    ///
    /// - `&A2aPeerProfile` - Ignored peer profile on WebAssembly.
    /// - `&str` - Ignored message text on WebAssembly.
    /// - `Option<&str>` - Ignored task ID on WebAssembly.
    /// - `Option<&str>` - Ignored context ID on WebAssembly.
    /// - `EventFn` - Ignored stream callback on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<A2aTask, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn stream_message<EventFn>(
        peer: &A2aPeerProfile,
        text: &str,
        task_id: Option<&str>,
        context_id: Option<&str>,
        on_event: EventFn,
    ) -> Result<A2aTask, String>
    where
        EventFn: FnMut(&A2aStreamEvent),
    {
        stream_a2a_message(peer, text, task_id, context_id, on_event)
    }
}
