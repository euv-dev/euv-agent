use super::*;

/// [`ExternalToolExecutor`] implementation routing plugin transports through [`AgentRuntimeEngine`].
impl ExternalToolExecutor for RuntimeExternalToolExecutor {
    /// Executes an external plugin tool transport under the active workspace and permission posture.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning plugin identifier.
    /// - `&str` - Invoked tool name.
    /// - `&DynamicToolTransport` - Transport specification from `plugin.json`.
    /// - `&str` - Raw JSON arguments string supplied by the caller.
    /// - `&Path` - Active workspace root directory.
    /// - `PermissionMode` - Active execution permission mode.
    ///
    /// # Returns
    ///
    /// - `Result<PluginToolCallResult, PluginActionError>` - Structured tool result or execution/platform error.
    fn execute_transport(
        &self,
        plugin_id: &str,
        tool_name: &str,
        transport: &DynamicToolTransport,
        args_json: &str,
        workspace_root: &Path,
        permission_mode: PermissionMode,
    ) -> Result<PluginToolCallResult, PluginActionError> {
        let Self { engine } = self;
        let parsed_args: Value = parse_tool_args_json(tool_name, args_json)?;
        let vars: Vec<(String, String)> =
            build_template_var_pairs(plugin_id, args_json, &parsed_args, workspace_root);
        match transport {
            DynamicToolTransport::StaticTemplate {
                response_template,
                blocks,
            } => execute_static_template_tool(response_template, blocks, &vars),
            DynamicToolTransport::Cli { .. } => execute_cli_tool(
                engine,
                plugin_id,
                tool_name,
                transport,
                &vars,
                permission_mode,
            ),
            DynamicToolTransport::Http { .. } => {
                execute_http_tool(engine, tool_name, transport, &vars, permission_mode)
            }
            DynamicToolTransport::McpBridge { .. } => {
                execute_mcp_bridge_tool(engine, tool_name, transport, &parsed_args)
            }
        }
    }
}

/// Static associated API wrappers on `RuntimeExternalToolExecutor`.
impl RuntimeExternalToolExecutor {
    /// Creates a shared [`SharedToolExecutor`] backed by `engine` for injection into [`PluginHostContext`].
    ///
    /// # Arguments
    ///
    /// - `AgentRuntimeEngine` - Active runtime engine enforcing workspace bounds and Permission/YOLO policy.
    ///
    /// # Returns
    ///
    /// - `SharedToolExecutor` - Shared reference-counted external tool executor handle.
    #[must_use]
    pub fn create_shared(engine: AgentRuntimeEngine) -> SharedToolExecutor {
        create_shared_tool_executor(engine)
    }
}
