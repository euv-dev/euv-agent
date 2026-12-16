use super::*;

/// Replaces template placeholders from `vars` inside `template`.
///
/// # Arguments
///
/// - `&str` - Source template text.
/// - `&[(&str, &str)]` - Ordered `(placeholder, replacement)` pairs.
///
/// # Returns
///
/// - `String` - Interpolated output string.
#[must_use]
pub(crate) fn render_template_vars(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out: String = template.to_string();
    for (key, val) in vars.iter() {
        out = out.replace(key, val);
    }
    out
}

/// Recursively interpolates template placeholders inside declarative [`DynamicUiBlock`] text fields.
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Source declarative UI block template.
/// - `&[(&str, &str)]` - Ordered `(placeholder, replacement)` pairs.
///
/// # Returns
///
/// - `DynamicUiBlock` - Interpolated native UI block ready for GPU rendering.
#[must_use]
pub(crate) fn render_block_template_vars(
    block: &DynamicUiBlock,
    vars: &[(&str, &str)],
) -> DynamicUiBlock {
    match block {
        DynamicUiBlock::Callout {
            title,
            description,
            tone,
        } => DynamicUiBlock::Callout {
            title: render_template_vars(title, vars),
            description: render_template_vars(description, vars),
            tone: *tone,
        },
        DynamicUiBlock::MetricGrid { title, items } => {
            let rendered_items: Vec<DynamicMetricItem> = items
                .iter()
                .map(|item: &DynamicMetricItem| {
                    DynamicMetricItem::new(
                        render_template_vars(item.get_label(), vars),
                        render_template_vars(item.get_value(), vars),
                        render_template_vars(item.get_delta(), vars),
                        item.get_tone(),
                    )
                })
                .collect();
            DynamicUiBlock::MetricGrid {
                title: render_template_vars(title, vars),
                items: rendered_items,
            }
        }
        DynamicUiBlock::KeyValues { title, items } => {
            let rendered_items: Vec<DynamicKeyValue> = items
                .iter()
                .map(|item: &DynamicKeyValue| {
                    DynamicKeyValue::new(
                        render_template_vars(item.get_key(), vars),
                        render_template_vars(item.get_value(), vars),
                    )
                })
                .collect();
            DynamicUiBlock::KeyValues {
                title: render_template_vars(title, vars),
                items: rendered_items,
            }
        }
        DynamicUiBlock::ActionPanel {
            title,
            subtitle,
            actions,
        } => {
            let rendered_actions: Vec<DynamicActionItem> = actions
                .iter()
                .map(|act: &DynamicActionItem| {
                    DynamicActionItem::new(
                        render_template_vars(act.get_label(), vars),
                        render_template_vars(act.get_command(), vars),
                        act.get_variant(),
                    )
                })
                .collect();
            DynamicUiBlock::ActionPanel {
                title: render_template_vars(title, vars),
                subtitle: render_template_vars(subtitle, vars),
                actions: rendered_actions,
            }
        }
        other => other.clone(),
    }
}

/// Parses and validates an external `plugin.json` document while enforcing non-privileged [`PluginOrigin::ExternalDynamic`] and [`PluginLockPolicy::Optional`].
///
/// # Arguments
///
/// - `&str` - Raw JSON manifest text.
/// - `Option<&Path>` - Optional plugin source directory on disk.
/// - `Option<&Path>` - Optional canonical `plugin.json` file path on disk.
///
/// # Returns
///
/// - `Result<PluginManifest, PluginActionError>` - Sanitized validated external plugin manifest.
pub(crate) fn parse_external_manifest_json(
    raw_json: &str,
    source_dir: Option<&Path>,
    manifest_path: Option<&Path>,
) -> Result<PluginManifest, PluginActionError> {
    let mut manifest: PluginManifest =
        from_str::<PluginManifest>(raw_json).map_err(|err: Error| {
            PluginActionError::InvalidManifest {
                reason: format!("json parse failed: {err}"),
            }
        })?;
    if manifest.get_schema_version() == 0 {
        let _: &mut PluginManifest = manifest.set_schema_version(PLUGIN_MANIFEST_SCHEMA_VERSION);
    }
    let _: &mut PluginManifest = manifest
        .set_origin(PluginOrigin::ExternalDynamic)
        .set_lock_policy(PluginLockPolicy::Optional);
    let src_dir_str: String = source_dir
        .map(|p: &Path| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let manifest_path_str: String = manifest_path
        .map(|p: &Path| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let hot_reloadable: bool = !manifest_path_str.is_empty();
    let entrypoint: PluginDynamicEntrypoint = PluginDynamicEntrypoint::new(
        manifest.get_schema_version(),
        src_dir_str,
        manifest_path_str,
        hot_reloadable,
    );
    let _: &mut PluginManifest = manifest.set_entrypoint(Some(entrypoint));
    PluginManifest::validate(&manifest)?;
    Ok(manifest)
}

/// Constructs an [`ExternalDynamicPlugin`] directly from a JSON manifest string (works identically on Native and WebAssembly).
///
/// # Arguments
///
/// - `&str` - Raw `plugin.json` content.
/// - `Option<&Path>` - Optional local directory root.
/// - `Option<&Path>` - Optional canonical `plugin.json` path.
///
/// # Returns
///
/// - `Result<ExternalDynamicPlugin, PluginActionError>` - Ready-to-register external dynamic plugin instance.
pub(crate) fn load_external_plugin_from_json(
    raw_json: &str,
    source_dir: Option<&Path>,
    manifest_path: Option<&Path>,
) -> Result<ExternalDynamicPlugin, PluginActionError> {
    let manifest: PluginManifest =
        parse_external_manifest_json(raw_json, source_dir, manifest_path)?;
    Ok(ExternalDynamicPlugin::new(manifest, raw_json.to_string()))
}

/// Loads an [`ExternalDynamicPlugin`] from a local directory containing `plugin.json` (or a direct `plugin.json` file path).
///
/// # Arguments
///
/// - `&Path` - Local directory path containing `plugin.json` or direct path to `plugin.json`.
///
/// # Returns
///
/// - `Result<ExternalDynamicPlugin, PluginActionError>` - Loaded dynamic plugin or I/O / WASM error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_external_plugin_from_dir(
    path: &Path,
) -> Result<ExternalDynamicPlugin, PluginActionError> {
    let (source_dir, manifest_path): (PathBuf, PathBuf) = if path.is_file() {
        let parent: PathBuf = path.parent().map(Path::to_path_buf).unwrap_or_default();
        (parent, path.to_path_buf())
    } else {
        (path.to_path_buf(), path.join(PLUGIN_MANIFEST_FILE_NAME))
    };
    let raw_json: String = fs::read_to_string(&manifest_path).map_err(|err: io::Error| {
        PluginActionError::IoFailure {
            detail: format!("read '{}' failed: {err}", manifest_path.display()),
        }
    })?;
    load_external_plugin_from_json(&raw_json, Some(&source_dir), Some(&manifest_path))
}

/// Returns [`PluginActionError::UnsupportedOnWasm`] when local directory import is attempted on WebAssembly.
///
/// # Arguments
///
/// - `&Path` - Requested local directory path.
///
/// # Returns
///
/// - `Result<ExternalDynamicPlugin, PluginActionError>` - Always [`PluginActionError::UnsupportedOnWasm`] on `wasm32`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn load_external_plugin_from_dir(
    path: &Path,
) -> Result<ExternalDynamicPlugin, PluginActionError> {
    let _: &Path = path;
    Err(PluginActionError::UnsupportedOnWasm {
        feature: FEATURE_NAME_DIR_IMPORT.to_string(),
    })
}

/// Generates a ready-to-import `plugin.json` template for 1-click dynamic plugin testing.
///
/// # Arguments
///
/// - `SamplePluginKind` - Sample plugin archetype to generate.
///
/// # Returns
///
/// - `String` - Valid formatted `plugin.json` manifest string.
#[must_use]
pub(crate) fn generate_sample_plugin_manifest(kind: SamplePluginKind) -> String {
    match kind {
        SamplePluginKind::Command => SAMPLE_COMMAND_MANIFEST_JSON.to_string(),
        SamplePluginKind::CliTool => SAMPLE_CLI_TOOL_MANIFEST_JSON.to_string(),
        SamplePluginKind::SkillPack => SAMPLE_SKILL_PACK_MANIFEST_JSON.to_string(),
    }
}
