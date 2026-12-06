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
pub const WORKSPACE_SKILL_DIRS: [(&str, &str); 4] = [
    (".agents/skills", "agentskills"),
    (".claude/skills", "claude"),
    (".gemini/skills", "antigravity"),
    (".cursor/skills", "cursor"),
];

/// GitHub Copilot single-file workspace instruction path.
pub const COPILOT_INSTRUCTIONS_FILE: &str = ".github/copilot-instructions.md";

/// Cline workspace rule file path.
pub const CLINE_RULES_FILE: &str = ".clinerules";

/// User-home relative skill directories discovered in Tier 0 metadata-only mode.
pub const USER_SKILL_DIRS: [(&str, &str); 4] = [
    (".agents/skills", "agentskills"),
    (".claude/skills", "claude"),
    (".gemini/skills", "antigravity"),
    (".gemini/config/skills", "antigravity"),
];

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
