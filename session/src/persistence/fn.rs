use super::*;

/// Returns the process-wide serialization lock guarding native persistence reads and writes.
///
/// # Returns
///
/// - `&'static RwLock<()>` - Shared `RwLock` instance.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn persistence_io_lock() -> &'static RwLock<()> {
    PERSISTENCE_IO_LOCK.get_or_init(|| RwLock::new(()))
}

/// Reads a UTF-8 JSON file with automatic sibling `.bak` recovery if the primary file is absent or unreadable.
///
/// # Arguments
///
/// - `&Path` - Primary persisted JSON file path.
///
/// # Returns
///
/// - `Result<Option<String>, String>` - Loaded UTF-8 text when present, `Ok(None)` when neither primary nor backup exists, or I/O diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_json_with_backup_fallback(path: &Path) -> Result<Option<String>, String> {
    let _guard: RwLockReadGuard<'_, ()> = AgentSafeSync::rwlock_read(persistence_io_lock());
    if path.is_file() {
        match fs::read_to_string(path) {
            Ok(raw) if !raw.trim().is_empty() => return Ok(Some(raw)),
            Ok(_) => {}
            Err(err) => {
                let bak: PathBuf = AgentConfigStore::backup_path_for(path);
                if bak.is_file()
                    && let Ok(bak_raw) = fs::read_to_string(&bak)
                    && !bak_raw.trim().is_empty()
                {
                    return Ok(Some(bak_raw));
                }
                return Err(format!("read `{}` failed: {err}", path.display()));
            }
        }
    }
    let bak: PathBuf = AgentConfigStore::backup_path_for(path);
    if bak.is_file()
        && let Ok(bak_raw) = fs::read_to_string(&bak)
        && !bak_raw.trim().is_empty()
    {
        return Ok(Some(bak_raw));
    }
    Ok(None)
}

/// Atomically writes a UTF-8 JSON file under the process-wide persistence lock using backup rotation.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
/// - `&str` - Complete JSON payload.
/// - `Option<u32>` - Optional Unix permission mode.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or filesystem error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_json_atomically_locked(
    path: &Path,
    json: &str,
    unix_mode: Option<u32>,
) -> Result<(), String> {
    let _guard: RwLockWriteGuard<'_, ()> = AgentSafeSync::rwlock_write(persistence_io_lock());
    AgentConfigStore::write_file_atomically(path, json.as_bytes(), unix_mode, true)
}

/// Constructs a [`PersistentStoragePaths`] rooted at `dir` with the specified `memory_only` flag.
///
/// # Arguments
///
/// - `&Path` - Configuration directory root.
/// - `bool` - Whether this storage descriptor operates strictly in memory.
///
/// # Returns
///
/// - `PersistentStoragePaths` - Populated storage paths structure.
pub(crate) fn build_storage_paths(dir: &Path, memory_only: bool) -> PersistentStoragePaths {
    PersistentStoragePaths {
        data_dir: dir.to_path_buf(),
        config_path: dir.join(FILE_CONFIG_JSON),
        secrets_path: dir.join(FILE_SECRETS_JSON),
        models_path: dir.join(FILE_MODELS_JSON),
        threads_path: dir.join(FILE_THREADS_JSON),
        paired_pcs_path: dir.join(FILE_PAIRED_PCS_JSON),
        schedules_path: dir.join(FILE_SCHEDULES_JSON),
        preferences_path: dir.join(FILE_PREFERENCES_JSON),
        voice_path: dir.join(FILE_VOICE_JSON),
        memory_only,
    }
}
