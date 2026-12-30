use super::*;

/// Default construction for [`PeerClientConfig`].
impl Default for PeerClientConfig {
    /// Returns default local peer bridge bind and endpoint addresses with an empty token reference.
    ///
    /// # Returns
    ///
    /// - `Self` - Default peer configuration.
    fn default() -> Self {
        Self {
            host_bind_addr: DEFAULT_PEER_HOST_BIND_ADDR.to_string(),
            remote_endpoint: DEFAULT_PEER_REMOTE_ENDPOINT.to_string(),
            pairing_token_ref: String::new(),
        }
    }
}

/// Default construction for [`ClientConfigBundle`].
impl Default for ClientConfigBundle {
    /// Returns a schema-versioned default [`ClientConfigBundle`] pointing at `"secrets.json"`.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean default unified configuration bundle.
    fn default() -> Self {
        Self {
            version: CLIENT_CONFIG_SCHEMA_VERSION,
            secrets_file: SECRETS_VAULT_FILE_NAME.to_string(),
            preferences: UserPreferences::default().sanitized(),
            models: ModelConfigStore::default(),
            plugins: PluginRegistryConfig::default(),
            voice: VoiceConfig::default().sanitized(),
            schedules: Vec::new(),
            peer: PeerClientConfig::default(),
            subagents: SubAgentConfigStore::default(),
            permission_mode: PermissionMode::default(),
        }
    }
}

/// Inherent implementation of [`ClientConfigBundle`].
impl ClientConfigBundle {
    /// Returns a sanitized copy with valid version, non-empty `secrets_file`, and sanitized sub-configs.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized portable configuration bundle.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let secrets_trimmed: String = self.get_secrets_file().trim().to_string();
        let secrets_file: String = if secrets_trimmed.is_empty() {
            SECRETS_VAULT_FILE_NAME.to_string()
        } else {
            secrets_trimmed
        };
        let host_bind: String = self.get_peer().get_host_bind_addr().trim().to_string();
        let remote_ep: String = self.get_peer().get_remote_endpoint().trim().to_string();
        let token_ref: String = self.get_peer().get_pairing_token_ref().trim().to_string();
        let peer: PeerClientConfig = PeerClientConfig::new(
            if host_bind.is_empty() {
                DEFAULT_PEER_HOST_BIND_ADDR.to_string()
            } else {
                host_bind
            },
            if remote_ep.is_empty() {
                DEFAULT_PEER_REMOTE_ENDPOINT.to_string()
            } else {
                remote_ep
            },
            token_ref,
        );
        Self {
            version: CLIENT_CONFIG_SCHEMA_VERSION,
            secrets_file,
            preferences: self.get_preferences().sanitized(),
            models: self.get_models().clone(),
            plugins: self.get_plugins().clone(),
            voice: self.get_voice().sanitized(),
            schedules: self.get_schedules().clone(),
            peer,
            subagents: self.get_subagents().sanitized(),
            permission_mode: self.get_permission_mode(),
        }
    }
}

/// Default construction for [`SecretVaultStore`].
impl Default for SecretVaultStore {
    /// Returns an empty schema-versioned [`SecretVaultStore`].
    ///
    /// # Returns
    ///
    /// - `Self` - Empty secrets vault.
    fn default() -> Self {
        Self {
            version: CLIENT_CONFIG_SCHEMA_VERSION,
            secrets: BTreeMap::new(),
        }
    }
}

/// Redacting [`Debug`] formatting for [`SecretVaultStore`] ensuring raw secret values never print.
impl Debug for SecretVaultStore {
    /// Formats vault version and stored key identifiers while replacing every secret value with `"[REDACTED]"`.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Target formatter instance.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting outcome.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Self { version, secrets } = self;
        let mut masked: BTreeMap<&str, &str> = BTreeMap::new();
        for key in secrets.keys() {
            let _: Option<&str> = masked.insert(key.as_str(), SECRET_REDACTED_PLACEHOLDER);
        }
        formatter
            .debug_struct(DBG_STRUCT_SECRET_VAULT)
            .field(DBG_FIELD_VERSION, version)
            .field(DBG_FIELD_SECRETS, &masked)
            .finish()
    }
}

/// Inherent implementation of [`SecretVaultStore`].
impl SecretVaultStore {
    /// Looks up a stored secret value by `key_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical secret key identifier (e.g. `"model.openai.api_key"`).
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Secret string when present and non-empty.
    #[must_use]
    pub fn get_secret(&self, key_id: &str) -> Option<&str> {
        let trimmed: &str = key_id.trim();
        let Self { secrets, .. } = self;
        secrets
            .get(trimmed)
            .map(String::as_str)
            .filter(|v: &&str| !v.is_empty())
    }

    /// Inserts or updates a secret value under `key_id`, or removes it when `value` is blank.
    ///
    /// # Arguments
    ///
    /// - `String` - Canonical secret key identifier.
    /// - `String` - Raw secret value.
    pub fn set_secret(&mut self, key_id: String, value: String) {
        let clean_key: String = key_id.trim().to_string();
        if clean_key.is_empty() {
            return;
        }
        let clean_val: String = value.trim().to_string();
        let Self { secrets, .. } = self;
        if clean_val.is_empty() {
            let _: Option<String> = secrets.remove(&clean_key);
        } else {
            let _: Option<String> = secrets.insert(clean_key, clean_val);
        }
    }

    /// Removes the secret stored under `key_id` when present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical secret key identifier to remove.
    pub fn remove_secret(&mut self, key_id: &str) {
        let Self { secrets, .. } = self;
        let _: Option<String> = secrets.remove(key_id.trim());
    }
}

/// Default schema version initialization for [`FullConfigTransferEnvelope`].
impl Default for FullConfigTransferEnvelope {
    /// Returns a clean schema-versioned [`FullConfigTransferEnvelope`] ready for export or overwrite transfer.
    ///
    /// # Returns
    ///
    /// - `Self` - Default full configuration transfer envelope.
    fn default() -> Self {
        Self {
            schema_version: CLIENT_CONFIG_SCHEMA_VERSION,
            exported_at: 0,
            source_device: String::new(),
            client_config: ClientConfigBundle::default(),
            secrets: SecretVaultStore::default(),
            schedules: Vec::new(),
            paired_pcs: Vec::new(),
            permission_mode: PermissionMode::default(),
            a2a_peers: Vec::new(),
            mcp_servers: Vec::new(),
        }
    }
}

/// Redacting [`Debug`] formatting for [`FullConfigTransferEnvelope`] ensuring secrets, tokens, and credentials never print.
impl Debug for FullConfigTransferEnvelope {
    /// Formats transfer envelope metadata using redacted sub-formatters and counts for credential-bearing collections.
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
            schema_version,
            exported_at,
            source_device,
            client_config,
            secrets,
            schedules,
            paired_pcs,
            permission_mode,
            a2a_peers,
            mcp_servers,
        } = self;
        let schedules_count: usize = schedules.len();
        let a2a_peers_count: usize = a2a_peers.len();
        let mcp_servers_count: usize = mcp_servers.len();
        formatter
            .debug_struct(DBG_STRUCT_FULL_CONFIG_ENVELOPE)
            .field(DBG_FIELD_SCHEMA_VERSION, schema_version)
            .field(DBG_FIELD_EXPORTED_AT, exported_at)
            .field(DBG_FIELD_SOURCE_DEVICE, source_device)
            .field(DBG_FIELD_MODELS, client_config.get_models())
            .field(DBG_FIELD_SECRETS, secrets)
            .field(DBG_FIELD_SCHEDULES_COUNT, &schedules_count)
            .field(DBG_FIELD_PAIRED_PCS, paired_pcs)
            .field(DBG_FIELD_PERMISSION_MODE, permission_mode)
            .field(DBG_FIELD_A2A_PEERS_COUNT, &a2a_peers_count)
            .field(DBG_FIELD_MCP_SERVERS_COUNT, &mcp_servers_count)
            .finish()
    }
}

/// Normalization helpers for [`FullConfigTransferEnvelope`].
impl FullConfigTransferEnvelope {
    /// Returns a sanitized copy with normalized `client_config`, synchronized `schedules`, and trimmed `source_device`.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized transfer envelope ready for atomic application.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let mut clean_cfg: ClientConfigBundle = self.get_client_config().sanitized();
        let effective_schedules: Vec<ScheduledAgentTask> = if !self.get_schedules().is_empty() {
            self.get_schedules().clone()
        } else {
            clean_cfg.get_schedules().clone()
        };
        let _: &mut ClientConfigBundle = clean_cfg.set_schedules(effective_schedules.clone());
        let effective_perm: PermissionMode =
            if self.get_permission_mode() != PermissionMode::default() {
                self.get_permission_mode()
            } else {
                clean_cfg.get_permission_mode()
            };
        let _: &mut ClientConfigBundle = clean_cfg.set_permission_mode(effective_perm);
        Self {
            schema_version: if self.get_schema_version() == 0 {
                CLIENT_CONFIG_SCHEMA_VERSION
            } else {
                self.get_schema_version()
            },
            exported_at: self.get_exported_at(),
            source_device: self.get_source_device().trim().to_string(),
            client_config: clean_cfg,
            secrets: self.get_secrets().clone(),
            schedules: effective_schedules,
            paired_pcs: self.get_paired_pcs().clone(),
            permission_mode: effective_perm,
            a2a_peers: self.get_a2a_peers().clone(),
            mcp_servers: self.get_mcp_servers().clone(),
        }
    }
}

/// Static associated API wrappers on `SecretVaultStore`.
impl SecretVaultStore {
    /// Returns `true` when `raw` is an environment variable secret reference (`{env:VAR}` or `$VAR`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate config value to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `raw` references an environment variable rather than a plaintext secret.
    #[must_use]
    pub fn is_env_ref(raw: &str) -> bool {
        is_env_ref(raw)
    }

    /// Returns `true` when `raw` is a valid second-level secret vault reference (`{secret:<key_id>}`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate config value to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `raw` references a non-empty secret vault key.
    #[must_use]
    pub fn is_secret_ref(raw: &str) -> bool {
        is_secret_ref(raw)
    }

    /// Formats a canonical second-level secret vault reference string (`{secret:<key_id>}`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Secret key identifier inside `secrets.json`.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted `{secret:<key_id>}` reference token.
    #[must_use]
    pub fn make_secret_ref(key_id: &str) -> String {
        make_secret_ref(key_id)
    }

    /// Derives the canonical `secrets.json` key identifier for a custom model profile's API key (`model.<profile_id>.api_key`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Model provider profile identifier (e.g. `"openai"`).
    ///
    /// # Returns
    ///
    /// - `String` - Canonical vault key identifier.
    #[must_use]
    pub fn model_api_key_secret_id(profile_id: &str) -> String {
        model_api_key_secret_id(profile_id)
    }

    /// Derives the canonical `secrets.json` key identifier for a sensitive custom header on a model profile (`model.<profile_id>.header.<norm_key>`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Model provider profile identifier.
    /// - `&str` - Sensitive custom HTTP header name.
    ///
    /// # Returns
    ///
    /// - `String` - Canonical vault key identifier.
    #[must_use]
    pub fn model_header_secret_id(profile_id: &str, header_key: &str) -> String {
        model_header_secret_id(profile_id, header_key)
    }

    /// Extracts the inner vault key identifier when `raw` matches `{secret:<key_id>}`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate config value to parse.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Trimmed key identifier inside `{secret:...}`, or `None`.
    #[must_use]
    pub fn parse_secret_ref(raw: &str) -> Option<&str> {
        parse_secret_ref(raw)
    }
}
