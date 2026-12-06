use super::*;

/// Server lifecycle management for native [`PeerBridgeServer`].
#[cfg(not(target_arch = "wasm32"))]
impl PeerBridgeServer {
    /// Starts a non-blocking background HTTP/JSON RPC bridge bound to `bind_addr`.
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
        let listener: TcpListener = TcpListener::bind(bind_addr)
            .map_err(|err: io::Error| format!("bridge bind `{bind_addr}` failed: {err}"))?;
        let local_addr: SocketAddr = listener
            .local_addr()
            .map_err(|err: io::Error| format!("bridge local_addr failed: {err}"))?;
        let endpoint: String = format!("{HTTP_SCHEME_PREFIX}{local_addr}");
        engine.set_bridge_url(endpoint);
        let shutdown: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let loop_flag: Arc<AtomicBool> = shutdown.clone();
        let loop_token: String = auth_token.clone();
        let thread_handle: JoinHandle<()> = spawn(move || {
            for incoming in listener.incoming() {
                if loop_flag.load(Ordering::Acquire) {
                    break;
                }
                if let Ok(stream) = incoming {
                    let _: Result<(), io::Error> = stream.set_nodelay(true);
                    handle_bridge_connection(stream, &engine, &loop_token);
                }
            }
        });
        Ok(Self {
            local_addr,
            auth_token,
            shutdown,
            thread_handle: Some(thread_handle),
        })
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

    /// Stops the background listener cleanly using an instant loopback wake socket and joins its worker thread.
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

/// Automatic graceful cleanup on drop guaranteeing zero leaked bridge sockets or threads.
#[cfg(not(target_arch = "wasm32"))]
impl Drop for PeerBridgeServer {
    /// Signals shutdown and joins the bridge accept thread when dropped.
    fn drop(&mut self) {
        self.stop();
    }
}

/// WebAssembly stub implementation for [`PeerBridgeServer`].
#[cfg(target_arch = "wasm32")]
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

    /// Returns the placeholder bind label on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `String` - Empty bind label.
    #[must_use]
    pub fn endpoint_url(&self) -> String {
        let Self { bind_label } = self;
        bind_label.clone()
    }

    /// Clears the WebAssembly stub bind label cleanly on shutdown.
    pub fn stop(&mut self) {
        let Self { bind_label } = self;
        bind_label.clear();
    }
}

/// Synchronous peer RPC invocation methods for [`PeerBridgeClient`].
impl PeerBridgeClient {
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
        let authority: String = parse_peer_authority(self.get_endpoint_url())?;
        let body: Vec<u8> = to_vec(request).map_err(|err: Error| format!("encode error: {err}"))?;
        let mut stream: TcpStream = TcpStream::connect(&authority)
            .map_err(|err: io::Error| format!("connect `{authority}` failed: {err}"))?;
        let _: Result<(), io::Error> = stream.set_nodelay(true);
        let timeout: Duration = Duration::from_secs(BRIDGE_IO_TIMEOUT_SECS);
        let _: Result<(), io::Error> = stream.set_read_timeout(Some(timeout));
        let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
        let token: &str = self.get_auth_token();
        let req_head: String = format!(
            "{HTTP_METHOD_POST} {RPC_HTTP_PATH} HTTP/1.1\r\nHost: {authority}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{RPC_TOKEN_HEADER}: {token}\r\nConnection: close\r\n\r\n",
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
        let resp_body: &[u8] = response_bytes
            .get(sep_idx + HTTP_HEADER_SEP.len()..)
            .unwrap_or(&[]);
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
}
