use super::*;

/// Mainstream agent specification family owning a discovered rule or skill.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum AgentRuleVendor {
    /// Open AgentSkills.io cross-agent progressive skill standard (`.agents/skills`).
    #[default]
    AgentSkills,
    /// Anthropic Claude Code (`CLAUDE.md`, `.claude/rules`, `.claude/skills`).
    ClaudeCode,
    /// OpenAI Codex (`AGENTS.md`, `AGENTS.override.md`, `.agents/skills`).
    Codex,
    /// Google Antigravity (`GEMINI.md`, `.gemini/rules`, `.gemini/skills`).
    Antigravity,
    /// Google Gemini CLI (`GEMINI.md`, `.gemini/GEMINI.md`).
    GeminiCli,
    /// Cursor IDE (`.cursorrules`, `.cursor/rules/*.mdc`).
    Cursor,
    /// Windsurf IDE (`.windsurfrules`, `.windsurf/rules`).
    Windsurf,
    /// GitHub Copilot (`.github/copilot-instructions.md`, `.github/instructions`).
    Copilot,
    /// Cline (`.clinerules`).
    Cline,
    /// OpenCode (`OPENCODE.md`).
    OpenCode,
}

/// Precedence scope where a rule or skill file resides.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum RuleScope {
    /// User-level global configuration directory.
    GlobalUser,
    /// Repository or workspace root configuration.
    #[default]
    WorkspaceRoot,
    /// Nested directory-scoped override closer to the active file.
    DirectoryLocal,
}

/// Three-tier progressive disclosure stage aligned with mainstream agent loading standards.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum DisclosureTier {
    /// Tier 0: lightweight name, description, and trigger metadata only.
    #[default]
    Tier0Metadata,
    /// Tier 1: full instruction body loaded on demand when triggered or requested.
    Tier1Body,
    /// Tier 2: auxiliary references, scripts, or templates loaded lazily on demand.
    Tier2Resource,
}

/// Condition determining when a discovered rule or skill activates into Tier 1.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum RuleActivationKind {
    /// Automatically eligible whenever the workspace session starts.
    AlwaysOn,
    /// Eligible when the active file matches one of the configured glob patterns.
    GlobMatched,
    /// Eligible when the agent or user selects it by description relevance.
    #[default]
    ModelDecision,
    /// Loaded strictly on explicit user command.
    ManualOnly,
}
