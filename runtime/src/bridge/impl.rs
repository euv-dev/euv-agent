use super::*;

/// Automatic volatile zeroization of ephemeral credentials when [`ResolvedRemoteChatModel`] is dropped.
impl Drop for ResolvedRemoteChatModel {
    /// Zeroizes API key, base URL, and custom headers when this resolved model originated from an ephemeral lease.
    fn drop(&mut self) {
        let Self {
            profile,
            is_ephemeral,
            ..
        } = self;
        if *is_ephemeral {
            EphemeralCrypto::zeroize_string(profile.get_mut_api_key());
            EphemeralCrypto::zeroize_string(profile.get_mut_base_url());
            EphemeralCrypto::zeroize_map(profile.get_mut_custom_headers());
        }
    }
}

/// RAM-only ephemeral lease vault operations for [`EphemeralModelVault`].
#[cfg(not(target_arch = "wasm32"))]
impl EphemeralModelVault {
    /// Sweeps expired leases and inserts a new ephemeral lease clamped to `10..=600` seconds.
    ///
    /// # Arguments
    ///
    /// - `String` - Unique ephemeral lease identifier.
    /// - `EphemeralModelForwardPayload` - Decrypted ephemeral model payload.
    /// - `u64` - Requested TTL in seconds (`0` defaults to `120`).
    pub(crate) fn insert(
        &self,
        lease_id: String,
        payload: EphemeralModelForwardPayload,
        ttl_secs: u64,
    ) {
        let clamped: u64 = EphemeralCrypto::clamp_ephemeral_ttl(ttl_secs);
        self.insert_with_duration(lease_id, payload, Duration::from_secs(clamped));
    }

    /// Sweeps expired leases and inserts a new ephemeral lease valid for `ttl`.
    ///
    /// # Arguments
    ///
    /// - `String` - Unique ephemeral lease identifier.
    /// - `EphemeralModelForwardPayload` - Decrypted ephemeral model payload.
    /// - `Duration` - Explicit lease lifetime duration.
    pub(crate) fn insert_with_duration(
        &self,
        lease_id: String,
        payload: EphemeralModelForwardPayload,
        ttl: Duration,
    ) {
        let Self { leases } = self;
        let now: Instant = Instant::now();
        let mut guard: RwLockWriteGuard<'_, HashMap<String, EphemeralModelLease>> =
            write_bridge_lock(leases);
        guard.retain(|_key: &String, entry: &mut EphemeralModelLease| entry.expires_at > now);
        let _: Option<EphemeralModelLease> = guard.insert(
            lease_id,
            EphemeralModelLease {
                payload,
                expires_at: now + ttl,
            },
        );
    }

    /// Resolves a live unexpired ephemeral lease into its synthetic [`ModelProviderProfile`], secret scrub list, and display label.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active ephemeral lease identifier.
    ///
    /// # Returns
    ///
    /// - `Option<(ModelProviderProfile, Vec<String>, String)>` - Synthetic profile, secret scrub strings, and display label if live.
    #[must_use]
    pub(crate) fn resolve_profile(
        &self,
        lease_id: &str,
    ) -> Option<(ModelProviderProfile, Vec<String>, String)> {
        let Self { leases } = self;
        let now: Instant = Instant::now();
        let guard: RwLockReadGuard<'_, HashMap<String, EphemeralModelLease>> =
            read_bridge_lock(leases);
        let entry: &EphemeralModelLease = guard.get(lease_id)?;
        if entry.expires_at <= now {
            return None;
        }
        let eph_profile: ModelProviderProfile =
            entry.payload.to_ephemeral_provider_profile(lease_id);
        let secrets: Vec<String> = entry.payload.collect_sensitive_values();
        let display_label: String = if entry.payload.get_model_id().trim().is_empty() {
            BRIDGE_EPHEMERAL_FALLBACK_LABEL.to_string()
        } else {
            entry.payload.get_model_id().clone()
        };
        Some((eph_profile, secrets, display_label))
    }

    /// Removes and zeroizes all expired ephemeral leases from RAM.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of expired leases purged and zeroized.
    pub(crate) fn sweep_expired(&self) -> usize {
        let Self { leases } = self;
        let now: Instant = Instant::now();
        let mut guard: RwLockWriteGuard<'_, HashMap<String, EphemeralModelLease>> =
            write_bridge_lock(leases);
        let before: usize = guard.len();
        guard.retain(|_key: &String, entry: &mut EphemeralModelLease| entry.expires_at > now);
        before.saturating_sub(guard.len())
    }

    /// Immediately removes and zeroizes the lease matching `lease_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ephemeral lease identifier to purge.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active lease matched and was purged.
    pub(crate) fn revoke(&self, lease_id: &str) -> bool {
        let Self { leases } = self;
        let now: Instant = Instant::now();
        let mut guard: RwLockWriteGuard<'_, HashMap<String, EphemeralModelLease>> =
            write_bridge_lock(leases);
        guard.retain(|_key: &String, entry: &mut EphemeralModelLease| entry.expires_at > now);
        guard.remove(lease_id).is_some()
    }

    /// Immediately clears and zeroizes every active ephemeral lease in RAM.
    pub(crate) fn clear_all(&self) {
        let Self { leases } = self;
        let mut guard: RwLockWriteGuard<'_, HashMap<String, EphemeralModelLease>> =
            write_bridge_lock(leases);
        guard.clear();
    }

    /// Sweeps expired leases and returns the current number of active RAM leases.
    ///
    /// # Returns
    ///
    /// - `usize` - Active unexpired ephemeral lease count.
    #[must_use]
    pub(crate) fn active_count(&self) -> usize {
        let Self { leases } = self;
        let now: Instant = Instant::now();
        let mut guard: RwLockWriteGuard<'_, HashMap<String, EphemeralModelLease>> =
            write_bridge_lock(leases);
        guard.retain(|_key: &String, entry: &mut EphemeralModelLease| entry.expires_at > now);
        guard.len()
    }
}

/// RAII cleanup dropping and zeroizing the tracked ephemeral lease on every exit path.
#[cfg(not(target_arch = "wasm32"))]
impl Drop for EphemeralLeaseGuard {
    /// Purges the active lease from the host vault and wipes the lease identifier.
    fn drop(&mut self) {
        let Self { vault, lease_id } = self;
        let _: bool = vault.revoke(lease_id.as_str());
        EphemeralCrypto::zeroize_string(lease_id);
    }
}

/// Secret error scrubbing helpers for [`SecretScrubber`].
#[cfg(not(target_arch = "wasm32"))]
impl SecretScrubber {
    /// Scrubs all tracked ephemeral secrets from `text`, replacing them with `"[REDACTED]"`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate outbound error text.
    ///
    /// # Returns
    ///
    /// - `String` - Scrubbed error message safe for wire transmission.
    #[must_use]
    pub(crate) fn scrub(&self, text: &str) -> String {
        let Self { secrets } = self;
        EphemeralCrypto::scrub_secrets(text, secrets.as_slice())
    }

    /// Recursively scrubs all tracked ephemeral secrets from every text, call, checkpoint, and nested subagent payload on `event`.
    ///
    /// # Arguments
    ///
    /// - `&mut RemoteStreamEvent` - Outbound SSE stream event mutated in place before serialization.
    pub(crate) fn scrub_remote_stream_event(&self, event: &mut RemoteStreamEvent) {
        let Self { secrets } = self;
        if secrets.is_empty() {
            return;
        }
        match event {
            RemoteStreamEvent::Delta(text)
            | RemoteStreamEvent::ReasoningDelta(text)
            | RemoteStreamEvent::ToolStarted(text) => {
                *text = self.scrub(text.as_str());
            }
            RemoteStreamEvent::CallStarted(record) | RemoteStreamEvent::CallFinished(record) => {
                self.scrub_call_record(record);
            }
            RemoteStreamEvent::TurnCheckpoint(messages) => {
                for message in messages.iter_mut() {
                    self.scrub_chat_message(message);
                }
            }
            RemoteStreamEvent::SubagentStarted(sub) | RemoteStreamEvent::SubagentFinished(sub) => {
                self.scrub_subagent_event(sub);
            }
            RemoteStreamEvent::SubagentEvent { event: inner, .. } => {
                self.scrub_remote_stream_event(inner);
            }
            RemoteStreamEvent::Completed(outcome_box) => match &mut **outcome_box {
                Ok(turn_result) => {
                    let clean_md: String = self.scrub(turn_result.get_assistant_markdown());
                    let clean_reasoning: String = self.scrub(turn_result.get_reasoning_content());
                    let _: &mut LlmAgentTurnResult = turn_result
                        .set_assistant_markdown(clean_md)
                        .set_reasoning_content(clean_reasoning);
                    for record in turn_result.get_mut_call_records().iter_mut() {
                        self.scrub_call_record(record);
                    }
                    for message in turn_result.get_mut_suspended_convo().iter_mut() {
                        self.scrub_chat_message(message);
                    }
                }
                Err(err_msg) => {
                    *err_msg = self.scrub(err_msg.as_str());
                }
            },
            RemoteStreamEvent::CharterUpdated(_)
            | RemoteStreamEvent::MetricsUpdated(_)
            | RemoteStreamEvent::DynamicUiMounted(_)
            | RemoteStreamEvent::PromptEpochRefreshed(_) => {}
        }
    }

    /// Scrubs all tracked ephemeral secrets from an [`AgentCallRecord`] payload in place.
    ///
    /// # Arguments
    ///
    /// - `&mut AgentCallRecord` - Call record mutated in place.
    fn scrub_call_record(&self, record: &mut AgentCallRecord) {
        let clean_args: String = self.scrub(record.get_arguments_json());
        let clean_output: String = self.scrub(record.get_output_text());
        let _: &mut AgentCallRecord = record
            .set_arguments_json(clean_args)
            .set_output_text(clean_output);
    }

    /// Scrubs all tracked ephemeral secrets from an [`LlmChatMessage`] payload in place.
    ///
    /// # Arguments
    ///
    /// - `&mut LlmChatMessage` - Chat message mutated in place.
    fn scrub_chat_message(&self, message: &mut LlmChatMessage) {
        let clean_content: String = self.scrub(message.get_content());
        let clean_reasoning: String = self.scrub(message.get_reasoning_content());
        let _: &mut LlmChatMessage = message
            .set_content(clean_content)
            .set_reasoning_content(clean_reasoning);
        for call in message.get_mut_tool_calls().iter_mut() {
            let clean_args: String = self.scrub(call.get_arguments_json());
            let _: &mut LlmToolCall = call.set_arguments_json(clean_args);
        }
    }

    /// Scrubs all tracked ephemeral secrets from a [`SubagentLifecycleEvent`] payload in place.
    ///
    /// # Arguments
    ///
    /// - `&mut SubagentLifecycleEvent` - Subagent lifecycle event mutated in place.
    fn scrub_subagent_event(&self, sub: &mut SubagentLifecycleEvent) {
        let clean_brief: String = self.scrub(sub.get_brief());
        let clean_output: String = self.scrub(sub.get_output_markdown());
        let clean_full_output: String = self.scrub(sub.get_full_output_markdown());
        let clean_reasoning: String = self.scrub(sub.get_reasoning_content());
        let _: &mut SubagentLifecycleEvent = sub
            .set_brief(clean_brief)
            .set_output_markdown(clean_output)
            .set_full_output_markdown(clean_full_output)
            .set_reasoning_content(clean_reasoning);
        for record in sub.get_mut_call_records().iter_mut() {
            self.scrub_call_record(record);
        }
    }
}

/// Automatic zeroization of tracked secret copies when [`SecretScrubber`] drops.
#[cfg(not(target_arch = "wasm32"))]
impl Drop for SecretScrubber {
    /// Overwrites every stored secret string via volatile writes on drop.
    fn drop(&mut self) {
        let Self { secrets } = self;
        for secret in secrets.iter_mut() {
            EphemeralCrypto::zeroize_string(secret);
        }
        secrets.clear();
    }
}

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
        let model_catalog: Arc<RwLock<HostModelCatalogState>> =
            Arc::new(RwLock::new(HostModelCatalogState::default()));
        let ephemeral_vault: EphemeralModelVault = EphemeralModelVault::default();
        let loop_flag: Arc<AtomicBool> = shutdown.clone();
        let loop_ctx: BridgeRuntimeContext = BridgeRuntimeContext {
            engine,
            auth_token: auth_token.clone(),
            chat_executor: chat_executor.clone(),
            config_exporter: config_exporter.clone(),
            active_model_label: active_model_label.clone(),
            active_cancels: active_cancels.clone(),
            model_catalog: model_catalog.clone(),
            ephemeral_vault: ephemeral_vault.clone(),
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
            model_catalog,
            ephemeral_vault,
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

    /// Publishes the host's configured model profiles into the sanitized remote catalog and internal profile lookup table.
    ///
    /// # Arguments
    ///
    /// - `String` - Identifier of the host's currently active model profile.
    /// - `Vec<ModelProviderProfile>` - Host-configured provider profiles (never includes ephemeral leases).
    pub fn set_remote_model_catalog(
        &self,
        active_profile_id: String,
        profiles: Vec<ModelProviderProfile>,
    ) {
        let Self { model_catalog, .. } = self;
        let mut entries: Vec<RemoteModelCatalogEntry> = Vec::with_capacity(profiles.len());
        let mut profiles_by_id: HashMap<String, ModelProviderProfile> =
            HashMap::with_capacity(profiles.len());
        for profile in profiles.into_iter() {
            let pid: &str = profile.get_id().as_str();
            if pid.trim().is_empty() || pid.starts_with(EPHEMERAL_PROFILE_ID_PREFIX) {
                continue;
            }
            let is_active: bool = pid == active_profile_id.as_str();
            entries.push(RemoteModelCatalogEntry::from_profile(&profile, is_active));
            let _: Option<ModelProviderProfile> = profiles_by_id.insert(pid.to_string(), profile);
        }
        let mut guard: RwLockWriteGuard<'_, HostModelCatalogState> =
            write_bridge_lock(model_catalog);
        let changed: bool = guard.entries != entries
            || guard.active_profile_id != active_profile_id
            || (guard.catalog_version == 0 && !entries.is_empty());
        if changed {
            guard.catalog_version = guard.catalog_version.saturating_add(1);
            guard.updated_at_ms = current_runtime_epoch_ms();
        }
        guard.active_profile_id = active_profile_id;
        guard.entries = entries;
        guard.profiles_by_id = profiles_by_id;
    }

    /// Returns the number of currently active unexpired ephemeral model leases held in host RAM.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of live RAM-only ephemeral leases.
    #[must_use]
    pub fn ephemeral_lease_count(&self) -> usize {
        let Self {
            ephemeral_vault, ..
        } = self;
        ephemeral_vault.active_count()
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

    /// Generates a cryptographically secure lowercase hex bearer token backed by OS CSPRNG entropy (`ring::rand::SystemRandom`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of random entropy bytes to sample (clamped to `16..=64`).
    ///
    /// # Returns
    ///
    /// - `String` - Lowercase hex-encoded cryptographically random token (`2 * clamped_bytes` hex chars).
    #[must_use]
    pub fn generate_secure_hex_token(num_bytes: usize) -> String {
        let byte_len: usize = num_bytes.clamp(16, 64);
        let mut buf: Vec<u8> = vec![0_u8; byte_len];
        let rng: SystemRandom = SystemRandom::new();
        if rand::SecureRandom::fill(&rng, &mut buf).is_err() {
            let now_ns: u128 = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|dur: Duration| dur.as_nanos())
                .unwrap_or(0);
            let seed: String = format!("{now_ns}:{}:{}", process::id(), byte_len);
            let digest: [u8; 32] = EphemeralCrypto::sha256(seed.as_bytes());
            for (idx, slot) in buf.iter_mut().enumerate() {
                *slot = digest[idx % digest.len()];
            }
        }
        let mut hex: String = String::with_capacity(byte_len * 2);
        for byte in buf.iter() {
            let hi: u8 = byte >> 4;
            let lo: u8 = byte & 0x0f;
            hex.push(char::from(if hi < 10 { b'0' + hi } else { b'a' + hi - 10 }));
            hex.push(char::from(if lo < 10 { b'0' + lo } else { b'a' + lo - 10 }));
        }
        hex
    }

    /// Stops the background listener cleanly, cancels all active remote turns, zeroizes ephemeral and cached host model secrets, and joins the accept loop thread.
    pub fn stop(&mut self) {
        let Self {
            local_addr,
            shutdown,
            thread_handle,
            active_cancels,
            model_catalog,
            ephemeral_vault,
            ..
        } = self;
        shutdown.store(true, Ordering::Release);
        ephemeral_vault.clear_all();
        {
            let mut cat_guard: RwLockWriteGuard<'_, HostModelCatalogState> =
                write_bridge_lock(model_catalog);
            for mut prof in cat_guard
                .profiles_by_id
                .drain()
                .map(|(_, p): (String, ModelProviderProfile)| p)
            {
                EphemeralCrypto::zeroize_string(prof.get_mut_api_key());
                EphemeralCrypto::zeroize_map(prof.get_mut_custom_headers());
            }
        }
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

    /// No-op remote model catalog publisher on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `String` - Ignored active profile identifier on WebAssembly.
    /// - `Vec<ModelProviderProfile>` - Ignored provider profiles on WebAssembly.
    pub fn set_remote_model_catalog(
        &self,
        _active_profile_id: String,
        _profiles: Vec<ModelProviderProfile>,
    ) {
    }

    /// Returns `0` on WebAssembly where no host ephemeral vault runs.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0` on WebAssembly.
    #[must_use]
    pub fn ephemeral_lease_count(&self) -> usize {
        0
    }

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

    /// Fetches the paired remote host's sanitized model catalog via authenticated `GET /api/v1/models`, returning `Ok(None)` on `304 Not Modified`.
    ///
    /// # Arguments
    ///
    /// - `Option<u64>` - Optional last observed `catalog_version` sent via `?since_version=` and `If-None-Match`.
    ///
    /// # Returns
    ///
    /// - `Result<Option<RemoteModelCatalogResponse>, String>` - `Ok(None)` when unchanged (`304`), `Ok(Some(catalog))` on `200 OK`, or auth/transport error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fetch_remote_models(
        &self,
        since_version: Option<u64>,
    ) -> Result<Option<RemoteModelCatalogResponse>, String> {
        let path: String = match since_version {
            Some(ver) => {
                format!("{PAIR_MODELS_HTTP_PATH}?{PAIR_MODELS_SINCE_VERSION_QUERY_KEY}={ver}")
            }
            None => PAIR_MODELS_HTTP_PATH.to_string(),
        };
        let url: String = self.build_target_url(path.as_str());
        let client: HttpClient = build_bridge_http_client(BRIDGE_CONTROL_HTTP_TIMEOUT_SECS);
        let policy: HttpRetryPolicy = bridge_control_retry_policy();
        let cancel: AtomicBool = AtomicBool::new(false);
        let mut attempt: usize = 0;
        loop {
            let mut req: RequestBuilder = client.get(&url);
            self.apply_auth_headers(&mut req);
            if let Some(ver) = since_version {
                let etag_val: String = format!("\"{ver}\"");
                let _: &mut RequestBuilder = req.header(HEADER_BRIDGE_IF_NONE_MATCH, etag_val);
            }
            match req.send() {
                Ok(resp) => {
                    let status: usize = resp.get_status_code();
                    if status == BRIDGE_HTTP_304_STATUS {
                        return Ok(None);
                    }
                    if status == BRIDGE_HTTP_401_STATUS {
                        return Err(ERR_INVALID_PAIRING_TOKEN.to_string());
                    }
                    if (200..300).contains(&status) {
                        let parsed: RemoteModelCatalogResponse =
                            from_slice(resp.bytes()).map_err(|err: Error| {
                                format!("decode remote models response failed: {err}")
                            })?;
                        return Ok(Some(parsed));
                    }
                    let status_u16: u16 = u16::try_from(status).unwrap_or(500);
                    let err_body: String = resp.text();
                    let err_msg: String =
                        format!("fetch remote models failed with HTTP {status_u16}: {err_body}");
                    if attempt >= policy.get_max_retries()
                        || classify_http_failure(Some(status_u16), &err_msg)
                            == HttpRetryDisposition::NonRetryable
                    {
                        return Err(err_msg);
                    }
                    let delay_ms: u64 = policy.compute_backoff_ms(attempt, None);
                    attempt = attempt.saturating_add(1);
                    if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), &cancel) {
                        return Err(ERR_REMOTE_CHAT_CANCELLED.to_string());
                    }
                }
                Err(req_err) => {
                    let err_msg: String = format!("fetch remote models `{url}` failed: {req_err}");
                    if attempt >= policy.get_max_retries()
                        || classify_http_failure(None, &err_msg)
                            == HttpRetryDisposition::NonRetryable
                    {
                        return Err(err_msg);
                    }
                    let delay_ms: u64 = policy.compute_backoff_ms(attempt, None);
                    attempt = attempt.saturating_add(1);
                    if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), &cancel) {
                        return Err(ERR_REMOTE_CHAT_CANCELLED.to_string());
                    }
                }
            }
        }
    }

    /// WebAssembly stub returning an unsupported error for synchronous native remote model catalog fetches.
    ///
    /// # Arguments
    ///
    /// - `Option<u64>` - Ignored version parameter on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<Option<RemoteModelCatalogResponse>, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn fetch_remote_models(
        &self,
        _since_version: Option<u64>,
    ) -> Result<Option<RemoteModelCatalogResponse>, String> {
        Err(ERR_WASM_TCP_UNSUPPORTED.to_string())
    }

    /// Requests immediate host-side purge and zeroization of an ephemeral model lease via authenticated `POST /api/v1/ephemeral-models/revoke`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ephemeral lease identifier to revoke.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - `Ok(true)` when an active lease was revoked, `Ok(false)` when already absent, or error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn revoke_ephemeral_model(&self, lease_id: &str) -> Result<bool, String> {
        let url: String = self.build_target_url(PAIR_EPHEMERAL_REVOKE_HTTP_PATH);
        let body: Vec<u8> = to_vec(&RemoteEphemeralRevokeRequest::new(lease_id.to_string()))
            .map_err(|err: Error| format!("encode ephemeral revoke request failed: {err}"))?;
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
                format!("ephemeral model revoke failed: {err}")
            }
        })?;
        let parsed: RemoteEphemeralRevokeResponse = from_slice(resp.bytes())
            .map_err(|err: Error| format!("decode ephemeral revoke response failed: {err}"))?;
        Ok(parsed.get_revoked())
    }

    /// WebAssembly stub returning an unsupported error for synchronous native ephemeral model revocation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored lease identifier on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - Always returns `ERR_WASM_TCP_UNSUPPORTED`.
    #[cfg(target_arch = "wasm32")]
    pub fn revoke_ephemeral_model(&self, _lease_id: &str) -> Result<bool, String> {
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
        let client: HttpClient = build_bridge_http_client(BRIDGE_APPROVAL_HTTP_TIMEOUT_SECS);
        let mut req: RequestBuilder = client.post(&url);
        self.apply_auth_headers(&mut req);
        let _: &mut RequestBuilder = req.body(body);
        let resp: HttpResponse = req.send().map_err(|err: RequestError| {
            let msg: String = format!("HTTP request to `{url}` failed: {err}");
            if msg.contains(BRIDGE_HTTP_401_MARKER) {
                ERR_INVALID_PAIRING_TOKEN.to_string()
            } else {
                format!("remote approval resolve failed: {msg}")
            }
        })?;
        let status_usize: usize = resp.get_status_code();
        let status_u16: u16 = u16::try_from(status_usize).unwrap_or(500);
        if status_u16 == 401 {
            return Err(ERR_INVALID_PAIRING_TOKEN.to_string());
        }
        if !(200..300).contains(&status_u16) {
            let err_body: String = resp.text();
            return Err(format!(
                "remote approval resolve failed: {}",
                format_http_status_error(&url, status_u16, &err_body)
            ));
        }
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

/// Default 30-second TTL initialization for [`RemoteModelCatalogCache`].
impl Default for RemoteModelCatalogCache {
    /// Returns an empty [`RemoteModelCatalogCache`] configured with the default 30-second TTL.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty remote model catalog cache.
    fn default() -> Self {
        Self::with_ttl(Duration::from_secs(DEFAULT_REMOTE_MODEL_CATALOG_TTL_SECS))
    }
}

/// TTL-bounded lookup, revalidation, and peer invalidation operations for [`RemoteModelCatalogCache`].
impl RemoteModelCatalogCache {
    /// Creates an empty [`RemoteModelCatalogCache`] using a custom freshness `ttl`.
    ///
    /// # Arguments
    ///
    /// - `Duration` - Maximum age before [`Self::needs_refresh`] returns `true`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty cache configured with `ttl`.
    #[must_use]
    pub fn with_ttl(ttl: Duration) -> Self {
        Self {
            ttl,
            entries: HashMap::new(),
        }
    }

    /// Returns the cached [`RemoteModelCatalogResponse`] for `pc_id` if present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC device identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&RemoteModelCatalogResponse>` - Cached sanitized model catalog reference when present.
    #[must_use]
    pub fn get(&self, pc_id: &str) -> Option<&RemoteModelCatalogResponse> {
        let Self { entries, .. } = self;
        entries
            .get(pc_id)
            .map(|entry: &RemoteModelCatalogCacheEntry| &entry.response)
    }

    /// Returns `true` when `pc_id` has no cached catalog or its cached entry has exceeded the configured TTL.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC device identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the client should revalidate against `GET /api/v1/models`.
    #[must_use]
    pub fn needs_refresh(&self, pc_id: &str) -> bool {
        let Self { ttl, entries } = self;
        let Some(entry) = entries.get(pc_id) else {
            return true;
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            entry.fetched_at.elapsed() >= *ttl
        }
        #[cfg(target_arch = "wasm32")]
        {
            let now_ms: u64 = current_runtime_epoch_ms();
            let elapsed_ms: u64 = now_ms.saturating_sub(entry.fetched_at_ms);
            Duration::from_millis(elapsed_ms) >= *ttl
        }
    }

    /// Inserts or replaces the cached remote model catalog for `pc_id` and resets its freshness timer.
    ///
    /// # Arguments
    ///
    /// - `String` - Paired PC device identifier.
    /// - `RemoteModelCatalogResponse` - Fresh sanitized remote model catalog response.
    pub fn upsert(&mut self, pc_id: String, response: RemoteModelCatalogResponse) {
        let Self { entries, .. } = self;
        let entry: RemoteModelCatalogCacheEntry = RemoteModelCatalogCacheEntry {
            response,
            #[cfg(not(target_arch = "wasm32"))]
            fetched_at: Instant::now(),
            #[cfg(target_arch = "wasm32")]
            fetched_at_ms: current_runtime_epoch_ms(),
        };
        let _: Option<RemoteModelCatalogCacheEntry> = entries.insert(pc_id, entry);
    }

    /// Resets the freshness timer for `pc_id` after receiving HTTP `304 Not Modified`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC device identifier whose cached catalog was confirmed unchanged.
    pub fn mark_unchanged(&mut self, pc_id: &str) {
        let Self { entries, .. } = self;
        if let Some(entry) = entries.get_mut(pc_id) {
            #[cfg(not(target_arch = "wasm32"))]
            {
                entry.fetched_at = Instant::now();
            }
            #[cfg(target_arch = "wasm32")]
            {
                entry.fetched_at_ms = current_runtime_epoch_ms();
            }
        }
    }

    /// Removes the cached remote model catalog for `pc_id` (for example on peer disconnect or unpair).
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC device identifier to evict.
    pub fn invalidate_peer(&mut self, pc_id: &str) {
        let Self { entries, .. } = self;
        let _: Option<RemoteModelCatalogCacheEntry> = entries.remove(pc_id);
    }

    /// Evicts all cached remote model catalogs across every paired PC.
    pub fn clear(&mut self) {
        let Self { entries, .. } = self;
        entries.clear();
    }
}
