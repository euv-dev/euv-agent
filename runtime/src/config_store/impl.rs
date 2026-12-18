use super::*;

/// Static associated API wrappers on `AgentConfigStore`.
impl AgentConfigStore {
    /// Recursively copies files and subdirectories from `src` into `dst` without ever overwriting existing destination files.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Source directory tree to migrate from.
    /// - `&Path` - Destination directory tree receiving missing files.
    ///
    /// # Returns
    ///
    /// - `Result<usize, String>` - Number of newly copied files, or I/O diagnostic error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn copy_dir_non_destructive(src: &Path, dst: &Path) -> Result<usize, String> {
        copy_dir_non_destructive(src, dst)
    }

    /// No-op non-destructive directory migration stub on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored source directory path on `wasm32`.
    /// - `&Path` - Ignored destination directory path on `wasm32`.
    ///
    /// # Returns
    ///
    /// - `Result<usize, String>` - Always `Ok(0)` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn copy_dir_non_destructive(src: &Path, dst: &Path) -> Result<usize, String> {
        copy_dir_non_destructive(src, dst)
    }

    /// Loads the unified `config.json` and its referenced `secrets.json`, auto-migrating legacy split files on first run with zero data loss.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to `config.json`.
    ///
    /// # Returns
    ///
    /// - `(ClientConfigBundle, SecretVaultStore)` - Sanitized redacted bundle and matching local secrets vault.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn load_bundle(config_path: &Path) -> (ClientConfigBundle, SecretVaultStore) {
        load_client_config_bundle(config_path)
    }

    /// Returns clean default unified config and empty vault on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored path on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `(ClientConfigBundle, SecretVaultStore)` - Clean defaults on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn load_bundle(config_path: &Path) -> (ClientConfigBundle, SecretVaultStore) {
        load_client_config_bundle(config_path)
    }

    /// Loads the separate local secrets vault from `path`, returning an empty vault when absent or invalid.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to `secrets.json`.
    ///
    /// # Returns
    ///
    /// - `SecretVaultStore` - Loaded secret vault store.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn load_secret_vault(path: &Path) -> SecretVaultStore {
        load_secret_vault(path)
    }

    /// Returns an empty secrets vault stub on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored path on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `SecretVaultStore` - Empty secrets vault.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn load_secret_vault(path: &Path) -> SecretVaultStore {
        load_secret_vault(path)
    }

    /// Moves any raw plaintext API keys or tokens found in `bundle` into `vault` and replaces them with `{secret:<key_id>}` references.
    ///
    /// # Arguments
    ///
    /// - `&mut ClientConfigBundle` - Mutable configuration bundle to sanitize in place.
    /// - `&mut SecretVaultStore` - Mutable local secrets vault receiving extracted plaintext values.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one plaintext secret was redacted and moved into `vault`.
    pub fn redact_bundle_secrets(
        bundle: &mut ClientConfigBundle,
        vault: &mut SecretVaultStore,
    ) -> bool {
        redact_bundle_secrets(bundle, vault)
    }

    /// Resolves the canonical persistent user home directory (`EUV_AGENT_HOME` -> `HOME` -> `USERPROFILE`) on native targets.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Resolved persistent user home directory when present in the environment.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn resolve_persistent_home_dir() -> Option<PathBuf> {
        resolve_persistent_home_dir()
    }

    /// Returns `None` on WebAssembly targets where no host filesystem home exists.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Always `None` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn resolve_persistent_home_dir() -> Option<PathBuf> {
        resolve_persistent_home_dir()
    }

    /// Resolves a config secret field (`{secret:<key_id>}`, `{env:<VAR>}`, `$VAR`, or raw literal) using `vault`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw field value from config or form input.
    /// - `&SecretVaultStore` - Loaded local secrets vault.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved secret string, or empty string when missing.
    #[must_use]
    pub fn resolve_secret_value(raw: &str, vault: &SecretVaultStore) -> String {
        resolve_secret_value(raw, vault)
    }

    /// Resolves a config secret field against the vault file located at `vault_path`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw secret field value.
    /// - `&Path` - Path to `secrets.json`.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved secret string, or empty string when absent.
    #[must_use]
    pub fn resolve_secret_value_from_path(raw: &str, vault_path: &Path) -> String {
        resolve_secret_value_from_path(raw, vault_path)
    }

    /// Resolves the local secrets vault path referenced by `bundle.secrets_file` relative to `config_path`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to `config.json`.
    /// - `&ClientConfigBundle` - Unified client configuration bundle declaring `secrets_file`.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Absolute or sibling filesystem path to `secrets.json`.
    #[must_use]
    pub fn resolve_secrets_vault_path(config_path: &Path, bundle: &ClientConfigBundle) -> PathBuf {
        resolve_secrets_vault_path(config_path, bundle)
    }

    /// Sanitizes, redacts all secrets into the referenced `secrets.json`, and atomically writes the portable `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `config.json` path.
    /// - `&ClientConfigBundle` - Client configuration bundle to redact and persist.
    ///
    /// # Returns
    ///
    /// - `Result<(ClientConfigBundle, SecretVaultStore), String>` - Final redacted bundle and updated vault on success.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_bundle(
        config_path: &Path,
        bundle: &ClientConfigBundle,
    ) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
        save_client_config_bundle(config_path, bundle)
    }

    /// WebAssembly stub redacting secrets in memory without writing to disk.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored config path on WebAssembly.
    /// - `&ClientConfigBundle` - Bundle to sanitize and redact.
    ///
    /// # Returns
    ///
    /// - `Result<(ClientConfigBundle, SecretVaultStore), String>` - Redacted in-memory bundle and vault.
    #[cfg(target_arch = "wasm32")]
    pub fn save_bundle(
        config_path: &Path,
        bundle: &ClientConfigBundle,
    ) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
        save_client_config_bundle(config_path, bundle)
    }

    /// Sanitizes `bundle`, redacts any plaintext secrets into `vault`, persists `secrets.json` (`0600`), and atomically writes `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `config.json` path.
    /// - `&ClientConfigBundle` - Client configuration bundle to persist.
    /// - `&SecretVaultStore` - Base local secrets vault to update with any newly redacted secrets.
    ///
    /// # Returns
    ///
    /// - `Result<(ClientConfigBundle, SecretVaultStore), String>` - Final redacted bundle and persisted vault.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_bundle_with_vault(
        config_path: &Path,
        bundle: &ClientConfigBundle,
        vault: &SecretVaultStore,
    ) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
        save_client_config_bundle_with_vault(config_path, bundle, vault)
    }

    /// WebAssembly stub for `save_client_config_bundle_with_vault`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored config path on WebAssembly.
    /// - `&ClientConfigBundle` - Bundle to sanitize and redact.
    /// - `&SecretVaultStore` - Base in-memory vault.
    ///
    /// # Returns
    ///
    /// - `Result<(ClientConfigBundle, SecretVaultStore), String>` - Redacted in-memory bundle and vault.
    #[cfg(target_arch = "wasm32")]
    pub fn save_bundle_with_vault(
        config_path: &Path,
        bundle: &ClientConfigBundle,
        vault: &SecretVaultStore,
    ) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
        save_client_config_bundle_with_vault(config_path, bundle, vault)
    }

    /// Atomically persists `vault` to `path` and enforces owner-only `0o600` permissions on Unix platforms.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `secrets.json` path.
    /// - `&SecretVaultStore` - Secrets vault payload to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable write or descriptive error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_secret_vault(path: &Path, vault: &SecretVaultStore) -> Result<(), String> {
        save_secret_vault(path, vault)
    }

    /// Strictly loads the unified `config.json` and its vault, falling back to `config.json.bak` and quarantining corrupt files without overwriting `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to `config.json`.
    ///
    /// # Returns
    ///
    /// - `Result<Option<(ClientConfigBundle, SecretVaultStore)>, String>` - `Ok(None)` when absent, `Ok(Some(..))` when parsed cleanly, or `Err` when unreadable/corrupt.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn try_load_bundle_strict(
        config_path: &Path,
    ) -> Result<Option<(ClientConfigBundle, SecretVaultStore)>, String> {
        try_load_client_config_bundle_strict(config_path)
    }

    /// Returns the canonical persistent data directory (`<persistent_home>/.euv-agent`) on native targets.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Resolved `.euv-agent` data directory path.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn default_persistent_data_dir() -> PathBuf {
        default_persistent_data_dir()
    }

    /// Writes `bytes` durably using a collision-free sibling temp file, `sync_all`, optional Unix mode, and optional `.bak` backup rotation.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination file path.
    /// - `&[u8]` - Complete raw bytes to persist.
    /// - `Option<u32>` - Optional Unix permission mode applied on Unix platforms.
    /// - `bool` - When `true`, rotates existing non-empty destination data to `<file>.bak`.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or descriptive I/O error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn write_file_atomically(
        path: &Path,
        bytes: &[u8],
        unix_mode: Option<u32>,
        keep_backup: bool,
    ) -> Result<(), String> {
        write_file_atomically(path, bytes, unix_mode, keep_backup)
    }

    /// Returns the sibling `.bak` backup path for `path`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Primary persisted file path.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Sibling backup path.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn backup_path_for(path: &Path) -> PathBuf {
        backup_path_for(path)
    }

    /// Copies a non-empty unreadable or corrupt file once to `<file>.corrupt.<epoch_ms>`, reusing any identical existing quarantine copy.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Corrupt source file path.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Quarantine copy path when created or reused.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn quarantine_corrupt_file(path: &Path) -> Option<PathBuf> {
        quarantine_corrupt_file(path)
    }

    /// No-op secrets vault persistence stub on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored destination path on WebAssembly.
    /// - `&SecretVaultStore` - Ignored vault on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Always `Ok(())` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn save_secret_vault(path: &Path, vault: &SecretVaultStore) -> Result<(), String> {
        save_secret_vault(path, vault)
    }
}
