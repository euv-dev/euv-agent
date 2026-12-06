pub(crate) const SKILLS_NAME: &str = "Skills, Rules & MCP";

pub(crate) const SKILLS_DESC: &str =
    "External skills, progressive 3-tier workspace rules, and local MCP server inspector.";

pub(crate) const SKILLS_ICON: &str = "book-open";

pub(crate) const SKILLS_VIEW_TITLE: &str = "Skills & MCP";

pub(crate) const CMD_SKILLS: &str = "/skills";

pub(crate) const CMD_SKILLS_USAGE: &str = "/skills [filter]";

pub(crate) const CMD_SKILLS_DESC: &str = "Inspect discovered external skills across Tier 0/1/2.";

pub(crate) const CMD_MCP: &str = "/mcp";

pub(crate) const CMD_MCP_USAGE: &str = "/mcp [server]";

pub(crate) const CMD_MCP_DESC: &str = "Inspect configured local and dynamic MCP servers.";

pub(crate) const CMD_RELOAD: &str = "/reload";

pub(crate) const CMD_RELOAD_USAGE: &str = "/reload";

pub(crate) const CMD_RELOAD_DESC: &str = "Re-scan progressive rules, skills, and MCP descriptors.";

pub(crate) const CMD_RULES: &str = "/rules";

pub(crate) const CMD_RULES_USAGE: &str = "/rules";

pub(crate) const CMD_RULES_DESC: &str = "Display active progressive 3-tier workspace rules.";

pub(crate) const CMD_LOAD: &str = "/load";

pub(crate) const CMD_LOAD_USAGE: &str = "/load <skill_id>";

pub(crate) const CMD_LOAD_DESC: &str = "Promote a discovered skill into active Tier 1 context.";

pub(crate) const CMD_UNLOAD: &str = "/unload";

pub(crate) const CMD_UNLOAD_USAGE: &str = "/unload <skill_id>";

pub(crate) const CMD_UNLOAD_DESC: &str = "Unload an active skill to reclaim context tokens.";

pub(crate) const CALLOUT_SKILLS_TITLE: &str = "Skills, Rules & MCP";

pub(crate) const SKILLS_DEFAULT_SUMMARY: &str = "Zero built-in prompts. Only workspace-discovered progressive rules, skills, and MCP connectors are loaded.";
