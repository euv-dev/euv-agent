use super::*;

/// Construction helpers for [`ExplorerPlugin`].
impl ExplorerPlugin {
    /// Creates the optional `builtin.explorer` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`ExplorerPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_EXPLORER.to_string(),
            EXPLORER_NAME.to_string(),
            EXPLORER_DESC.to_string(),
            PluginCategory::Workspace,
            EXPLORER_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::RightPane,
            PluginCapability::OverlayModal,
            PluginCapability::HeaderWidget,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![
            make_slot_view(
                VIEW_ID_BUILTIN_EXPLORER_PANE,
                EXPLORER_PANE_TITLE,
                EXPLORER_ICON,
                PluginSlotKind::RightPane,
                10,
            ),
            make_slot_view(
                VIEW_ID_BUILTIN_EXPLORER_VIEWER,
                EXPLORER_VIEWER_TITLE,
                EXPLORER_ICON,
                PluginSlotKind::OverlayModal,
                20,
            ),
        ];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_DIFF, CMD_DIFF_USAGE, CMD_DIFF_DESC, &[]),
            make_slash_command(CMD_LS, CMD_LS_USAGE, CMD_LS_DESC, &[]),
            make_slash_command(CMD_READ, CMD_READ_USAGE, CMD_READ_DESC, &[]),
            make_slash_command(CMD_EDIT, CMD_EDIT_USAGE, CMD_EDIT_DESC, &[]),
            make_slash_command(CMD_SEARCH, CMD_SEARCH_USAGE, CMD_SEARCH_DESC, &[]),
        ];
        let tools: Vec<PluginToolSpec> = vec![
            make_tool_spec(
                TOOL_LIST_DIRECTORY,
                TOOL_LIST_DIRECTORY_DESC,
                SCHEMA_PATH_ARG,
                0,
            ),
            make_tool_spec(TOOL_READ_FILE, TOOL_READ_FILE_DESC, SCHEMA_PATH_ARG, 0),
            make_tool_spec(TOOL_WRITE_FILE, TOOL_WRITE_FILE_DESC, SCHEMA_WRITE_ARG, 1),
            make_tool_spec(
                TOOL_SEARCH_WORKSPACE,
                TOOL_SEARCH_WORKSPACE_DESC,
                SCHEMA_QUERY_ARG,
                0,
            ),
            make_tool_spec(TOOL_GIT_DIFF, TOOL_GIT_DIFF_DESC, SCHEMA_PATH_ARG, 0),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`ExplorerPlugin`].
impl AgentPlugin for ExplorerPlugin {
    /// Returns the immutable manifest for `builtin.explorer`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles explorer slash commands (`/diff`, `/ls`, `/read`, `/edit`, `/search`).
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
        let target: &str = if args.is_empty() {
            TARGET_WORKSPACE_ROOT
        } else {
            args
        };
        let ws_name: String = host.workspace_name();
        match trigger.as_str() {
            CMD_DIFF => Some(with_plugin_i18n(
                make_callout_result(
                    true,
                    format!("Opened git diff viewer for `{target}` in `{ws_name}`."),
                    CALLOUT_EXPLORER_TITLE,
                    format!("Diff target: {target}"),
                    DynamicTone::Primary,
                    Some(VIEW_ID_BUILTIN_EXPLORER_VIEWER),
                ),
                I18N_PLUGIN_REPLY_EXPLORER_DIFF,
                &[(I18N_ARG_TARGET, target), (I18N_ARG_WS, ws_name.as_str())],
            )),
            CMD_LS | CMD_SEARCH => Some(with_plugin_i18n(
                make_callout_result(
                    true,
                    format!("Explorer `{trigger}` targeting `{target}` in `{ws_name}`."),
                    CALLOUT_EXPLORER_TITLE,
                    format!("Workspace `{ws_name}` target: {target}"),
                    DynamicTone::Neutral,
                    Some(VIEW_ID_BUILTIN_EXPLORER_PANE),
                ),
                I18N_PLUGIN_REPLY_EXPLORER_TARGET,
                &[
                    (I18N_ARG_CMD, trigger.as_str()),
                    (I18N_ARG_TARGET, target),
                    (I18N_ARG_WS, ws_name.as_str()),
                ],
            )),
            CMD_READ => {
                if !args.is_empty() {
                    let _: &mut PluginHostContext = host.set_active_file(Some(args.to_string()));
                }
                Some(with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Previewing `{target}` in Code Viewer."),
                        CALLOUT_EXPLORER_TITLE,
                        format!("Active file: {target}"),
                        DynamicTone::Primary,
                        Some(VIEW_ID_BUILTIN_EXPLORER_VIEWER),
                    ),
                    I18N_PLUGIN_REPLY_EXPLORER_PREVIEW,
                    &[(I18N_ARG_TARGET, target)],
                ))
            }
            CMD_EDIT => Some(with_plugin_i18n(
                make_callout_result(
                    true,
                    format!("Edit session requested for `{target}`."),
                    CALLOUT_EXPLORER_TITLE,
                    format!("Scoped write target: {target}"),
                    DynamicTone::Warning,
                    Some(VIEW_ID_BUILTIN_EXPLORER_VIEWER),
                ),
                I18N_PLUGIN_REPLY_EXPLORER_EDIT,
                &[(I18N_ARG_TARGET, target)],
            )),
            _ => None,
        }
    }

    /// Handles explorer LLM tool dispatches (`list_directory`, `read_file`, `write_file`, `search_workspace`, `git_diff`).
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
        let name: &str = request.get_tool_name().as_str();
        let ws_name: String = host.workspace_name();
        match name {
            TOOL_LIST_DIRECTORY | TOOL_READ_FILE | TOOL_WRITE_FILE | TOOL_GIT_DIFF => {
                let target: String =
                    extract_json_string(request.get_arguments_json(), JSON_KEY_PATH)
                        .unwrap_or_else(|| TARGET_WORKSPACE_ROOT.to_string());
                Some(PluginToolCallResult::new(
                    true,
                    format!("Explorer tool `{name}` routed for `{target}` in `{ws_name}`."),
                ))
            }
            TOOL_SEARCH_WORKSPACE => {
                let query: String =
                    extract_json_string(request.get_arguments_json(), JSON_KEY_QUERY)
                        .unwrap_or_else(|| TARGET_WORKSPACE_ROOT.to_string());
                Some(PluginToolCallResult::new(
                    true,
                    format!("Explorer search `{query}` routed in `{ws_name}`."),
                ))
            }
            _ => None,
        }
    }
}
