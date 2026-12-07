use super::*;

/// Target `.agents/skills/` directory scope for installing, listing, or deleting managed skills.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SkillInstallScope {
    /// User-global `.agents` skill root (`~/.agents/skills/`).
    GlobalDotAgents,
    /// Workspace-local `.agents` skill root (`<workspace>/.agents/skills/`).
    #[default]
    WorkspaceDotAgents,
}

/// User decision strategy applied when an incoming URL skill collides with an existing skill name.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SkillCollisionResolution {
    /// Preserve the existing skill untouched and skip installing the incoming skill.
    #[default]
    KeepExisting,
    /// Atomically overwrite the existing skill with the newly fetched content and URL metadata.
    OverwriteIncoming,
    /// Install the incoming skill under an automatically suffixed unique name (`<name>-2`, `<name>-3`, ...).
    AutoRename,
}

/// Result returned by fetching a remote skill URL into a managed `.agents/skills/` directory.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "outcome", content = "payload", rename_all = "snake_case")]
pub enum SkillFetchOutcome {
    /// Skill was newly installed (including via auto-rename) or existing copy was kept untouched.
    Installed(ManagedSkillItem),
    /// Existing skill at the same name and scope was atomically overwritten with fresh content.
    Overwritten(ManagedSkillItem),
    /// Skill name collided with an existing `.agents/skills/<name>/SKILL.md` and requires user decision.
    Conflict(SkillNameConflict),
}
