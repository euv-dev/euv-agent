use super::*;

/// Persistent CRUD and BM25 retrieval operations for [`OmniMemoryStore`].
impl OmniMemoryStore {
    /// Opens or initializes an [`OmniMemoryStore`] backed by `path`, loading existing entries from disk when present.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Destination JSON file path for atomic persistence.
    ///
    /// # Returns
    ///
    /// - `Self` - Thread-safe memory store populated with any existing persisted entries.
    #[must_use]
    pub fn open(path: PathBuf) -> Self {
        let initial: Vec<OmniMemoryEntry> = load_omni_memory_entries(&path);
        Self {
            path,
            entries: Arc::new(RwLock::new(initial)),
        }
    }

    /// Returns a cloned copy of the backing JSON file path.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Configured persistence path.
    #[must_use]
    pub fn storage_path(&self) -> PathBuf {
        let Self { path, .. } = self;
        path.clone()
    }

    /// Acquires a shared read guard over the in-memory entry list without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockReadGuard<'_, Vec<OmniMemoryEntry>>>` - Active read guard when lock acquisition succeeds.
    fn read_entries(&self) -> Option<RwLockReadGuard<'_, Vec<OmniMemoryEntry>>> {
        let Self { entries, .. } = self;
        try_safe_rwlock_read(entries)
    }

    /// Acquires an exclusive write guard over the in-memory entry list without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockWriteGuard<'_, Vec<OmniMemoryEntry>>>` - Active write guard when lock acquisition succeeds.
    fn write_entries(&self) -> Option<RwLockWriteGuard<'_, Vec<OmniMemoryEntry>>> {
        let Self { entries, .. } = self;
        try_safe_rwlock_write(entries)
    }

    /// Lists all persisted [`OmniMemoryEntry`] records currently loaded in this store.
    ///
    /// # Returns
    ///
    /// - `Vec<OmniMemoryEntry>` - Cloned snapshot of all stored memories.
    #[must_use]
    pub fn list_memories(&self) -> Vec<OmniMemoryEntry> {
        let Some(guard) = self.read_entries() else {
            return Vec::new();
        };
        guard.clone()
    }

    /// Upserts a long-term memory entry by case-insensitive `key` and atomically persists the store to disk.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical lookup key identifying this memory entry.
    /// - `&str` - Long-term memory content body.
    /// - `Vec<String>` - Optional search tags associated with this entry.
    ///
    /// # Returns
    ///
    /// - `Result<OmniMemoryEntry, String>` - Saved entry snapshot or validation/persistence error.
    pub fn save_memory(
        &self,
        key: &str,
        content: &str,
        tags: Vec<String>,
    ) -> Result<OmniMemoryEntry, String> {
        let clean_key: String = key.trim().to_string();
        let clean_content: String = content.trim().to_string();
        if clean_key.is_empty() || clean_content.is_empty() {
            return Err(ERR_MEMORY_EMPTY_INPUT.to_string());
        }
        let normalized_tags: Vec<String> = normalize_memory_tags(tags);
        let now: String = current_omni_timestamp();
        let (saved, snapshot): (OmniMemoryEntry, Vec<OmniMemoryEntry>) = {
            let Some(mut guard) = self.write_entries() else {
                return Err(ERR_MEMORY_LOCK_UNAVAILABLE.to_string());
            };
            let result_entry: OmniMemoryEntry = if let Some(existing) = guard
                .iter_mut()
                .find(|item: &&mut OmniMemoryEntry| item.get_key().eq_ignore_ascii_case(&clean_key))
            {
                let _: &mut OmniMemoryEntry = existing
                    .set_key(clean_key)
                    .set_content(clean_content)
                    .set_tags(normalized_tags)
                    .set_updated_at(now);
                existing.clone()
            } else {
                let id: String = next_omni_memory_id(&clean_key);
                let entry: OmniMemoryEntry = OmniMemoryEntry::new(
                    id,
                    clean_key,
                    clean_content,
                    normalized_tags,
                    now.clone(),
                    now,
                );
                guard.push(entry.clone());
                entry
            };
            (result_entry, guard.clone())
        };
        let storage_path: PathBuf = self.storage_path();
        save_omni_memory_entries(&storage_path, &snapshot)?;
        Ok(saved)
    }

    /// Searches persisted long-term memories using tokenized BM25 keyword relevance scoring.
    ///
    /// # Arguments
    ///
    /// - `&str` - Natural language or keyword search query.
    /// - `usize` - Maximum number of hits to return (`0` defaults to [`DEFAULT_MEMORY_SEARCH_LIMIT`]).
    ///
    /// # Returns
    ///
    /// - `Vec<OmniMemorySearchHit>` - Ranked search hits sorted by descending BM25 score.
    #[must_use]
    pub fn search_memories(&self, query: &str, limit: usize) -> Vec<OmniMemorySearchHit> {
        let effective_limit: usize = if limit == 0 {
            DEFAULT_MEMORY_SEARCH_LIMIT
        } else {
            limit
        };
        let snapshot: Vec<OmniMemoryEntry> = self.list_memories();
        score_memories_bm25(&snapshot, query, effective_limit)
    }

    /// Deletes a memory entry matching `id_or_key` and atomically persists the updated store.
    ///
    /// # Arguments
    ///
    /// - `&str` - Entry `id` or case-insensitive `key` to remove.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - `Ok(true)` when an entry was deleted, `Ok(false)` when not found, or persistence error.
    pub fn delete_memory(&self, id_or_key: &str) -> Result<bool, String> {
        let trimmed: &str = id_or_key.trim();
        if trimmed.is_empty() {
            return Ok(false);
        }
        let (removed, snapshot): (bool, Vec<OmniMemoryEntry>) = {
            let Some(mut guard) = self.write_entries() else {
                return Err(ERR_MEMORY_LOCK_UNAVAILABLE.to_string());
            };
            let before_len: usize = guard.len();
            guard.retain(|item: &OmniMemoryEntry| !item.matches_id_or_key(trimmed));
            let did_remove: bool = guard.len() != before_len;
            (did_remove, guard.clone())
        };
        if removed {
            let storage_path: PathBuf = self.storage_path();
            save_omni_memory_entries(&storage_path, &snapshot)?;
        }
        Ok(removed)
    }
}

/// Static associated API wrappers on `OmniMemoryStore`.
impl OmniMemoryStore {
    /// Reads UTF-8 text from the host operating system clipboard (`pbpaste` on macOS, `wl-paste`/`xclip` on Linux, PowerShell on Windows).
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Clipboard text payload or graceful platform error.
    #[cfg(target_os = "macos")]
    pub fn clipboard_read() -> Result<String, String> {
        clipboard_read()
    }

    /// Reads UTF-8 text from the Linux desktop clipboard using `wl-paste` with `xclip` fallback.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Clipboard text payload or diagnostic error.
    #[cfg(target_os = "linux")]
    pub fn clipboard_read() -> Result<String, String> {
        clipboard_read()
    }

    /// Reads UTF-8 text from the Windows clipboard using PowerShell `Get-Clipboard`.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Clipboard text payload or diagnostic error.
    #[cfg(target_os = "windows")]
    pub fn clipboard_read() -> Result<String, String> {
        clipboard_read()
    }

    /// Returns a graceful unsupported error for clipboard reads on Android, iOS, and WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Graceful unsupported diagnostic.
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    pub fn clipboard_read() -> Result<String, String> {
        clipboard_read()
    }

    /// Writes UTF-8 `text` into the macOS system clipboard using `pbcopy`.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to place on the clipboard.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or diagnostic error.
    #[cfg(target_os = "macos")]
    pub fn clipboard_write(text: &str) -> Result<(), String> {
        clipboard_write(text)
    }

    /// Writes UTF-8 `text` into the Linux clipboard via `wl-copy` with `xclip` fallback.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to place on the clipboard.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or diagnostic error.
    #[cfg(target_os = "linux")]
    pub fn clipboard_write(text: &str) -> Result<(), String> {
        clipboard_write(text)
    }

    /// Writes UTF-8 `text` into the Windows clipboard via PowerShell `Set-Clipboard`.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to place on the clipboard.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or diagnostic error.
    #[cfg(target_os = "windows")]
    pub fn clipboard_write(text: &str) -> Result<(), String> {
        clipboard_write(text)
    }

    /// Returns a graceful unsupported error for clipboard writes on Android, iOS, and WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored clipboard text on unsupported platforms.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Graceful unsupported diagnostic.
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    pub fn clipboard_write(text: &str) -> Result<(), String> {
        clipboard_write(text)
    }

    /// Encodes arbitrary bytes into standard RFC 4648 base64 without external dependencies.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw binary input bytes.
    ///
    /// # Returns
    ///
    /// - `String` - Base64-encoded ASCII string.
    #[must_use]
    pub fn encode_base64_standard(input: &[u8]) -> String {
        encode_base64_standard(input)
    }

    /// Registers a cross-platform host notification handler used by `send_notification` before OS CLI fallbacks.
    ///
    /// # Arguments
    ///
    /// - `Option<OmniNotificationHandler>` - Clickable notification callback (`None` restores OS CLI fallback only).
    pub fn set_notification_handler(handler: Option<OmniNotificationHandler>) {
        let lock: &RwLock<Option<OmniNotificationHandler>> =
            OMNI_NOTIFICATION_HANDLER.get_or_init(|| RwLock::new(None));
        if let Some(mut guard) = try_safe_rwlock_write(lock) {
            *guard = handler;
        }
    }
}
