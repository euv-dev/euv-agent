use super::*;

/// Construction helpers for [`SkillsPlugin`].
impl SkillsPlugin {
    /// Creates the optional `builtin.skills` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`SkillsPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_SKILLS.to_string(),
            SKILLS_NAME.to_string(),
            SKILLS_DESC.to_string(),
            PluginCategory::Knowledge,
            SKILLS_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::SkillPack,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_BUILTIN_SKILLS,
            SKILLS_VIEW_TITLE,
            SKILLS_ICON,
            SIDEBAR_ORDER_SKILLS,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_SKILLS, CMD_SKILLS_USAGE, CMD_SKILLS_DESC, &[]),
            make_slash_command(CMD_MCP, CMD_MCP_USAGE, CMD_MCP_DESC, &[]),
            make_slash_command(CMD_RELOAD, CMD_RELOAD_USAGE, CMD_RELOAD_DESC, &[]),
            make_slash_command(CMD_RULES, CMD_RULES_USAGE, CMD_RULES_DESC, &[]),
            make_slash_command(CMD_LOAD, CMD_LOAD_USAGE, CMD_LOAD_DESC, &[]),
            make_slash_command(CMD_UNLOAD, CMD_UNLOAD_USAGE, CMD_UNLOAD_DESC, &[]),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, Vec::new());
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`SkillsPlugin`].
impl AgentPlugin for SkillsPlugin {
    /// Returns the immutable manifest for `builtin.skills`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles skills, rules, and MCP slash commands (`/skills`, `/mcp`, `/reload`, `/rules`, `/load`, `/unload`).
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
        let ws_name: String = host.workspace_name();
        match trigger.as_str() {
            CMD_SKILLS | CMD_MCP | CMD_RULES => Some(with_plugin_i18n(
                make_callout_result(
                    true,
                    format!("Opened `{trigger}` inspector for `{ws_name}`."),
                    CALLOUT_SKILLS_TITLE,
                    SKILLS_DEFAULT_SUMMARY.to_string(),
                    DynamicTone::Primary,
                    Some(VIEW_ID_BUILTIN_SKILLS),
                ),
                I18N_PLUGIN_REPLY_SKILLS_OPENED,
                &[
                    (I18N_ARG_CMD, trigger.as_str()),
                    (I18N_ARG_WS, ws_name.as_str()),
                ],
            )),
            CMD_RELOAD => Some(with_plugin_i18n(
                make_callout_result(
                    true,
                    format!(
                        "Reloaded progressive skills, rules, and MCP registry for `{ws_name}`."
                    ),
                    CALLOUT_SKILLS_TITLE,
                    format!("Workspace `{ws_name}` re-indexed."),
                    DynamicTone::Success,
                    Some(VIEW_ID_BUILTIN_SKILLS),
                ),
                I18N_PLUGIN_REPLY_SKILLS_RELOADED,
                &[(I18N_ARG_WS, ws_name.as_str())],
            )),
            CMD_LOAD | CMD_UNLOAD => {
                if args.is_empty() {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Specify a skill identifier for `{trigger}`."),
                            CALLOUT_SKILLS_TITLE,
                            format!("Missing target for {trigger}."),
                            DynamicTone::Warning,
                            Some(VIEW_ID_BUILTIN_SKILLS),
                        ),
                        I18N_PLUGIN_REPLY_SKILLS_MISSING_ID,
                        &[(I18N_ARG_CMD, trigger.as_str())],
                    ));
                }
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Processed `{trigger}` for skill `{args}`."),
                        CALLOUT_SKILLS_TITLE,
                        format!("Skill `{args}` updated via {trigger}."),
                        DynamicTone::Success,
                        Some(VIEW_ID_BUILTIN_SKILLS),
                    ),
                    I18N_PLUGIN_REPLY_SKILLS_PROCESSED,
                    &[(I18N_ARG_CMD, trigger.as_str()), (I18N_ARG_ID, args)],
                ))
            }
            _ => None,
        }
    }
}
