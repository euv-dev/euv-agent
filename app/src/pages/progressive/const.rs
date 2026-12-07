/// Panel title for the read-only local Skills & MCP inspector.
pub const PROG_PAGE_TITLE: &str = "Local Skills & MCP";

/// Accessible label for the refresh icon button rescanning local skills and MCP configs.
pub const PROG_BTN_RESCAN: &str = "Refresh local Skills and MCP";

/// Segmented tab label for discovered local Skills & Rules.
pub const PROG_TAB_SKILLS: &str = "Skills";

/// Segmented tab label for discovered local MCP servers.
pub const PROG_TAB_MCP: &str = "MCP";

/// Read-only status badge text.
pub const PROG_BADGE_READONLY: &str = "Read-only";

/// Scope badge label for global user-home configs.
pub const PROG_SCOPE_USER: &str = "User";

/// Scope badge label for workspace-local configs.
pub const PROG_SCOPE_WORKSPACE: &str = "Workspace";

/// Disabled badge label for MCP servers marked disabled.
pub const PROG_BADGE_DISABLED: &str = "Disabled";

/// Empty state heading when no external rules or skills are found locally.
pub const PROG_EMPTY_TITLE: &str = "No local skills found";

/// Empty state description when no local rules or skills exist.
pub const PROG_EMPTY_DESC: &str = "Scans ~/.gemini/config/skills, ~/.agents/skills, ~/.claude/skills, ~/.codex/skills, and workspace .agents/skills, AGENTS.md, CLAUDE.md (0 built-ins).";

/// Empty state heading when no local MCP servers are discovered.
pub const PROG_MCP_EMPTY_TITLE: &str = "No local MCP servers found";

/// Empty state description when no local MCP configuration files exist.
pub const PROG_MCP_EMPTY_DESC: &str = "Scans workspace .mcp.json/.cursor/mcp.json/.vscode/mcp.json and user ~/.gemini/antigravity/mcp_config.json, ~/.claude.json, ~/.cursor/mcp.json, ~/.codex/config.toml (read-only).";

pub(crate) const PROG_FILES_SINGULAR: &str = "file";

pub(crate) const PROG_FILES_PLURAL: &str = "files";

pub(crate) const PROG_TOGGLE_A11Y_EXPAND: &str = "Expand skill files for";

pub(crate) const PROG_TOGGLE_A11Y_COLLAPSE: &str = "Collapse skill files for";

pub(crate) const PROG_OPEN_SKILL_A11Y: &str = "Open skill definition";

pub(crate) const PROG_FILES_WELL_HEADER: &str = "SKILL RESOURCES";

pub(crate) const PROG_FILES_TOGGLE_HEIGHT_PX: f32 = 24.0;

pub(crate) const PROG_FILES_CHEVRON_PX: f32 = 12.0;

pub(crate) const PROG_SUB_FILE_ICON_PX: f32 = 13.0;

pub(crate) const PROG_GUIDE_BAR_WIDTH_PX: f32 = 2.0;
