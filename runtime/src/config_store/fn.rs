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
    env::home_dir().filter(|dir: &PathBuf| !dir.as_os_str().is_empty())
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
    if let Ok(raw_data) = env::var(ENV_VAR_EUV_AGENT_DATA_DIR)
        && !raw_data.trim().is_empty()
    {
        return PathBuf::from(raw_data.trim());
    }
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
            let name_lossy: Cow<'_, str> = file_name.to_string_lossy();
            if ext == Some(CONFIG_STORE_TMP_EXT)
                || ext == Some(CONFIG_STORE_PART_EXT)
                || name_lossy.contains(CONFIG_STORE_TMP_SEGMENT)
                || name_lossy.contains(CONFIG_STORE_SWAP_BAK_SEGMENT)
                || name_lossy.contains(CONFIG_STORE_CORRUPT_SEGMENT)
            {
                continue;
            }
            if dst_path.is_dir()
                || (dst_path.is_file()
                    && fs::metadata(&dst_path).is_ok_and(|meta: Metadata| meta.len() > 0))
            {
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

/// Returns the process-wide `secrets.json` cache lock.
///
/// # Returns
///
/// - `&'static RwLock<BTreeMap<PathBuf, SecretVaultCacheEntry>>` - Shared cache lock.
#[cfg(not(target_arch = "wasm32"))]
fn secret_vault_cache() -> &'static RwLock<BTreeMap<PathBuf, SecretVaultCacheEntry>> {
    SECRET_VAULT_CACHE.get_or_init(|| RwLock::new(BTreeMap::new()))
}

/// Reads the `(mtime_epoch_nanos, byte_len)` fingerprint of `path` when it exists on disk.
///
/// # Arguments
///
/// - `&Path` - Target filesystem path.
///
/// # Returns
///
/// - `Option<(u128, u64)>` - Modification timestamp in nanoseconds and file byte length.
#[cfg(not(target_arch = "wasm32"))]
fn secret_vault_fingerprint(path: &Path) -> Option<(u128, u64)> {
    let meta: Metadata = fs::metadata(path).ok()?;
    let mtime_nanos: u128 = meta
        .modified()
        .ok()
        .and_then(|ts: SystemTime| ts.duration_since(UNIX_EPOCH).ok())
        .map(|dur: Duration| dur.as_nanos())
        .unwrap_or(0);
    Some((mtime_nanos, meta.len()))
}

/// Returns the sibling last-known-good backup path (`<file>.bak`) for `path`.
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
pub(crate) fn backup_path_for(path: &Path) -> PathBuf {
    let mut raw: OsString = path.as_os_str().to_os_string();
    raw.push(CONFIG_STORE_BAK_SUFFIX);
    PathBuf::from(raw)
}

/// Generates a collision-free sibling temporary file path (`<file>.tmp.<pid>.<seq>`) for atomic replacement.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
///
/// # Returns
///
/// - `PathBuf` - Unique sibling temporary file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn unique_temp_path_for(path: &Path) -> PathBuf {
    let seq: u64 = ATOMIC_WRITE_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = process::id();
    let mut raw: OsString = path.as_os_str().to_os_string();
    raw.push(format!("{CONFIG_STORE_TMP_SEGMENT}{pid}.{seq}"));
    PathBuf::from(raw)
}

/// Generates a collision-free sibling staging backup path (`<file>.bak.<pid>.<seq>`) for safe replacement fallback.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
///
/// # Returns
///
/// - `PathBuf` - Unique sibling staging backup file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn unique_swap_backup_path_for(path: &Path) -> PathBuf {
    let seq: u64 = ATOMIC_WRITE_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = process::id();
    let mut raw: OsString = path.as_os_str().to_os_string();
    raw.push(format!("{CONFIG_STORE_SWAP_BAK_SEGMENT}{pid}.{seq}"));
    PathBuf::from(raw)
}

/// Replaces an existing destination file with `tmp_path` by staging the current file into a sibling backup and rolling back on failure.
///
/// # Arguments
///
/// - `&Path` - Fully written temporary file path ready to commit.
/// - `&Path` - Existing regular destination file path to replace.
/// - `bool` - When `true`, preserves the staged backup at `<file>.bak` if no `.bak` exists yet.
///
/// # Returns
///
/// - `Result<(), io::Error>` - `Ok(())` on successful replacement, or the underlying I/O error after restoring `path`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn replace_file_via_backup_swap(
    tmp_path: &Path,
    path: &Path,
    keep_backup: bool,
) -> Result<(), io::Error> {
    let stage_bak: PathBuf = unique_swap_backup_path_for(path);
    if fs::rename(path, &stage_bak).is_err() {
        let _: u64 = fs::copy(path, &stage_bak)?;
        if let Err(rm_err) = fs::remove_file(path) {
            let _: Result<(), io::Error> = fs::remove_file(&stage_bak);
            return Err(rm_err);
        }
    }
    match fs::rename(tmp_path, path) {
        Ok(()) => {
            if keep_backup {
                let bak_path: PathBuf = backup_path_for(path);
                if bak_path.is_file() || fs::rename(&stage_bak, &bak_path).is_err() {
                    let _: Result<(), io::Error> = fs::remove_file(&stage_bak);
                }
            } else {
                let _: Result<(), io::Error> = fs::remove_file(&stage_bak);
            }
            Ok(())
        }
        Err(commit_err) => {
            if fs::rename(&stage_bak, path).is_err() && fs::copy(&stage_bak, path).is_ok() {
                let _: Result<(), io::Error> = fs::remove_file(&stage_bak);
            }
            Err(commit_err)
        }
    }
}

/// Writes `bytes` to `path` durably using a unique sibling temporary file, `sync_all`, optional Unix mode, and optional `.bak` rotation.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
/// - `&[u8]` - Complete raw bytes to persist.
/// - `Option<u32>` - Optional Unix permission mode applied to the temporary and final files (for example `Some(0o600)`).
/// - `bool` - When `true`, copies any existing non-empty destination file to `<file>.bak` prior to replacement.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or a descriptive I/O error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_file_atomically(
    path: &Path,
    bytes: &[u8],
    unix_mode: Option<u32>,
    keep_backup: bool,
) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create dir '{}' failed: {err}", parent.display()))?;
    }
    let tmp_path: PathBuf = unique_temp_path_for(path);
    let mut open_opts: OpenOptions = OpenOptions::new();
    let _: &mut OpenOptions = open_opts.write(true).create_new(true);
    #[cfg(unix)]
    if let Some(mode) = unix_mode {
        let _: &mut OpenOptions = open_opts.mode(mode);
    }
    let mut file: File = open_opts.open(&tmp_path).map_err(|err: io::Error| {
        format!("create temp file '{}' failed: {err}", tmp_path.display())
    })?;
    #[cfg(target_os = "android")]
    if let Some(mode) = unix_mode {
        let perms: Permissions = Permissions::from_mode(mode);
        let _: Result<(), io::Error> = fs::set_permissions(&tmp_path, perms);
    }
    #[cfg(all(unix, not(target_os = "android")))]
    if let Some(mode) = unix_mode {
        let perms: Permissions = Permissions::from_mode(mode);
        if let Err(err) = fs::set_permissions(&tmp_path, perms)
            && !matches!(
                err.kind(),
                ErrorKind::PermissionDenied | ErrorKind::Unsupported
            )
        {
            drop(file);
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
            return Err(format!("set temp file mode failed: {err}"));
        }
    }
    #[cfg(not(unix))]
    let _: Option<u32> = unix_mode;
    if let Err(err) = file.write_all(bytes) {
        drop(file);
        let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
        return Err(format!(
            "write temp file '{}' failed: {err}",
            tmp_path.display()
        ));
    }
    if let Err(err) = file.sync_all() {
        #[cfg(target_os = "android")]
        let tolerate_sync: bool =
            matches!(err.kind(), ErrorKind::InvalidInput | ErrorKind::Unsupported);
        #[cfg(not(target_os = "android"))]
        let tolerate_sync: bool = false;
        if !tolerate_sync {
            drop(file);
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
            return Err(format!(
                "sync temp file '{}' failed: {err}",
                tmp_path.display()
            ));
        }
    }
    drop(file);
    if keep_backup
        && let Ok(meta) = fs::metadata(path)
        && meta.is_file()
        && meta.len() > 0
    {
        let bak_path: PathBuf = backup_path_for(path);
        let _: Result<u64, io::Error> = fs::copy(path, &bak_path);
        #[cfg(unix)]
        if let Some(mode) = unix_mode {
            let perms: Permissions = Permissions::from_mode(mode);
            let _: Result<(), io::Error> = fs::set_permissions(&bak_path, perms);
        }
    }
    let rename_res: Result<(), io::Error> = match fs::rename(&tmp_path, path) {
        Ok(()) => Ok(()),
        Err(first_err) => {
            if path.is_file() {
                replace_file_via_backup_swap(&tmp_path, path, keep_backup).or(Err(first_err))
            } else {
                Err(first_err)
            }
        }
    };
    if let Err(err) = rename_res {
        let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
        return Err(format!("commit file '{}' failed: {err}", path.display()));
    }
    #[cfg(unix)]
    if let Some(parent) = path.parent().filter(|p: &&Path| !p.as_os_str().is_empty())
        && let Ok(dir_file) = File::open(parent)
    {
        let _: Result<(), io::Error> = dir_file.sync_all();
    }
    #[cfg(unix)]
    if let Some(mode) = unix_mode {
        let perms: Permissions = Permissions::from_mode(mode);
        let _: Result<(), io::Error> = fs::set_permissions(path, perms);
    }
    Ok(())
}

/// Copies a non-empty unreadable or unparseable file once to `<file>.corrupt.<epoch_ms>`, reusing an existing identical quarantine copy when present.
///
/// # Arguments
///
/// - `&Path` - Corrupt source file path.
///
/// # Returns
///
/// - `Option<PathBuf>` - Quarantine copy path when preserved on disk.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn quarantine_corrupt_file(path: &Path) -> Option<PathBuf> {
    let bytes: Vec<u8> = fs::read(path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let base_name: String = path.file_name()?.to_string_lossy().into_owned();
    let prefix: String = format!("{base_name}{CONFIG_STORE_CORRUPT_SEGMENT}");
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && let Ok(entries) = fs::read_dir(parent)
    {
        for entry_res in entries {
            let Ok(entry) = entry_res else {
                continue;
            };
            let candidate_name: String = entry.file_name().to_string_lossy().into_owned();
            if candidate_name.starts_with(prefix.as_str()) {
                let candidate_path: PathBuf = entry.path();
                if fs::read(&candidate_path).ok().as_deref() == Some(bytes.as_slice()) {
                    return Some(candidate_path);
                }
            }
        }
    }
    let epoch_ms: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|dur: Duration| dur.as_millis())
        .unwrap_or(0);
    let mut dst_raw: OsString = path.as_os_str().to_os_string();
    dst_raw.push(format!("{CONFIG_STORE_CORRUPT_SEGMENT}{epoch_ms}"));
    let dst_path: PathBuf = PathBuf::from(dst_raw);
    fs::write(&dst_path, &bytes).ok()?;
    #[cfg(unix)]
    if let Ok(meta) = fs::metadata(path) {
        let _: Result<(), io::Error> = fs::set_permissions(&dst_path, meta.permissions());
    }
    Some(dst_path)
}

/// Strictly reads the separate local secrets vault from `path`, distinguishing missing files from read or parse errors without caching invalid data.
///
/// # Arguments
///
/// - `&Path` - Path to `secrets.json`.
///
/// # Returns
///
/// - `Result<Option<SecretVaultStore>, String>` - `Ok(None)` when absent, `Ok(Some(vault))` when valid (including `.bak` fallback), or `Err` on unreadable/corrupt data.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn try_load_secret_vault(path: &Path) -> Result<Option<SecretVaultStore>, String> {
    let cache: &'static RwLock<BTreeMap<PathBuf, SecretVaultCacheEntry>> = secret_vault_cache();
    let meta: Metadata = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            let mut guard: RwLockWriteGuard<'_, BTreeMap<PathBuf, SecretVaultCacheEntry>> =
                safe_rwlock_write(cache);
            let _: Option<SecretVaultCacheEntry> = guard.remove(path);
            return Ok(None);
        }
        Err(err) => {
            return Err(format!(
                "stat secrets vault '{}' failed: {err}",
                path.display()
            ));
        }
    };
    let mtime_nanos: u128 = meta
        .modified()
        .ok()
        .and_then(|ts: SystemTime| ts.duration_since(UNIX_EPOCH).ok())
        .map(|dur: Duration| dur.as_nanos())
        .unwrap_or(0);
    let byte_len: u64 = meta.len();
    {
        let guard: RwLockReadGuard<'_, BTreeMap<PathBuf, SecretVaultCacheEntry>> =
            safe_rwlock_read(cache);
        if let Some((cached_mtime, cached_len, cached_vault)) = guard.get(path)
            && *cached_mtime == mtime_nanos
            && *cached_len == byte_len
        {
            return Ok(Some(cached_vault.clone()));
        }
    }
    let raw: String = fs::read_to_string(path).map_err(|err: io::Error| {
        format!("read secrets vault '{}' failed: {err}", path.display())
    })?;
    match from_str::<SecretVaultStore>(&raw) {
        Ok(parsed) => {
            let mut guard: RwLockWriteGuard<'_, BTreeMap<PathBuf, SecretVaultCacheEntry>> =
                safe_rwlock_write(cache);
            let _: Option<SecretVaultCacheEntry> =
                guard.insert(path.to_path_buf(), (mtime_nanos, byte_len, parsed.clone()));
            Ok(Some(parsed))
        }
        Err(parse_err) => {
            let bak_path: PathBuf = backup_path_for(path);
            if let Ok(bak_raw) = fs::read_to_string(&bak_path)
                && let Ok(bak_parsed) = from_str::<SecretVaultStore>(&bak_raw)
            {
                let _: Option<PathBuf> = quarantine_corrupt_file(path);
                return Ok(Some(bak_parsed));
            }
            let _: Option<PathBuf> = quarantine_corrupt_file(path);
            Err(format!(
                "parse secrets vault '{}' failed: {parse_err}",
                path.display()
            ))
        }
    }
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
    try_load_secret_vault(path)
        .ok()
        .flatten()
        .unwrap_or_default()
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
    let json_text: String = to_string_pretty(vault)
        .map_err(|err: Error| format!("serialize secrets vault failed: {err}"))?;
    #[cfg(unix)]
    let mode_opt: Option<u32> = Some(SECRETS_UNIX_FILE_MODE);
    #[cfg(not(unix))]
    let mode_opt: Option<u32> = None;
    write_file_atomically(path, json_text.as_bytes(), mode_opt, true)?;
    let cache: &'static RwLock<BTreeMap<PathBuf, SecretVaultCacheEntry>> = secret_vault_cache();
    let mut guard: RwLockWriteGuard<'_, BTreeMap<PathBuf, SecretVaultCacheEntry>> =
        safe_rwlock_write(cache);
    if let Some((mtime_nanos, byte_len)) = secret_vault_fingerprint(path) {
        let _: Option<SecretVaultCacheEntry> =
            guard.insert(path.to_path_buf(), (mtime_nanos, byte_len, vault.clone()));
    } else {
        let _: Option<SecretVaultCacheEntry> = guard.remove(path);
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
        let profile_id: String = profile.get_id().clone();
        let raw_key: String = profile.get_api_key().trim().to_string();
        if !raw_key.is_empty()
            && !SecretVaultStore::is_secret_ref(&raw_key)
            && !SecretVaultStore::is_env_ref(&raw_key)
        {
            let key_id: String = SecretVaultStore::model_api_key_secret_id(profile_id.as_str());
            vault.set_secret(key_id.clone(), raw_key);
            let _: &mut ModelProviderProfile =
                profile.set_api_key(SecretVaultStore::make_secret_ref(&key_id));
            redacted = true;
        }
        for (header_key, header_val) in profile.get_mut_custom_headers().iter_mut() {
            if !EphemeralCrypto::is_sensitive_header_key(header_key.as_str()) {
                continue;
            }
            let raw_header_val: String = header_val.trim().to_string();
            if !raw_header_val.is_empty()
                && !SecretVaultStore::is_secret_ref(&raw_header_val)
                && !SecretVaultStore::is_env_ref(&raw_header_val)
            {
                let secret_id: String = SecretVaultStore::model_header_secret_id(
                    profile_id.as_str(),
                    header_key.as_str(),
                );
                vault.set_secret(secret_id.clone(), raw_header_val);
                *header_val = SecretVaultStore::make_secret_ref(&secret_id);
                redacted = true;
            }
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
    let mut clean: ClientConfigBundle = bundle.sanitized();
    let vault_path: PathBuf = resolve_secrets_vault_path(config_path, &clean);
    let mut next_vault: SecretVaultStore = try_load_secret_vault(&vault_path)?.unwrap_or_default();
    let redacted_any: bool = redact_bundle_secrets(&mut clean, &mut next_vault);
    if redacted_any {
        save_secret_vault(&vault_path, &next_vault)?;
    }
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize client config bundle failed: {err}"))?;
    write_file_atomically(config_path, json_text.as_bytes(), None, true)?;
    Ok((clean, next_vault))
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
    let vault_matches_disk: bool = !redacted_any
        && matches!(
            try_load_secret_vault(&vault_path),
            Ok(Some(disk_vault)) if disk_vault == next_vault
        );
    if redacted_any
        || (!vault_matches_disk && (!next_vault.get_secrets().is_empty() || vault_path.is_file()))
    {
        save_secret_vault(&vault_path, &next_vault)?;
    }
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize client config bundle failed: {err}"))?;
    write_file_atomically(config_path, json_text.as_bytes(), None, true)?;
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

/// Strictly reads the unified `config.json` and its vault, falling back to `config.json.bak` and quarantining corrupt files without overwriting `config.json`.
///
/// # Arguments
///
/// - `&Path` - Path to `config.json`.
///
/// # Returns
///
/// - `Result<Option<(ClientConfigBundle, SecretVaultStore)>, String>` - `Ok(None)` when absent, `Ok(Some(..))` when parsed cleanly (or recovered from `.bak`), or `Err` on unreadable/corrupt data.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn try_load_client_config_bundle_strict(
    config_path: &Path,
) -> Result<Option<(ClientConfigBundle, SecretVaultStore)>, String> {
    let raw: String = match fs::read_to_string(config_path) {
        Ok(raw) => raw,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(format!(
                "read client config '{}' failed: {err}",
                config_path.display()
            ));
        }
    };
    let parsed_opt: Result<ClientConfigBundle, String> = if raw.trim().is_empty() {
        Err(format!(
            "client config '{}' is empty",
            config_path.display()
        ))
    } else {
        from_str::<ClientConfigBundle>(&raw).map_err(|err: Error| {
            format!(
                "parse client config '{}' failed: {err}",
                config_path.display()
            )
        })
    };
    let bundle: ClientConfigBundle = match parsed_opt {
        Ok(parsed) => parsed.sanitized(),
        Err(err_msg) => {
            let bak_path: PathBuf = backup_path_for(config_path);
            if let Ok(bak_raw) = fs::read_to_string(&bak_path)
                && let Ok(bak_parsed) = from_str::<ClientConfigBundle>(&bak_raw)
            {
                let _: Option<PathBuf> = quarantine_corrupt_file(config_path);
                bak_parsed.sanitized()
            } else {
                let _: Option<PathBuf> = quarantine_corrupt_file(config_path);
                return Err(err_msg);
            }
        }
    };
    let vault_path: PathBuf = resolve_secrets_vault_path(config_path, &bundle);
    let vault: SecretVaultStore = try_load_secret_vault(&vault_path)
        .ok()
        .flatten()
        .unwrap_or_default();
    Ok(Some((bundle, vault)))
}

/// Loads the unified `config.json` and its referenced `secrets.json`, auto-migrating legacy split files on first run without ever overwriting corrupt files.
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
    match try_load_client_config_bundle_strict(config_path) {
        Ok(Some((mut bundle, mut vault))) => {
            let mut needs_resave: bool = false;
            if bundle.get_subagents().get_profiles().is_empty()
                && let Some(parent_dir) = config_path
                    .parent()
                    .filter(|p: &&Path| !p.as_os_str().is_empty())
            {
                let legacy_subagents: PathBuf = parent_dir.join(SUBAGENTS_CONFIG_FILE_NAME);
                if legacy_subagents.is_file() {
                    let imported: SubAgentConfigStore =
                        load_subagent_config_store(&legacy_subagents);
                    if !imported.get_profiles().is_empty() {
                        let _: &mut ClientConfigBundle = bundle.set_subagents(imported);
                        needs_resave = true;
                    }
                }
            }
            let vault_path: PathBuf = resolve_secrets_vault_path(config_path, &bundle);
            let vault_readable: bool = try_load_secret_vault(&vault_path).is_ok();
            if vault_readable && (redact_bundle_secrets(&mut bundle, &mut vault) || needs_resave) {
                let _: Result<(ClientConfigBundle, SecretVaultStore), String> =
                    save_client_config_bundle_with_vault(config_path, &bundle, &vault);
            }
            return (bundle, vault);
        }
        Err(_) => {
            return (ClientConfigBundle::default(), SecretVaultStore::default());
        }
        Ok(None) => {}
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
    let existing_vault: SecretVaultStore = match try_load_secret_vault(&vault_path) {
        Ok(vault_opt) => vault_opt.unwrap_or_default(),
        Err(_) => {
            let mut clean: ClientConfigBundle = bundle.sanitized();
            let mut next_vault: SecretVaultStore = SecretVaultStore::default();
            let _: bool = redact_bundle_secrets(&mut clean, &mut next_vault);
            return (clean, next_vault);
        }
    };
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
