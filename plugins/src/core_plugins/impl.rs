use super::*;

/// Construction helpers for [`CorePluginsPlugin`].
impl CorePluginsPlugin {
    /// Creates the mandatory locked `core.plugins` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`CorePluginsPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_CORE_PLUGINS.to_string(),
            CORE_PLUGINS_NAME.to_string(),
            CORE_PLUGINS_DESC.to_string(),
            PluginCategory::Core,
            CORE_PLUGINS_ICON.to_string(),
            PluginLockPolicy::MandatoryLocked,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::HeaderWidget,
        ];
        let views: Vec<PluginViewSpec> = vec![make_sidebar_view(
            VIEW_ID_CORE_PLUGINS,
            CORE_PLUGINS_VIEW_TITLE,
            CORE_PLUGINS_ICON,
            SIDEBAR_ORDER_PLUGINS,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![make_slash_command(
            CMD_PLUGINS,
            CMD_PLUGINS_USAGE,
            CMD_PLUGINS_DESC,
            &[CMD_PLUGIN_ALIAS],
        )];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`CorePluginsPlugin`].
impl AgentPlugin for CorePluginsPlugin {
    /// Returns the immutable manifest for `core.plugins`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles plugin management slash commands (`/plugins`, `/plugin`).
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured plugin center focus result when matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        match trigger.as_str() {
            CMD_PLUGINS | CMD_PLUGIN_ALIAS => Some(make_callout_result(
                true,
                CALLOUT_PLUGINS_BODY.to_string(),
                CALLOUT_PLUGINS_TITLE,
                CALLOUT_PLUGINS_BODY.to_string(),
                DynamicTone::Primary,
                Some(VIEW_ID_CORE_PLUGINS),
            )),
            _ => None,
        }
    }
}
