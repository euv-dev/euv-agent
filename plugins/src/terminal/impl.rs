use super::*;

/// Construction helpers for [`TerminalPlugin`].
impl TerminalPlugin {
    /// Creates the optional `builtin.terminal` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`TerminalPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_TERMINAL.to_string(),
            TERMINAL_NAME.to_string(),
            TERMINAL_DESC.to_string(),
            PluginCategory::Workspace,
            TERMINAL_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_BUILTIN_TERMINAL,
            TERMINAL_VIEW_TITLE,
            TERMINAL_ICON,
            SIDEBAR_ORDER_TERMINAL,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_RUN, CMD_RUN_USAGE, CMD_RUN_DESC, &[]),
            make_slash_command(CMD_CLONE, CMD_CLONE_USAGE, CMD_CLONE_DESC, &[]),
            make_slash_command(CMD_EXEC, CMD_EXEC_USAGE, CMD_EXEC_DESC, &[]),
            make_slash_command(CMD_GIT, CMD_GIT_USAGE, CMD_GIT_DESC, &[]),
        ];
        let tools: Vec<PluginToolSpec> = vec![make_tool_spec(
            TOOL_RUN_COMMAND,
            TOOL_RUN_COMMAND_DESC,
            SCHEMA_RUN_COMMAND,
            2,
        )];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`TerminalPlugin`].
impl AgentPlugin for TerminalPlugin {
    /// Returns the immutable manifest for `builtin.terminal`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles terminal slash commands (`/run`, `/clone`, `/exec`, `/git`).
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
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let args: &str = request.get_args().trim();
        let mode_label: &str = permission_mode_label(host.get_permission_mode());
        match trigger.as_str() {
            CMD_RUN | CMD_EXEC => {
                if args.is_empty() {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Usage: `{CMD_RUN_USAGE}`"),
                            CALLOUT_TERMINAL_TITLE,
                            format!("Missing shell command. Active mode: {mode_label}"),
                            DynamicTone::Warning,
                            Some(VIEW_ID_BUILTIN_TERMINAL),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_RUN_USAGE)],
                    ));
                }
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Queued `{args}` in Terminal (`{mode_label}`)."),
                        CALLOUT_TERMINAL_TITLE,
                        format!("Command: {args} (policy: {mode_label})"),
                        DynamicTone::Primary,
                        Some(VIEW_ID_BUILTIN_TERMINAL),
                    ),
                    I18N_PLUGIN_REPLY_TERM_QUEUED,
                    &[(I18N_ARG_CMD, args), (I18N_ARG_MODE, mode_label)],
                ))
            }
            CMD_CLONE => {
                if args.is_empty() {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Usage: `{CMD_CLONE_USAGE}`"),
                            CALLOUT_TERMINAL_TITLE,
                            format!("Missing repository URL. Usage: {CMD_CLONE_USAGE}"),
                            DynamicTone::Warning,
                            Some(VIEW_ID_BUILTIN_TERMINAL),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_CLONE_USAGE)],
                    ));
                }
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Repository clone queued for `{args}` (`{mode_label}`)."),
                        CALLOUT_TERMINAL_TITLE,
                        format!("Clone target: {args}"),
                        DynamicTone::Primary,
                        Some(VIEW_ID_BUILTIN_TERMINAL),
                    ),
                    I18N_PLUGIN_REPLY_TERM_CLONE_QUEUED,
                    &[(I18N_ARG_TARGET, args), (I18N_ARG_MODE, mode_label)],
                ))
            }
            CMD_GIT => {
                let subcmd: &str = if args.is_empty() {
                    DEFAULT_GIT_SUBCMD
                } else {
                    args
                };
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Queued `git {subcmd}` (`{mode_label}`)."),
                        CALLOUT_TERMINAL_TITLE,
                        format!("Git operation: git {subcmd}"),
                        DynamicTone::Primary,
                        Some(VIEW_ID_BUILTIN_TERMINAL),
                    ),
                    I18N_PLUGIN_REPLY_TERM_GIT_QUEUED,
                    &[(I18N_ARG_CMD, subcmd), (I18N_ARG_MODE, mode_label)],
                ))
            }
            _ => None,
        }
    }

    /// Handles `run_command` LLM tool invocations under the active permission posture.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and serialized JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Structured tool result when handled.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        if request.get_tool_name() != TOOL_RUN_COMMAND {
            return None;
        }
        let mode_label: &str = permission_mode_label(host.get_permission_mode());
        let cmd: String =
            extract_json_string(request.get_arguments_json(), JSON_KEY_COMMAND).unwrap_or_default();
        if cmd.is_empty() {
            return Some(PluginToolCallResult::new(
                false,
                format!("Missing `{JSON_KEY_COMMAND}` argument."),
            ));
        }
        Some(PluginToolCallResult::new(
            true,
            format!("Terminal command `{cmd}` routed under `{mode_label}` policy."),
        ))
    }
}
