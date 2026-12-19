/// Number of built-in system prompts bundled with the client (strictly zero by design).
pub const BUILTIN_PROMPT_COUNT: usize = 0;

/// Number of built-in skills bundled with the client (strictly zero by design).
pub const BUILTIN_SKILL_COUNT: usize = 0;

/// Approximate metadata token budget per discovered skill in Tier 0 discovery mode.
pub const DEFAULT_DISCOVERY_TOKEN_BUDGET_PER_SKILL: usize = 100;

/// Average characters per token used for deterministic token budget estimation.
pub const CHARS_PER_ESTIMATED_TOKEN: usize = 4;

/// Canonical entry filename for AgentSkills.io, Claude Code, Codex, and Antigravity skills.
pub const SKILL_ENTRY_FILE_NAME: &str = "SKILL.md";

/// YAML frontmatter opening and closing fence delimiter.
pub const FRONTMATTER_DELIMITER: &str = "---";

/// YAML frontmatter key for skill or rule display name.
pub const FRONTMATTER_KEY_NAME: &str = "name";

/// YAML frontmatter key for concise Tier 0 discovery description.
pub const FRONTMATTER_KEY_DESCRIPTION: &str = "description";

/// YAML frontmatter key for file glob filters (Cursor `.mdc` and Antigravity rules).
pub const FRONTMATTER_KEY_GLOBS: &str = "globs";

/// YAML frontmatter key for always-on rule activation (Cursor `.mdc`).
pub const FRONTMATTER_KEY_ALWAYS_APPLY: &str = "alwaysApply";

/// YAML frontmatter key for trigger mode (Antigravity rules).
pub const FRONTMATTER_KEY_TRIGGER: &str = "trigger";

/// Trigger value indicating an always-on rule.
pub const TRIGGER_ALWAYS_ON: &str = "always_on";

/// Trigger value indicating a glob-matched rule.
pub const TRIGGER_GLOB: &str = "glob";

/// Trigger value indicating manual activation only.
pub const TRIGGER_MANUAL: &str = "manual";

/// Boolean true literal accepted in YAML frontmatter fields.
pub const YAML_BOOL_TRUE: &str = "true";

/// Tier 2 lazy resource subdirectories recognized inside a skill directory.
pub const PROGRESSIVE_RESOURCE_SUBDIRS: [&str; 4] =
    ["references", "scripts", "templates", "assets"];

/// Standard workspace rule files scanned in deterministic precedence order.
pub const WORKSPACE_RULE_FILES: [(&str, &str); 9] = [
    ("AGENTS.md", "codex"),
    ("AGENTS.override.md", "codex"),
    ("CLAUDE.md", "claude"),
    (".claude/CLAUDE.md", "claude"),
    ("GEMINI.md", "gemini"),
    (".gemini/GEMINI.md", "antigravity"),
    (".cursorrules", "cursor"),
    (".windsurfrules", "windsurf"),
    ("OPENCODE.md", "opencode"),
];

/// Standard workspace rule directories containing `.md` or `.mdc` progressive rule files.
pub const WORKSPACE_RULE_DIRS: [(&str, &str); 5] = [
    (".cursor/rules", "cursor"),
    (".claude/rules", "claude"),
    (".gemini/rules", "antigravity"),
    (".windsurf/rules", "windsurf"),
    (".github/instructions", "copilot"),
];

/// Standard workspace skill root directories containing `<skill>/SKILL.md`.
pub const WORKSPACE_SKILL_DIRS: [(&str, &str); 5] = [
    (".agents/skills", "agentskills"),
    (".claude/skills", "claude"),
    (".gemini/skills", "antigravity"),
    (".cursor/skills", "cursor"),
    ("skills", "agentskills"),
];

/// GitHub Copilot single-file workspace instruction path.
pub const COPILOT_INSTRUCTIONS_FILE: &str = ".github/copilot-instructions.md";

/// Cline workspace rule file path.
pub const CLINE_RULES_FILE: &str = ".clinerules";

/// User-home relative skill directories discovered in Tier 0 metadata-only mode.
pub const USER_SKILL_DIRS: [(&str, &str); 5] = [
    (".agents/skills", "agentskills"),
    (".claude/skills", "claude"),
    (".codex/skills", "codex"),
    (".gemini/skills", "antigravity"),
    (".gemini/config/skills", "antigravity"),
];

/// Workspace-relative MCP server configuration files scanned in read-only inspection mode.
pub const WORKSPACE_MCP_CONFIG_FILES: [&str; 10] = [
    ".mcp.json",
    ".cursor/mcp.json",
    ".vscode/mcp.json",
    ".gemini/mcp.json",
    ".gemini/mcp_config.json",
    ".gemini/settings.json",
    ".claude/settings.json",
    ".claude/settings.local.json",
    ".kiro/settings/mcp.json",
    ".trae/mcp.json",
];

/// User-home relative MCP server configuration files scanned in read-only inspection mode.
pub const USER_MCP_CONFIG_FILES: [&str; 46] = [
    ".gemini/config/mcp_config.json",
    ".gemini/config/mcp.json",
    ".gemini/antigravity/mcp_config.json",
    ".gemini/antigravity-cli/mcp_config.json",
    ".gemini/settings.json",
    ".claude.json",
    ".claude/settings.json",
    ".claude/settings.local.json",
    ".claude/mcp.json",
    ".cursor/mcp.json",
    ".codex/mcp.json",
    ".codex/config.toml",
    ".codeium/windsurf/mcp_config.json",
    ".config/zed/settings.json",
    ".config/opencode/opencode.json",
    ".config/opencode/config.json",
    ".kiro/settings/mcp.json",
    ".trae/mcp.json",
    ".hermes/config.yaml",
    "Library/Application Support/Claude/claude_desktop_config.json",
    "Library/Application Support/Code/User/mcp.json",
    "Library/Application Support/Code/User/settings.json",
    "Library/Application Support/Code - Insiders/User/mcp.json",
    "Library/Application Support/Cursor/User/mcp.json",
    "Library/Application Support/Trae/User/mcp.json",
    "Library/Application Support/Trae CN/User/mcp.json",
    "Library/Application Support/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json",
    "Library/Application Support/Cursor/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json",
    "Library/Application Support/Code/User/globalStorage/rooveterinaryinc.roo-cline/settings/mcp_settings.json",
    "Library/Application Support/Code/User/globalStorage/rooveterinaryinc.roo-cline/settings/cline_mcp_settings.json",
    ".config/Claude/claude_desktop_config.json",
    ".config/Code/User/mcp.json",
    ".config/Code/User/settings.json",
    ".config/Code - Insiders/User/mcp.json",
    ".config/Cursor/User/mcp.json",
    ".config/Trae/User/mcp.json",
    ".config/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json",
    ".config/Code/User/globalStorage/rooveterinaryinc.roo-cline/settings/mcp_settings.json",
    "AppData/Roaming/Claude/claude_desktop_config.json",
    "AppData/Roaming/Code/User/mcp.json",
    "AppData/Roaming/Code/User/settings.json",
    "AppData/Roaming/Code - Insiders/User/mcp.json",
    "AppData/Roaming/Cursor/User/mcp.json",
    "AppData/Roaming/Trae/User/mcp.json",
    "AppData/Roaming/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json",
    "AppData/Roaming/Code/User/globalStorage/rooveterinaryinc.roo-cline/settings/mcp_settings.json",
];

/// User-home relative plugin directories whose direct subdirectories are scanned for MCP manifests.
pub const USER_MCP_PLUGIN_DIRS: [&str; 2] = [".gemini/config/plugins", ".claude/plugins"];

/// MCP configuration filenames recognized inside each user plugin directory.
pub const MCP_PLUGIN_CONFIG_FILES: [&str; 2] = ["mcp_config.json", ".mcp.json"];

/// Read-only transport label for command-spawned stdio MCP servers.
pub const MCP_TRANSPORT_STDIO: &str = "stdio";

/// Read-only transport label for Streamable HTTP MCP servers.
pub const MCP_TRANSPORT_HTTP: &str = "http";

/// Read-only transport label for Server-Sent Events MCP servers.
pub const MCP_TRANSPORT_SSE: &str = "sse";

/// Read-only transport fallback label when no command or URL field is present.
pub const MCP_TRANSPORT_UNKNOWN: &str = "unknown";

/// User-home relative global rule directories discovered in Tier 0 metadata-only mode.
pub const USER_RULE_DIRS: [(&str, &str); 3] = [
    (".claude/rules", "claude"),
    (".gemini/rules", "antigravity"),
    (".gemini/config/rules", "antigravity"),
];

/// Error returned when activating a skill identifier not present in Tier 0 discovery.
pub const ERR_SKILL_NOT_DISCOVERED: &str = "skill not found in Tier 0 discovery index";

/// Error returned when attaching a Tier 2 resource to a skill that is not yet loaded in Tier 1.
pub const ERR_SKILL_NOT_LOADED: &str =
    "skill must be loaded into Tier 1 before attaching Tier 2 resources";

/// Error returned when a Tier 2 resource path attempts directory traversal.
pub const ERR_INVALID_RESOURCE_PATH: &str = "invalid resource path outside skill root";

/// Separator between composed active instruction sections.
pub const INSTRUCTION_SECTION_SEP: &str = "\n\n";

/// Vendor tag for Claude Code rule sources.
pub const VENDOR_TAG_CLAUDE: &str = "claude";

/// Vendor tag for Codex rule sources.
pub const VENDOR_TAG_CODEX: &str = "codex";

/// Vendor tag for Antigravity rule sources.
pub const VENDOR_TAG_ANTIGRAVITY: &str = "antigravity";

/// Vendor tag for Gemini CLI rule sources.
pub const VENDOR_TAG_GEMINI: &str = "gemini";

/// Vendor tag for Cursor rule sources.
pub const VENDOR_TAG_CURSOR: &str = "cursor";

/// Vendor tag for Windsurf rule sources.
pub const VENDOR_TAG_WINDSURF: &str = "windsurf";

/// Vendor tag for Copilot rule sources.
pub const VENDOR_TAG_COPILOT: &str = "copilot";

/// Vendor tag for Cline rule sources.
pub const VENDOR_TAG_CLINE: &str = "cline";

/// Vendor tag for OpenCode rule sources.
pub const VENDOR_TAG_OPENCODE: &str = "opencode";

/// Display label for the AgentSkills specification.
pub const VENDOR_LABEL_AGENTSKILLS: &str = "AgentSkills";

/// Display label for Claude Code.
pub const VENDOR_LABEL_CLAUDE: &str = "Claude Code";

/// Display label for Codex.
pub const VENDOR_LABEL_CODEX: &str = "Codex";

/// Display label for Antigravity.
pub const VENDOR_LABEL_ANTIGRAVITY: &str = "Antigravity";

/// Display label for Gemini CLI.
pub const VENDOR_LABEL_GEMINI: &str = "Gemini CLI";

/// Display label for Cursor.
pub const VENDOR_LABEL_CURSOR: &str = "Cursor";

/// Display label for Windsurf.
pub const VENDOR_LABEL_WINDSURF: &str = "Windsurf";

/// Display label for Copilot.
pub const VENDOR_LABEL_COPILOT: &str = "Copilot";

/// Display label for Cline.
pub const VENDOR_LABEL_CLINE: &str = "Cline";

/// Display label for OpenCode.
pub const VENDOR_LABEL_OPENCODE: &str = "OpenCode";

/// Display label for global user-level rule and skill scope.
pub const SCOPE_LABEL_GLOBAL: &str = "Global";

/// Display label for workspace-root rule and skill scope.
pub const SCOPE_LABEL_WORKSPACE: &str = "Workspace";

/// Display label for directory-local rule and skill scope.
pub const SCOPE_LABEL_LOCAL: &str = "Local";

/// Source path caption for MCP servers contributed by an enabled plugin bridge.
pub const MCP_SOURCE_PLUGIN_BRIDGE: &str = "plugin-mcp-bridge";

/// Persistent JSON filename stored under `~/.euv-agent/` tracking 30-day half-life skill usage scores.
pub const SKILL_USAGE_FILE_NAME: &str = "skill-usage.json";

/// Half-life duration in seconds (`30` days) for exponential skill usage decay ranking.
pub const SKILL_USAGE_HALF_LIFE_SECS: f64 = 30.0 * 86_400.0;

/// Hard upper bound in tokens for the injected Tier 0 external skill catalog.
pub const SKILL_CATALOG_MAX_TOKENS: usize = 5_000;

/// Numerator of the context-window fraction (`2%`) allocated to the Tier 0 skill catalog budget.
pub const SKILL_CATALOG_WINDOW_PCT_NUM: u64 = 2;

/// Denominator of the context-window fraction (`2%`) allocated to the Tier 0 skill catalog budget.
pub const SKILL_CATALOG_WINDOW_PCT_DEN: u64 = 100;

/// Maximum UTF-8 character length retained per external skill description in the Tier 0 catalog.
pub const SKILL_DESC_MAX_CHARS: usize = 1_024;

/// Top-level YAML mapping keys containing MCP server tables.
pub(crate) const YAML_MCP_ROOT_KEYS: [&str; 3] = ["mcp_servers", "mcpServers", "servers"];
