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
