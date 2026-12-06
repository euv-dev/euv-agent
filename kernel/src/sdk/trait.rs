use super::*;

/// Object-safe runtime plugin contract implemented by all first-party and dynamically imported plugins.
pub trait AgentPlugin: Send + Sync {
    /// Returns the immutable manifest declaring identity, lock policy, capabilities, and contributions.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest metadata reference.
    fn manifest(&self) -> &PluginManifest;

    /// Invoked once when the plugin is registered into [`PluginRegistry`].
    ///
    /// # Arguments
    ///
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on successful registration.
    fn on_register(&mut self, host: &mut PluginHostContext) -> Result<(), PluginActionError> {
        let _: &mut PluginHostContext = host;
        Ok(())
    }

    /// Invoked whenever the plugin transitions into the enabled state.
    ///
    /// # Arguments
    ///
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on successful activation.
    fn on_enable(&mut self, host: &mut PluginHostContext) -> Result<(), PluginActionError> {
        let _: &mut PluginHostContext = host;
        Ok(())
    }

    /// Invoked whenever an optional plugin transitions into the disabled state.
    ///
    /// # Arguments
    ///
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on clean deactivation.
    fn on_disable(&mut self, host: &mut PluginHostContext) -> Result<(), PluginActionError> {
        let _: &mut PluginHostContext = host;
        Ok(())
    }

    /// Invoked immediately before an external dynamic plugin is removed or hot-reloaded.
    ///
    /// # Arguments
    ///
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on clean unload.
    fn on_unload(&mut self, host: &mut PluginHostContext) -> Result<(), PluginActionError> {
        let _: &mut PluginHostContext = host;
        Ok(())
    }

    /// Handles a slash command routed in O(1) to this plugin.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command trigger and arguments.
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured command result when handled by this plugin.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: (&PluginCommandRequest, &mut PluginHostContext) = (request, host);
        None
    }

    /// Executes an LLM agent tool call routed in O(1) to this plugin.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool name and serialized JSON arguments.
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Structured tool result when handled by this plugin.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let _: (&PluginToolCallRequest, &mut PluginHostContext) = (request, host);
        None
    }

    /// Executes a non-blocking background tick for plugins declaring [`PluginCapability::BackgroundTick`].
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds provided by the host.
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `PluginTickOutcome` - Whether any plugin state changed during this tick.
    fn background_tick(&mut self, now_ms: u64, host: &mut PluginHostContext) -> PluginTickOutcome {
        let _: (u64, &mut PluginHostContext) = (now_ms, host);
        PluginTickOutcome::Idle
    }

    /// Returns milliseconds until this plugin next needs a wakeup, or `None` for zero-wakeup idle sleep.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds provided by the host.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Exact delay until next wakeup or `None` when idle.
    fn next_tick_delay_ms(&self, now_ms: u64) -> Option<u64> {
        let _: u64 = now_ms;
        None
    }

    /// Evaluates a synchronous runtime lifecycle hook for plugins declaring [`PluginCapability::LifecycleHooks`].
    ///
    /// # Arguments
    ///
    /// - `&PluginHookEvent` - Lifecycle hook event payload.
    /// - `&mut PluginHostContext` - Mutable microkernel host context.
    ///
    /// # Returns
    ///
    /// - `PluginHookDecision` - Allow, Deny, or Annotate decision.
    fn on_hook(
        &mut self,
        event: &PluginHookEvent,
        host: &mut PluginHostContext,
    ) -> PluginHookDecision {
        let _: (&PluginHookEvent, &mut PluginHostContext) = (event, host);
        PluginHookDecision::Allow
    }
}

/// Platform-abstracted executor injected by `euv-agent-runtime` for external CLI, HTTP, and MCP tool bridges.
pub trait ExternalToolExecutor: Send + Sync {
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
    /// - `Result<PluginToolCallResult, PluginActionError>` - Tool result or execution/platform error.
    fn execute_transport(
        &self,
        plugin_id: &str,
        tool_name: &str,
        transport: &DynamicToolTransport,
        args_json: &str,
        workspace_root: &Path,
        permission_mode: PermissionMode,
    ) -> Result<PluginToolCallResult, PluginActionError>;
}
