/// Maximum bytes inspected from the start of a file during Tier 0 metadata-only discovery.
pub const TIER0_METADATA_PEEK_BYTES: usize = 4096;

/// Markdown file extension recognized inside progressive rule directories.
pub const RULE_EXT_MD: &str = "md";

/// Cursor MDC rule file extension recognized inside `.cursor/rules`.
pub const RULE_EXT_MDC: &str = "mdc";

/// Fallback description label when a discovered workspace rule omits frontmatter description.
pub const DEFAULT_RULE_DESCRIPTION: &str = "Workspace progressive instruction file";

/// Fallback error when a discovered skill entry cannot be read from disk.
pub const ERR_READ_SKILL_FAILED: &str = "failed to read progressive skill entry from disk";

/// Fallback error when a requested Tier 2 auxiliary resource does not exist.
pub const ERR_RESOURCE_NOT_FOUND: &str = "requested Tier 2 progressive resource not found";

/// Namespace prefix applied to Tier 0 skill identifiers contributed by enabled plugins.
pub const PLUGIN_SKILL_ID_PREFIX: &str = "plugin:";

/// JSON and TOML key selecting an MCP server command.
pub const MCP_CONFIG_KEY_COMMAND: &str = "command";

/// JSON and TOML key selecting MCP server command arguments.
pub const MCP_CONFIG_KEY_ARGS: &str = "args";

/// JSON and TOML key disabling an MCP server.
pub const MCP_CONFIG_KEY_DISABLED: &str = "disabled";

/// JSON and TOML key enabling an MCP server.
pub const MCP_CONFIG_KEY_ENABLED: &str = "enabled";

/// TOML boolean value that disables an MCP server.
pub const MCP_TOML_BOOL_FALSE: &str = "false";

/// TOML boolean value that enables an MCP server.
pub const MCP_TOML_BOOL_TRUE: &str = "true";

/// Namespace prefix applied to discovered MCP server identifiers returned by Tier 0 sparse routing.
pub const TIER0_MCP_ID_PREFIX: &str = "mcp:";

/// TOML file extension for MCP server configuration files.
pub(crate) const MCP_EXT_TOML: &str = "toml";

/// YAML file extension for MCP server configuration files.
pub(crate) const MCP_EXT_YAML: &str = "yaml";

/// Short YAML file extension for MCP server configuration files.
pub(crate) const MCP_EXT_YML: &str = "yml";

/// JSON root object keys containing MCP server maps.
pub(crate) const MCP_ROOT_MAP_KEYS: [&str; 3] = ["mcpServers", "servers", "mcp_servers"];

/// JSON object key for nested server maps inside VS Code `settings.json` `mcp` blocks.
pub(crate) const MCP_KEY_SERVERS: &str = "servers";

/// JSON key for `mcp` blocks inside OpenCode or VS Code `settings.json` files.
pub(crate) const MCP_KEY_MCP: &str = "mcp";

/// JSON key for Zed `context_servers` entries.
pub(crate) const MCP_KEY_CONTEXT_SERVERS: &str = "context_servers";

/// JSON key for Claude Code per-project overrides inside `~/.claude.json`.
pub(crate) const MCP_KEY_PROJECTS: &str = "projects";

/// JSON key for `mcpServers` maps inside Claude project records.
pub(crate) const MCP_KEY_MCP_SERVERS: &str = "mcpServers";

/// Primary URL key inside MCP server configuration entries.
pub(crate) const MCP_KEY_URL: &str = "url";

/// Alternate camel-case URL key inside MCP server configuration entries.
pub(crate) const MCP_KEY_SERVER_URL: &str = "serverUrl";

/// Alternate HTTP URL key inside MCP server configuration entries.
pub(crate) const MCP_KEY_HTTP_URL: &str = "httpUrl";

/// Alternate endpoint URL key inside MCP server configuration entries.
pub(crate) const MCP_KEY_ENDPOINT: &str = "endpoint";

/// Primary transport type key inside MCP server configuration entries.
pub(crate) const MCP_KEY_TYPE: &str = "type";

/// Alternate transport key inside MCP server configuration entries.
pub(crate) const MCP_KEY_TRANSPORT: &str = "transport";

/// Environment map key inside MCP server configuration entries.
pub(crate) const MCP_KEY_ENV: &str = "env";

/// OpenCode alternate environment map key inside MCP server configuration entries.
pub(crate) const MCP_KEY_ENVIRONMENT: &str = "environment";

/// HTTP headers map key inside JSON and TOML MCP server entries.
pub(crate) const MCP_KEY_HEADERS: &str = "headers";

/// Alternate HTTP headers map key inside TOML MCP server entries.
pub(crate) const MCP_KEY_HTTP_HEADERS: &str = "http_headers";

/// Codex bearer token environment variable key inside TOML MCP server entries.
pub(crate) const MCP_KEY_BEARER_TOKEN_ENV_VAR: &str = "bearer_token_env_var";

/// Zed nested command object executable path key.
pub(crate) const MCP_KEY_PATH: &str = "path";

/// TOML table prefix identifying Codex MCP server definitions.
pub(crate) const MCP_TOML_PREFIX: &str = "mcp_servers.";

/// TOML subtable suffix for server environment variables.
pub(crate) const MCP_TOML_SUB_ENV: &str = ".env";

/// TOML subtable suffix for static HTTP headers.
pub(crate) const MCP_TOML_SUB_HTTP_HEADERS: &str = ".http_headers";

/// TOML subtable suffix for environment-sourced HTTP headers.
pub(crate) const MCP_TOML_SUB_ENV_HTTP_HEADERS: &str = ".env_http_headers";

/// Camel-case Streamable HTTP transport label.
pub(crate) const MCP_STREAMABLE_HTTP: &str = "streamablehttp";

/// Hyphenated Streamable HTTP transport label.
pub(crate) const MCP_STREAMABLE_HTTP_DASH: &str = "streamable-http";

/// OpenCode remote HTTP transport label.
pub(crate) const MCP_TRANSPORT_REMOTE: &str = "remote";

/// Placeholder variable expanding to the owning Antigravity plugin directory.
pub(crate) const MCP_VAR_PLUGIN_ROOT: &str = "PLUGIN_ROOT";

/// Placeholder variable expanding to the owning Claude plugin directory.
pub(crate) const MCP_VAR_CLAUDE_PLUGIN_ROOT: &str = "CLAUDE_PLUGIN_ROOT";

/// Placeholder variable expanding to the owning extension directory.
pub(crate) const MCP_VAR_EXTENSION_PATH: &str = "extensionPath";

/// Placeholder variable expanding to the active workspace root directory.
pub(crate) const MCP_VAR_WORKSPACE_FOLDER: &str = "workspaceFolder";

/// Placeholder variable expanding to the active user home directory.
pub(crate) const MCP_VAR_USER_HOME: &str = "userHome";

/// Prefix for explicit environment variable placeholders (`${env:VAR}`).
pub(crate) const MCP_VAR_ENV_PREFIX: &str = "env:";

/// Dotfile filename eligible for root-level plugin MCP server maps.
pub(crate) const MCP_FILE_PLUGIN_DOT: &str = ".mcp.json";

/// HTTP `Authorization` header synthesized from `bearer_token_env_var`.
pub(crate) const MCP_HEADER_AUTH: &str = "Authorization";

/// Prefix for bearer authorization header values.
pub(crate) const MCP_BEARER_PREFIX: &str = "Bearer ";

/// Minimum active-bit overlap required for Tier 0 sparse routing hits.
pub(crate) const TIER0_ROUTE_MIN_OVERLAP: u16 = 1;
