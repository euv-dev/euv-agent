use super::*;

/// Returns the default persistent path (`~/.euv-agent/cold_start_recovery.json`) for storing cold-start recovery checkpoints.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON checkpoint file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_cold_start_recovery_path() -> PathBuf {
    default_persistent_data_dir().join(COLD_START_RECOVERY_FILE_NAME)
}

/// Returns the relative fallback cold-start recovery checkpoint path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative `cold_start_recovery.json` path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn default_cold_start_recovery_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(COLD_START_RECOVERY_FILE_NAME)
}

/// Atomically persists `bundle` to `path` via temp-file write and rename so sudden process exits never leave partial JSON.
///
/// # Arguments
///
/// - `&Path` - Destination `cold_start_recovery.json` file path.
/// - `&ColdStartRecoveryBundle` - Cold-start recovery bundle to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable atomic commit or filesystem error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_cold_start_recovery(
    path: &Path,
    bundle: &ColdStartRecoveryBundle,
) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create recovery dir failed: {err}"))?;
    }
    let clean: ColdStartRecoveryBundle = bundle.clone().sanitized();
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize cold-start recovery failed: {err}"))?;
    let tmp_path: PathBuf = path.with_extension(COLD_START_RECOVERY_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp recovery file failed: {err}"))?;
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit recovery file failed: {err}"))
}

/// No-op filesystem recovery persistence stub on WebAssembly (browser persistence uses `web_save_cold_start_recovery`).
///
/// # Arguments
///
/// - `&Path` - Ignored path on WebAssembly.
/// - `&ColdStartRecoveryBundle` - Ignored bundle on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always returns `Ok(())`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_cold_start_recovery(
    path: &Path,
    bundle: &ColdStartRecoveryBundle,
) -> Result<(), String> {
    let _: (&Path, &ColdStartRecoveryBundle) = (path, bundle);
    Ok(())
}

/// Loads persisted cold-start recovery checkpoints from `path`, transitions any `Running` tasks to `InterruptedOnColdStart`, preserves terminal `was_running_at_exit` flags, and persists the marked state atomically.
///
/// # Arguments
///
/// - `&Path` - Source `cold_start_recovery.json` file path.
///
/// # Returns
///
/// - `ColdStartRecoveryBundle` - Loaded recovery bundle with previously running tasks marked interrupted.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_cold_start_recovery_and_mark_interrupted(
    path: &Path,
) -> ColdStartRecoveryBundle {
    let Ok(raw) = fs::read_to_string(path) else {
        return ColdStartRecoveryBundle::default();
    };
    let mut bundle: ColdStartRecoveryBundle = from_str::<ColdStartRecoveryBundle>(&raw)
        .unwrap_or_default()
        .sanitized();
    let transitioned: usize = bundle.mark_running_as_interrupted();
    let wm_transitioned: usize = bundle.mark_running_watermarks_interrupted();
    if transitioned > 0 || wm_transitioned > 0 {
        let _: Result<(), String> = save_cold_start_recovery(path, &bundle);
    }
    bundle
}

/// Returns an empty cold-start recovery bundle on WebAssembly (browser persistence uses `web_load_cold_start_recovery`).
///
/// # Arguments
///
/// - `&Path` - Ignored path on WebAssembly.
///
/// # Returns
///
/// - `ColdStartRecoveryBundle` - Empty default bundle.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_cold_start_recovery_and_mark_interrupted(
    path: &Path,
) -> ColdStartRecoveryBundle {
    let _: &Path = path;
    ColdStartRecoveryBundle::default()
}
