use super::*;

/// Builds a validated first-party [`PluginManifest`] from `seed` and declared contribution lists.
///
/// # Arguments
///
/// - `FirstPartyManifestSeed` - Core metadata seed for the plugin.
/// - `Vec<PluginCapability>` - Declared capability flags.
/// - `Vec<PluginViewSpec>` - Contributed UI views and slots.
/// - `Vec<PluginSlashCommandSpec>` - Contributed slash commands.
/// - `Vec<PluginToolSpec>` - Contributed LLM-callable tools.
///
/// # Returns
///
/// - `PluginManifest` - Populated first-party plugin manifest.
#[must_use]
pub(crate) fn build_first_party_manifest(
    seed: FirstPartyManifestSeed,
    capabilities: Vec<PluginCapability>,
    views: Vec<PluginViewSpec>,
    commands: Vec<PluginSlashCommandSpec>,
    tools: Vec<PluginToolSpec>,
) -> PluginManifest {
    let mut manifest: PluginManifest = PluginManifest::default();
    let lock_policy: PluginLockPolicy = seed.get_lock_policy();
    let forced_enabled: bool =
        lock_policy == PluginLockPolicy::MandatoryLocked || seed.get_default_enabled();
    let _: &mut PluginManifest = manifest
        .set_schema_version(PLUGIN_MANIFEST_SCHEMA_VERSION)
        .set_id(seed.get_id().clone())
        .set_name(seed.get_name().clone())
        .set_version(FIRST_PARTY_PLUGIN_VERSION.to_string())
        .set_description(seed.get_description().clone())
        .set_category(seed.get_category())
        .set_author(FIRST_PARTY_PLUGIN_AUTHOR.to_string())
        .set_icon(seed.get_icon().clone())
        .set_origin(PluginOrigin::FirstPartyBuiltin)
        .set_lock_policy(lock_policy)
        .set_default_enabled(forced_enabled)
        .set_capabilities(capabilities)
        .set_views(views)
        .set_commands(commands)
        .set_tools(tools);
    manifest
}

/// Builds a center stage [`PluginViewSpec`] launched from Plugins Center and Command Palette without duplicating a sidebar row.
///
/// # Arguments
///
/// - `&str` - Stable view identifier.
/// - `&str` - Navigation display title.
/// - `&str` - Vector icon key.
/// - `u16` - Ascending sort order.
///
/// # Returns
///
/// - `PluginViewSpec` - Configured non-sidebar center view specification.
#[must_use]
pub(crate) fn make_center_view(id: &str, title: &str, icon: &str, order: u16) -> PluginViewSpec {
    PluginViewSpec::new(
        id.to_string(),
        title.to_string(),
        icon.to_string(),
        PluginSlotKind::CenterView,
        order,
        false,
    )
}

/// Builds a sidebar-visible center stage [`PluginViewSpec`].
///
/// # Arguments
///
/// - `&str` - Stable view identifier.
/// - `&str` - Navigation display title.
/// - `&str` - Vector icon key.
/// - `u16` - Ascending sidebar sort order.
///
/// # Returns
///
/// - `PluginViewSpec` - Configured sidebar center view specification.
#[must_use]
pub(crate) fn make_sidebar_view(id: &str, title: &str, icon: &str, order: u16) -> PluginViewSpec {
    PluginViewSpec::new(
        id.to_string(),
        title.to_string(),
        icon.to_string(),
        PluginSlotKind::CenterView,
        order,
        true,
    )
}

/// Builds a non-sidebar auxiliary slot [`PluginViewSpec`].
///
/// # Arguments
///
/// - `&str` - Stable view identifier.
/// - `&str` - Display title.
/// - `&str` - Vector icon key.
/// - `PluginSlotKind` - Target microkernel UI host slot.
/// - `u16` - Ascending sibling sort order.
///
/// # Returns
///
/// - `PluginViewSpec` - Configured auxiliary view specification.
#[must_use]
pub(crate) fn make_slot_view(
    id: &str,
    title: &str,
    icon: &str,
    slot: PluginSlotKind,
    order: u16,
) -> PluginViewSpec {
    PluginViewSpec::new(
        id.to_string(),
        title.to_string(),
        icon.to_string(),
        slot,
        order,
        false,
    )
}

/// Builds a [`PluginSlashCommandSpec`] with optional aliases.
///
/// # Arguments
///
/// - `&str` - Primary slash trigger.
/// - `&str` - Concise usage synopsis.
/// - `&str` - Short single-line description.
/// - `&[&str]` - Optional alternate trigger aliases.
///
/// # Returns
///
/// - `PluginSlashCommandSpec` - Populated slash command specification.
#[must_use]
pub(crate) fn make_slash_command(
    trigger: &str,
    usage: &str,
    description: &str,
    aliases: &[&str],
) -> PluginSlashCommandSpec {
    let mut spec: PluginSlashCommandSpec = PluginSlashCommandSpec::new(
        trigger.to_string(),
        usage.to_string(),
        description.to_string(),
    );
    let alias_vec: Vec<String> = aliases
        .iter()
        .map(|alias: &&str| (*alias).to_string())
        .collect();
    let _: &mut PluginSlashCommandSpec = spec.set_aliases(alias_vec);
    spec
}

/// Builds a [`PluginToolSpec`] for a compiled first-party plugin tool.
///
/// # Arguments
///
/// - `&str` - Tool function name exposed to the model.
/// - `&str` - Human-readable tool description.
/// - `&str` - JSON Schema object string for accepted parameters.
/// - `u8` - Risk tier (`0=ReadOnly`, `1=ScopedWrite`, `2=ExternalOrDestructive`).
///
/// # Returns
///
/// - `PluginToolSpec` - Configured tool specification.
#[must_use]
pub(crate) fn make_tool_spec(
    name: &str,
    description: &str,
    schema_json: &str,
    risk_tier: u8,
) -> PluginToolSpec {
    PluginToolSpec::new(
        name.to_string(),
        description.to_string(),
        schema_json.to_string(),
        risk_tier,
    )
}

/// Builds a [`PluginCommandResult`] carrying a single [`DynamicUiBlock::Callout`] and optional view focus.
///
/// # Arguments
///
/// - `bool` - Command success flag.
/// - `String` - Markdown summary text.
/// - `&str` - Callout heading title.
/// - `String` - Callout description body.
/// - `DynamicTone` - Semantic tone.
/// - `Option<&str>` - Optional view identifier to focus.
///
/// # Returns
///
/// - `PluginCommandResult` - Structured command result.
#[must_use]
pub(crate) fn make_callout_result(
    ok: bool,
    markdown: String,
    callout_title: &str,
    callout_description: String,
    tone: DynamicTone,
    focus_view_id: Option<&str>,
) -> PluginCommandResult {
    let mut res: PluginCommandResult = PluginCommandResult::new(ok, markdown);
    let block: DynamicUiBlock = DynamicUiBlock::Callout {
        title: callout_title.to_string(),
        description: callout_description,
        tone,
    };
    let _: &mut PluginCommandResult = res
        .set_blocks(vec![block])
        .set_focus_view_id(focus_view_id.map(str::to_string));
    res
}

/// Attaches structured localization metadata (`i18n_key` and placeholder pairs) to `res` while keeping its English fallback text intact.
///
/// # Arguments
///
/// - `PluginCommandResult` - Command result carrying English fallback text and blocks.
/// - `&str` - Canonical `plugin_reply.*` localization key.
/// - `&[(&str, &str)]` - Ordered `(placeholder_name, value)` interpolation pairs.
///
/// # Returns
///
/// - `PluginCommandResult` - Updated command result with structured localization payload.
#[must_use]
pub(crate) fn with_plugin_i18n(
    mut res: PluginCommandResult,
    key: &str,
    pairs: &[(&str, &str)],
) -> PluginCommandResult {
    let _: &mut PluginCommandResult = res.set_i18n_payload(key, pairs);
    res
}

/// Returns a canonical snake-case string label for `mode`.
///
/// # Arguments
///
/// - `PermissionMode` - Active permission mode.
///
/// # Returns
///
/// - `&'static str` - Canonical lowercase permission mode label.
#[must_use]
pub(crate) fn permission_mode_label(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::AskAlways => PERM_LABEL_ASK_ALWAYS,
        PermissionMode::PlanReadOnly => PERM_LABEL_PLAN_READ_ONLY,
        PermissionMode::AcceptEdits => PERM_LABEL_ACCEPT_EDITS,
        PermissionMode::AutoSafe => PERM_LABEL_AUTO_SAFE,
        PermissionMode::Yolo => PERM_LABEL_YOLO,
    }
}

/// Extracts a trimmed string property named `key` from a JSON object payload.
///
/// # Arguments
///
/// - `&str` - Raw JSON object string.
/// - `&str` - Property key to extract.
///
/// # Returns
///
/// - `Option<String>` - Extracted trimmed string value if present and non-empty.
#[must_use]
pub(crate) fn extract_json_string(raw_json: &str, key: &str) -> Option<String> {
    let value: Value = from_str(raw_json).ok()?;
    let text: &str = value.get(key)?.as_str()?;
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Extracts an unsigned integer property named `key` from a JSON object payload.
///
/// # Arguments
///
/// - `&str` - Raw JSON object string.
/// - `&str` - Property key to extract.
///
/// # Returns
///
/// - `Option<usize>` - Parsed unsigned integer value when present.
#[must_use]
pub(crate) fn extract_json_usize(raw_json: &str, key: &str) -> Option<usize> {
    let value: Value = from_str(raw_json).ok()?;
    let raw: u64 = value.get(key)?.as_u64()?;
    usize::try_from(raw).ok()
}

/// Extracts a floating-point property named `key` from a JSON object payload.
///
/// # Arguments
///
/// - `&str` - Raw JSON object string.
/// - `&str` - Property key to extract.
///
/// # Returns
///
/// - `Option<f32>` - Parsed finite `f32` value when present.
#[must_use]
pub(crate) fn extract_json_f32(raw_json: &str, key: &str) -> Option<f32> {
    let value: Value = from_str(raw_json).ok()?;
    let raw: f64 = value.get(key)?.as_f64()?;
    if raw.is_finite() {
        Some(raw as f32)
    } else {
        None
    }
}

/// Resolves the `~/.euv-agent` directory path on native targets (`EUV_AGENT_HOME` -> `HOME` -> `USERPROFILE`).
///
/// # Returns
///
/// - `PathBuf` - Resolved `.euv-agent` home directory path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_euv_agent_home_dir() -> PathBuf {
    AgentConfigStore::default_persistent_data_dir()
}

/// Returns a deterministic relative `.euv-agent` placeholder path on WebAssembly.
///
/// # Returns
///
/// - `PathBuf` - Relative `.euv-agent` path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn resolve_euv_agent_home_dir() -> PathBuf {
    PathBuf::from(EUV_AGENT_HOME_DIR_NAME)
}

/// Returns the current Unix epoch timestamp in milliseconds on native targets.
///
/// # Returns
///
/// - `u64` - Milliseconds elapsed since the Unix epoch.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn current_epoch_ms() -> u64 {
    let elapsed: Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}

/// Returns a monotonic synthetic millisecond fallback on WebAssembly where `SystemTime::now()` traps.
///
/// # Returns
///
/// - `u64` - Synthetic timestamp in milliseconds.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn current_epoch_ms() -> u64 {
    0
}

/// Opens a native OS folder selection dialog on Desktop (macOS `osascript`, Linux `zenity`/`kdialog`, Windows PowerShell `FolderBrowserDialog`), returning `Ok(None)` when cancelled.
///
/// # Arguments
///
/// - `&Path` - Optional starting directory hint for platforms that accept an initial path.
///
/// # Returns
///
/// - `Result<Option<String>, String>` - Selected absolute directory path, `Ok(None)` on cancel, or actionable platform message.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn pick_native_directory_dialog(initial_dir: &Path) -> Result<Option<String>, String> {
    #[cfg(target_os = "macos")]
    {
        let start_str: String = initial_dir.to_string_lossy().into_owned();
        let jxa_res: Result<Output, io::Error> = Command::new(PICKER_CMD_OSASCRIPT)
            .arg(PICKER_ARG_LANG_FLAG)
            .arg(PICKER_ARG_JAVASCRIPT)
            .arg(PICKER_ARG_EXPR_FLAG)
            .arg(PICKER_SCRIPT_MACOS_JXA)
            .arg(PICKER_ARG_END_OPTS)
            .arg(&start_str)
            .output();
        if let Ok(output) = jxa_res
            && output.status.success()
        {
            let picked: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if picked.is_empty() {
                None
            } else {
                Some(picked)
            });
        }
        let output: Output = Command::new(PICKER_CMD_OSASCRIPT)
            .arg(PICKER_ARG_EXPR_FLAG)
            .arg(PICKER_SCRIPT_MACOS)
            .arg(PICKER_ARG_END_OPTS)
            .arg(&start_str)
            .output()
            .map_err(|err: io::Error| format!("launch macOS folder picker failed: {err}"))?;
        if !output.status.success() {
            return Ok(None);
        }
        let picked: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if picked.is_empty() {
            Ok(None)
        } else {
            Ok(Some(picked))
        }
    }
    #[cfg(target_os = "linux")]
    {
        let start_str: String = initial_dir.to_string_lossy().into_owned();
        let mut zenity_cmd: Command = Command::new(PICKER_CMD_ZENITY);
        let _: &mut Command = zenity_cmd
            .arg(PICKER_ARG_FILE_SELECTION)
            .arg(PICKER_ARG_DIRECTORY)
            .arg(PICKER_TITLE_LINUX);
        if !start_str.trim().is_empty() {
            let trimmed_dir: &str = start_str.trim().trim_end_matches('/');
            let _: &mut Command = zenity_cmd.arg(format!("--filename={trimmed_dir}/"));
        }
        let zenity_res: Result<Output, io::Error> = zenity_cmd.output();
        if let Ok(output) = zenity_res {
            if !output.status.success() {
                return Ok(None);
            }
            let picked: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if picked.is_empty() {
                None
            } else {
                Some(picked)
            });
        }
        let kdialog_res: Result<Output, io::Error> = Command::new(PICKER_CMD_KDIALOG)
            .arg(PICKER_ARG_GETEXISTINGDIR)
            .arg(&start_str)
            .output();
        if let Ok(output) = kdialog_res {
            if !output.status.success() {
                return Ok(None);
            }
            let picked: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if picked.is_empty() {
                None
            } else {
                Some(picked)
            });
        }
        Err(ERR_PICKER_LINUX_MISSING.to_string())
    }
    #[cfg(target_os = "windows")]
    {
        let start_str: String = initial_dir.to_string_lossy().into_owned();
        let mut ps_cmd: Command = Command::new(PICKER_CMD_POWERSHELL);
        let _: &mut Command = ps_cmd
            .arg(PICKER_ARG_NO_PROFILE)
            .arg(PICKER_ARG_STA)
            .arg(PICKER_ARG_COMMAND)
            .arg(PICKER_SCRIPT_WINDOWS);
        if !start_str.trim().is_empty() {
            let _: &mut Command = ps_cmd.env(PICKER_ENV_WINDOWS_INIT_DIR, start_str);
        }
        let output: Output = ps_cmd
            .output()
            .map_err(|err: io::Error| format!("launch Windows folder picker failed: {err}"))?;
        if !output.status.success() {
            return Ok(None);
        }
        let picked: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if picked.is_empty() {
            Ok(None)
        } else {
            Ok(Some(picked))
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _: &Path = initial_dir;
        Err(ERR_PICKER_UNSUPPORTED_PLATFORM.to_string())
    }
}

/// WebAssembly stub informing callers that native directory pickers are unavailable in browsers.
///
/// # Arguments
///
/// - `&Path` - Ignored initial directory on WebAssembly.
///
/// # Returns
///
/// - `Result<Option<String>, String>` - Actionable unsupported diagnostic.
#[cfg(target_arch = "wasm32")]
pub(crate) fn pick_native_directory_dialog(initial_dir: &Path) -> Result<Option<String>, String> {
    let _: &Path = initial_dir;
    Err(ERR_PICKER_WASM.to_string())
}
