/// Pluggable persistence backend for `threads.json` and `paired_pcs.json` shared across native desktop, mobile, and WebAssembly targets.
pub trait SessionStorageHooks: Send + Sync {
    /// Loads the raw serialized `threads.json` document when present.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Raw JSON string if stored, `Ok(None)` when absent, or I/O error.
    fn load_threads_json(&self) -> Result<Option<String>, String>;

    /// Atomically persists the raw serialized `threads.json` document.
    ///
    /// # Arguments
    ///
    /// - `&str` - Encoded `PersistedConversationBundle` JSON string.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable commit or descriptive error.
    fn save_threads_json(&self, json: &str) -> Result<(), String>;

    /// Loads the raw serialized `paired_pcs.json` document when present.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Raw JSON string if stored, `Ok(None)` when absent, or I/O error.
    fn load_paired_pcs_json(&self) -> Result<Option<String>, String>;

    /// Atomically persists the raw serialized `paired_pcs.json` document.
    ///
    /// # Arguments
    ///
    /// - `&str` - Encoded `PairedPcStore` JSON string.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable commit or descriptive error.
    fn save_paired_pcs_json(&self, json: &str) -> Result<(), String>;
}
