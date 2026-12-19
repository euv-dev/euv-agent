use super::*;

/// Static associated API wrappers on `ProgressiveLoader`.
impl ProgressiveLoader {
    /// Performs Tier 0 metadata-only progressive discovery across mainstream agent rule and skill roots without loading bodies.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory to scan.
    /// - `Option<&Path>` - Optional user home directory for global user rules and skills (`None` keeps scan workspace-hermetic).
    ///
    /// # Returns
    ///
    /// - `ProgressiveContextState` - Discovered Tier 0 index with strictly zero built-ins and zero Tier 1 bodies loaded.
    #[must_use]
    pub fn scan_tier0_metadata(
        workspace_root: &Path,
        user_home: Option<&Path>,
    ) -> ProgressiveContextState {
        scan_tier0_metadata(workspace_root, user_home)
    }

    /// Scans only local workspace, user, and plugin MCP configuration files without scanning rules or skills.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory to scan.
    /// - `Option<&Path>` - Optional user home directory (`None` keeps scan workspace-hermetic).
    ///
    /// # Returns
    ///
    /// - `Vec<DiscoveredMcpServer>` - Redacted MCP server descriptors with secret values omitted.
    #[must_use]
    pub fn scan_local_mcp_servers(
        workspace_root: &Path,
        user_home: Option<&Path>,
    ) -> Vec<DiscoveredMcpServer> {
        let mut state: ProgressiveContextState = ProgressiveContextState::new_clean();
        scan_local_mcp_configs(&mut state, workspace_root, user_home);
        state.get_mcp_servers().clone()
    }

    /// Resolves a runnable [`McpServerSpec`] on demand from `discovered`'s source config without persisting secret values.
    ///
    /// # Arguments
    ///
    /// - `&DiscoveredMcpServer` - Redacted MCP server descriptor returned by local discovery.
    /// - `&Path` - Workspace root directory used for placeholder expansion.
    /// - `Option<&Path>` - Optional user home directory used for placeholder expansion and plugin-root detection.
    ///
    /// # Returns
    ///
    /// - `McpServerSpec` - Runnable transport specification populated with expanded target, args, env, and headers.
    #[must_use]
    pub fn resolve_mcp_server_spec(
        discovered: &DiscoveredMcpServer,
        workspace_root: &Path,
        user_home: Option<&Path>,
    ) -> McpServerSpec {
        resolve_mcp_server_spec(discovered, workspace_root, user_home, &[])
    }

    /// Routes a natural-language or CJK/English query against Tier 0 skill, rule, and MCP metadata without loading Tier 1 bodies.
    ///
    /// # Arguments
    ///
    /// - `&ProgressiveContextState` - Progressive context state containing Tier 0 skills, rules, and discovered MCP servers.
    /// - `&str` - User query or task cue in English or CJK.
    /// - `usize` - Maximum number of top-ranked hits to return.
    ///
    /// # Returns
    ///
    /// - `Vec<SparseSearchHit>` - Ranked Tier 0 skill/rule IDs and `mcp:<name>` server hits ordered by descending overlap.
    #[must_use]
    pub fn route_tier0_for_query(
        state: &ProgressiveContextState,
        query: &str,
        top_k: usize,
    ) -> Vec<SparseSearchHit> {
        route_tier0_for_query(state, query, top_k)
    }
}
