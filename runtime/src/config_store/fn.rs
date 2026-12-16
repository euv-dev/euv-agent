use super::*;

/// Resolves the canonical persistent user home directory (`EUV_AGENT_HOME` -> `HOME` -> `USERPROFILE`) on native targets.
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved persistent user home directory when present in the environment.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_persistent_home_dir() -> Option<PathBuf> {
    if let Ok(agent_home) = env::var(ENV_VAR_EUV_AGENT_HOME)
        && !agent_home.trim().is_empty()
    {
        return Some(PathBuf::from(agent_home));
    }
    if let Ok(home) = env::var(ENV_VAR_HOME)
        && !home.trim().is_empty()
    {
        return Some(PathBuf::from(home));
    }
    if let Ok(profile) = env::var(ENV_VAR_USERPROFILE)
        && !profile.trim().is_empty()
    {
        return Some(PathBuf::from(profile));
    }
    None
}

/// Returns `None` on WebAssembly targets where no host filesystem home exists.
///
/// # Returns
///
/// - `Option<PathBuf>` - Always `None` on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn resolve_persistent_home_dir() -> Option<PathBuf> {
    None
}

/// Returns the canonical persistent data directory (`<persistent_home>/.euv-agent`).
///
/// # Returns
///
/// - `PathBuf` - Resolved `.euv-agent` data directory path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_persistent_data_dir() -> PathBuf {
    if let Some(home) = resolve_persistent_home_dir() {
        return home.join(AGENT_CONFIG_DIR_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME)
}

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
pub(crate) fn copy_dir_non_destructive(src: &Path, dst: &Path) -> Result<usize, String> {
    if !src.is_dir() {
        return Ok(0);
    }
    if src == dst {
        return Ok(0);
    }
    fs::create_dir_all(dst).map_err(|err: io::Error| {
        format!(
            "failed to create persistent directory '{}': {err}",
            dst.display()
        )
    })?;
    let mut copied: usize = 0;
    let entries: ReadDir = fs::read_dir(src).map_err(|err: io::Error| {
        format!("failed to read source directory '{}': {err}", src.display())
    })?;
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let src_path: PathBuf = entry.path();
        let file_name: OsString = entry.file_name();
        let dst_path: PathBuf = dst.join(&file_name);
        if src_path.is_dir() {
            let sub_copied: usize = copy_dir_non_destructive(&src_path, &dst_path)?;
            copied = copied.saturating_add(sub_copied);
        } else if src_path.is_file() {
            let ext: Option<&str> = src_path.extension().and_then(OsStr::to_str);
            if ext == Some(CONFIG_STORE_TMP_EXT) || ext == Some(CONFIG_STORE_PART_EXT) {
                continue;
            }
            if dst_path.exists() {
                continue;
            }
            let _: u64 = fs::copy(&src_path, &dst_path).map_err(|err: io::Error| {
                format!(
                    "failed to copy '{}' to '{}': {err}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
            copied = copied.saturating_add(1);
        }
    }
    Ok(copied)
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
pub(crate) fn copy_dir_non_destructive(src: &Path, dst: &Path) -> Result<usize, String> {
    let _: (&Path, &Path) = (src, dst);
    Ok(0)
}

/// Returns the default unified portable client configuration path (`~/.euv-agent/config.json`).
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON bundle path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_client_config_path() -> PathBuf {
    default_persistent_data_dir().join(CLIENT_CONFIG_FILE_NAME)
}

/// Returns the relative fallback unified configuration path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative `config.json` path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn default_client_config_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(CLIENT_CONFIG_FILE_NAME)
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
pub(crate) fn resolve_secrets_vault_path(
    config_path: &Path,
    bundle: &ClientConfigBundle,
) -> PathBuf {
    let raw_target: &str = bundle.get_secrets_file().trim();
    let effective: &str = if raw_target.is_empty() {
        SECRETS_VAULT_FILE_NAME
    } else {
        raw_target
    };
    let target_path: PathBuf = PathBuf::from(effective);
    if target_path.is_absolute() {
        return target_path;
    }
    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        return parent.join(target_path);
    }
    target_path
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
pub(crate) fn load_secret_vault(path: &Path) -> SecretVaultStore {
    let Ok(raw) = fs::read_to_string(path) else {
        return SecretVaultStore::default();
    };
    from_str::<SecretVaultStore>(&raw).unwrap_or_default()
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
pub(crate) fn load_secret_vault(path: &Path) -> SecretVaultStore {
    let _: &Path = path;
    SecretVaultStore::default()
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
pub(crate) fn save_secret_vault(path: &Path, vault: &SecretVaultStore) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create secrets vault dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(vault)
        .map_err(|err: Error| format!("serialize secrets vault failed: {err}"))?;
    let tmp_path: PathBuf = path.with_extension(CONFIG_STORE_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp secrets vault failed: {err}"))?;
    #[cfg(unix)]
    {
        let perms: Permissions = Permissions::from_mode(SECRETS_UNIX_FILE_MODE);
        let _: Result<(), io::Error> = fs::set_permissions(&tmp_path, perms);
    }
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit secrets vault failed: {err}"))?;
    #[cfg(unix)]
    {
        let perms: Permissions = Permissions::from_mode(SECRETS_UNIX_FILE_MODE);
        let _: Result<(), io::Error> = fs::set_permissions(path, perms);
    }
    Ok(())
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
pub(crate) fn save_secret_vault(path: &Path, vault: &SecretVaultStore) -> Result<(), String> {
    let _: (&Path, &SecretVaultStore) = (path, vault);
    Ok(())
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
pub(crate) fn redact_bundle_secrets(
    bundle: &mut ClientConfigBundle,
    vault: &mut SecretVaultStore,
) -> bool {
    let mut redacted: bool = false;
    for profile in bundle.get_mut_models().get_mut_profiles().iter_mut() {
        let raw_key: String = profile.get_api_key().trim().to_string();
        if !raw_key.is_empty()
            && !SecretVaultStore::is_secret_ref(&raw_key)
            && !SecretVaultStore::is_env_ref(&raw_key)
        {
            let key_id: String =
                SecretVaultStore::model_api_key_secret_id(profile.get_id().as_str());
            vault.set_secret(key_id.clone(), raw_key);
            let _: &mut ModelProviderProfile =
                profile.set_api_key(SecretVaultStore::make_secret_ref(&key_id));
            redacted = true;
        }
    }
    let raw_voice_key: String = bundle.get_voice().get_api_key().trim().to_string();
    if !raw_voice_key.is_empty()
        && !SecretVaultStore::is_secret_ref(&raw_voice_key)
        && !SecretVaultStore::is_env_ref(&raw_voice_key)
    {
        vault.set_secret(VOICE_API_KEY_SECRET_ID.to_string(), raw_voice_key);
        let _: &mut VoiceConfig = bundle
            .get_mut_voice()
            .set_api_key(SecretVaultStore::make_secret_ref(VOICE_API_KEY_SECRET_ID));
        redacted = true;
    }
    let raw_peer_tok: String = bundle.get_peer().get_pairing_token_ref().trim().to_string();
    if !raw_peer_tok.is_empty()
        && !SecretVaultStore::is_secret_ref(&raw_peer_tok)
        && !SecretVaultStore::is_env_ref(&raw_peer_tok)
    {
        vault.set_secret(PEER_TOKEN_SECRET_ID.to_string(), raw_peer_tok);
        let _: &mut PeerClientConfig = bundle
            .get_mut_peer()
            .set_pairing_token_ref(SecretVaultStore::make_secret_ref(PEER_TOKEN_SECRET_ID));
        redacted = true;
    }
    redacted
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
pub(crate) fn save_client_config_bundle(
    config_path: &Path,
    bundle: &ClientConfigBundle,
) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
    let clean: ClientConfigBundle = bundle.sanitized();
    let vault_path: PathBuf = resolve_secrets_vault_path(config_path, &clean);
    let existing_vault: SecretVaultStore = load_secret_vault(&vault_path);
    save_client_config_bundle_with_vault(config_path, &clean, &existing_vault)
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
pub(crate) fn save_client_config_bundle(
    config_path: &Path,
    bundle: &ClientConfigBundle,
) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
    let _: &Path = config_path;
    let mut clean: ClientConfigBundle = bundle.sanitized();
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    let _: bool = redact_bundle_secrets(&mut clean, &mut vault);
    Ok((clean, vault))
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
pub(crate) fn save_client_config_bundle_with_vault(
    config_path: &Path,
    bundle: &ClientConfigBundle,
    vault: &SecretVaultStore,
) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
    let mut clean: ClientConfigBundle = bundle.sanitized();
    let mut next_vault: SecretVaultStore = vault.clone();
    let vault_path: PathBuf = resolve_secrets_vault_path(config_path, &clean);
    let redacted_any: bool = redact_bundle_secrets(&mut clean, &mut next_vault);
    if redacted_any || !next_vault.get_secrets().is_empty() || vault_path.is_file() {
        save_secret_vault(&vault_path, &next_vault)?;
    }
    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create client config dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize client config bundle failed: {err}"))?;
    let tmp_path: PathBuf = config_path.with_extension(CONFIG_STORE_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp client config bundle failed: {err}"))?;
    fs::rename(&tmp_path, config_path)
        .map_err(|err: io::Error| format!("commit client config bundle failed: {err}"))?;
    Ok((clean, next_vault))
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
pub(crate) fn save_client_config_bundle_with_vault(
    config_path: &Path,
    bundle: &ClientConfigBundle,
    vault: &SecretVaultStore,
) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
    let _: &Path = config_path;
    let mut clean: ClientConfigBundle = bundle.sanitized();
    let mut next_vault: SecretVaultStore = vault.clone();
    let _: bool = redact_bundle_secrets(&mut clean, &mut next_vault);
    Ok((clean, next_vault))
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
pub(crate) fn load_client_config_bundle(
    config_path: &Path,
) -> (ClientConfigBundle, SecretVaultStore) {
    if let Ok(raw) = fs::read_to_string(config_path) {
        let mut bundle: ClientConfigBundle = from_str::<ClientConfigBundle>(&raw)
            .unwrap_or_default()
            .sanitized();
        let mut needs_resave: bool = false;
        if bundle.get_subagents().get_profiles().is_empty()
            && let Some(parent_dir) = config_path
                .parent()
                .filter(|p: &&Path| !p.as_os_str().is_empty())
        {
            let legacy_subagents: PathBuf = parent_dir.join(SUBAGENTS_CONFIG_FILE_NAME);
            if legacy_subagents.is_file() {
                let imported: SubAgentConfigStore = load_subagent_config_store(&legacy_subagents);
                if !imported.get_profiles().is_empty() {
                    let _: &mut ClientConfigBundle = bundle.set_subagents(imported);
                    needs_resave = true;
                }
            }
        }
        let vault_path: PathBuf = resolve_secrets_vault_path(config_path, &bundle);
        let mut vault: SecretVaultStore = load_secret_vault(&vault_path);
        if redact_bundle_secrets(&mut bundle, &mut vault) || needs_resave {
            let _: Result<(ClientConfigBundle, SecretVaultStore), String> =
                save_client_config_bundle_with_vault(config_path, &bundle, &vault);
        }
        return (bundle, vault);
    }
    let Some(parent_dir) = config_path
        .parent()
        .filter(|p: &&Path| !p.as_os_str().is_empty())
    else {
        return (ClientConfigBundle::default(), SecretVaultStore::default());
    };
    let legacy_prefs: PathBuf = parent_dir.join(PREFERENCES_FILE_NAME);
    let legacy_models: PathBuf = parent_dir.join(LEGACY_MODELS_FILE_NAME);
    let legacy_plugins: PathBuf = parent_dir.join(PLUGINS_CONFIG_FILE_NAME);
    let legacy_voice: PathBuf = parent_dir.join(VOICE_CONFIG_FILE_NAME);
    let legacy_schedules: PathBuf = parent_dir.join(LEGACY_SCHEDULES_FILE_NAME);
    let legacy_subagents: PathBuf = parent_dir.join(SUBAGENTS_CONFIG_FILE_NAME);
    let any_legacy: bool = legacy_prefs.is_file()
        || legacy_models.is_file()
        || legacy_plugins.is_file()
        || legacy_voice.is_file()
        || legacy_schedules.is_file()
        || legacy_subagents.is_file();
    if !any_legacy {
        return (ClientConfigBundle::default(), SecretVaultStore::default());
    }
    let mut bundle: ClientConfigBundle = ClientConfigBundle::default();
    if legacy_prefs.is_file() {
        let _: &mut ClientConfigBundle =
            bundle.set_preferences(load_user_preferences(&legacy_prefs));
    }
    if legacy_models.is_file() {
        let _: &mut ClientConfigBundle = bundle.set_models(load_model_config_store(&legacy_models));
    }
    if legacy_plugins.is_file() {
        let _: &mut ClientConfigBundle =
            bundle.set_plugins(PluginRegistry::load_config(&legacy_plugins));
    }
    if legacy_voice.is_file() {
        let _: &mut ClientConfigBundle = bundle.set_voice(load_voice_config(&legacy_voice));
    }
    if let Ok(raw_sched) = fs::read_to_string(&legacy_schedules)
        && let Ok(parsed_sched) = from_str::<Vec<ScheduledAgentTask>>(&raw_sched)
    {
        let _: &mut ClientConfigBundle = bundle.set_schedules(parsed_sched);
    }
    if legacy_subagents.is_file() {
        let _: &mut ClientConfigBundle =
            bundle.set_subagents(load_subagent_config_store(&legacy_subagents));
    }
    let vault_path: PathBuf = resolve_secrets_vault_path(config_path, &bundle);
    let existing_vault: SecretVaultStore = load_secret_vault(&vault_path);
    match save_client_config_bundle_with_vault(config_path, &bundle, &existing_vault) {
        Ok(pair) => pair,
        Err(_) => {
            let mut clean: ClientConfigBundle = bundle.sanitized();
            let mut next_vault: SecretVaultStore = existing_vault;
            let _: bool = redact_bundle_secrets(&mut clean, &mut next_vault);
            (clean, next_vault)
        }
    }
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
pub(crate) fn load_client_config_bundle(
    config_path: &Path,
) -> (ClientConfigBundle, SecretVaultStore) {
    let _: &Path = config_path;
    (ClientConfigBundle::default(), SecretVaultStore::default())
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
pub(crate) fn resolve_secret_value(raw: &str, vault: &SecretVaultStore) -> String {
    let trimmed: &str = raw.trim();
    if let Some(key_id) = SecretVaultStore::parse_secret_ref(trimmed) {
        return vault.get_secret(key_id).unwrap_or_default().to_string();
    }
    if let Some(var_name) = ModelConfigStore::parse_env_secret_reference(trimmed) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            return env::var(&var_name).unwrap_or_default();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: String = var_name;
            return String::new();
        }
    }
    trimmed.to_string()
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
pub(crate) fn resolve_secret_value_from_path(raw: &str, vault_path: &Path) -> String {
    let trimmed: &str = raw.trim();
    if SecretVaultStore::is_secret_ref(trimmed) {
        let vault: SecretVaultStore = load_secret_vault(vault_path);
        return resolve_secret_value(trimmed, &vault);
    }
    resolve_secret_value(trimmed, &SecretVaultStore::default())
}

/// Resolves a config secret field against the default `~/.euv-agent/config.json` referenced secrets vault.
///
/// # Arguments
///
/// - `&str` - Raw secret field value (`{secret:...}`, `{env:...}`, or literal).
///
/// # Returns
///
/// - `String` - Resolved secret string, or empty string when absent.
#[must_use]
pub(crate) fn resolve_secret_value_default(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if SecretVaultStore::is_secret_ref(trimmed) {
        let cfg_path: PathBuf = default_client_config_path();
        let bundle: ClientConfigBundle = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                fs::read_to_string(&cfg_path)
                    .ok()
                    .and_then(|txt: String| from_str::<ClientConfigBundle>(&txt).ok())
                    .unwrap_or_default()
                    .sanitized()
            }
            #[cfg(target_arch = "wasm32")]
            {
                ClientConfigBundle::default()
            }
        };
        let vault_path: PathBuf = resolve_secrets_vault_path(&cfg_path, &bundle);
        return resolve_secret_value_from_path(trimmed, &vault_path);
    }
    resolve_secret_value(trimmed, &SecretVaultStore::default())
}
