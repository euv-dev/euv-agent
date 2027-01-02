use super::*;

/// Path construction helpers for [`PersistentStoragePaths`].
impl PersistentStoragePaths {
    /// Builds canonical `~/.euv-agent/` storage paths rooted beneath `home_dir`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - User home directory path.
    ///
    /// # Returns
    ///
    /// - `Self` - Storage paths pointing to `<home_dir>/.euv-agent/*.json`.
    #[must_use]
    pub fn from_home_dir(home_dir: &Path) -> Self {
        let dir: PathBuf = home_dir.join(SESSION_DATA_DIR_NAME);
        build_storage_paths(&dir, false)
    }

    /// Builds storage paths directly inside an explicit configuration directory `config_dir`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Configuration directory path containing `config.json`, `threads.json`, and sibling stores.
    ///
    /// # Returns
    ///
    /// - `Self` - Storage paths pointing inside `config_dir`.
    #[must_use]
    pub fn from_config_dir(config_dir: &Path) -> Self {
        build_storage_paths(config_dir, false)
    }

    /// Builds an isolated in-memory storage path descriptor that never writes to disk.
    ///
    /// # Returns
    ///
    /// - `Self` - Memory-only storage paths descriptor.
    #[must_use]
    pub fn isolated_memory() -> Self {
        let dir: PathBuf = PathBuf::from(VIRTUAL_MEMORY_DATA_DIR);
        build_storage_paths(&dir, true)
    }

    /// Resolves the platform-default persistent storage paths (native `~/.euv-agent` or isolated memory on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `Self` - Default platform storage paths.
    #[must_use]
    pub fn default_platform() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir: PathBuf = AgentConfigStore::default_persistent_data_dir();
            Self::from_config_dir(&dir)
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self::isolated_memory()
        }
    }
}

/// Native filesystem [`SessionStorageHooks`] implementation using atomic backup-rotated writes.
#[cfg(not(target_arch = "wasm32"))]
impl SessionStorageHooks for NativeFsStorageHooks {
    /// Loads `threads.json` atomically with `.bak` fallback under the process-wide I/O lock.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Raw JSON text when present, `Ok(None)` when absent, or I/O error.
    fn load_threads_json(&self) -> Result<Option<String>, String> {
        read_json_with_backup_fallback(self.get_threads_path())
    }

    /// Atomically persists `threads.json` with backup rotation under the process-wide I/O lock.
    ///
    /// # Arguments
    ///
    /// - `&str` - Serialized `threads.json` content.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or filesystem error.
    fn save_threads_json(&self, json: &str) -> Result<(), String> {
        write_json_atomically_locked(self.get_threads_path(), json, None)
    }

    /// Loads `paired_pcs.json` atomically with `.bak` fallback under the process-wide I/O lock.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Raw JSON text when present, `Ok(None)` when absent, or I/O error.
    fn load_paired_pcs_json(&self) -> Result<Option<String>, String> {
        read_json_with_backup_fallback(self.get_paired_pcs_path())
    }

    /// Atomically persists `paired_pcs.json` with owner-only `0o600` Unix permissions and backup rotation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Serialized `paired_pcs.json` content.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or filesystem error.
    fn save_paired_pcs_json(&self, json: &str) -> Result<(), String> {
        write_json_atomically_locked(self.get_paired_pcs_path(), json, Some(PAIRED_PCS_UNIX_MODE))
    }
}

/// Constructors for [`InMemoryStorageHooks`].
impl InMemoryStorageHooks {
    /// Creates an empty in-memory storage hooks backend.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty in-memory storage backend.
    #[must_use]
    pub fn create() -> Self {
        Self::default()
    }

    /// Creates an in-memory storage hooks backend seeded with initial JSON payloads.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Optional initial `threads.json` text.
    /// - `Option<String>` - Optional initial `paired_pcs.json` text.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-seeded in-memory storage backend.
    #[must_use]
    pub fn with_initial(
        initial_threads_json: Option<String>,
        initial_paired_pcs_json: Option<String>,
    ) -> Self {
        Self {
            threads_json: Arc::new(RwLock::new(initial_threads_json)),
            paired_pcs_json: Arc::new(RwLock::new(initial_paired_pcs_json)),
        }
    }
}

/// In-memory [`SessionStorageHooks`] implementation safe across native, `wasm32`, and `guest-wasm`.
impl SessionStorageHooks for InMemoryStorageHooks {
    /// Returns the in-memory `threads.json` payload when present.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Cloned stored JSON string or `Ok(None)`.
    fn load_threads_json(&self) -> Result<Option<String>, String> {
        let Self { threads_json, .. } = self;
        let guard: RwLockReadGuard<'_, Option<String>> = AgentSafeSync::rwlock_read(threads_json);
        Ok(guard.clone())
    }

    /// Stores `json` as the in-memory `threads.json` payload.
    ///
    /// # Arguments
    ///
    /// - `&str` - Serialized `threads.json` text.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Always `Ok(())`.
    fn save_threads_json(&self, json: &str) -> Result<(), String> {
        let Self { threads_json, .. } = self;
        let mut guard: RwLockWriteGuard<'_, Option<String>> =
            AgentSafeSync::rwlock_write(threads_json);
        *guard = Some(json.to_string());
        Ok(())
    }

    /// Returns the in-memory `paired_pcs.json` payload when present.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Cloned stored JSON string or `Ok(None)`.
    fn load_paired_pcs_json(&self) -> Result<Option<String>, String> {
        let Self {
            paired_pcs_json, ..
        } = self;
        let guard: RwLockReadGuard<'_, Option<String>> =
            AgentSafeSync::rwlock_read(paired_pcs_json);
        Ok(guard.clone())
    }

    /// Stores `json` as the in-memory `paired_pcs.json` payload.
    ///
    /// # Arguments
    ///
    /// - `&str` - Serialized `paired_pcs.json` text.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Always `Ok(())`.
    fn save_paired_pcs_json(&self, json: &str) -> Result<(), String> {
        let Self {
            paired_pcs_json, ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, Option<String>> =
            AgentSafeSync::rwlock_write(paired_pcs_json);
        *guard = Some(json.to_string());
        Ok(())
    }
}

/// Static persistence helpers on [`ThreadStorePersistence`].
impl ThreadStorePersistence {
    /// Serializes `bundle` into canonical GUI-compatible `threads.json` text with bounded call payloads.
    ///
    /// # Arguments
    ///
    /// - `&PersistedConversationBundle` - Bundle to encode.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Encoded JSON text or serialization diagnostic.
    pub fn serialize_bundle(bundle: &PersistedConversationBundle) -> Result<String, String> {
        bundle.to_json_string()
    }

    /// Deserializes raw `threads.json` text into a normalized [`PersistedConversationBundle`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON text.
    /// - `&str` - Fallback timestamp string applied to threads omitting timestamps.
    ///
    /// # Returns
    ///
    /// - `Result<PersistedConversationBundle, String>` - Normalized bundle or parse diagnostic.
    pub fn deserialize_bundle(
        raw: &str,
        fallback_timestamp: &str,
    ) -> Result<PersistedConversationBundle, String> {
        PersistedConversationBundle::from_json_str(raw, fallback_timestamp)
    }

    /// Loads and normalizes the persisted conversation bundle from `hooks`.
    ///
    /// # Arguments
    ///
    /// - `&dyn SessionStorageHooks` - Active persistence backend.
    /// - `&str` - Fallback timestamp string applied when restored threads omit timestamps.
    ///
    /// # Returns
    ///
    /// - `Result<Option<PersistedConversationBundle>, String>` - Loaded bundle, `Ok(None)` if absent, or I/O/parse error.
    pub fn load_bundle(
        hooks: &dyn SessionStorageHooks,
        fallback_timestamp: &str,
    ) -> Result<Option<PersistedConversationBundle>, String> {
        let Some(raw) = hooks.load_threads_json()? else {
            return Ok(None);
        };
        if raw.trim().is_empty() {
            return Ok(None);
        }
        let parsed: PersistedConversationBundle =
            Self::deserialize_bundle(&raw, fallback_timestamp)?;
        Ok(Some(parsed))
    }

    /// Serializes and saves `bundle` through `hooks`.
    ///
    /// # Arguments
    ///
    /// - `&dyn SessionStorageHooks` - Active persistence backend.
    /// - `&PersistedConversationBundle` - Bundle to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or error diagnostic.
    pub fn save_bundle(
        hooks: &dyn SessionStorageHooks,
        bundle: &PersistedConversationBundle,
    ) -> Result<(), String> {
        let json: String = Self::serialize_bundle(bundle)?;
        hooks.save_threads_json(&json)
    }

    /// Loads [`PairedPcStore`] from `hooks`, returning an empty default store when absent.
    ///
    /// # Arguments
    ///
    /// - `&dyn SessionStorageHooks` - Active persistence backend.
    ///
    /// # Returns
    ///
    /// - `Result<PairedPcStore, String>` - Loaded paired PC store or parse/I/O error.
    pub fn load_paired_pcs(hooks: &dyn SessionStorageHooks) -> Result<PairedPcStore, String> {
        let Some(raw) = hooks.load_paired_pcs_json()? else {
            return Ok(PairedPcStore::default());
        };
        if raw.trim().is_empty() {
            return Ok(PairedPcStore::default());
        }
        from_str::<PairedPcStore>(&raw)
            .map_err(|err: Error| format!("parse paired_pcs.json failed: {err}"))
    }

    /// Serializes and saves [`PairedPcStore`] through `hooks`.
    ///
    /// # Arguments
    ///
    /// - `&dyn SessionStorageHooks` - Active persistence backend.
    /// - `&PairedPcStore` - Paired PC store to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or error diagnostic.
    pub fn save_paired_pcs(
        hooks: &dyn SessionStorageHooks,
        store: &PairedPcStore,
    ) -> Result<(), String> {
        let json: String = to_string_pretty(store)
            .map_err(|err: Error| format!("serialize paired_pcs.json failed: {err}"))?;
        hooks.save_paired_pcs_json(&json)
    }
}
