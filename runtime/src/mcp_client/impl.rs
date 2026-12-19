use super::*;

/// Terminates and reaps the backing `stdio` MCP child process when a pooled session is dropped.
#[cfg(not(target_arch = "wasm32"))]
impl Drop for PooledStdioSession {
    /// Terminates and reaps the backing child process if it has not already exited.
    fn drop(&mut self) {
        let Self { child, .. } = self;
        if !matches!(child.try_wait(), Ok(Some(_))) {
            let _: Result<(), io::Error> = child.kill();
            let _: Result<ExitStatus, io::Error> = child.wait();
        }
    }
}

/// Handshake, liveness, and JSON-RPC request helpers for [`PooledStdioSession`].
#[cfg(not(target_arch = "wasm32"))]
impl PooledStdioSession {
    /// Runs `initialize` (with protocol-version negotiation) followed by `notifications/initialized` over this freshly spawned session.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical MCP server name for diagnostic messages.
    /// - `Duration` - Maximum wait duration per handshake attempt.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` once the server acknowledges initialization.
    pub(crate) fn handshake(
        &mut self,
        server_name: &str,
        rpc_timeout: Duration,
    ) -> Result<(), String> {
        let Self {
            stdin,
            responses,
            stderr_tail,
            next_req_id,
            ..
        } = self;
        let mut last_err: String = ERR_MCP_INVALID_RESPONSE.to_string();
        for (idx, proto) in MCP_PROTO_VERSIONS.iter().enumerate() {
            let req_id: u64 = MCP_REQ_ID_INITIALIZE.wrapping_add(idx as u64);
            *next_req_id = req_id.wrapping_add(1).max(MCP_REQ_ID_OPERATION);
            let init_req: Value = build_mcp_jsonrpc_request(
                req_id,
                MCP_CLIENT_METHOD_INITIALIZE,
                build_mcp_initialize_params(proto),
            );
            if let Err(err) = write_stdio_jsonrpc_line(stdin, &init_req) {
                return Err(format_mcp_err_with_stderr(err, stderr_tail));
            }
            let init_resp: Value = recv_stdio_jsonrpc_response(responses, req_id, rpc_timeout)
                .map_err(|err: String| format_mcp_err_with_stderr(err, stderr_tail))?;
            match unwrap_mcp_jsonrpc_result(&init_resp, &format!("{server_name} initialize")) {
                Ok(_) => {
                    let notif: Value = build_mcp_initialized_notification();
                    return write_stdio_jsonrpc_line(stdin, &notif)
                        .map_err(|err: String| format_mcp_err_with_stderr(err, stderr_tail));
                }
                Err(err) => {
                    last_err = err;
                }
            }
        }
        Err(format_mcp_err_with_stderr(last_err, stderr_tail))
    }

    /// Returns `true` when the child process has not yet exited.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while `child.try_wait()` reports `Ok(None)`.
    pub(crate) fn is_alive(&mut self) -> bool {
        let Self { child, .. } = self;
        matches!(child.try_wait(), Ok(None))
    }

    /// Sends one JSON-RPC request over this initialized session using a monotonic request identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical MCP server name for diagnostic messages.
    /// - `&str` - JSON-RPC method (`tools/list` or `tools/call`).
    /// - `&Value` - Method parameters JSON object.
    /// - `Duration` - Maximum wait duration for the matching response.
    ///
    /// # Returns
    ///
    /// - `Result<Value, StdioRpcError>` - Unwrapped `result` value, retryable transport error, or non-retryable protocol error.
    pub(crate) fn send_rpc(
        &mut self,
        server_name: &str,
        method: &str,
        params: &Value,
        rpc_timeout: Duration,
    ) -> Result<Value, StdioRpcError> {
        let Self {
            stdin,
            responses,
            stderr_tail,
            next_req_id,
            ..
        } = self;
        let req_id: u64 = *next_req_id;
        *next_req_id = next_req_id.wrapping_add(1).max(MCP_REQ_ID_OPERATION);
        let op_req: Value = build_mcp_jsonrpc_request(req_id, method, params.clone());
        write_stdio_jsonrpc_line(stdin, &op_req).map_err(|err: String| {
            StdioRpcError::Transport(format_mcp_err_with_stderr(err, stderr_tail))
        })?;
        let op_resp: Value = recv_stdio_jsonrpc_response(responses, req_id, rpc_timeout).map_err(
            |err: String| StdioRpcError::Transport(format_mcp_err_with_stderr(err, stderr_tail)),
        )?;
        unwrap_mcp_jsonrpc_result(&op_resp, &format!("{server_name} {method}"))
            .map_err(StdioRpcError::Protocol)
    }
}

/// Slot eviction helpers for [`McpStdioPoolState`].
#[cfg(not(target_arch = "wasm32"))]
impl McpStdioPoolState {
    /// Removes idle slots whose age meets or exceeds `idle_ttl` and are not currently borrowed by an in-flight RPC.
    ///
    /// # Arguments
    ///
    /// - `Instant` - Current monotonic timestamp.
    ///
    /// # Returns
    ///
    /// - `Vec<StdioPoolSlot>` - Removed slots to be dropped outside the pool lock.
    pub(crate) fn take_expired(&mut self, now: Instant) -> Vec<StdioPoolSlot> {
        let Self {
            slots, idle_ttl, ..
        } = self;
        let expired_keys: Vec<String> = slots
            .iter()
            .filter(|(_, slot): &(&String, &StdioPoolSlot)| {
                now.saturating_duration_since(slot.last_used) >= *idle_ttl
                    && Arc::strong_count(&slot.session) == 1
            })
            .map(|(key, _): (&String, &StdioPoolSlot)| key.clone())
            .collect();
        let mut evicted: Vec<StdioPoolSlot> = Vec::with_capacity(expired_keys.len());
        for key in expired_keys.into_iter() {
            if let Some(slot) = slots.remove(&key) {
                evicted.push(slot);
            }
        }
        evicted
    }

    /// Evicts least-recently-used idle slots until capacity remains for `incoming_key` or no idle slots remain.
    ///
    /// # Arguments
    ///
    /// - `&str` - Server key about to be inserted.
    ///
    /// # Returns
    ///
    /// - `Vec<StdioPoolSlot>` - Evicted slots to be dropped outside the pool lock.
    pub(crate) fn take_lru_for_capacity(&mut self, incoming_key: &str) -> Vec<StdioPoolSlot> {
        let Self {
            slots, max_conns, ..
        } = self;
        let mut evicted: Vec<StdioPoolSlot> = Vec::new();
        while slots.len() >= *max_conns && !slots.contains_key(incoming_key) {
            let lru_key: Option<String> = slots
                .iter()
                .filter(|(_, slot): &(&String, &StdioPoolSlot)| {
                    Arc::strong_count(&slot.session) == 1
                })
                .min_by_key(|(_, slot): &(&String, &StdioPoolSlot)| slot.last_used)
                .map(|(key, _): (&String, &StdioPoolSlot)| key.clone());
            let Some(victim_key) = lru_key else {
                break;
            };
            if let Some(slot) = slots.remove(&victim_key) {
                evicted.push(slot);
            }
        }
        evicted
    }
}

/// Default pool configuration (`16` max connections, `300s` idle TTL) for [`McpStdioPool`].
impl Default for McpStdioPool {
    /// Creates a pool configured with [`MCP_STDIO_POOL_DEFAULT_MAX_CONNS`] and [`MCP_STDIO_POOL_DEFAULT_IDLE_TTL_SECS`].
    ///
    /// # Returns
    ///
    /// - `Self` - Default persistent `stdio` MCP connection pool.
    fn default() -> Self {
        Self::with_config(
            MCP_STDIO_POOL_DEFAULT_MAX_CONNS,
            Duration::from_secs(MCP_STDIO_POOL_DEFAULT_IDLE_TTL_SECS),
        )
    }
}

/// Native persistent `stdio` connection pooling methods for [`McpStdioPool`].
#[cfg(not(target_arch = "wasm32"))]
impl McpStdioPool {
    /// Creates a new [`McpStdioPool`] bounded by `max_conns` (clamped `>= 1`) and `idle_ttl`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum number of concurrent pooled child processes (`0` is clamped to `1`).
    /// - `Duration` - Idle time-to-live after which unused child processes are evicted and reaped.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty configured persistent `stdio` MCP connection pool.
    #[must_use]
    pub fn with_config(max_conns: usize, idle_ttl: Duration) -> Self {
        Self {
            state: Arc::new(RwLock::new(McpStdioPoolState {
                slots: BTreeMap::new(),
                max_conns: max_conns.max(1),
                idle_ttl,
                is_shutdown: false,
            })),
        }
    }

    /// Removes `key` from the pool table only if its entry still points to `session_arc`, dropping the slot outside the lock.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical server key.
    /// - `&Arc<RwLock<PooledStdioSession>>` - Expected session handle to remove.
    fn remove_if_same(&self, key: &str, session_arc: &Arc<RwLock<PooledStdioSession>>) {
        let Self { state } = self;
        let removed: Option<StdioPoolSlot> = {
            let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
            if guard
                .slots
                .get(key)
                .is_some_and(|slot: &StdioPoolSlot| Arc::ptr_eq(&slot.session, session_arc))
            {
                guard.slots.remove(key)
            } else {
                None
            }
        };
        drop(removed);
    }

    /// Refreshes `last_used` for `key` when its slot still points to `session_arc`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical server key.
    /// - `&Arc<RwLock<PooledStdioSession>>` - Expected session handle to touch.
    fn touch_if_same(&self, key: &str, session_arc: &Arc<RwLock<PooledStdioSession>>) {
        let Self { state } = self;
        let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
        if let Some(slot) = guard.slots.get_mut(key)
            && Arc::ptr_eq(&slot.session, session_arc)
        {
            slot.last_used = Instant::now();
        }
    }

    /// Executes one JSON-RPC method against a pooled `stdio` MCP server, transparently reconnecting once on dead-child or transport failure while preserving JSON-RPC application errors without respawning.
    ///
    /// # Arguments
    ///
    /// - `&McpServerSpec` - Target `stdio` MCP server specification.
    /// - `&str` - JSON-RPC method name (`tools/list` or `tools/call`).
    /// - `Value` - Method parameters JSON object.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Unwrapped JSON-RPC `result` value or transport/protocol error diagnostic.
    pub fn call(&self, spec: &McpServerSpec, method: &str, params: Value) -> Result<Value, String> {
        let Self { state } = self;
        let trimmed_name: &str = spec.get_name().trim();
        let key: String = if trimmed_name.is_empty() {
            spec.get_command_or_url().trim().to_string()
        } else {
            trimmed_name.to_string()
        };
        let spec_hash: u64 = compute_mcp_spec_hash(spec);
        let (existing_arc, evicted): (Option<Arc<RwLock<PooledStdioSession>>>, Vec<StdioPoolSlot>) = {
            let now: Instant = Instant::now();
            let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
            let mut dropped: Vec<StdioPoolSlot> = guard.take_expired(now);
            if guard.is_shutdown {
                drop(guard);
                drop(dropped);
                return Err(ERR_MCP_POOL_SHUTDOWN.to_string());
            }
            let matched: Option<Arc<RwLock<PooledStdioSession>>> = guard
                .slots
                .get_mut(&key)
                .filter(|slot: &&mut StdioPoolSlot| slot.spec_hash == spec_hash)
                .map(|slot: &mut StdioPoolSlot| {
                    slot.last_used = now;
                    Arc::clone(&slot.session)
                });
            if matched.is_none()
                && let Some(stale) = guard.slots.remove(&key)
            {
                dropped.push(stale);
            }
            (matched, dropped)
        };
        drop(evicted);
        let rpc_timeout: Duration = Duration::from_millis(spec.effective_timeout_ms());
        if let Some(session_arc) = existing_arc {
            let attempt: Option<Result<Value, StdioRpcError>> = {
                let mut session_guard: RwLockWriteGuard<'_, PooledStdioSession> =
                    safe_rwlock_write(&session_arc);
                if session_guard.is_alive() {
                    Some(session_guard.send_rpc(spec.get_name(), method, &params, rpc_timeout))
                } else {
                    None
                }
            };
            match attempt {
                Some(Ok(val)) => {
                    self.touch_if_same(&key, &session_arc);
                    return Ok(val);
                }
                Some(Err(StdioRpcError::Protocol(msg))) => {
                    self.touch_if_same(&key, &session_arc);
                    return Err(msg);
                }
                Some(Err(StdioRpcError::Transport(_))) | None => {
                    self.remove_if_same(&key, &session_arc);
                    drop(session_arc);
                }
            }
        }
        let mut fresh: PooledStdioSession = spawn_and_init_stdio_session(spec)?;
        let fresh_pid: u32 = fresh.pid;
        let outcome: Result<Value, String> =
            match fresh.send_rpc(spec.get_name(), method, &params, rpc_timeout) {
                Ok(val) => Ok(val),
                Err(StdioRpcError::Protocol(msg)) => Err(msg),
                Err(StdioRpcError::Transport(msg)) => return Err(msg),
            };
        let (rejected_shutdown, displaced): (bool, Vec<StdioPoolSlot>) = {
            let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
            if guard.is_shutdown {
                (true, Vec::new())
            } else {
                let mut dropped: Vec<StdioPoolSlot> = guard.take_lru_for_capacity(&key);
                let new_slot: StdioPoolSlot = StdioPoolSlot {
                    session: Arc::new(RwLock::new(fresh)),
                    spec_hash,
                    pid: fresh_pid,
                    last_used: Instant::now(),
                };
                if let Some(prev) = guard.slots.insert(key, new_slot) {
                    dropped.push(prev);
                }
                (false, dropped)
            }
        };
        drop(displaced);
        if rejected_shutdown {
            return Err(ERR_MCP_POOL_SHUTDOWN.to_string());
        }
        outcome
    }

    /// Evicts and reaps every idle pooled session older than `idle_ttl`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of idle child sessions evicted and terminated.
    pub fn evict_idle(&self) -> usize {
        let Self { state } = self;
        let evicted: Vec<StdioPoolSlot> = {
            let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
            guard.take_expired(Instant::now())
        };
        let count: usize = evicted.len();
        drop(evicted);
        count
    }

    /// Removes and reaps the pooled session registered for `server_name`, if present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical MCP server name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an entry was removed and terminated.
    pub fn remove_server(&self, server_name: &str) -> bool {
        let Self { state } = self;
        let removed: Option<StdioPoolSlot> = {
            let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
            guard.slots.remove(server_name.trim())
        };
        let found: bool = removed.is_some();
        drop(removed);
        found
    }

    /// Terminates and removes all pooled sessions while leaving the pool open for future connections.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of pooled sessions terminated and removed.
    pub fn clear(&self) -> usize {
        let Self { state } = self;
        let drained: BTreeMap<String, StdioPoolSlot> = {
            let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
            take(&mut guard.slots)
        };
        let count: usize = drained.len();
        drop(drained);
        count
    }

    /// Cooperatively shuts down the pool, terminating and reaping all pooled sessions and rejecting subsequent spawns.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of pooled sessions terminated and removed.
    pub fn shutdown(&self) -> usize {
        let Self { state } = self;
        let drained: BTreeMap<String, StdioPoolSlot> = {
            let mut guard: RwLockWriteGuard<'_, McpStdioPoolState> = safe_rwlock_write(state);
            guard.is_shutdown = true;
            take(&mut guard.slots)
        };
        let count: usize = drained.len();
        drop(drained);
        count
    }

    /// Returns the number of currently tracked pooled `stdio` sessions.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of sessions stored in the pool table.
    #[must_use]
    pub fn active_count(&self) -> usize {
        let Self { state } = self;
        let guard: RwLockReadGuard<'_, McpStdioPoolState> = safe_rwlock_read(state);
        guard.slots.len()
    }

    /// Returns the operating-system PID currently backing `server_name`, if pooled.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical MCP server name.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Child process PID when pooled.
    #[must_use]
    pub fn server_pid(&self, server_name: &str) -> Option<u32> {
        let Self { state } = self;
        let guard: RwLockReadGuard<'_, McpStdioPoolState> = safe_rwlock_read(state);
        guard
            .slots
            .get(server_name.trim())
            .map(|slot: &StdioPoolSlot| slot.pid)
    }
}

/// WebAssembly stubs for [`McpStdioPool`] where native child processes are unavailable.
#[cfg(target_arch = "wasm32")]
impl McpStdioPool {
    /// Creates an inert [`McpStdioPool`] stub on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `usize` - Ignored maximum connection count on WebAssembly.
    /// - `Duration` - Ignored idle TTL on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Self` - Inert WebAssembly pool handle.
    #[must_use]
    pub fn with_config(max_conns: usize, idle_ttl: Duration) -> Self {
        let _: (usize, Duration) = (max_conns, idle_ttl);
        Self { marker: 0 }
    }

    /// Rejects `stdio` MCP invocations cleanly on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&McpServerSpec` - Ignored server specification on WebAssembly.
    /// - `&str` - Ignored JSON-RPC method on WebAssembly.
    /// - `Value` - Ignored JSON-RPC parameters on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Unsupported error diagnostic on WebAssembly.
    pub fn call(&self, spec: &McpServerSpec, method: &str, params: Value) -> Result<Value, String> {
        let _: (&McpServerSpec, &str, &Value, usize) = (spec, method, &params, self.active_count());
        Err(ERR_MCP_WASM_UNSUPPORTED.to_string())
    }

    /// No-op idle eviction returning `0` on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0` on WebAssembly.
    pub fn evict_idle(&self) -> usize {
        self.active_count()
    }

    /// No-op server removal returning `false` on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored server name on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `false` on WebAssembly.
    pub fn remove_server(&self, server_name: &str) -> bool {
        let _: (&str, usize) = (server_name, self.active_count());
        false
    }

    /// No-op clear returning `0` on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0` on WebAssembly.
    pub fn clear(&self) -> usize {
        self.active_count()
    }

    /// No-op shutdown returning `0` on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0` on WebAssembly.
    pub fn shutdown(&self) -> usize {
        self.active_count()
    }

    /// Returns `0` active pooled sessions on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0` on WebAssembly.
    #[must_use]
    pub fn active_count(&self) -> usize {
        let Self { marker } = self;
        usize::from(*marker)
    }

    /// Returns `None` for any server PID on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored server name on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Always `None` on WebAssembly.
    #[must_use]
    pub fn server_pid(&self, server_name: &str) -> Option<u32> {
        let _: (&str, usize) = (server_name, self.active_count());
        None
    }
}

/// Tool discovery, persistent `stdio` pooling, invocation, and lock-safe caching methods for [`McpClientManager`].
impl McpClientManager {
    /// Creates a new [`McpClientManager`] with an empty discovered-tool cache and default persistent `stdio` pool.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-use MCP JSON-RPC 2.0 client manager.
    #[must_use]
    pub fn create() -> Self {
        Self::default()
    }

    /// Creates a new [`McpClientManager`] backed by a custom [`McpStdioPool`].
    ///
    /// # Arguments
    ///
    /// - `McpStdioPool` - Configured persistent `stdio` MCP connection pool.
    ///
    /// # Returns
    ///
    /// - `Self` - MCP client manager reusing `stdio_pool`.
    #[must_use]
    pub fn with_stdio_pool(stdio_pool: McpStdioPool) -> Self {
        Self {
            discovered_tools: Arc::new(RwLock::new(BTreeMap::new())),
            stdio_pool,
        }
    }

    /// Converts a discovered [`McpDiscoveredTool`] into an OpenAI-format function tool schema [`Value`].
    ///
    /// # Arguments
    ///
    /// - `&McpDiscoveredTool` - Discovered MCP tool descriptor.
    ///
    /// # Returns
    ///
    /// - `Value` - OpenAI-compatible function tool schema JSON object.
    #[must_use]
    pub fn tool_to_openai_schema(tool: &McpDiscoveredTool) -> Value {
        mcp_discovered_tool_to_openai_schema(tool)
    }

    /// Returns a reference to this manager's persistent `stdio` connection pool.
    ///
    /// # Returns
    ///
    /// - `&McpStdioPool` - Underlying `stdio` connection pool.
    #[must_use]
    pub fn stdio_pool(&self) -> &McpStdioPool {
        let Self { stdio_pool, .. } = self;
        stdio_pool
    }

    /// Shuts down this manager's persistent `stdio` pool, terminating and reaping all pooled child processes.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of pooled child sessions terminated.
    pub fn shutdown_stdio_pool(&self) -> usize {
        self.stdio_pool().shutdown()
    }

    /// Terminates and removes all pooled child sessions inside the process-wide shared `stdio` pool without closing it to future calls.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of shared pooled child sessions terminated.
    pub fn clear_shared_stdio_pool() -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        {
            SHARED_MCP_STDIO_POOL.get().map_or(0, McpStdioPool::clear)
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }

    /// Acquires a shared read guard over the cached tool registry without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockReadGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>>` - Active read guard when lock acquisition succeeds.
    fn read_cache(&self) -> Option<RwLockReadGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>> {
        let Self {
            discovered_tools, ..
        } = self;
        try_safe_rwlock_read(discovered_tools)
    }

    /// Acquires an exclusive write guard over the cached tool registry without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockWriteGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>>` - Active write guard when lock acquisition succeeds.
    fn write_cache(
        &self,
    ) -> Option<RwLockWriteGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>> {
        let Self {
            discovered_tools, ..
        } = self;
        try_safe_rwlock_write(discovered_tools)
    }

    /// Connects to the MCP server described by `spec` (reusing the persistent `stdio` pool when `Stdio`), runs `tools/list`, caches the discovered tools, and returns them.
    ///
    /// # Arguments
    ///
    /// - `&McpServerSpec` - Target MCP server transport and connection specification.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<McpDiscoveredTool>, String>` - Discovered server tools or transport/protocol error.
    pub fn discover_server_tools(
        &self,
        spec: &McpServerSpec,
    ) -> Result<Vec<McpDiscoveredTool>, String> {
        let tools: Vec<McpDiscoveredTool> =
            discover_mcp_server_tools_with_pool(spec, self.stdio_pool())?;
        if let Some(mut guard) = self.write_cache() {
            let _: Option<Vec<McpDiscoveredTool>> =
                guard.insert(spec.get_name().clone(), tools.clone());
        }
        Ok(tools)
    }

    /// Resolves `discovered` on demand from its source configuration (including headers, env, and placeholder expansion) and runs `tools/list`.
    ///
    /// # Arguments
    ///
    /// - `&DiscoveredMcpServer` - Redacted MCP server descriptor returned by local discovery.
    /// - `&Path` - Workspace root directory for placeholder expansion.
    /// - `Option<&Path>` - Optional user home directory for placeholder expansion and plugin-root lookup.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<McpDiscoveredTool>, String>` - Discovered server tools or transport/protocol error.
    pub fn discover_discovered_server_tools(
        &self,
        discovered: &DiscoveredMcpServer,
        workspace_root: &Path,
        user_home: Option<&Path>,
    ) -> Result<Vec<McpDiscoveredTool>, String> {
        let spec: McpServerSpec =
            resolve_mcp_server_spec(discovered, workspace_root, user_home, &[]);
        self.discover_server_tools(&spec)
    }

    /// Invokes `tool_name` on the MCP server described by `spec` (reusing the persistent `stdio` pool when `Stdio`) and returns the extracted result string.
    ///
    /// # Arguments
    ///
    /// - `&McpServerSpec` - Target MCP server transport and connection specification.
    /// - `&str` - Tool name registered on the MCP server.
    /// - `&Value` - JSON arguments object passed to `tools/call`.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Tool text or JSON result payload, or transport/protocol error.
    pub fn call_mcp_tool(
        &self,
        spec: &McpServerSpec,
        tool_name: &str,
        args: &Value,
    ) -> Result<String, String> {
        call_mcp_server_tool_with_pool(spec, tool_name, args, self.stdio_pool())
    }

    /// Returns previously cached tools for `server_name`, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical MCP server name.
    ///
    /// # Returns
    ///
    /// - `Vec<McpDiscoveredTool>` - Cloned cached tool list (empty when not yet discovered).
    #[must_use]
    pub fn cached_tools(&self, server_name: &str) -> Vec<McpDiscoveredTool> {
        let Some(guard) = self.read_cache() else {
            return Vec::new();
        };
        guard.get(server_name).cloned().unwrap_or_default()
    }

    /// Clears all cached MCP tool discovery entries across every server.
    pub fn clear_cache(&self) {
        if let Some(mut guard) = self.write_cache() {
            guard.clear();
        }
    }
}
