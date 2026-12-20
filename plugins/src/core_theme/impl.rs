use super::*;

/// Construction helpers for [`CoreThemePlugin`].
impl CoreThemePlugin {
    /// Creates the mandatory locked `core.theme` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`CoreThemePlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_CORE_THEME.to_string(),
            CORE_THEME_NAME.to_string(),
            CORE_THEME_DESC.to_string(),
            PluginCategory::Appearance,
            CORE_THEME_ICON.to_string(),
            PluginLockPolicy::MandatoryLocked,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::OverlayModal,
            PluginCapability::SettingsSection,
            PluginCapability::SlashCommands,
            PluginCapability::HeaderWidget,
        ];
        let views: Vec<PluginViewSpec> = vec![
            make_slot_view(
                VIEW_ID_CORE_THEME_SETTINGS,
                CORE_THEME_SETTINGS_TITLE,
                CORE_THEME_ICON,
                PluginSlotKind::SettingsSection,
                10,
            ),
            make_slot_view(
                VIEW_ID_CORE_THEME_HEADER,
                CORE_THEME_HEADER_TITLE,
                CORE_THEME_ICON,
                PluginSlotKind::HeaderWidget,
                30,
            ),
        ];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_SETTINGS, CMD_SETTINGS_USAGE, CMD_SETTINGS_DESC, &[]),
            make_slash_command(CMD_THEME, CMD_THEME_USAGE, CMD_THEME_DESC, &[]),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`CoreThemePlugin`].
impl AgentPlugin for CoreThemePlugin {
    /// Returns the immutable manifest for `core.theme`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles theme and customization slash commands (`/settings`, `/theme`).
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured theme configuration result when matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let args: &str = request.get_args().trim();
        match trigger.as_str() {
            CMD_SETTINGS | CMD_THEME => {
                let requested: &str = if args.is_empty() {
                    VALUE_CURRENT_THEME
                } else {
                    args
                };
                let block: DynamicUiBlock = DynamicUiBlock::KeyValues {
                    title: THEME_CARD_TITLE.to_string(),
                    items: vec![
                        DynamicKeyValue::new(KEY_SCHEMES.to_string(), VALUE_SCHEMES.to_string()),
                        DynamicKeyValue::new(KEY_CONTROLS.to_string(), VALUE_CONTROLS.to_string()),
                        DynamicKeyValue::new(KEY_REQUEST.to_string(), requested.to_string()),
                    ],
                };
                let mut res: PluginCommandResult = PluginCommandResult::new(
                    true,
                    format!("Theme & Preferences opened (`{requested}`)."),
                );
                let _: &mut PluginCommandResult = res
                    .set_blocks(vec![block])
                    .set_focus_view_id(Some(VIEW_ID_CORE_THEME_SETTINGS.to_string()))
                    .set_i18n_payload(
                        I18N_PLUGIN_REPLY_THEME_OPENED,
                        &[(I18N_ARG_VALUE, requested)],
                    );
                Some(res)
            }
            _ => None,
        }
    }
}
