use super::*;

/// Convenience helpers for [`PluginManifest`].
impl PluginManifest {
    /// Returns `true` when this plugin is a mandatory locked core plugin that cannot be disabled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for [`PluginLockPolicy::MandatoryLocked`], `false` otherwise.
    #[must_use]
    pub fn is_required(&self) -> bool {
        self.get_lock_policy() == PluginLockPolicy::MandatoryLocked
    }

    /// Returns `true` when this plugin originated from a runtime external dynamic import.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for [`PluginOrigin::ExternalDynamic`].
    #[must_use]
    pub fn is_external(&self) -> bool {
        self.get_origin() == PluginOrigin::ExternalDynamic
    }

    /// Returns `true` when this manifest declares `capability`.
    ///
    /// # Arguments
    ///
    /// - `PluginCapability` - Capability flag to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `capability` is present in the manifest.
    #[must_use]
    pub fn has_capability(&self, capability: PluginCapability) -> bool {
        self.get_capabilities().contains(&capability)
    }

    /// Returns the number of sidebar-visible views contributed by this manifest.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of sidebar-visible views.
    #[must_use]
    pub fn sidebar_view_count(&self) -> usize {
        self.get_views()
            .iter()
            .filter(|view: &&PluginViewSpec| view.get_show_in_sidebar())
            .count()
    }

    /// Returns a reference to the optional theme pack contributed by this manifest.
    ///
    /// # Returns
    ///
    /// - `Option<&PluginThemePack>` - Optional theme pack reference.
    #[must_use]
    pub fn theme_pack_ref(&self) -> Option<&PluginThemePack> {
        let Self { theme_pack, .. } = self;
        theme_pack.as_ref()
    }

    /// Returns a reference to the optional dynamic entrypoint metadata.
    ///
    /// # Returns
    ///
    /// - `Option<&PluginDynamicEntrypoint>` - Optional entrypoint metadata reference.
    #[must_use]
    pub fn entrypoint_ref(&self) -> Option<&PluginDynamicEntrypoint> {
        let Self { entrypoint, .. } = self;
        entrypoint.as_ref()
    }
}

/// Safe optional field accessor for [`PluginToolSpec`].
impl PluginToolSpec {
    /// Returns a reference to the optional external dynamic execution transport.
    ///
    /// # Returns
    ///
    /// - `Option<&DynamicToolTransport>` - Optional tool transport reference.
    #[must_use]
    pub fn transport_ref(&self) -> Option<&DynamicToolTransport> {
        let Self { transport, .. } = self;
        transport.as_ref()
    }
}

/// Safe optional field accessor for [`PluginCommandResult`].
impl PluginCommandResult {
    /// Returns the optional view identifier requested for focus after command completion.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Optional view identifier slice.
    #[must_use]
    pub fn focus_view_id_ref(&self) -> Option<&str> {
        let Self { focus_view_id, .. } = self;
        focus_view_id.as_deref()
    }

    /// Returns the optional i18n catalog key (`plugin_reply.*`) for presentation-layer localization.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Optional catalog key slice.
    #[must_use]
    pub fn i18n_key_ref(&self) -> Option<&str> {
        let Self { i18n_key, .. } = self;
        i18n_key.as_deref()
    }

    /// Attaches an i18n catalog key and ordered `(placeholder, value)` substitution pairs.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical i18n catalog key (e.g. `"plugin_reply.peer_disconnected"`).
    /// - `&[(&str, &str)]` - Ordered `(placeholder_name, value)` replacement pairs.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable command result for fluent chaining.
    pub fn set_i18n_payload(&mut self, key: &str, pairs: &[(&str, &str)]) -> &mut Self {
        let owned_args: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v): &(&str, &str)| ((*k).to_string(), (*v).to_string()))
            .collect();
        let _: &mut Self = self
            .set_i18n_key(Some(key.to_string()))
            .set_i18n_args(owned_args);
        self
    }
}

/// Safe optional field accessor for [`ImportedPluginRecord`].
impl ImportedPluginRecord {
    /// Returns the optional inline raw `plugin.json` text retained for portable restore.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Optional raw JSON text slice.
    #[must_use]
    pub fn inline_manifest_json_ref(&self) -> Option<&str> {
        let Self {
            inline_manifest_json,
            ..
        } = self;
        inline_manifest_json.as_deref()
    }
}

/// Safe optional field accessor for [`PluginStatusSnapshot`].
impl PluginStatusSnapshot {
    /// Returns the optional most recent plugin error caption.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Optional diagnostic error caption.
    #[must_use]
    pub fn last_error_ref(&self) -> Option<&str> {
        let Self { last_error, .. } = self;
        last_error.as_deref()
    }
}

/// Default schema-versioned configuration for [`PluginRegistryConfig`].
impl Default for PluginRegistryConfig {
    /// Creates an empty plugin registry configuration stamped with [`PLUGIN_MANIFEST_SCHEMA_VERSION`].
    ///
    /// # Returns
    ///
    /// - `Self` - Clean default plugin registry config.
    fn default() -> Self {
        Self {
            schema_version: PLUGIN_MANIFEST_SCHEMA_VERSION,
            enabled_overrides: BTreeMap::new(),
            imported_plugins: Vec::new(),
        }
    }
}

/// Human-readable error formatting helpers for [`PluginActionError`].
impl PluginActionError {
    /// Formats this plugin error into a concise user-facing diagnostic message.
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable error summary.
    #[must_use]
    pub fn summary(&self) -> String {
        match self {
            Self::NotFound { plugin_id } => format!("Plugin '{plugin_id}' was not found."),
            Self::DuplicateId { plugin_id } => {
                format!("Plugin '{plugin_id}' is already registered.")
            }
            Self::CorePluginLocked { plugin_id } => {
                format!("Core plugin '{plugin_id}' is mandatory and cannot be disabled or removed.")
            }
            Self::CannotUninstallBuiltin { plugin_id } => {
                format!("Built-in plugin '{plugin_id}' cannot be uninstalled; disable it instead.")
            }
            Self::InvalidManifest { reason } => format!("Invalid plugin manifest: {reason}"),
            Self::ReservedTriggerConflict { trigger, owner_id } => {
                format!("Slash trigger '{trigger}' is reserved by core plugin '{owner_id}'.")
            }
            Self::IoFailure { detail } => format!("Plugin storage error: {detail}"),
            Self::ExecutionFailed { detail } => format!("Plugin execution failed: {detail}"),
            Self::UnsupportedOnWasm { feature } => {
                format!(
                    "Plugin feature '{feature}' requires native runtime and is unavailable on WebAssembly."
                )
            }
        }
    }
}

/// Static associated API wrappers on `PluginManifest`.
impl PluginManifest {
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
    pub fn normalize_slash_trigger(trigger: &str) -> String {
        normalize_slash_trigger(trigger)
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
    pub fn sanitize_rel_path(rel_path: &str) -> Result<String, PluginActionError> {
        sanitize_plugin_rel_path(rel_path)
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
    pub fn validate(manifest: &PluginManifest) -> Result<(), PluginActionError> {
        validate_plugin_manifest(manifest)
    }
}

/// Optional thread-context accessors for [`PluginToolCallRequest`].
impl PluginToolCallRequest {
    /// Returns the optional calling conversation thread identifier for recursive subagent lineage propagation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tool call request reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Calling thread identifier when available.
    #[must_use]
    pub fn try_get_caller_thread_id(&self) -> Option<&str> {
        let Self {
            caller_thread_id, ..
        } = self;
        caller_thread_id.as_deref()
    }
}
