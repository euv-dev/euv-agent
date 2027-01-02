use super::*;

/// Redacting [`Debug`] formatting for [`ActiveEphemeralLease`] ensuring pairing tokens never appear in logs.
impl Debug for ActiveEphemeralLease {
    /// Formats lease metadata while replacing `peer_token` with `"[REDACTED]"`.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Target formatter instance.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting outcome.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            lease_id,
            peer_id,
            peer_endpoint,
            local_profile_id,
            local_model_id,
            expires_at_epoch_secs,
            ..
        } = self;
        formatter
            .debug_struct(DBG_ACTIVE_EPHEMERAL_LEASE)
            .field(DBG_FIELD_LEASE_ID, lease_id)
            .field(DBG_FIELD_PEER_ID, peer_id)
            .field(DBG_FIELD_PEER_ENDPOINT, peer_endpoint)
            .field(DBG_FIELD_PEER_TOKEN, &REMOTE_REDACTED_MASK)
            .field(DBG_FIELD_LOCAL_PROFILE_ID, local_profile_id)
            .field(DBG_FIELD_LOCAL_MODEL_ID, local_model_id)
            .field(DBG_FIELD_EXPIRES_AT, expires_at_epoch_secs)
            .finish()
    }
}

/// Default empty initialization for [`RemotePeerCoordinator`].
impl Default for RemotePeerCoordinator {
    /// Returns an empty [`RemotePeerCoordinator`] with no paired peers or running local host.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty remote peer coordinator.
    fn default() -> Self {
        Self::new()
    }
}

/// Pairing, ETag catalog caching, AEAD ephemeral lease management, and local peer bridge hosting on [`RemotePeerCoordinator`].
impl RemotePeerCoordinator {
    /// Creates an empty [`RemotePeerCoordinator`].
    ///
    /// # Returns
    ///
    /// - `Self` - New coordinator with empty peer and lease registries.
    #[must_use]
    pub fn new() -> Self {
        Self {
            peers: Vec::new(),
            active_peer_id: None,
            catalog_cache: BTreeMap::new(),
            active_ephemeral_leases: BTreeMap::new(),
            next_lease_seq: 1,
            #[cfg(not(target_arch = "wasm32"))]
            local_host: None,
            #[cfg(not(target_arch = "wasm32"))]
            host_model_slot: Arc::new(RwLock::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            local_host_device_id: String::new(),
            #[cfg(not(target_arch = "wasm32"))]
            local_host_device_name: String::new(),
            #[cfg(not(target_arch = "wasm32"))]
            local_host_workspace_name: String::new(),
        }
    }

    /// Initializes a [`RemotePeerCoordinator`] from a persisted [`PairedPcStore`].
    ///
    /// # Arguments
    ///
    /// - `PairedPcStore` - Previously persisted paired PC store.
    ///
    /// # Returns
    ///
    /// - `Self` - Coordinator seeded with `store.peers`.
    #[must_use]
    pub fn from_store(store: PairedPcStore) -> Self {
        let mut coord: Self = Self::new();
        let Self { peers, .. } = &mut coord;
        *peers = store.get_peers().clone();
        coord
    }

    /// Exports the current paired peers into a persistable [`PairedPcStore`].
    ///
    /// # Returns
    ///
    /// - `PairedPcStore` - Serializable store snapshot.
    #[must_use]
    pub fn to_store(&self) -> PairedPcStore {
        let Self { peers, .. } = self;
        PairedPcStore::new(1, peers.clone())
    }

    /// Returns a slice of all known paired remote PC profiles.
    ///
    /// # Returns
    ///
    /// - `&[PairedPcProfile]` - Ordered slice of paired peers.
    #[must_use]
    pub fn peers(&self) -> &[PairedPcProfile] {
        let Self { peers, .. } = self;
        peers.as_slice()
    }

    /// Finds a paired remote PC profile by device identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC device identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&PairedPcProfile>` - Matching paired peer reference when found.
    #[must_use]
    pub fn find_peer(&self, peer_id: &str) -> Option<&PairedPcProfile> {
        let Self { peers, .. } = self;
        peers
            .iter()
            .find(|p: &&PairedPcProfile| p.get_id().as_str() == peer_id)
    }

    /// Returns the active paired PC device identifier, if any.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active paired peer identifier slice.
    #[must_use]
    pub fn active_peer_id(&self) -> Option<&str> {
        let Self { active_peer_id, .. } = self;
        active_peer_id.as_deref()
    }

    /// Returns the currently active paired PC profile when set and present.
    ///
    /// # Returns
    ///
    /// - `Option<&PairedPcProfile>` - Active paired peer reference.
    #[must_use]
    pub fn active_peer(&self) -> Option<&PairedPcProfile> {
        let active_id: &str = self.active_peer_id()?;
        self.find_peer(active_id)
    }

    /// Selects or clears the active paired remote PC identifier.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Target peer ID to activate, or `None` to disconnect active selection.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when valid or error when `peer_id` is unknown.
    pub fn set_active_peer(&mut self, peer_id: Option<String>) -> Result<(), String> {
        if let Some(ref pid) = peer_id
            && self.find_peer(pid).is_none()
        {
            return Err(format!("paired peer `{pid}` not found"));
        }
        let Self { active_peer_id, .. } = self;
        *active_peer_id = peer_id;
        Ok(())
    }

    /// Inserts or replaces a paired remote PC profile by device ID.
    ///
    /// # Arguments
    ///
    /// - `PairedPcProfile` - Paired peer profile to store.
    pub fn upsert_peer(&mut self, profile: PairedPcProfile) {
        let Self { peers, .. } = self;
        if let Some(existing) = peers
            .iter_mut()
            .find(|p: &&mut PairedPcProfile| p.get_id() == profile.get_id())
        {
            *existing = profile;
        } else {
            peers.push(profile);
        }
    }

    /// Removes a paired remote PC profile, invalidates its model catalog cache, and clears active selection if matched.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC device identifier to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an existing peer was removed.
    pub fn remove_peer(&mut self, peer_id: &str) -> bool {
        let _: usize = self.revoke_all_ephemeral_leases_for_peer(peer_id);
        self.invalidate_peer_catalog(peer_id);
        let Self {
            peers,
            active_peer_id,
            ..
        } = self;
        if active_peer_id.as_deref() == Some(peer_id) {
            *active_peer_id = None;
        }
        let before: usize = peers.len();
        peers.retain(|p: &PairedPcProfile| p.get_id().as_str() != peer_id);
        peers.len() < before
    }

    /// Disconnects the currently active remote peer, revoking any active ephemeral leases held for it.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Previously active peer ID when one was connected.
    pub fn disconnect_active_peer(&mut self) -> Option<String> {
        let prev: Option<String> = {
            let Self { active_peer_id, .. } = self;
            active_peer_id.take()
        };
        if let Some(ref pid) = prev {
            let _: usize = self.revoke_all_ephemeral_leases_for_peer(pid);
            self.invalidate_peer_catalog(pid);
        }
        prev
    }

    /// Seeds the ETag model catalog cache directly from a verified [`RemotePairClaimResponse`] with zero additional network round-trips.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    /// - `&RemotePairClaimResponse` - Verified pairing claim response payload.
    pub fn seed_catalog_from_claim(&mut self, peer_id: &str, claim: &RemotePairClaimResponse) {
        let ver: u64 = claim.get_remote_model_catalog_version();
        let entry: RemoteCatalogCacheEntry = RemoteCatalogCacheEntry::new(
            peer_id.to_string(),
            format!("\"{ver}\""),
            ver,
            claim.get_active_profile_id().clone(),
            claim.get_remote_models().clone(),
            AgentRuntimeEngine::current_epoch_secs(),
        );
        let Self { catalog_cache, .. } = self;
        let _: Option<RemoteCatalogCacheEntry> = catalog_cache.insert(peer_id.to_string(), entry);
    }

    /// Applies an ETag fetch outcome (`NotModified` or `Updated`) onto the per-peer catalog cache.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    /// - `&RemoteCatalogFetchOutcome` - Revalidation outcome returned by the peer bridge.
    pub fn apply_catalog_fetch_outcome(
        &mut self,
        peer_id: &str,
        outcome: &RemoteCatalogFetchOutcome,
    ) {
        let now_secs: u64 = AgentRuntimeEngine::current_epoch_secs();
        let Self { catalog_cache, .. } = self;
        match outcome {
            RemoteCatalogFetchOutcome::NotModified => {
                if let Some(entry) = catalog_cache.get_mut(peer_id) {
                    let _: &mut RemoteCatalogCacheEntry =
                        entry.set_last_refreshed_epoch_secs(now_secs);
                }
            }
            RemoteCatalogFetchOutcome::Updated(resp) => {
                let ver: u64 = resp.get_catalog_version();
                let entry: RemoteCatalogCacheEntry = RemoteCatalogCacheEntry::new(
                    peer_id.to_string(),
                    format!("\"{ver}\""),
                    ver,
                    resp.get_active_profile_id().clone(),
                    resp.get_models().clone(),
                    now_secs,
                );
                let _: Option<RemoteCatalogCacheEntry> =
                    catalog_cache.insert(peer_id.to_string(), entry);
            }
        }
    }

    /// Returns the cached remote model catalog entry for `peer_id`, if present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&RemoteCatalogCacheEntry>` - Cached ETag catalog entry.
    #[must_use]
    pub fn cached_catalog(&self, peer_id: &str) -> Option<&RemoteCatalogCacheEntry> {
        let Self { catalog_cache, .. } = self;
        catalog_cache.get(peer_id)
    }

    /// Returns the slice of cached sanitized remote models for `peer_id` (empty when uncached).
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    ///
    /// # Returns
    ///
    /// - `&[RemoteModelCatalogEntry]` - Sanitized remote model entries.
    #[must_use]
    pub fn cached_models(&self, peer_id: &str) -> &[RemoteModelCatalogEntry] {
        self.cached_catalog(peer_id)
            .map(|c: &RemoteCatalogCacheEntry| c.get_models().as_slice())
            .unwrap_or(&[])
    }

    /// Evicts any cached remote model catalog for `peer_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    pub fn invalidate_peer_catalog(&mut self, peer_id: &str) {
        let Self { catalog_cache, .. } = self;
        let _: Option<RemoteCatalogCacheEntry> = catalog_cache.remove(peer_id);
    }

    /// Revalidates `peer_id`'s sanitized remote model catalog over HTTP using `If-None-Match` ETag headers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    ///
    /// # Returns
    ///
    /// - `Result<RemoteCatalogFetchOutcome, String>` - `NotModified` on HTTP `304`, `Updated(catalog)` on HTTP `200`, or transport/auth error.
    pub fn refresh_remote_models_for_peer(
        &mut self,
        peer_id: &str,
    ) -> Result<RemoteCatalogFetchOutcome, String> {
        let peer: PairedPcProfile = self
            .find_peer(peer_id)
            .cloned()
            .ok_or_else(|| format!("paired peer `{peer_id}` not found"))?;
        let since_ver: Option<u64> = self
            .cached_catalog(peer_id)
            .map(RemoteCatalogCacheEntry::get_catalog_version)
            .filter(|ver: &u64| *ver > 0);
        let client: PeerBridgeClient =
            PeerBridgeClient::new(peer.get_endpoint_url().clone(), peer.get_token().clone());
        let outcome: RemoteCatalogFetchOutcome = match client.fetch_remote_models(since_ver)? {
            None => RemoteCatalogFetchOutcome::NotModified,
            Some(catalog) => RemoteCatalogFetchOutcome::Updated(catalog),
        };
        self.apply_catalog_fetch_outcome(peer_id, &outcome);
        Ok(outcome)
    }

    /// Parses a pairing URI (`euv-agent://pair?...` or `euv-pair://v1?...`), claims the remote PC host, seeds its remote model catalog zero-RTT, and activates it.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scanned or pasted pairing URI string.
    ///
    /// # Returns
    ///
    /// - `Result<PairedPcProfile, String>` - Verified paired PC profile or parse/auth/network error.
    pub fn pair_from_uri(&mut self, uri: &str) -> Result<PairedPcProfile, String> {
        let payload: PeerPairingPayload = match PeerPairingPayload::parse_qr_protocol(uri) {
            Ok(EuvAgentQrProtocol::RemoteControlPair(p)) => p,
            Ok(_) => return Err(ERR_EXPECTED_PAIRING_URI.to_string()),
            Err(_) => PeerPairingPayload::from_pairing_uri(uri)?,
        };
        self.connect_direct(
            payload.get_endpoint_url().as_str(),
            payload.get_token().as_str(),
        )
    }

    /// Authenticates directly against `endpoint_url` with `token`, claims remote metadata, seeds its sanitized model catalog zero-RTT, and marks it active.
    ///
    /// # Arguments
    ///
    /// - `&str` - Remote PC bridge HTTP/HTTPS endpoint URL.
    /// - `&str` - Shared pairing bearer token.
    ///
    /// # Returns
    ///
    /// - `Result<PairedPcProfile, String>` - Verified paired PC profile or transport/auth error.
    pub fn connect_direct(
        &mut self,
        endpoint_url: &str,
        token: &str,
    ) -> Result<PairedPcProfile, String> {
        let client: PeerBridgeClient =
            PeerBridgeClient::new(endpoint_url.trim().to_string(), token.trim().to_string());
        let claim: RemotePairClaimResponse = client.claim_pairing()?;
        let now_secs: u64 = AgentRuntimeEngine::current_epoch_secs();
        let mut peer: PairedPcProfile = PairedPcProfile::new(
            claim.get_device_id().clone(),
            claim.get_device_name().clone(),
            endpoint_url.trim().to_string(),
            token.trim().to_string(),
            claim.get_workspace_name().clone(),
            claim.get_active_model_label().clone(),
        );
        let _: &mut PairedPcProfile = peer
            .set_paired_at_epoch_secs(now_secs)
            .set_last_seen_epoch_secs(now_secs)
            .set_online(true);
        let peer_id: String = peer.get_id().clone();
        self.upsert_peer(peer.clone());
        self.seed_catalog_from_claim(&peer_id, &claim);
        let Self { active_peer_id, .. } = self;
        *active_peer_id = Some(peer_id);
        Ok(peer)
    }

    /// Encrypts a local model profile and resolved API key into a RAM-only AEAD [`RemoteChatModelSelection::EphemeralForwarded`] envelope and registers an [`ActiveEphemeralLease`] (never storing the plaintext API key).
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier bound into the AEAD AAD transcript.
    /// - `&PairedPcProfile` - Target paired remote PC profile.
    /// - `&ModelProviderProfile` - Local model profile being forwarded ephemerally.
    /// - `&str` - Resolved runtime API key credential (zeroized after encryption; never stored on `ActiveEphemeralLease` or disk).
    /// - `u64` - Requested RAM lease TTL in seconds (`0` defaults to `120`; clamped to `10..=600`).
    ///
    /// # Returns
    ///
    /// - `Result<(RemoteChatModelSelection, ActiveEphemeralLease), String>` - Encrypted model selection and secret-free active lease metadata.
    pub fn prepare_ephemeral_local_model_selection(
        &mut self,
        thread_id: &str,
        peer: &PairedPcProfile,
        profile: &ModelProviderProfile,
        resolved_api_key: &str,
        ttl_secs: u64,
    ) -> Result<(RemoteChatModelSelection, ActiveEphemeralLease), String> {
        let mut runtime_prof: ModelProviderProfile = profile.clone();
        let _: &mut ModelProviderProfile =
            runtime_prof.set_api_key(resolved_api_key.trim().to_string());
        let payload: EphemeralModelForwardPayload =
            EphemeralModelForwardPayload::from_profile(&runtime_prof);
        EphemeralCrypto::zeroize_string(runtime_prof.get_mut_api_key());
        EphemeralCrypto::zeroize_map(runtime_prof.get_mut_custom_headers());
        let effective_ttl: u64 = EphemeralCrypto::clamp_ephemeral_ttl(if ttl_secs == 0 {
            DEFAULT_EPHEMERAL_LEASE_TTL_SECS
        } else {
            ttl_secs
        });
        let seq: u64 = {
            let Self { next_lease_seq, .. } = self;
            let cur: u64 = *next_lease_seq;
            *next_lease_seq = cur.saturating_add(1);
            cur
        };
        let now_ms: u64 = current_session_epoch_ms();
        let lease_id: String = format!("{EPHEMERAL_LEASE_ID_PREFIX}{now_ms}-{seq}");
        let nonce: [u8; 12] =
            derive_ephemeral_nonce(seq, now_ms, peer.get_id(), thread_id, &lease_id);
        let envelope: EncryptedEphemeralModelEnvelope =
            EncryptedEphemeralModelEnvelope::encrypt_for_remote(
                peer.get_token(),
                thread_id,
                lease_id.clone(),
                effective_ttl,
                nonce,
                &payload,
            )?;
        let now_secs: u64 = AgentRuntimeEngine::current_epoch_secs();
        let lease: ActiveEphemeralLease = ActiveEphemeralLease::new(
            lease_id,
            peer.get_id().clone(),
            peer.get_endpoint_url().clone(),
            peer.get_token().clone(),
            profile.get_id().clone(),
            profile.get_model_id().clone(),
            now_secs.saturating_add(effective_ttl),
        );
        let Self {
            active_ephemeral_leases,
            ..
        } = self;
        let _: Option<ActiveEphemeralLease> =
            active_ephemeral_leases.insert(thread_id.to_string(), lease.clone());
        Ok((
            RemoteChatModelSelection::EphemeralForwarded { envelope },
            lease,
        ))
    }

    /// Returns the active ephemeral lease registered for `thread_id`, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&ActiveEphemeralLease>` - Secret-free active lease descriptor.
    #[must_use]
    pub fn active_lease_for_thread(&self, thread_id: &str) -> Option<&ActiveEphemeralLease> {
        let Self {
            active_ephemeral_leases,
            ..
        } = self;
        active_ephemeral_leases.get(thread_id)
    }

    /// Returns the total number of tracked active ephemeral leases across all threads.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of tracked active ephemeral leases.
    #[must_use]
    pub fn active_ephemeral_lease_count(&self) -> usize {
        let Self {
            active_ephemeral_leases,
            ..
        } = self;
        active_ephemeral_leases.len()
    }

    /// Revokes any active ephemeral model lease held for `thread_id` via `POST /api/v1/ephemeral-models/revoke` (best-effort) and drops local lease state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier whose ephemeral lease should be revoked.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - `Ok(true)` if the peer confirmed lease purge, `Ok(false)` when no lease was active or already expired, or transport diagnostic.
    pub fn revoke_ephemeral_lease_for_thread(&mut self, thread_id: &str) -> Result<bool, String> {
        let lease_opt: Option<ActiveEphemeralLease> = {
            let Self {
                active_ephemeral_leases,
                ..
            } = self;
            active_ephemeral_leases.remove(thread_id)
        };
        let Some(lease) = lease_opt else {
            return Ok(false);
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let client: PeerBridgeClient = PeerBridgeClient::new(
                lease.get_peer_endpoint().clone(),
                lease.get_peer_token().clone(),
            );
            client.revoke_ephemeral_model(lease.get_lease_id())
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: ActiveEphemeralLease = lease;
            Err(ERR_WASM_REMOTE_IO_UNSUPPORTED.to_string())
        }
    }

    /// Revokes all active ephemeral model leases targeting `peer_id` across every thread (best-effort).
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of local leases dropped for `peer_id`.
    pub fn revoke_all_ephemeral_leases_for_peer(&mut self, peer_id: &str) -> usize {
        let matching_threads: Vec<String> = {
            let Self {
                active_ephemeral_leases,
                ..
            } = self;
            active_ephemeral_leases
                .iter()
                .filter(|(_, lease): &(&String, &ActiveEphemeralLease)| {
                    lease.get_peer_id().as_str() == peer_id
                })
                .map(|(tid, _): (&String, &ActiveEphemeralLease)| tid.clone())
                .collect()
        };
        let count: usize = matching_threads.len();
        for tid in matching_threads.into_iter() {
            let _: Result<bool, String> = self.revoke_ephemeral_lease_for_thread(&tid);
        }
        count
    }

    /// Starts the local PC peer bridge server (`PeerBridgeServer`), publishes the sanitized host model catalog, and installs a remote chat executor honoring per-request permission modes.
    ///
    /// # Arguments
    ///
    /// - `AgentRuntimeEngine` - Host runtime engine executing tools.
    /// - `Arc<RwLock<PluginRegistry>>` - Shared microkernel plugin registry.
    /// - `CoordinationBlackboard` - Shared coordination blackboard.
    /// - `&ModelConfigStore` - Host configured model profiles.
    /// - `&SecretVaultStore` - Host local secrets vault for resolving runtime API keys in memory.
    /// - `LocalHostStartConfig` - Bind address, pairing token, active host model ID, and baseline permission posture.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Bound HTTP endpoint URL on success or bind/platform error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_local_host(
        &mut self,
        engine: AgentRuntimeEngine,
        plugin_registry: Arc<RwLock<PluginRegistry>>,
        blackboard: CoordinationBlackboard,
        model_store: &ModelConfigStore,
        secrets_vault: &SecretVaultStore,
        config: LocalHostStartConfig,
    ) -> Result<String, String> {
        let _: bool = self.stop_local_host();
        let bind_addr: &str = config.get_bind_addr().as_str();
        let token: String = config.get_token().clone();
        let active_model_id: &str = config.get_active_model_id().as_str();
        let permission_mode: PermissionMode = config.get_permission_mode();
        let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
            mode: permission_mode,
        });
        let resolved_profiles: Vec<ModelProviderProfile> =
            resolve_host_profiles(model_store, secrets_vault);
        let active_prof: Option<ModelProviderProfile> = resolved_profiles
            .iter()
            .find(|p: &&ModelProviderProfile| p.get_id().eq_ignore_ascii_case(active_model_id))
            .or_else(|| resolved_profiles.first())
            .cloned();
        let active_label: String = active_prof
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_model_id().clone())
            .unwrap_or_default();
        let active_pid: String = active_prof
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_id().clone())
            .unwrap_or_else(|| active_model_id.to_string());
        let dev_info: PeerDeviceInfo = engine.device_info();
        let ws_name: String = engine
            .workspace_root()
            .file_name()
            .map(|n: &OsStr| n.to_string_lossy().into_owned())
            .filter(|s: &String| !s.trim().is_empty())
            .unwrap_or_else(|| dev_info.get_workspace_root().clone());
        let executor: RemoteChatExecutor = {
            let Self {
                host_model_slot, ..
            } = self;
            {
                let mut slot_guard: RwLockWriteGuard<'_, Option<ModelProviderProfile>> =
                    AgentSafeSync::rwlock_write(host_model_slot);
                *slot_guard = active_prof;
            }
            build_pc_remote_chat_executor(
                engine.clone(),
                plugin_registry,
                blackboard,
                Arc::clone(host_model_slot),
            )
        };
        let server: PeerBridgeServer = PeerBridgeServer::start_with_chat_executor(
            bind_addr,
            token,
            engine,
            active_label,
            executor,
        )?;
        server.set_remote_model_catalog(active_pid, resolved_profiles);
        let endpoint: String = server.endpoint_url();
        let Self {
            local_host,
            local_host_device_id,
            local_host_device_name,
            local_host_workspace_name,
            ..
        } = self;
        *local_host_device_id = dev_info.get_device_id().clone();
        *local_host_device_name = dev_info.get_display_name().clone();
        *local_host_workspace_name = ws_name;
        *local_host = Some(server);
        Ok(endpoint)
    }

    /// WebAssembly stub returning an informative unsupported error when starting a local TCP peer bridge host.
    ///
    /// # Arguments
    ///
    /// - `AgentRuntimeEngine` - Ignored on WebAssembly.
    /// - `Arc<RwLock<PluginRegistry>>` - Ignored on WebAssembly.
    /// - `CoordinationBlackboard` - Ignored on WebAssembly.
    /// - `&ModelConfigStore` - Ignored model store on WebAssembly.
    /// - `&SecretVaultStore` - Ignored secrets vault on WebAssembly.
    /// - `LocalHostStartConfig` - Ignored host start configuration on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Always returns `Err(ERR_WASM_HOST_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn start_local_host(
        &mut self,
        _engine: AgentRuntimeEngine,
        _plugin_registry: Arc<RwLock<PluginRegistry>>,
        _blackboard: CoordinationBlackboard,
        _model_store: &ModelConfigStore,
        _secrets_vault: &SecretVaultStore,
        _config: LocalHostStartConfig,
    ) -> Result<String, String> {
        Err(ERR_WASM_HOST_UNSUPPORTED.to_string())
    }

    /// Synchronizes updated host model profiles into the running local [`PeerBridgeServer`] catalog without restarting the listener.
    ///
    /// # Arguments
    ///
    /// - `&ModelConfigStore` - Updated host model store.
    /// - `&SecretVaultStore` - Host secrets vault.
    /// - `&str` - Active host model profile identifier.
    pub fn sync_local_host_catalog(
        &self,
        model_store: &ModelConfigStore,
        secrets_vault: &SecretVaultStore,
        active_model_id: &str,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                local_host,
                host_model_slot,
                ..
            } = self;
            let resolved_profiles: Vec<ModelProviderProfile> =
                resolve_host_profiles(model_store, secrets_vault);
            let active_prof: Option<ModelProviderProfile> = resolved_profiles
                .iter()
                .find(|p: &&ModelProviderProfile| p.get_id().eq_ignore_ascii_case(active_model_id))
                .or_else(|| resolved_profiles.first())
                .cloned();
            let active_label: String = active_prof
                .as_ref()
                .map(|p: &ModelProviderProfile| p.get_model_id().clone())
                .unwrap_or_default();
            let active_pid: String = active_prof
                .as_ref()
                .map(|p: &ModelProviderProfile| p.get_id().clone())
                .unwrap_or_else(|| active_model_id.to_string());
            {
                let mut slot_guard: RwLockWriteGuard<'_, Option<ModelProviderProfile>> =
                    AgentSafeSync::rwlock_write(host_model_slot);
                *slot_guard = active_prof;
            }
            if let Some(server) = local_host.as_ref() {
                server.set_active_model_label(active_label);
                server.set_remote_model_catalog(active_pid, resolved_profiles);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&ModelConfigStore, &SecretVaultStore, &str) =
                (model_store, secrets_vault, active_model_id);
        }
    }

    /// Stops the running local peer bridge host cleanly, zeroizing host ephemeral and cached secrets.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active host server was stopped.
    pub fn stop_local_host(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { local_host, .. } = self;
            if let Some(mut server) = local_host.take() {
                server.stop();
                return true;
            }
            false
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// Returns `true` when the local peer bridge host listener is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when hosting locally.
    #[must_use]
    pub fn is_local_host_running(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { local_host, .. } = self;
            local_host.is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// Returns the bound HTTP endpoint URL of the active local peer bridge host, if running.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Local host HTTP endpoint URL.
    #[must_use]
    pub fn local_host_endpoint(&self) -> Option<String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { local_host, .. } = self;
            local_host.as_ref().map(PeerBridgeServer::endpoint_url)
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }

    /// Builds the unified `euv-agent://pair?...` pairing URI for the active local peer bridge host.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Scannable pairing URI when local host is running.
    #[must_use]
    pub fn local_host_pairing_uri(&self) -> Option<String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                local_host,
                local_host_device_id,
                local_host_device_name,
                local_host_workspace_name,
                ..
            } = self;
            let server: &PeerBridgeServer = local_host.as_ref()?;
            let payload: PeerPairingPayload = QrCodeMatrix::build_local_pairing_payload(
                local_host_device_id.as_str(),
                local_host_device_name.as_str(),
                server.bound_port(),
                server.pairing_token(),
                local_host_workspace_name.as_str(),
            );
            Some(payload.to_unified_pair_uri())
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }

    /// Encodes the active local peer bridge host pairing URI into a scannable [`QrCodeMatrix`].
    ///
    /// # Returns
    ///
    /// - `Result<Option<QrCodeMatrix>, String>` - `Ok(Some(matrix))` when hosting, `Ok(None)` when stopped, or QR encoding error.
    pub fn local_host_qr_matrix(&self) -> Result<Option<QrCodeMatrix>, String> {
        let Some(uri) = self.local_host_pairing_uri() else {
            return Ok(None);
        };
        let matrix: QrCodeMatrix = QrCodeMatrix::encode(&uri)?;
        Ok(Some(matrix))
    }
}
