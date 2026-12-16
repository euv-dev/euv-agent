use super::*;

/// Normalizes a slash command trigger into lowercase with a single leading `/`.
///
/// # Arguments
///
/// - `&str` - Raw trigger string with or without leading slash.
///
/// # Returns
///
/// - `String` - Normalized lowercase slash trigger (empty if input was whitespace).
#[must_use]
pub(crate) fn normalize_slash_trigger(trigger: &str) -> String {
    let trimmed: &str = trigger.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lowered: String = trimmed.to_ascii_lowercase();
    if lowered.starts_with(SLASH_PREFIX) {
        lowered
    } else {
        format!("{SLASH_PREFIX}{lowered}")
    }
}

/// Validates a reverse-dot plugin identifier (`3..=64` ASCII lowercase alphanumeric, `.`, `-`, `_`).
///
/// # Arguments
///
/// - `&str` - Candidate plugin identifier.
///
/// # Returns
///
/// - `Result<(), PluginActionError>` - `Ok(())` when valid or [`PluginActionError::InvalidManifest`].
pub(crate) fn validate_plugin_id(id: &str) -> Result<(), PluginActionError> {
    let trimmed: &str = id.trim();
    let len: usize = trimmed.len();
    if !(PLUGIN_ID_MIN_LEN..=PLUGIN_ID_MAX_LEN).contains(&len) {
        return Err(PluginActionError::InvalidManifest {
            reason: ERR_MSG_PLUGIN_ID_LEN.to_string(),
        });
    }
    let mut chars: Chars<'_> = trimmed.chars();
    let first_ok: bool = chars
        .next()
        .is_some_and(|ch: char| ch.is_ascii_lowercase() || ch.is_ascii_digit());
    let rest_ok: bool = chars.all(|ch: char| {
        ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '_'
    });
    if !first_ok || !rest_ok {
        return Err(PluginActionError::InvalidManifest {
            reason: ERR_MSG_PLUGIN_ID_CHARS.to_string(),
        });
    }
    Ok(())
}

/// Validates and normalizes a plugin-relative POSIX path, rejecting absolute paths and `..` traversal.
///
/// # Arguments
///
/// - `&str` - Candidate relative path inside a plugin directory.
///
/// # Returns
///
/// - `Result<String, PluginActionError>` - Sanitized POSIX relative path or [`PluginActionError::InvalidManifest`].
pub(crate) fn sanitize_plugin_rel_path(rel_path: &str) -> Result<String, PluginActionError> {
    let trimmed: &str = rel_path.trim();
    if trimmed.is_empty()
        || trimmed.starts_with(SLASH_PREFIX)
        || trimmed.starts_with('\\')
        || trimmed.contains(WINDOWS_DRIVE_MARKER)
    {
        return Err(PluginActionError::InvalidManifest {
            reason: ERR_MSG_PLUGIN_REL_PATH_INVALID.to_string(),
        });
    }
    let mut clean_parts: Vec<&str> = Vec::new();
    for segment in trimmed.split(['/', '\\']) {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == PARENT_DIR_SEGMENT {
            return Err(PluginActionError::InvalidManifest {
                reason: ERR_MSG_PLUGIN_REL_PATH_INVALID.to_string(),
            });
        }
        clean_parts.push(segment);
    }
    if clean_parts.is_empty() {
        return Err(PluginActionError::InvalidManifest {
            reason: ERR_MSG_PLUGIN_REL_PATH_INVALID.to_string(),
        });
    }
    Ok(clean_parts.join(SLASH_PREFIX))
}

/// Validates structural invariants, identifiers, commands, views, tools, and relative paths of `manifest`.
///
/// # Arguments
///
/// - `&PluginManifest` - Plugin manifest to validate.
///
/// # Returns
///
/// - `Result<(), PluginActionError>` - `Ok(())` when valid or [`PluginActionError::InvalidManifest`].
pub(crate) fn validate_plugin_manifest(manifest: &PluginManifest) -> Result<(), PluginActionError> {
    validate_plugin_id(manifest.get_id())?;
    if manifest.get_name().trim().is_empty() {
        return Err(PluginActionError::InvalidManifest {
            reason: ERR_MSG_PLUGIN_NAME_EMPTY.to_string(),
        });
    }
    if manifest.get_version().trim().is_empty() {
        return Err(PluginActionError::InvalidManifest {
            reason: ERR_MSG_PLUGIN_VERSION_EMPTY.to_string(),
        });
    }
    for view in manifest.get_views().iter() {
        if view.get_id().trim().is_empty() {
            return Err(PluginActionError::InvalidManifest {
                reason: ERR_MSG_PLUGIN_VIEW_ID_EMPTY.to_string(),
            });
        }
    }
    for cmd in manifest.get_commands().iter() {
        if normalize_slash_trigger(cmd.get_trigger()).is_empty() {
            return Err(PluginActionError::InvalidManifest {
                reason: ERR_MSG_PLUGIN_TRIGGER_EMPTY.to_string(),
            });
        }
    }
    for tool in manifest.get_tools().iter() {
        if tool.get_name().trim().is_empty() {
            return Err(PluginActionError::InvalidManifest {
                reason: ERR_MSG_PLUGIN_TOOL_NAME_EMPTY.to_string(),
            });
        }
        if let Some(DynamicToolTransport::Cli { cwd_relative, .. }) = tool.transport_ref()
            && !cwd_relative.trim().is_empty()
        {
            let _: String = sanitize_plugin_rel_path(cwd_relative)?;
        }
    }
    for pack in manifest.get_skill_packs().iter() {
        let _: String = sanitize_plugin_rel_path(pack.get_relative_markdown_path())?;
    }
    Ok(())
}
