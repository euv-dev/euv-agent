use super::*;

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
        }
    }
}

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
        }
    }
}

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
