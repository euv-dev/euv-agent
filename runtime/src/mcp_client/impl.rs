use super::*;

/// Tool discovery, invocation, and lock-safe caching methods for [`McpClientManager`].
impl McpClientManager {
    /// Creates a new [`McpClientManager`] with an empty discovered-tool cache.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-use MCP JSON-RPC 2.0 client manager.
    #[must_use]
    pub fn create() -> Self {
        Self::default()
    }

    /// Acquires a shared read guard over the cached tool registry without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockReadGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>>` - Active read guard when lock acquisition succeeds.
    fn read_cache(&self) -> Option<RwLockReadGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>> {
        let Self { discovered_tools } = self;
        if let Ok(guard) = discovered_tools.try_read() {
            return Some(guard);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                Some(block_in_place(|| discovered_tools.blocking_read()))
            } else {
                Some(discovered_tools.blocking_read())
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            discovered_tools.try_read().ok()
        }
    }

    /// Acquires an exclusive write guard over the cached tool registry without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockWriteGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>>` - Active write guard when lock acquisition succeeds.
    fn write_cache(
        &self,
    ) -> Option<RwLockWriteGuard<'_, BTreeMap<String, Vec<McpDiscoveredTool>>>> {
        let Self { discovered_tools } = self;
        if let Ok(guard) = discovered_tools.try_write() {
            return Some(guard);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                Some(block_in_place(|| discovered_tools.blocking_write()))
            } else {
                Some(discovered_tools.blocking_write())
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            discovered_tools.try_write().ok()
        }
    }

    /// Connects to the MCP server described by `spec`, runs `initialize` -> `notifications/initialized` -> `tools/list`, caches the discovered tools, and returns them.
    ///
    /// # Arguments
    ///
    /// - `&McpServerSpec` - Target MCP server transport and connection specification.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<McpDiscoveredTool>, String>` - Discovered server tools or transport/protocol error.
    pub fn discover_server_tools(
        &self,
        spec: &McpServerSpec,
    ) -> Result<Vec<McpDiscoveredTool>, String> {
        let tools: Vec<McpDiscoveredTool> = discover_mcp_server_tools(spec)?;
        if let Some(mut guard) = self.write_cache() {
            let _: Option<Vec<McpDiscoveredTool>> =
                guard.insert(spec.get_name().clone(), tools.clone());
        }
        Ok(tools)
    }

    /// Connects to the MCP server described by `spec`, runs `initialize` -> `notifications/initialized` -> `tools/call`, and returns the extracted result string.
    ///
    /// # Arguments
    ///
    /// - `&McpServerSpec` - Target MCP server transport and connection specification.
    /// - `&str` - Tool name registered on the MCP server.
    /// - `&Value` - JSON arguments object passed to `tools/call`.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Tool text or JSON result payload, or transport/protocol error.
    pub fn call_mcp_tool(
        &self,
        spec: &McpServerSpec,
        tool_name: &str,
        args: &Value,
    ) -> Result<String, String> {
        call_mcp_server_tool(spec, tool_name, args)
    }

    /// Returns previously cached tools for `server_name`, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical MCP server name.
    ///
    /// # Returns
    ///
    /// - `Vec<McpDiscoveredTool>` - Cloned cached tool list (empty when not yet discovered).
    #[must_use]
    pub fn cached_tools(&self, server_name: &str) -> Vec<McpDiscoveredTool> {
        let Some(guard) = self.read_cache() else {
            return Vec::new();
        };
        guard.get(server_name).cloned().unwrap_or_default()
    }

    /// Clears all cached MCP tool discovery entries across every server.
    pub fn clear_cache(&self) {
        if let Some(mut guard) = self.write_cache() {
            guard.clear();
        }
    }
}
