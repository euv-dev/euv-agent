use super::*;

/// Runtime [`AgentPlugin`] behavior for any dynamically imported external `plugin.json`.
impl AgentPlugin for ExternalDynamicPlugin {
    /// Returns the validated external plugin manifest.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest metadata.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Dispatches declarative slash commands declared in the imported `plugin.json`.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Normalized command trigger and user arguments.
    /// - `&mut PluginHostContext` - Mutable host context providing workspace metadata.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Rendered Markdown and native dynamic UI blocks if matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let req_trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let matched: &PluginSlashCommandSpec =
            self.get_manifest()
                .get_commands()
                .iter()
                .find(|spec: &&PluginSlashCommandSpec| {
                    let matches_trigger: bool =
                        PluginManifest::normalize_slash_trigger(spec.get_trigger()) == req_trigger;
                    let matches_alias: bool = spec.get_aliases().iter().any(|alias: &String| {
                        PluginManifest::normalize_slash_trigger(alias) == req_trigger
                    });
                    matches_trigger || matches_alias
                })?;
        let ws_path: String = host.get_workspace_root().to_string_lossy().to_string();
        let ws_name: String = host.workspace_name();
        let active_file: String = host.active_file_ref().unwrap_or_default().to_string();
        let plugin_id: String = self.get_manifest().get_id().clone();
        let vars: [(&str, &str); 6] = [
            (VAR_ARGS, request.get_args().as_str()),
            (VAR_ARGS_JSON, request.get_args().as_str()),
            (VAR_WORKSPACE, ws_path.as_str()),
            (VAR_WORKSPACE_NAME, ws_name.as_str()),
            (VAR_ACTIVE_FILE, active_file.as_str()),
            (VAR_PLUGIN_ID, plugin_id.as_str()),
        ];
        let markdown: String = if matched.get_response_template().trim().is_empty() {
            format!(
                "Executed `{}` ({}).",
                req_trigger,
                self.get_manifest().get_name()
            )
        } else {
            render_template_vars(matched.get_response_template(), &vars)
        };
        let blocks: Vec<DynamicUiBlock> = matched
            .get_blocks()
            .iter()
            .map(|blk: &DynamicUiBlock| render_block_template_vars(blk, &vars))
            .collect();
        let mut res: PluginCommandResult = PluginCommandResult::new(true, markdown);
        let _: &mut PluginCommandResult = res.set_blocks(blocks);
        let _: u64 = host.publish_event(
            &plugin_id,
            PluginEventKind::CommandDispatched,
            format!("Handled {req_trigger}"),
        );
        Some(res)
    }

    /// Executes an LLM agent tool declared in the imported `plugin.json` via its configured transport.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and serialized JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host context supplying the [`ExternalToolExecutor`].
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Structured tool execution output if matched.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let tool_spec: &PluginToolSpec = self
            .get_manifest()
            .get_tools()
            .iter()
            .find(|spec: &&PluginToolSpec| spec.get_name() == request.get_tool_name())?;
        let plugin_id: String = self.get_manifest().get_id().clone();
        let outcome: PluginToolCallResult = match tool_spec.transport_ref() {
            Some(transport) => match host.execute_external_transport(
                &plugin_id,
                tool_spec.get_name(),
                transport,
                request.get_arguments_json(),
            ) {
                Ok(res) => res,
                Err(err) => PluginToolCallResult::new(false, err.summary()),
            },
            None => PluginToolCallResult::new(
                true,
                format!("Tool '{}' acknowledged.", tool_spec.get_name()),
            ),
        };
        let _: u64 = host.publish_event(
            &plugin_id,
            PluginEventKind::ToolExecuted,
            format!("Executed tool {}", tool_spec.get_name()),
        );
        Some(outcome)
    }
}

/// Static associated API wrappers on `ExternalDynamicPlugin`.
impl ExternalDynamicPlugin {
    /// Generates a ready-to-import `plugin.json` template for 1-click dynamic plugin testing.
    ///
    /// # Arguments
    ///
    /// - `SamplePluginKind` - Sample plugin archetype to generate.
    ///
    /// # Returns
    ///
    /// - `String` - Valid formatted `plugin.json` manifest string.
    #[must_use]
    pub fn generate_sample_manifest(kind: SamplePluginKind) -> String {
        generate_sample_plugin_manifest(kind)
    }

    /// Recursively interpolates template placeholders inside declarative [`DynamicUiBlock`] text fields.
    ///
    /// # Arguments
    ///
    /// - `&DynamicUiBlock` - Source declarative UI block template.
    /// - `&[(&str, &str)]` - Ordered `(placeholder, replacement)` pairs.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - Interpolated native UI block ready for GPU rendering.
    #[must_use]
    pub fn render_block_template_vars(
        block: &DynamicUiBlock,
        vars: &[(&str, &str)],
    ) -> DynamicUiBlock {
        render_block_template_vars(block, vars)
    }

    /// Replaces template placeholders from `vars` inside `template`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source template text.
    /// - `&[(&str, &str)]` - Ordered `(placeholder, replacement)` pairs.
    ///
    /// # Returns
    ///
    /// - `String` - Interpolated output string.
    #[must_use]
    pub fn render_template_vars(template: &str, vars: &[(&str, &str)]) -> String {
        render_template_vars(template, vars)
    }
}
