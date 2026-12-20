use super::*;

/// Construction helpers for [`CoreChatPlugin`].
impl CoreChatPlugin {
    /// Creates the mandatory locked `core.chat` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`CoreChatPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_CORE_CHAT.to_string(),
            CORE_CHAT_NAME.to_string(),
            CORE_CHAT_DESC.to_string(),
            PluginCategory::Core,
            CORE_CHAT_ICON.to_string(),
            PluginLockPolicy::MandatoryLocked,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
        ];
        let views: Vec<PluginViewSpec> = vec![make_sidebar_view(
            VIEW_ID_CORE_CHAT,
            CORE_CHAT_VIEW_TITLE,
            CORE_CHAT_ICON,
            SIDEBAR_ORDER_CHAT,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_HELP, CMD_HELP_USAGE, CMD_HELP_DESC, &[]),
            make_slash_command(CMD_STATUS, CMD_STATUS_USAGE, CMD_STATUS_DESC, &[]),
            make_slash_command(CMD_CLEAR, CMD_CLEAR_USAGE, CMD_CLEAR_DESC, &[]),
            make_slash_command(CMD_NEW, CMD_NEW_USAGE, CMD_NEW_DESC, &[]),
            make_slash_command(CMD_COMPACT, CMD_COMPACT_USAGE, CMD_COMPACT_DESC, &[]),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`CoreChatPlugin`].
impl AgentPlugin for CoreChatPlugin {
    /// Returns the immutable manifest for `core.chat`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles core chat slash commands (`/help`, `/status`, `/clear`, `/new`, `/compact`).
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured command response when matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let args: &str = request.get_args().trim();
        match trigger.as_str() {
            CMD_HELP => Some(make_callout_result(
                true,
                CALLOUT_HELP_BODY.to_string(),
                CALLOUT_HELP_TITLE,
                CALLOUT_HELP_BODY.to_string(),
                DynamicTone::Primary,
                Some(VIEW_ID_CORE_CHAT),
            )),
            CMD_STATUS => {
                let ws_name: String = host.workspace_name();
                let perm: &str = permission_mode_label(host.get_permission_mode());
                let active: String = host.active_file_ref().unwrap_or(VALUE_NONE).to_string();
                let items: Vec<DynamicKeyValue> = vec![
                    DynamicKeyValue::new(KEY_WORKSPACE.to_string(), ws_name.clone()),
                    DynamicKeyValue::new(KEY_PERMISSION_MODE.to_string(), perm.to_string()),
                    DynamicKeyValue::new(KEY_ACTIVE_FILE.to_string(), active),
                ];
                let block: DynamicUiBlock = DynamicUiBlock::KeyValues {
                    title: CALLOUT_STATUS_TITLE.to_string(),
                    items,
                };
                let mut res: PluginCommandResult = PluginCommandResult::new(
                    true,
                    format!("Workspace `{ws_name}` · permission `{perm}`."),
                );
                let _: &mut PluginCommandResult = res
                    .set_blocks(vec![block])
                    .set_focus_view_id(Some(VIEW_ID_CORE_CHAT.to_string()))
                    .set_i18n_payload(
                        I18N_PLUGIN_REPLY_CHAT_STATUS,
                        &[(I18N_ARG_WS, ws_name.as_str()), (I18N_ARG_MODE, perm)],
                    );
                Some(res)
            }
            CMD_CLEAR => Some(make_callout_result(
                true,
                CALLOUT_CLEAR_BODY.to_string(),
                CALLOUT_CLEAR_TITLE,
                CALLOUT_CLEAR_BODY.to_string(),
                DynamicTone::Neutral,
                Some(VIEW_ID_CORE_CHAT),
            )),
            CMD_NEW => {
                let title: &str = if args.is_empty() {
                    DEFAULT_THREAD_TITLE
                } else {
                    args
                };
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Started new conversation thread: `{title}`."),
                        CALLOUT_NEW_TITLE,
                        format!("Thread `{title}` initialized."),
                        DynamicTone::Success,
                        Some(VIEW_ID_CORE_CHAT),
                    ),
                    I18N_PLUGIN_REPLY_CHAT_NEW_THREAD,
                    &[(I18N_ARG_LABEL, title)],
                ))
            }
            CMD_COMPACT => {
                let focus: &str = if args.is_empty() {
                    DEFAULT_COMPACT_FOCUS
                } else {
                    args
                };
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Compacting context focusing on `{focus}`."),
                        CALLOUT_COMPACT_TITLE,
                        format!("Compaction target: {focus}"),
                        DynamicTone::Primary,
                        Some(VIEW_ID_CORE_CHAT),
                    ),
                    I18N_PLUGIN_REPLY_CHAT_COMPACT_FOCUS,
                    &[(I18N_ARG_TEXT, focus)],
                ))
            }
            _ => None,
        }
    }
}
