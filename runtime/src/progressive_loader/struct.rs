use super::*;

/// Static namespace for progressive tier-0 skill and MCP metadata discovery.
pub struct ProgressiveLoader;

/// Expansion context controlling placeholder substitution for MCP configuration fields.
pub(crate) struct McpExpandContext<'a> {
    /// Active workspace root directory used for `${workspaceFolder}` and project matching.
    pub(crate) workspace_root: &'a Path,
    /// Optional user home directory used for `~` and `${userHome}` expansion.
    pub(crate) user_home: Option<&'a Path>,
    /// Optional owning plugin root directory for `${PLUGIN_ROOT}` and `${CLAUDE_PLUGIN_ROOT}`.
    pub(crate) plugin_root: Option<&'a Path>,
    /// When `true`, also resolves `${env:VAR}` and `${VAR}` placeholders from process environment.
    pub(crate) resolve_env_vars: bool,
}

/// Parsed MCP server record pairing redacted metadata with ephemeral secret values for on-demand use only.
pub(crate) struct McpRawServer {
    /// Redacted server descriptor safe to persist and display (never holds secret values).
    pub(crate) discovered: DiscoveredMcpServer,
    /// Ephemeral expanded environment key-value pairs discarded after Tier 0 discovery.
    pub(crate) env: BTreeMap<String, String>,
    /// Ephemeral expanded HTTP header key-value pairs discarded after Tier 0 discovery.
    pub(crate) headers: BTreeMap<String, String>,
}

/// Mutable accumulator aggregating fields and subtables for a single TOML `[mcp_servers.<name>]` entry.
#[derive(Default)]
pub(crate) struct McpTomlDraft {
    /// Executable command path or name for stdio servers.
    pub(crate) command: String,
    /// Endpoint URL for HTTP or SSE servers.
    pub(crate) url: String,
    /// Optional explicit lowercase `type` or `transport` override.
    pub(crate) explicit_type: String,
    /// Parsed command-line arguments.
    pub(crate) args: Vec<String>,
    /// Sorted environment variable key names declared by this server.
    pub(crate) env_keys: Vec<String>,
    /// Ephemeral environment variable values resolved on demand.
    pub(crate) env: BTreeMap<String, String>,
    /// Sorted HTTP header key names declared by this server.
    pub(crate) header_keys: Vec<String>,
    /// Ephemeral HTTP header values resolved on demand.
    pub(crate) headers: BTreeMap<String, String>,
    /// Whether the entry is explicitly disabled.
    pub(crate) disabled: bool,
}
