use super::*;

/// Cursor-indexed receive buffer operations avoiding per-frame `Vec::drain` memmoves.
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`WsRxBuffer`].
impl WsRxBuffer {
    /// Wraps an initial leftover byte vector captured after the HTTP upgrade handshake.
    ///
    /// # Arguments
    ///
    /// - `Vec<u8>` - Initial unread receive bytes.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized cursor receive buffer.
    #[must_use]
    pub(crate) fn from_vec(data: Vec<u8>) -> Self {
        Self { data, cursor: 0 }
    }

    /// Returns the unread slice currently buffered.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Unread byte slice starting at `cursor`.
    #[must_use]
    pub(crate) fn unread(&self) -> &[u8] {
        let Self { data, cursor } = self;
        &data[*cursor..]
    }

    /// Returns the count of unread bytes currently buffered.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of unread bytes available.
    #[must_use]
    pub(crate) fn len(&self) -> usize {
        self.unread().len()
    }

    /// Returns `true` when zero unread bytes remain buffered.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Appends freshly read socket bytes to the tail of the buffer.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Fresh socket bytes read from the stream.
    pub(crate) fn extend_from_slice(&mut self, bytes: &[u8]) {
        let Self { data, cursor } = self;
        if *cursor > 0 && *cursor >= data.len() {
            data.clear();
            *cursor = 0;
        }
        data.extend_from_slice(bytes);
    }

    /// Advances the unread cursor by `count` bytes and compacts storage only once half the buffer (and at least 4 KiB) is consumed.
    ///
    /// # Arguments
    ///
    /// - `usize` - Byte count consumed by a decoded frame.
    pub(crate) fn consume(&mut self, count: usize) {
        let Self { data, cursor } = self;
        *cursor = cursor.saturating_add(count).min(data.len());
        if *cursor >= data.len() {
            data.clear();
            *cursor = 0;
        } else if *cursor >= 4096 && cursor.saturating_mul(2) >= data.len() {
            let remaining: usize = data.len() - *cursor;
            data.copy_within(*cursor.., 0);
            data.truncate(remaining);
            *cursor = 0;
        }
    }
}

/// Native TCP/TLS stream read/write wrappers for [`SignalWsStream`].
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`SignalWsStream`].
impl SignalWsStream {
    /// Updates the underlying socket read timeout for non-blocking poll slicing.
    ///
    /// # Arguments
    ///
    /// - `Option<Duration>` - Optional read timeout duration.
    pub(crate) fn set_read_timeout(&self, timeout: Option<Duration>) {
        match self {
            Self::Plain(tcp) => {
                let _: io::Result<()> = tcp.set_read_timeout(timeout);
            }
            Self::Tls(tls) => {
                let _: io::Result<()> = tls.get_ref().set_read_timeout(timeout);
            }
        }
    }
}

/// `io::Read` implementation forwarding to plain TCP or rustls TLS streams.
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Read`] for [`SignalWsStream`].
impl Read for SignalWsStream {
    /// Reads bytes from the underlying TCP or TLS connection.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Destination read buffer.
    ///
    /// # Returns
    ///
    /// - `io::Result<usize>` - Bytes read or I/O error.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.read(buf),
            Self::Tls(tls) => tls.read(buf),
        }
    }
}

/// `io::Write` implementation forwarding to plain TCP or rustls TLS streams.
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Write`] for [`SignalWsStream`].
impl Write for SignalWsStream {
    /// Writes bytes to the underlying TCP or TLS connection.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte slice.
    ///
    /// # Returns
    ///
    /// - `io::Result<usize>` - Bytes written or I/O error.
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.write(buf),
            Self::Tls(tls) => tls.write(buf),
        }
    }

    /// Flushes the underlying TCP or TLS connection.
    ///
    /// # Returns
    ///
    /// - `io::Result<()>` - Flush outcome.
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(tcp) => tcp.flush(),
            Self::Tls(tls) => tls.flush(),
        }
    }
}

/// Static associated API on [`SignalMeshClient`] for RFC 6455 crypto, REST calls, and store persistence.
impl SignalMeshClient {
    /// Computes the RFC 6455 `Sec-WebSocket-Accept` digest for `client_key`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Base64 client `Sec-WebSocket-Key`.
    ///
    /// # Returns
    ///
    /// - `String` - Base64 SHA-1 accept digest.
    #[must_use]
    pub fn compute_ws_accept_key(client_key: &str) -> String {
        compute_ws_accept_key(client_key)
    }

    /// Loads saved distributed signaling networks from `path`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to `signal_networks.json`.
    ///
    /// # Returns
    ///
    /// - `SignalNetworkStore` - Persisted or empty signaling store.
    #[must_use]
    pub fn load_signal_networks(path: &Path) -> SignalNetworkStore {
        load_signal_networks(path)
    }

    /// Atomically persists `store` to `path` with `0o600` Unix permissions.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `signal_networks.json` file path.
    /// - `&SignalNetworkStore` - Store to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Persistence result.
    pub fn save_signal_networks(path: &Path, store: &SignalNetworkStore) -> Result<(), String> {
        save_signal_networks(path, store)
    }

    /// Queries `GET /api/signal/v1/health` on the target signaling server.
    ///
    /// # Arguments
    ///
    /// - `&str` - Signaling server base URL (for example `https://devhub.vip`).
    ///
    /// # Returns
    ///
    /// - `Result<SignalHealthResponse, String>` - Live server health snapshot or error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_health(server_url: &str) -> Result<SignalHealthResponse, String> {
        let base: &str = server_url.trim().trim_end_matches('/');
        let url: String = format!("{base}{SIGNAL_HEALTH_HTTP_PATH}");
        let bytes: Vec<u8> = send_signal_http_request(HTTP_METHOD_GET, &url, None, None)?;
        from_slice::<SignalHealthResponse>(&bytes)
            .map_err(|err: Error| format!("parse signaling health failed: {err}"))
    }

    /// WebAssembly stub directing health queries to the browser runtime bridge.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored signaling server URL.
    ///
    /// # Returns
    ///
    /// - `Result<SignalHealthResponse, String>` - Always returns `Err` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn fetch_health(_server_url: &str) -> Result<SignalHealthResponse, String> {
        Err(ERR_SIGNAL_WASM_USE_WEB_RUNTIME.to_string())
    }

    /// Creates a distributed signaling network over REST (`POST /api/signal/v1/networks`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Signaling server base URL.
    /// - `&CreateSignalNetworkRequest` - Network topology and creator metadata.
    ///
    /// # Returns
    ///
    /// - `Result<CreateSignalNetworkResponse, String>` - Created network credentials and topology.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn create_network_http(
        server_url: &str,
        req: &CreateSignalNetworkRequest,
    ) -> Result<CreateSignalNetworkResponse, String> {
        let base: &str = server_url.trim().trim_end_matches('/');
        let url: String = format!("{base}{SIGNAL_NETWORKS_HTTP_PATH}");
        let body: Vec<u8> = to_vec(req)
            .map_err(|err: Error| format!("serialize create network request failed: {err}"))?;
        let bytes: Vec<u8> = send_signal_http_request(HTTP_METHOD_POST, &url, None, Some(&body))?;
        from_slice::<CreateSignalNetworkResponse>(&bytes)
            .map_err(|err: Error| format!("parse create network response failed: {err}"))
    }

    /// Joins an existing distributed signaling network over REST (`POST /api/signal/v1/networks/join`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Signaling server base URL.
    /// - `&JoinSignalNetworkRequest` - Invite code/secret and joining node metadata.
    ///
    /// # Returns
    ///
    /// - `Result<JoinSignalNetworkResponse, String>` - Joined node credentials and live topology.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn join_network_http(
        server_url: &str,
        req: &JoinSignalNetworkRequest,
    ) -> Result<JoinSignalNetworkResponse, String> {
        let base: &str = server_url.trim().trim_end_matches('/');
        let url: String = format!("{base}{SIGNAL_NETWORKS_JOIN_HTTP_PATH}");
        let body: Vec<u8> = to_vec(req)
            .map_err(|err: Error| format!("serialize join network request failed: {err}"))?;
        let bytes: Vec<u8> = send_signal_http_request(HTTP_METHOD_POST, &url, None, Some(&body))?;
        from_slice::<JoinSignalNetworkResponse>(&bytes)
            .map_err(|err: Error| format!("parse join network response failed: {err}"))
    }

    /// Fetches the live topology snapshot over REST (`GET /api/signal/v1/networks/{id}/topology`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Signaling server base URL.
    /// - `&str` - Target network identifier.
    /// - `&str` - Authenticated member `node_secret`.
    ///
    /// # Returns
    ///
    /// - `Result<SignalTopologySnapshot, String>` - Live topology graph snapshot.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_topology_http(
        server_url: &str,
        network_id: &str,
        node_secret: &str,
    ) -> Result<SignalTopologySnapshot, String> {
        let base: &str = server_url.trim().trim_end_matches('/');
        let url: String = format!("{base}{SIGNAL_NETWORKS_HTTP_PATH}/{network_id}/topology");
        let bytes: Vec<u8> =
            send_signal_http_request(HTTP_METHOD_GET, &url, Some(node_secret), None)?;
        from_slice::<SignalTopologySnapshot>(&bytes)
            .map_err(|err: Error| format!("parse signaling topology failed: {err}"))
    }
}

/// Live background WebSocket connection management on [`SignalMeshSession`].
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`SignalMeshSession`].
impl SignalMeshSession {
    /// Opens a live background WebSocket session to `server_url` sending `handshake` as the first frame.
    ///
    /// # Arguments
    ///
    /// - `String` - Signaling server HTTP/HTTPS base URL (for example `https://devhub.vip`).
    /// - `SignalClientMessage` - First-frame handshake (`CreateNetwork`, `JoinNetwork`, or `Auth`).
    /// - `Option<String>` - Optional existing `node_secret` preserved across `Auth` reconnects.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Active session handle or URL validation error.
    pub fn connect(
        server_url: String,
        handshake: SignalClientMessage,
        existing_secret: Option<String>,
    ) -> Result<Self, String> {
        let clean_server: String = server_url.trim().trim_end_matches('/').to_string();
        let ws_url: String = SignalInviteQrPayload::http_to_ws_url(&clean_server, SIGNAL_WS_PATH)?;
        let mut init_snap: SignalSessionSnapshot = SignalSessionSnapshot::default();
        let _: &mut SignalSessionSnapshot = init_snap.set_server_url(clean_server);
        if let Some(secret) = existing_secret {
            let _: &mut SignalSessionSnapshot = init_snap.set_node_secret(secret);
        }
        let state: Arc<Mutex<SignalSessionSnapshot>> = Arc::new(Mutex::new(init_snap));
        let shutdown: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let (cmd_tx, cmd_rx): (Sender<SignalClientMessage>, Receiver<SignalClientMessage>) =
            channel();
        let (event_tx, event_rx): (Sender<SignalClientEvent>, Receiver<SignalClientEvent>) =
            channel();
        let worker_state: Arc<Mutex<SignalSessionSnapshot>> = Arc::clone(&state);
        let worker_shutdown: Arc<AtomicBool> = Arc::clone(&shutdown);
        let worker: JoinHandle<()> = spawn(move || {
            run_signal_ws_worker(
                ws_url,
                handshake,
                cmd_rx,
                event_tx,
                worker_state,
                worker_shutdown,
            );
        });
        Ok(Self {
            cmd_tx,
            event_rx,
            state,
            shutdown,
            worker: Some(worker),
        })
    }

    /// Enqueues a [`SignalClientMessage`] for immediate asynchronous transmission on the live socket.
    ///
    /// # Arguments
    ///
    /// - `SignalClientMessage` - Outbound signaling command or relay message.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when queued cleanly onto the worker thread.
    pub fn send_message(&self, msg: SignalClientMessage) -> bool {
        let Self { cmd_tx, .. } = self;
        cmd_tx.send(msg).is_ok()
    }

    /// Drains all pending [`SignalClientEvent`] notifications without blocking the UI thread.
    ///
    /// # Returns
    ///
    /// - `Vec<SignalClientEvent>` - Chronological batch of newly arrived events.
    pub fn poll_events(&self) -> Vec<SignalClientEvent> {
        let Self { event_rx, .. } = self;
        let mut drained: Vec<SignalClientEvent> = Vec::new();
        while let Ok(ev) = event_rx.try_recv() {
            drained.push(ev);
        }
        drained
    }

    /// Returns a cloned snapshot of the active session credentials, connection state, and live topology.
    ///
    /// # Returns
    ///
    /// - `SignalSessionSnapshot` - Current session state snapshot.
    #[must_use]
    pub fn snapshot(&self) -> SignalSessionSnapshot {
        let Self { state, .. } = self;
        state
            .lock()
            .map(|guard: MutexGuard<'_, SignalSessionSnapshot>| guard.clone())
            .unwrap_or_default()
    }

    /// Signals cooperative shutdown and detaches any running worker cleanly without sleeping on the UI thread.
    pub fn stop(&mut self) {
        let Self {
            shutdown, worker, ..
        } = self;
        shutdown.store(true, Ordering::Release);
        if let Some(handle) = worker.take()
            && handle.is_finished()
        {
            let _: Result<(), Box<dyn Any + Send>> = handle.join();
        }
    }
}

/// Clean shutdown guard ensuring background signaling sockets terminate when dropped.
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Drop`] for [`SignalMeshSession`].
impl Drop for SignalMeshSession {
    /// Stops the background signaling worker cleanly on drop.
    fn drop(&mut self) {
        self.stop();
    }
}

/// WebAssembly stub methods on [`SignalMeshSession`] keeping cross-target compilation uniform.
#[cfg(target_arch = "wasm32")]
/// Inherent implementation of [`SignalMeshSession`].
impl SignalMeshSession {
    /// Returns a WebAssembly redirection error directing callers to `web_runtime` browser WebSockets.
    ///
    /// # Arguments
    ///
    /// - `String` - Unused server URL.
    /// - `SignalClientMessage` - Unused handshake message.
    /// - `Option<String>` - Unused secret.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Always returns `Err` on WebAssembly.
    pub fn connect(
        _server_url: String,
        _handshake: SignalClientMessage,
        _existing_secret: Option<String>,
    ) -> Result<Self, String> {
        Err(ERR_SIGNAL_WASM_USE_WEB_RUNTIME.to_string())
    }

    /// No-op send stub on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `SignalClientMessage` - Unused message.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `false`.
    pub fn send_message(&self, _msg: SignalClientMessage) -> bool {
        false
    }

    /// Returns an empty event list on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Vec<SignalClientEvent>` - Always empty.
    pub fn poll_events(&self) -> Vec<SignalClientEvent> {
        Vec::new()
    }

    /// Returns the stored snapshot on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `SignalSessionSnapshot` - Current snapshot.
    #[must_use]
    pub fn snapshot(&self) -> SignalSessionSnapshot {
        let Self { state } = self;
        state.clone()
    }

    /// No-op stop stub on WebAssembly.
    pub fn stop(&mut self) {}
}
