use super::*;

/// Construction helpers for [`CoreModelsPlugin`].
impl CoreModelsPlugin {
    /// Creates the mandatory locked `core.models` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`CoreModelsPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_CORE_MODELS.to_string(),
            CORE_MODELS_NAME.to_string(),
            CORE_MODELS_DESC.to_string(),
            PluginCategory::Core,
            CORE_MODELS_ICON.to_string(),
            PluginLockPolicy::MandatoryLocked,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::OverlayModal,
            PluginCapability::HeaderWidget,
            PluginCapability::SlashCommands,
        ];
        let views: Vec<PluginViewSpec> = vec![
            make_slot_view(
                VIEW_ID_CORE_MODELS_MODAL,
                CORE_MODELS_MODAL_TITLE,
                CORE_MODELS_ICON,
                PluginSlotKind::OverlayModal,
                10,
            ),
            make_slot_view(
                VIEW_ID_CORE_MODELS_HEADER,
                CORE_MODELS_HEADER_TITLE,
                CORE_MODELS_ICON,
                PluginSlotKind::HeaderWidget,
                10,
            ),
        ];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_MODEL, CMD_MODEL_USAGE, CMD_MODEL_DESC, &[]),
            make_slash_command(CMD_MODELS, CMD_MODELS_USAGE, CMD_MODELS_DESC, &[]),
            make_slash_command(CMD_EFFORT, CMD_EFFORT_USAGE, CMD_EFFORT_DESC, &[]),
            make_slash_command(CMD_HARNESS, CMD_HARNESS_USAGE, CMD_HARNESS_DESC, &[]),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`CoreModelsPlugin`].
impl AgentPlugin for CoreModelsPlugin {
    /// Returns the immutable manifest for `core.models`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles model configuration slash commands (`/model`, `/models`, `/effort`, `/harness`).
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured command result when matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let args: &str = request.get_args().trim();
        match trigger.as_str() {
            CMD_MODEL | CMD_MODELS => {
                let selection: &str = if args.is_empty() {
                    VALUE_CURRENT_ACTIVE
                } else {
                    args
                };
                let block: DynamicUiBlock = DynamicUiBlock::KeyValues {
                    title: CALLOUT_MODELS_TITLE.to_string(),
                    items: vec![
                        DynamicKeyValue::new(
                            KEY_PROVIDERS.to_string(),
                            MODELS_PROVIDERS_SUMMARY.to_string(),
                        ),
                        DynamicKeyValue::new(KEY_SELECTION.to_string(), selection.to_string()),
                    ],
                };
                let mut res: PluginCommandResult = PluginCommandResult::new(
                    true,
                    format!("Model configuration active (`{selection}`)."),
                );
                let _: &mut PluginCommandResult = res
                    .set_blocks(vec![block])
                    .set_focus_view_id(Some(VIEW_ID_CORE_MODELS_MODAL.to_string()))
                    .set_i18n_payload(
                        I18N_PLUGIN_REPLY_MODELS_ACTIVE,
                        &[(I18N_ARG_MODEL, selection)],
                    );
                Some(res)
            }
            CMD_EFFORT => {
                let level: &str = if args.is_empty() {
                    DEFAULT_EFFORT_LEVEL
                } else {
                    args
                };
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Reasoning effort set to `{level}`."),
                        CALLOUT_EFFORT_TITLE,
                        format!("Active effort profile: {level}"),
                        DynamicTone::Primary,
                        None,
                    ),
                    I18N_PLUGIN_REPLY_MODELS_EFFORT,
                    &[(I18N_ARG_VALUE, level)],
                ))
            }
            CMD_HARNESS => {
                let harness: &str = if args.is_empty() {
                    DEFAULT_HARNESS_LABEL
                } else {
                    args
                };
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Execution harness set to `{harness}`."),
                        CALLOUT_HARNESS_TITLE,
                        format!("Active harness: {harness}"),
                        DynamicTone::Primary,
                        None,
                    ),
                    I18N_PLUGIN_REPLY_MODELS_HARNESS,
                    &[(I18N_ARG_HARNESS, harness)],
                ))
            }
            _ => None,
        }
    }
}
