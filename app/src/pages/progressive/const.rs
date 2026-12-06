/// Page title for the Progressive Rules and Skills Inspector.
pub const PROG_PAGE_TITLE: &str = "Progressive Rules & Skills";

/// Page subtitle stating the zero-built-in invariant and 3-tier mainstream disclosure model.
pub const PROG_PAGE_SUBTITLE: &str = "Strictly zero built-in skills or system prompts; Tier 0 metadata discovery, Tier 1 on-demand body activation, and Tier 2 lazy resource loading";

/// Page eyebrow text.
pub const PROG_PAGE_EYEBROW: &str = "MAINSTREAM PROGRESSIVE DISCLOSURE";

/// Page badge label.
pub const PROG_PAGE_BADGE: &str = "0 Built-ins";

/// Alert banner heading confirming zero built-in prompts or skills.
pub const PROG_ZERO_ALERT_TITLE: &str = "Zero Built-in Prompts & Zero Built-in Skills Verified";

/// Alert banner copy describing supported mainstream discovery locations.
pub const PROG_ZERO_ALERT_DESC: &str = "Discovers external AGENTS.md, CLAUDE.md, GEMINI.md, .cursor/rules/*.mdc, .claude/skills, .agents/skills, and .gemini/skills on demand.";

/// Button label triggering a fresh Tier 0 metadata scan.
pub const PROG_BTN_RESCAN: &str = "Rescan Tier 0";

/// Button label loading a discovered skill into Tier 1.
pub const PROG_BTN_LOAD: &str = "Load Tier 1";

/// Button label unloading an active skill back to Tier 0.
pub const PROG_BTN_UNLOAD: &str = "Unload";

/// Section title for Tier 0 discovered external index.
pub const PROG_SEC_DISCOVERED_TITLE: &str = "Tier 0 Discovery Index";

/// Section subtitle for Tier 0 index.
pub const PROG_SEC_DISCOVERED_SUB: &str = "Only lightweight frontmatter metadata is indexed initially; full bodies load strictly on demand";

/// Section title for active Tier 1 and Tier 2 instruction viewer.
pub const PROG_SEC_LOADED_TITLE: &str = "Active Tier 1 & Tier 2 Instructions";

/// Section subtitle for active loaded skills.
pub const PROG_SEC_LOADED_SUB: &str =
    "Inspect currently active external Markdown instructions and lazily load Tier 2 references";

/// Empty state heading when no external rules/skills exist in workspace.
pub const PROG_EMPTY_TITLE: &str = "No External Rules or Skills Found";

/// Empty state description when workspace contains no rule files.
pub const PROG_EMPTY_DESC: &str = "Add AGENTS.md, CLAUDE.md, .cursor/rules/*.mdc, or .agents/skills/<name>/SKILL.md to your workspace and click Rescan Tier 0.";

/// Empty state heading when no Tier 1 skills have been activated yet.
pub const PROG_ACTIVE_EMPTY_TITLE: &str = "0 Tier 1 Instructions Loaded";

/// Empty state description explaining zero token overhead until activation.
pub const PROG_ACTIVE_EMPTY_DESC: &str = "Context starts strictly empty (0 tokens). Click Load Tier 1 on any discovered entry above to activate it.";

/// Stat card label for Tier 0 discovered entry count.
pub const PROG_STAT_TIER0: &str = "Tier 0 Discovered";

/// Stat card label for Tier 1 active entry count.
pub const PROG_STAT_TIER1: &str = "Tier 1 Active";

/// Stat card label for built-in prompt/skill count.
pub const PROG_STAT_BUILTIN: &str = "Built-in Count";

/// Stat card caption for built-in invariant.
pub const PROG_STAT_BUILTIN_CAP: &str = "Verified empty by protocol";
