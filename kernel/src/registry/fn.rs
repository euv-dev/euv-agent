use super::*;

/// Resolves the active persistent user home directory (`EUV_AGENT_HOME` -> `HOME` -> `USERPROFILE`).
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved persistent user home directory when available.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
fn resolve_kernel_home_dir() -> Option<PathBuf> {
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

/// Returns the default persistent path (`~/.euv-agent/plugins.json`) for storing plugin enablement and imported records.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON configuration file path.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn default_plugins_config_path() -> PathBuf {
    if let Some(home) = resolve_kernel_home_dir() {
        return home
            .join(KERNEL_CONFIG_DIR_NAME)
            .join(PLUGINS_CONFIG_FILE_NAME);
    }
    PathBuf::from(KERNEL_CONFIG_DIR_NAME).join(PLUGINS_CONFIG_FILE_NAME)
}

/// Returns the relative fallback configuration path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative plugins config path.
#[cfg(all(test, target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_plugins_config_path() -> PathBuf {
    PathBuf::from(KERNEL_CONFIG_DIR_NAME).join(PLUGINS_CONFIG_FILE_NAME)
}

/// Returns the default managed directory (`~/.euv-agent/plugins`) for dynamically imported external plugins.
///
/// # Returns
///
/// - `PathBuf` - Resolved local plugins directory path.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn default_plugins_dir_path() -> PathBuf {
    if let Some(home) = resolve_kernel_home_dir() {
        return home.join(KERNEL_CONFIG_DIR_NAME).join(PLUGINS_DIR_NAME);
    }
    PathBuf::from(KERNEL_CONFIG_DIR_NAME).join(PLUGINS_DIR_NAME)
}

/// Returns the relative fallback plugins directory path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative plugins directory path.
#[cfg(all(test, target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_plugins_dir_path() -> PathBuf {
    PathBuf::from(KERNEL_CONFIG_DIR_NAME).join(PLUGINS_DIR_NAME)
}

/// Loads persisted plugin enablement and imported plugin records from `config_path`, returning defaults when absent.
///
/// # Arguments
///
/// - `&Path` - Path to the `plugins.json` configuration file.
///
/// # Returns
///
/// - `PluginRegistryConfig` - Loaded plugin configuration or clean default.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_plugin_registry_config(config_path: &Path) -> PluginRegistryConfig {
    let Ok(raw) = fs::read_to_string(config_path) else {
        return PluginRegistryConfig::default();
    };
    from_str::<PluginRegistryConfig>(&raw).unwrap_or_default()
}

/// Returns default in-memory plugin configuration on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored path parameter on `wasm32`.
///
/// # Returns
///
/// - `PluginRegistryConfig` - Clean default plugin configuration.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_plugin_registry_config(config_path: &Path) -> PluginRegistryConfig {
    let _: &Path = config_path;
    PluginRegistryConfig::default()
}

/// Atomically persists `config` to `config_path` via temp-file write and rename.
///
/// # Arguments
///
/// - `&Path` - Destination `plugins.json` file path.
/// - `&PluginRegistryConfig` - Configuration payload to persist.
///
/// # Returns
///
/// - `Result<(), PluginActionError>` - `Ok(())` on durable commit or [`PluginActionError::IoFailure`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_plugin_registry_config(
    config_path: &Path,
    config: &PluginRegistryConfig,
) -> Result<(), PluginActionError> {
    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err: io::Error| PluginActionError::IoFailure {
            detail: format!("create plugins config dir failed: {err}"),
        })?;
    }
    let json_text: String =
        to_string_pretty(config).map_err(|err: Error| PluginActionError::IoFailure {
            detail: format!("serialize plugins config failed: {err}"),
        })?;
    let tmp_path: PathBuf = config_path.with_extension(CONFIG_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes()).map_err(|err: io::Error| {
        PluginActionError::IoFailure {
            detail: format!("write temp plugins config failed: {err}"),
        }
    })?;
    fs::rename(&tmp_path, config_path).map_err(|err: io::Error| PluginActionError::IoFailure {
        detail: format!("commit plugins config failed: {err}"),
    })
}

/// No-op persistence stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored destination path on `wasm32`.
/// - `&PluginRegistryConfig` - Ignored configuration payload on `wasm32`.
///
/// # Returns
///
/// - `Result<(), PluginActionError>` - Always `Ok(())` on `wasm32`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_plugin_registry_config(
    config_path: &Path,
    config: &PluginRegistryConfig,
) -> Result<(), PluginActionError> {
    let _: (&Path, &PluginRegistryConfig) = (config_path, config);
    Ok(())
}

/// Persists `raw_json` into `<plugins_dir>/<plugin_id>/plugin.json` on native platforms and returns `(source_dir, manifest_path)`.
///
/// # Arguments
///
/// - `&Path` - Managed plugins root directory.
/// - `&str` - Validated plugin identifier.
/// - `&str` - Raw `plugin.json` text.
///
/// # Returns
///
/// - `Result<(PathBuf, PathBuf), PluginActionError>` - Managed plugin directory and manifest file paths.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_managed_manifest_file(
    plugins_dir: &Path,
    plugin_id: &str,
    raw_json: &str,
) -> Result<(PathBuf, PathBuf), PluginActionError> {
    let target_dir: PathBuf = plugins_dir.join(plugin_id);
    fs::create_dir_all(&target_dir).map_err(|err: io::Error| PluginActionError::IoFailure {
        detail: format!("create plugin dir '{}' failed: {err}", target_dir.display()),
    })?;
    let manifest_path: PathBuf = target_dir.join(PLUGIN_MANIFEST_FILE_NAME);
    let tmp_path: PathBuf = manifest_path.with_extension(CONFIG_TMP_EXT);
    fs::write(&tmp_path, raw_json.as_bytes()).map_err(|err: io::Error| {
        PluginActionError::IoFailure {
            detail: format!("write temp manifest failed: {err}"),
        }
    })?;
    fs::rename(&tmp_path, &manifest_path).map_err(|err: io::Error| {
        PluginActionError::IoFailure {
            detail: format!(
                "commit manifest '{}' failed: {err}",
                manifest_path.display()
            ),
        }
    })?;
    Ok((target_dir, manifest_path))
}

/// Removes `<plugins_dir>/<plugin_id>` when `source_dir` resides inside the managed `plugins_dir`.
///
/// # Arguments
///
/// - `&Path` - Managed plugins root directory.
/// - `&str` - External plugin identifier being uninstalled.
/// - `&str` - Recorded plugin source directory path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cleanup_managed_plugin_dir(plugins_dir: &Path, plugin_id: &str, source_dir: &str) {
    if source_dir.trim().is_empty() {
        return;
    }
    let expected: PathBuf = plugins_dir.join(plugin_id);
    let candidate: PathBuf = PathBuf::from(source_dir);
    if candidate == expected && expected.is_dir() {
        let _: Result<(), io::Error> = fs::remove_dir_all(&expected);
    }
}

/// No-op managed directory cleanup stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored managed plugins root directory.
/// - `&str` - Ignored plugin identifier.
/// - `&str` - Ignored source directory path.
#[cfg(target_arch = "wasm32")]
pub(crate) fn cleanup_managed_plugin_dir(plugins_dir: &Path, plugin_id: &str, source_dir: &str) {
    let _: (&Path, &str, &str) = (plugins_dir, plugin_id, source_dir);
}
