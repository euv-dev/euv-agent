use super::*;

/// Debug formatter for native [`PeerBridgeServer`].
#[cfg(not(target_arch = "wasm32"))]
/// Formatting / debug-printing for [`PeerBridgeServer`].
impl Debug for PeerBridgeServer {
    /// Formats bound socket address and chat executor availability without exposing secret tokens.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Target formatter instance.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting result.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            local_addr,
            chat_executor,
            ..
        } = self;
        let has_executor: bool = read_bridge_lock(chat_executor).is_some();
        formatter
            .debug_struct(BRIDGE_SERVER_DEBUG_NAME)
            .field(BRIDGE_DEBUG_FIELD_ADDR, local_addr)
            .field(BRIDGE_DEBUG_FIELD_HAS_EXECUTOR, &has_executor)
            .finish()
    }
}

/// Server lifecycle management for native [`PeerBridgeServer`].
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`PeerBridgeServer`].
impl PeerBridgeServer {
    /// Starts a concurrent background HTTP/JSON/SSE peer bridge bound to `bind_addr`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Socket bind address (for example `"127.0.0.1:0"` or `"0.0.0.0:47890"`).
    /// - `String` - Shared pairing token verified via constant-time comparison (empty allows open local testing).
    /// - `AgentRuntimeEngine` - Unified runtime engine servicing incoming PC and Mobile RPC calls.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Active bridge handle with its concrete local socket address.
    pub fn start(
        bind_addr: &str,
        auth_token: String,
        engine: AgentRuntimeEngine,
    ) -> Result<Self, String> {
        Self::start_internal(bind_addr, auth_token, engine, String::new(), None)
    }

    /// Starts a concurrent peer bridge wired to a PC-side [`RemoteChatExecutor`] for live mobile chat proxying.
    ///
    /// # Arguments
    ///
    /// - `&str` - Socket bind address (for example `"0.0.0.0:47890"` or `"127.0.0.1:0"`).
    /// - `String` - Shared pairing bearer token validated in constant time.
    /// - `AgentRuntimeEngine` - Unified PC runtime engine servicing workspace tools and RPCs.
    /// - `String` - Active PC LLM model display label reported during pairing claim handshakes.
    /// - `RemoteChatExecutor` - Pluggable PC chat stream executor callback.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Active peer bridge server handle.
    pub fn start_with_chat_executor(
        bind_addr: &str,
        auth_token: String,
        engine: AgentRuntimeEngine,
        active_model_label: String,
        executor: RemoteChatExecutor,
    ) -> Result<Self, String> {
        Self::start_internal(
            bind_addr,
            auth_token,
            engine,
            active_model_label,
            Some(executor),
        )
    }

    /// Internal shared constructor spawning the concurrent accept loop and worker threads.
    ///
    /// # Arguments
    ///
    /// - `&str` - Socket bind address.
    /// - `String` - Shared pairing token.
    /// - `AgentRuntimeEngine` - Unified runtime engine.
    /// - `String` - Initial active model label.
    /// - `Option<RemoteChatExecutor>` - Optional PC chat stream executor.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Active peer bridge handle.
    fn start_internal(
        bind_addr: &str,
        auth_token: String,
        engine: AgentRuntimeEngine,
        active_model_label_str: String,
        executor: Option<RemoteChatExecutor>,
    ) -> Result<Self, String> {
        let listener: TcpListener = TcpListener::bind(bind_addr)
            .map_err(|err: io::Error| format!("bridge bind `{bind_addr}` failed: {err}"))?;
        let local_addr: SocketAddr = listener
            .local_addr()
            .map_err(|err: io::Error| format!("bridge local_addr failed: {err}"))?;
        let endpoint: String = format!("{HTTP_SCHEME_PREFIX}{local_addr}");
        engine.set_bridge_url(endpoint);
        let shutdown: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let chat_executor: Arc<RwLock<Option<RemoteChatExecutor>>> =
            Arc::new(RwLock::new(executor));
        let config_exporter: Arc<RwLock<Option<RemoteConfigExporter>>> =
            Arc::new(RwLock::new(None));
        let active_model_label: Arc<RwLock<String>> = Arc::new(RwLock::new(active_model_label_str));
        let active_cancels: ActiveCancelMap = Arc::new(RwLock::new(BTreeMap::new()));
        let loop_flag: Arc<AtomicBool> = shutdown.clone();
        let loop_ctx: BridgeRuntimeContext = BridgeRuntimeContext {
            engine,
            auth_token: auth_token.clone(),
            chat_executor: chat_executor.clone(),
            config_exporter: config_exporter.clone(),
            active_model_label: active_model_label.clone(),
            active_cancels: active_cancels.clone(),
        };
        let thread_handle: JoinHandle<()> = spawn(move || {
            for incoming in listener.incoming() {
                if loop_flag.load(Ordering::Acquire) {
                    break;
                }
                if let Ok(stream) = incoming {
                    if loop_flag.load(Ordering::Acquire) {
                        break;
                    }
                    let _: Result<(), io::Error> = stream.set_nodelay(true);
                    let worker_ctx: BridgeRuntimeContext = loop_ctx.clone();
                    let _: JoinHandle<()> = spawn(move || {
                        handle_bridge_connection(stream, &worker_ctx);
                    });
                }
            }
        });
        Ok(Self {
            local_addr,
            auth_token,
            shutdown,
            thread_handle: Some(thread_handle),
            chat_executor,
            config_exporter,
            active_model_label,
            active_cancels,
        })
    }

    /// Installs or replaces the live PC [`RemoteChatExecutor`] without restarting the bridge socket.
    ///
    /// # Arguments
    ///
    /// - `RemoteChatExecutor` - New chat stream executor callback.
    pub fn set_chat_executor(&self, executor: RemoteChatExecutor) {
        let Self { chat_executor, .. } = self;
        let mut guard: RwLockWriteGuard<'_, Option<RemoteChatExecutor>> =
            write_bridge_lock(chat_executor);
        *guard = Some(executor);
    }

    /// Installs or replaces the live full-configuration exporter callback serving `GET /api/v1/config/export`.
    ///
    /// # Arguments
    ///
    /// - `RemoteConfigExporter` - Callback returning the host's live [`FullConfigTransferEnvelope`].
    pub fn set_config_exporter(&self, exporter: RemoteConfigExporter) {
        let Self {
            config_exporter, ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, Option<RemoteConfigExporter>> =
            write_bridge_lock(config_exporter);
        *guard = Some(exporter);
    }

    /// Updates the active PC model label reported to mobile clients by `POST /api/v1/pair/claim`.
    ///
    /// # Arguments
    ///
    /// - `String` - New active model display label.
    pub fn set_active_model_label(&self, label: String) {
        let Self {
            active_model_label, ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, String> = write_bridge_lock(active_model_label);
        *guard = label;
    }

    /// Returns the concrete bound socket address of this peer bridge.
    ///
    /// # Returns
    ///
    /// - `SocketAddr` - Bound local socket address.
    #[must_use]
    pub fn bound_addr(&self) -> SocketAddr {
        let Self { local_addr, .. } = self;
        *local_addr
    }

    /// Returns the bound TCP listening port of this peer bridge.
    ///
    /// # Returns
    ///
    /// - `u16` - Bound TCP port number.
    #[must_use]
    pub fn bound_port(&self) -> u16 {
        self.bound_addr().port()
    }

    /// Returns the formatted HTTP endpoint URL (`http://host:port`) reachable by paired peers.
    ///
    /// # Returns
    ///
    /// - `String` - Peer endpoint URL string.
    #[must_use]
    pub fn endpoint_url(&self) -> String {
        format!("{HTTP_SCHEME_PREFIX}{}", self.bound_addr())
    }

    /// Returns the configured pairing token string.
    ///
    /// # Returns
    ///
    /// - `&str` - Shared pairing token reference.
    #[must_use]
    pub fn pairing_token(&self) -> &str {
        let Self { auth_token, .. } = self;
        auth_token.as_str()
    }

    /// Stops the background listener cleanly, cancels all active remote turns, and joins the accept loop thread.
    pub fn stop(&mut self) {
        let Self {
            local_addr,
            shutdown,
            thread_handle,
            active_cancels,
            ..
        } = self;
        shutdown.store(true, Ordering::Release);
        {
            let guard: RwLockReadGuard<'_, BTreeMap<String, Arc<AtomicBool>>> =
                read_bridge_lock(active_cancels);
            for flag in guard.values() {
                flag.store(true, Ordering::Release);
            }
        }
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
        let wake_ok: bool = TcpStream::connect_timeout(
            &wake_addr,
            Duration::from_millis(BRIDGE_STOP_WAKE_TIMEOUT_MS),
        )
        .is_ok();
        if let Some(handle) = thread_handle.take() {
            if wake_ok {
                let deadline: Instant =
                    Instant::now() + Duration::from_millis(BRIDGE_STOP_JOIN_TIMEOUT_MS);
                while !handle.is_finished() && Instant::now() < deadline {
                    sleep(Duration::from_millis(BRIDGE_STOP_JOIN_STEP_MS));
                }
            }
            if handle.is_finished() {
                let _: Result<(), Box<dyn Any + Send>> = handle.join();
            }
        }
    }
}

/// Automatic graceful cleanup on drop guaranteeing zero leaked bridge sockets or threads.
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Drop`] for [`PeerBridgeServer`].
impl Drop for PeerBridgeServer {
    /// Signals shutdown and joins the bridge accept thread when dropped.
    fn drop(&mut self) {
        self.stop();
    }
}

/// WebAssembly stub implementation for [`PeerBridgeServer`].
#[cfg(target_arch = "wasm32")]
/// Inherent implementation of [`PeerBridgeServer`].
impl PeerBridgeServer {
    /// Returns an informative error on WebAssembly where local TCP listeners cannot be opened.
    ///
    /// # Arguments
    ///
    /// - `&str` - Requested bind address.
    /// - `String` - Pairing token.
    /// - `AgentRuntimeEngine` - Runtime engine.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    pub fn start(
        _bind_addr: &str,
        _auth_token: String,
        _engine: AgentRuntimeEngine,
    ) -> Result<Self, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Returns an informative error on WebAssembly where local TCP listeners cannot be opened.
    ///
    /// # Arguments
    ///
    /// - `&str` - Requested bind address.
    /// - `String` - Pairing token.
    /// - `AgentRuntimeEngine` - Runtime engine.
    /// - `String` - Active model label.
    /// - `RemoteChatExecutor` - Chat stream executor callback.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    pub fn start_with_chat_executor(
        _bind_addr: &str,
        _auth_token: String,
        _engine: AgentRuntimeEngine,
        _active_model_label: String,
        _executor: RemoteChatExecutor,
    ) -> Result<Self, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// No-op chat executor setter on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `RemoteChatExecutor` - Ignored executor on WebAssembly.
    pub fn set_chat_executor(&self, _executor: RemoteChatExecutor) {}

    /// No-op config exporter setter on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `RemoteConfigExporter` - Ignored config exporter on WebAssembly.
    pub fn set_config_exporter(&self, _exporter: RemoteConfigExporter) {}

    /// No-op model label setter on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `String` - Ignored model label on WebAssembly.
    pub fn set_active_model_label(&self, _label: String) {}

    /// Returns `0` on WebAssembly where no local TCP port is bound.
    ///
    /// # Returns
    ///
    /// - `u16` - Always `0` on WebAssembly.
    #[must_use]
    pub fn bound_port(&self) -> u16 {
        0
    }

    /// Returns the placeholder bind label on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `String` - Empty bind label.
    #[must_use]
    pub fn endpoint_url(&self) -> String {
        let Self { bind_label, .. } = self;
        bind_label.clone()
    }

    /// Returns the placeholder pairing token on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `&str` - Configured token string.
    #[must_use]
    pub fn pairing_token(&self) -> &str {
        let Self { auth_token, .. } = self;
        auth_token.as_str()
    }

    /// Clears the WebAssembly stub bind label cleanly on shutdown.
    pub fn stop(&mut self) {
        let Self {
            bind_label,
            auth_token,
        } = self;
        bind_label.clear();
        auth_token.clear();
    }
}

/// Synchronous peer RPC, pairing claim, and live SSE chat streaming methods for [`PeerBridgeClient`].
impl PeerBridgeClient {
    /// Formats a full `http://` or `https://` endpoint URL for the given relative bridge `path`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Relative HTTP path starting with `/`.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized target URL.
    #[cfg(not(target_arch = "wasm32"))]
    fn build_target_url(&self, path: &str) -> String {
        let base: &str = self.get_endpoint_url().trim().trim_end_matches('/');
        if base.starts_with(HTTP_SCHEME_PREFIX) || base.starts_with(HTTPS_SCHEME_PREFIX) {
            format!("{base}{path}")
        } else {
            format!("{HTTP_SCHEME_PREFIX}{base}{path}")
        }
    }

    /// Attaches `Authorization: Bearer`, `X-Agent-Token`, and JSON content type headers to `req`.
    ///
    /// # Arguments
    ///
    /// - `&mut RequestBuilder` - Outgoing `http-request` builder.
    #[cfg(not(target_arch = "wasm32"))]
    fn apply_auth_headers(&self, req: &mut RequestBuilder) {
        let _: &mut RequestBuilder = req.header(HEADER_BRIDGE_CONTENT_TYPE, BRIDGE_MIME_JSON);
        let token: &str = self.get_auth_token().as_str();
        if !token.is_empty() {
            let _: &mut RequestBuilder = req.header(
                HEADER_BRIDGE_AUTHORIZATION,
                format!("{BRIDGE_BEARER_PREFIX}{token}"),
            );
            let _: &mut RequestBuilder = req.header(RPC_TOKEN_HEADER, token);
        }
    }

    /// Sends an authenticated JSON RPC request to the remote PC or Mobile peer and decodes the response.
    ///
    /// # Arguments
    ///
    /// - `&AgentRpcRequest` - Typed RPC request to execute remotely.
    ///
    /// # Returns
    ///
    /// - `Result<AgentRpcResponse, String>` - Decoded peer response or network/decode error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn call(&self, request: &AgentRpcRequest) -> Result<AgentRpcResponse, String> {
        let body: Vec<u8> = to_vec(request).map_err(|err: Error| format!("encode error: {err}"))?;
        let timeout_secs: u64 = rpc_io_timeout_secs(request);
        if self
            .get_endpoint_url()
            .trim()
            .to_ascii_lowercase()
            .starts_with(HTTPS_SCHEME_PREFIX)
        {
            let url: String = self.build_target_url(RPC_HTTP_PATH);
            let client: HttpClient = build_bridge_http_client(timeout_secs);
            let mut req: RequestBuilder = client.post(&url);
            self.apply_auth_headers(&mut req);
            let _: &mut RequestBuilder = req.body(body);
            let resp: HttpResponse = req
                .send()
                .map_err(|err: RequestError| format!("peer RPC `{url}` failed: {err:?}"))?;
            let status_code: u16 = u16::try_from(resp.get_status_code()).unwrap_or(0);
            if status_code == 401 {
                return Err(ERR_INVALID_PAIRING_TOKEN.to_string());
            }
            if !(200..300).contains(&status_code) {
                let detail: String = String::from_utf8_lossy(resp.bytes()).into_owned();
                return Err(format!("peer RPC failed with HTTP {status_code}: {detail}"));
            }
            return from_slice(resp.bytes())
                .map_err(|err: Error| format!("decode response error: {err}"));
        }
        let authority: String = parse_peer_authority(self.get_endpoint_url())?;
        let connect_timeout: Duration = Duration::from_secs(BRIDGE_CONNECT_TIMEOUT_SECS);
        let mut stream: TcpStream = connect_peer_tcp(&authority, connect_timeout)?;
        let _: Result<(), io::Error> = stream.set_nodelay(true);
        let timeout: Duration = Duration::from_secs(timeout_secs);
        let _: Result<(), io::Error> = stream.set_read_timeout(Some(timeout));
        let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
        let token: &str = self.get_auth_token();
        let req_head: String = format!(
            "{HTTP_METHOD_POST} {RPC_HTTP_PATH} HTTP/1.1\r\nHost: {authority}\r\n{HEADER_BRIDGE_CONTENT_TYPE}: {BRIDGE_MIME_JSON}\r\nContent-Length: {}\r\n{HEADER_BRIDGE_AUTHORIZATION}: {BRIDGE_BEARER_PREFIX}{token}\r\n{RPC_TOKEN_HEADER}: {token}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream
            .write_all(req_head.as_bytes())
            .map_err(|err: io::Error| format!("write header error: {err}"))?;
        stream
            .write_all(&body)
            .map_err(|err: io::Error| format!("write body error: {err}"))?;
        stream
            .flush()
            .map_err(|err: io::Error| format!("flush error: {err}"))?;
        let mut response_bytes: Vec<u8> = Vec::with_capacity(1024);
        let _: usize = stream
            .read_to_end(&mut response_bytes)
            .map_err(|err: io::Error| format!("read response error: {err}"))?;
        let Some(sep_idx) = find_header_delimiter(&response_bytes, HTTP_HEADER_SEP.as_bytes())
        else {
            return Err(ERR_MALFORMED_HTTP_RESPONSE.to_string());
        };
        let status_code: u16 = parse_http_status_code(&response_bytes[..sep_idx])
            .ok_or_else(|| ERR_MALFORMED_HTTP_RESPONSE.to_string())?;
        let resp_body: &[u8] = response_bytes
            .get(sep_idx + HTTP_HEADER_SEP.len()..)
            .unwrap_or(&[]);
        if status_code == 401 {
            return Err(ERR_INVALID_PAIRING_TOKEN.to_string());
        }
        if !(200..300).contains(&status_code) {
            let detail: String = String::from_utf8_lossy(resp_body).into_owned();
            return Err(format!("peer RPC failed with HTTP {status_code}: {detail}"));
        }
        from_slice(resp_body).map_err(|err: Error| format!("decode response error: {err}"))
    }

    /// WebAssembly fallback returning a descriptive transport notice for synchronous TCP calls.
    ///
    /// # Arguments
    ///
    /// - `&AgentRpcRequest` - Unused request on synchronous WASM path.
    ///
    /// # Returns
    ///
    /// - `Result<AgentRpcResponse, String>` - Transport error notice.
    #[cfg(target_arch = "wasm32")]
    pub fn call(&self, _request: &AgentRpcRequest) -> Result<AgentRpcResponse, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Verifies pairing credentials against `POST /api/v1/pair/claim` and returns the PC host's identity metadata.
    ///
    /// # Returns
    ///
    /// - `Result<RemotePairClaimResponse, String>` - Verified PC metadata or authentication/network error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn claim_pairing(&self) -> Result<RemotePairClaimResponse, String> {
        let url: String = self.build_target_url(PAIR_CLAIM_HTTP_PATH);
        let client: HttpClient = build_bridge_http_client(BRIDGE_CONTROL_HTTP_TIMEOUT_SECS);
        let policy: HttpRetryPolicy = bridge_control_retry_policy();
        let cancel: AtomicBool = AtomicBool::new(false);
        let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
            let mut req: RequestBuilder = client.post(&url);
            self.apply_auth_headers(&mut req);
            let _: &mut RequestBuilder = req.body(EMPTY_JSON_OBJECT.as_bytes().to_vec());
            req.send()
        })
        .map_err(|err: String| {
            if err.contains(BRIDGE_HTTP_401_MARKER) {
                ERR_INVALID_PAIRING_TOKEN.to_string()
            } else {
                format!("pair claim failed: {err}")
            }
        })?;
        from_slice(resp.bytes())
            .map_err(|err: Error| format!("decode pair claim response failed: {err}"))
    }

    /// WebAssembly stub returning an unsupported error for native pairing claims.
    ///
    /// # Returns
    ///
    /// - `Result<RemotePairClaimResponse, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn claim_pairing(&self) -> Result<RemotePairClaimResponse, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Fetches the host device's live [`FullConfigTransferEnvelope`] via authenticated `GET /api/v1/config/export`.
    ///
    /// # Returns
    ///
    /// - `Result<FullConfigTransferEnvelope, String>` - Validated full configuration transfer envelope or error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_config_export(&self) -> Result<FullConfigTransferEnvelope, String> {
        let url: String = self.build_target_url(PAIR_CONFIG_EXPORT_HTTP_PATH);
        let client: HttpClient = build_bridge_http_client(BRIDGE_CONTROL_HTTP_TIMEOUT_SECS);
        let policy: HttpRetryPolicy = bridge_control_retry_policy();
        let cancel: AtomicBool = AtomicBool::new(false);
        let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
            let mut req: RequestBuilder = client.get(&url);
            self.apply_auth_headers(&mut req);
            req.send()
        })
        .map_err(|err: String| {
            if err.contains(BRIDGE_HTTP_401_MARKER) {
                ERR_INVALID_PAIRING_TOKEN.to_string()
            } else {
                format!("config export failed: {err}")
            }
        })?;
        let parsed: FullConfigTransferEnvelope = from_slice(resp.bytes())
            .map_err(|err: Error| format!("decode config export response failed: {err}"))?;
        Ok(parsed.sanitized())
    }

    /// WebAssembly stub returning an unsupported error for synchronous native config export fetches.
    ///
    /// # Returns
    ///
    /// - `Result<FullConfigTransferEnvelope, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn fetch_config_export(&self) -> Result<FullConfigTransferEnvelope, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Fetches live isolated state metadata from the controlled remote host via authenticated `GET /api/v1/remote/state`.
    ///
    /// # Returns
    ///
    /// - `Result<RemoteHostStateSnapshot, String>` - Remote host state snapshot or transport/auth error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_remote_state(&self) -> Result<RemoteHostStateSnapshot, String> {
        let url: String = self.build_target_url(PAIR_REMOTE_STATE_HTTP_PATH);
        let client: HttpClient = build_bridge_http_client(BRIDGE_CONTROL_HTTP_TIMEOUT_SECS);
        let policy: HttpRetryPolicy = bridge_control_retry_policy();
        let cancel: AtomicBool = AtomicBool::new(false);
        let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
            let mut req: RequestBuilder = client.get(&url);
            self.apply_auth_headers(&mut req);
            req.send()
        })
        .map_err(|err: String| {
            if err.contains(BRIDGE_HTTP_401_MARKER) {
                ERR_INVALID_PAIRING_TOKEN.to_string()
            } else {
                format!("remote state failed: {err}")
            }
        })?;
        from_slice(resp.bytes())
            .map_err(|err: Error| format!("decode remote state response failed: {err}"))
    }

    /// WebAssembly stub returning an unsupported error for synchronous native remote state queries.
    ///
    /// # Returns
    ///
    /// - `Result<RemoteHostStateSnapshot, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn fetch_remote_state(&self) -> Result<RemoteHostStateSnapshot, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Forwards a pending approval resolution strictly to the controlled remote host via authenticated `POST /api/v1/approvals/resolve`.
    ///
    /// # Arguments
    ///
    /// - `&RemoteApprovalResolveRequest` - Approval resolution payload targeting the remote host engine.
    ///
    /// # Returns
    ///
    /// - `Result<AgentRpcResponse, String>` - Remote host execution response or transport/auth error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn resolve_remote_approval(
        &self,
        resolve_req: &RemoteApprovalResolveRequest,
    ) -> Result<AgentRpcResponse, String> {
        let url: String = self.build_target_url(PAIR_APPROVALS_RESOLVE_HTTP_PATH);
        let body: Vec<u8> = to_vec(resolve_req)
            .map_err(|err: Error| format!("encode approval resolve request failed: {err}"))?;
        let client: HttpClient = build_bridge_http_client(BRIDGE_CONTROL_HTTP_TIMEOUT_SECS);
        let policy: HttpRetryPolicy = bridge_control_retry_policy();
        let cancel: AtomicBool = AtomicBool::new(false);
        let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
            let mut req: RequestBuilder = client.post(&url);
            self.apply_auth_headers(&mut req);
            let _: &mut RequestBuilder = req.body(body.clone());
            req.send()
        })
        .map_err(|err: String| {
            if err.contains(BRIDGE_HTTP_401_MARKER) {
                ERR_INVALID_PAIRING_TOKEN.to_string()
            } else {
                format!("remote approval resolve failed: {err}")
            }
        })?;
        from_slice(resp.bytes())
            .map_err(|err: Error| format!("decode remote approval response failed: {err}"))
    }

    /// WebAssembly stub returning an unsupported error for synchronous native remote approval forwarding.
    ///
    /// # Arguments
    ///
    /// - `&RemoteApprovalResolveRequest` - Ignored request on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<AgentRpcResponse, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn resolve_remote_approval(
        &self,
        _resolve_req: &RemoteApprovalResolveRequest,
    ) -> Result<AgentRpcResponse, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Requests immediate cancellation of an active remote PC chat turn via `POST /api/v1/chat/cancel`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to cancel on the remote PC.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when the PC bridge accepted the cancellation request.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn cancel_remote_chat(&self, thread_id: &str) -> Result<(), String> {
        let url: String = self.build_target_url(PAIR_CHAT_CANCEL_HTTP_PATH);
        let body: Vec<u8> = to_vec(&RemoteChatCancelRequest::new(thread_id.to_string()))
            .map_err(|err: Error| format!("encode cancel request failed: {err}"))?;
        let client: HttpClient = build_bridge_http_client(BRIDGE_CONTROL_HTTP_TIMEOUT_SECS);
        let policy: HttpRetryPolicy = bridge_control_retry_policy();
        let cancel: AtomicBool = AtomicBool::new(false);
        let _: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
            let mut req: RequestBuilder = client.post(&url);
            self.apply_auth_headers(&mut req);
            let _: &mut RequestBuilder = req.body(body.clone());
            req.send()
        })
        .map_err(|err: String| {
            if err.contains(BRIDGE_HTTP_401_MARKER) {
                ERR_INVALID_PAIRING_TOKEN.to_string()
            } else {
                format!("remote cancel failed: {err}")
            }
        })?;
        Ok(())
    }

    /// WebAssembly stub returning an unsupported error for remote chat cancellation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored thread identifier on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn cancel_remote_chat(&self, _thread_id: &str) -> Result<(), String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Executes a remote agent turn on the paired PC via `POST /api/v1/chat/stream` and delivers live SSE [`LlmStreamEvent`] frames to `on_event`.
    ///
    /// # Arguments
    ///
    /// - `&RemoteChatStreamRequest` - Conversation history, charter, and execution settings to proxy.
    /// - `&AtomicBool` - Cooperative local cancellation flag; when set, triggers `cancel_remote_chat`.
    /// - `EventFn` - Live streaming callback invoked for every incremental event (`Delta`, `ReasoningDelta`, `ToolStarted`, `CallStarted`, `CallFinished`, `CharterUpdated`, `MetricsUpdated`, `DynamicUiMounted`).
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Finalized remote PC turn result or transport/execution error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn stream_remote_chat<EventFn>(
        &self,
        req: &RemoteChatStreamRequest,
        cancel_flag: &AtomicBool,
        mut on_event: EventFn,
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
    {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(ERR_REMOTE_CHAT_CANCELLED.to_string());
        }
        if self
            .get_endpoint_url()
            .trim()
            .starts_with(HTTPS_SCHEME_PREFIX)
        {
            return self.stream_remote_chat_https(req, cancel_flag, &mut on_event);
        }
        self.stream_remote_chat_http_live(req, cancel_flag, &mut on_event)
    }

    /// Streams live incremental SSE frames over raw HTTP/1.1 TCP so every token and tool call renders immediately on mobile.
    ///
    /// # Arguments
    ///
    /// - `&RemoteChatStreamRequest` - Remote chat execution request payload.
    /// - `&AtomicBool` - Cooperative cancellation flag polled between SSE frames.
    /// - `&mut EventFn` - Incremental event callback.
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Final turn result or transport/cancel error.
    #[cfg(not(target_arch = "wasm32"))]
    fn stream_remote_chat_http_live<EventFn>(
        &self,
        req: &RemoteChatStreamRequest,
        cancel_flag: &AtomicBool,
        on_event: &mut EventFn,
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
    {
        let authority: String = parse_peer_authority(self.get_endpoint_url())?;
        let body: Vec<u8> = to_vec(req)
            .map_err(|err: Error| format!("encode remote chat request failed: {err}"))?;
        let connect_timeout: Duration = Duration::from_secs(BRIDGE_CONNECT_TIMEOUT_SECS);
        let mut stream: TcpStream = connect_peer_tcp(&authority, connect_timeout)?;
        let _: Result<(), io::Error> = stream.set_nodelay(true);
        let _: Result<(), io::Error> =
            stream.set_write_timeout(Some(Duration::from_secs(BRIDGE_IO_TIMEOUT_SECS)));
        let _: Result<(), io::Error> =
            stream.set_read_timeout(Some(Duration::from_secs(BRIDGE_IO_TIMEOUT_SECS)));
        let token: &str = self.get_auth_token().as_str();
        let req_head: String = format!(
            "{HTTP_METHOD_POST} {PAIR_CHAT_STREAM_HTTP_PATH} HTTP/1.1\r\nHost: {authority}\r\n{HEADER_BRIDGE_CONTENT_TYPE}: {BRIDGE_MIME_JSON}\r\n{HEADER_BRIDGE_ACCEPT}: {BRIDGE_MIME_EVENT_STREAM}\r\nContent-Length: {}\r\n{HEADER_BRIDGE_AUTHORIZATION}: {BRIDGE_BEARER_PREFIX}{token}\r\n{RPC_TOKEN_HEADER}: {token}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream
            .write_all(req_head.as_bytes())
            .map_err(|err: io::Error| format!("write stream header failed: {err}"))?;
        stream
            .write_all(&body)
            .map_err(|err: io::Error| format!("write stream body failed: {err}"))?;
        stream
            .flush()
            .map_err(|err: io::Error| format!("flush stream request failed: {err}"))?;
        let mut reader: BufReader<TcpStream> = BufReader::new(stream);
        let mut status_line: String = String::new();
        let head_count: usize = reader
            .read_line(&mut status_line)
            .map_err(|err: io::Error| format!("read stream status failed: {err}"))?;
        if head_count == 0 {
            return Err(ERR_MALFORMED_HTTP_RESPONSE.to_string());
        }
        let status_code: u16 = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|code: &str| code.parse::<u16>().ok())
            .unwrap_or(0);
        let mut is_chunked: bool = false;
        loop {
            let mut header_line: String = String::new();
            let count: usize = reader
                .read_line(&mut header_line)
                .map_err(|err: io::Error| format!("read stream header failed: {err}"))?;
            if count == 0 || header_line == "\r\n" || header_line == "\n" {
                break;
            }
            if let Some((key, val)) = header_line.split_once(':')
                && key
                    .trim()
                    .eq_ignore_ascii_case(HEADER_TRANSFER_ENCODING_LOWER)
                && val.to_ascii_lowercase().contains(TRANSFER_ENCODING_CHUNKED)
            {
                is_chunked = true;
            }
        }
        if status_code == 401 {
            return Err(ERR_INVALID_PAIRING_TOKEN.to_string());
        }
        if !(200..300).contains(&status_code) {
            let mut err_body: String = String::new();
            let _: Result<usize, io::Error> = reader.read_to_string(&mut err_body);
            return Err(format!(
                "remote chat stream failed with HTTP {status_code}: {err_body}"
            ));
        }
        let _: Result<(), io::Error> = reader
            .get_ref()
            .set_read_timeout(Some(Duration::from_millis(BRIDGE_SSE_POLL_TIMEOUT_MS)));
        let mut final_outcome: Option<Result<LlmAgentTurnResult, String>> = None;
        let mut line_buf: String = String::new();
        loop {
            if cancel_flag.load(Ordering::Acquire) {
                let _: Result<(), String> = self.cancel_remote_chat(req.get_thread_id().as_str());
                return Err(ERR_REMOTE_CHAT_CANCELLED.to_string());
            }
            line_buf.clear();
            match reader.read_line(&mut line_buf) {
                Ok(0) => break,
                Ok(_) => {
                    if is_chunked && !line_buf.trim_start().starts_with(BRIDGE_SSE_DATA_PREFIX) {
                        continue;
                    }
                    if let Some(outcome) = consume_remote_sse_line(&line_buf, on_event)? {
                        final_outcome = Some(outcome);
                        break;
                    }
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Err(err) => return Err(format!("read remote SSE stream failed: {err}")),
            }
        }
        match final_outcome {
            Some(outcome) => outcome,
            None => Err(ERR_REMOTE_STREAM_INCOMPLETE.to_string()),
        }
    }

    /// Executes `POST /api/v1/chat/stream` over TLS using `http-request` when targeting an `https://` PC tunnel.
    ///
    /// # Arguments
    ///
    /// - `&RemoteChatStreamRequest` - Remote chat execution request payload.
    /// - `&AtomicBool` - Cooperative cancellation flag.
    /// - `&mut EventFn` - Incremental event callback.
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Final turn result or transport/execution error.
    #[cfg(not(target_arch = "wasm32"))]
    fn stream_remote_chat_https<EventFn>(
        &self,
        req: &RemoteChatStreamRequest,
        cancel_flag: &AtomicBool,
        on_event: &mut EventFn,
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
    {
        let url: String = self.build_target_url(PAIR_CHAT_STREAM_HTTP_PATH);
        let body: Vec<u8> = to_vec(req)
            .map_err(|err: Error| format!("encode remote chat request failed: {err}"))?;
        let client: HttpClient = build_bridge_http_client(BRIDGE_HTTPS_STREAM_TIMEOUT_SECS);
        let mut builder: RequestBuilder = client.post(&url);
        self.apply_auth_headers(&mut builder);
        let _: &mut RequestBuilder = builder.header(HEADER_BRIDGE_ACCEPT, BRIDGE_MIME_EVENT_STREAM);
        let _: &mut RequestBuilder = builder.body(body);
        let resp: HttpResponse = builder
            .send()
            .map_err(|err: RequestError| format!("remote stream POST `{url}` failed: {err}"))?;
        let status: usize = resp.get_status_code();
        if status == 401 {
            return Err(ERR_INVALID_PAIRING_TOKEN.to_string());
        }
        if !(200..300).contains(&status) {
            let body_text: String = resp.text();
            return Err(format!(
                "remote chat stream failed with HTTP {status}: {body_text}"
            ));
        }
        let body_text: String = resp.text();
        let mut final_outcome: Option<Result<LlmAgentTurnResult, String>> = None;
        for line in body_text.lines() {
            if cancel_flag.load(Ordering::Acquire) {
                return Err(ERR_REMOTE_CHAT_CANCELLED.to_string());
            }
            if let Some(outcome) = consume_remote_sse_line(line, on_event)? {
                final_outcome = Some(outcome);
                break;
            }
        }
        match final_outcome {
            Some(outcome) => outcome,
            None => Err(ERR_REMOTE_STREAM_INCOMPLETE.to_string()),
        }
    }

    /// WebAssembly stub returning an unsupported error for remote chat streaming.
    ///
    /// # Arguments
    ///
    /// - `&RemoteChatStreamRequest` - Ignored request on WebAssembly.
    /// - `&AtomicBool` - Ignored cancellation flag on WebAssembly.
    /// - `EventFn` - Ignored event callback on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<LlmAgentTurnResult, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn stream_remote_chat<EventFn>(
        &self,
        _req: &RemoteChatStreamRequest,
        _cancel_flag: &AtomicBool,
        _on_event: EventFn,
    ) -> Result<LlmAgentTurnResult, String>
    where
        EventFn: FnMut(LlmStreamEvent),
    {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }
}

/// Static associated API wrappers on `PeerBridgeClient`.
impl PeerBridgeClient {
    /// Parses a single SSE line from `/api/v1/chat/stream`, forwarding incremental events to `on_event` and returning any terminal `Completed` outcome.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single SSE line read from the remote bridge response.
    /// - `&mut EventFn` - Live event callback for incremental streaming events.
    ///
    /// # Returns
    ///
    /// - `Result<Option<Result<LlmAgentTurnResult, String>>, String>` - `Some(outcome)` on terminal `Completed`, `None` for incremental or non-data lines, or decode error.
    pub fn consume_remote_sse_line<EventFn>(
        line: &str,
        on_event: &mut EventFn,
    ) -> Result<Option<Result<LlmAgentTurnResult, String>>, String>
    where
        EventFn: FnMut(LlmStreamEvent),
    {
        consume_remote_sse_line(line, on_event)
    }
}
