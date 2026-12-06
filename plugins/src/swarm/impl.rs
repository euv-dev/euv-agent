use super::*;

/// Construction helpers for [`SwarmPlugin`].
impl SwarmPlugin {
    /// Creates the optional `builtin.swarm` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`SwarmPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_SWARM.to_string(),
            SWARM_NAME.to_string(),
            SWARM_DESC.to_string(),
            PluginCategory::Orchestration,
            SWARM_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_sidebar_view(
            VIEW_ID_BUILTIN_SWARM,
            SWARM_VIEW_TITLE,
            SWARM_ICON,
            SIDEBAR_ORDER_SWARM,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![make_slash_command(
            CMD_SWARM,
            CMD_SWARM_USAGE,
            CMD_SWARM_DESC,
            &[],
        )];
        let tools: Vec<PluginToolSpec> = vec![
            make_tool_spec(
                TOOL_SWARM_STATUS,
                TOOL_SWARM_STATUS_DESC,
                EMPTY_JSON_OBJECT_SCHEMA,
                0,
            ),
            make_tool_spec(TOOL_SWARM_ADD, TOOL_SWARM_ADD_DESC, SCHEMA_SWARM_ADD, 1),
            make_tool_spec(TOOL_SWARM_POST, TOOL_SWARM_POST_DESC, SCHEMA_SWARM_POST, 1),
            make_tool_spec(TOOL_SWARM_KILL, TOOL_SWARM_KILL_DESC, SCHEMA_SWARM_KILL, 2),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self { manifest }
    }
}

/// [`AgentPlugin`] implementation for [`SwarmPlugin`].
impl AgentPlugin for SwarmPlugin {
    /// Returns the immutable manifest for `builtin.swarm`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles `/swarm` orchestration commands.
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
        let _: &mut PluginHostContext = host;
        let trigger: String = normalize_slash_trigger(request.get_trigger());
        if trigger != CMD_SWARM {
            return None;
        }
        let args: &str = request.get_args().trim();
        let action: &str = if args.is_empty() {
            SWARM_DEFAULT_SUBCMD
        } else {
            args
        };
        Some(make_callout_result(
            true,
            format!("Swarm orchestration command `{action}` dispatched."),
            CALLOUT_SWARM_TITLE,
            format!("Action: {action}"),
            DynamicTone::Primary,
            Some(VIEW_ID_BUILTIN_SWARM),
        ))
    }

    /// Handles swarm LLM tool invocations (`swarm_status`, `swarm_add`, `swarm_post`, `swarm_kill`).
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
        let _: &mut PluginHostContext = host;
        let name: &str = request.get_tool_name().as_str();
        match name {
            TOOL_SWARM_STATUS => Some(PluginToolCallResult::new(
                true,
                format!("Swarm status queried via `{TOOL_SWARM_STATUS}`."),
            )),
            TOOL_SWARM_ADD | TOOL_SWARM_KILL => {
                let worker: String =
                    extract_json_string(request.get_arguments_json(), JSON_KEY_NAME)
                        .unwrap_or_else(|| VALUE_NONE.to_string());
                Some(PluginToolCallResult::new(
                    true,
                    format!("Swarm tool `{name}` routed for worker `{worker}`."),
                ))
            }
            TOOL_SWARM_POST => {
                let text: String = extract_json_string(request.get_arguments_json(), JSON_KEY_TEXT)
                    .unwrap_or_default();
                Some(PluginToolCallResult::new(
                    true,
                    format!("Swarm board post routed ({} bytes).", text.len()),
                ))
            }
            _ => None,
        }
    }
}
