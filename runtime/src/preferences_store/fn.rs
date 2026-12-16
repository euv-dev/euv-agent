use super::*;

/// Returns the default persistent path (`~/.euv-agent/preferences.json`) for storing deep user customization preferences.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON preferences file path.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn default_preferences_path() -> PathBuf {
    default_persistent_data_dir().join(PREFERENCES_FILE_NAME)
}

/// Returns the relative fallback preferences path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative preferences file path.
#[cfg(all(test, target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_preferences_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(PREFERENCES_FILE_NAME)
}

/// Loads persisted user customization preferences from `path`, always returning a sanitized copy with valid bounds.
///
/// # Arguments
///
/// - `&Path` - Path to the `preferences.json` file.
///
/// # Returns
///
/// - `UserPreferences` - Loaded and sanitized customization preferences or sanitized defaults when absent or invalid.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_user_preferences(path: &Path) -> UserPreferences {
    let Ok(raw) = fs::read_to_string(path) else {
        return UserPreferences::default().sanitized();
    };
    from_str::<UserPreferences>(&raw)
        .unwrap_or_default()
        .sanitized()
}

/// Returns sanitized default user customization preferences on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored preferences path parameter on WebAssembly.
///
/// # Returns
///
/// - `UserPreferences` - Sanitized default user preferences.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_user_preferences(path: &Path) -> UserPreferences {
    let _: &Path = path;
    UserPreferences::default().sanitized()
}

/// Atomically persists sanitized user customization preferences to `path` via temp-file write and rename.
///
/// # Arguments
///
/// - `&Path` - Destination `preferences.json` file path.
/// - `&UserPreferences` - User customization preferences to sanitize and persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable atomic write or filesystem error diagnostic.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn save_user_preferences(path: &Path, prefs: &UserPreferences) -> Result<(), String> {
    let clean: UserPreferences = prefs.sanitized();
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create preferences dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize preferences failed: {err}"))?;
    let tmp_path: PathBuf = path.with_extension(PREFERENCES_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp preferences failed: {err}"))?;
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit preferences failed: {err}"))
}

/// No-op preferences persistence stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored destination path on WebAssembly.
/// - `&UserPreferences` - Ignored user preferences payload on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always returns `Ok(())` on WebAssembly.
#[cfg(all(test, target_arch = "wasm32"))]
pub(crate) fn save_user_preferences(path: &Path, prefs: &UserPreferences) -> Result<(), String> {
    let _: (&Path, &UserPreferences) = (path, prefs);
    Ok(())
}
