use super::*;

/// Persisted URL provenance record linking a `.agents/skills/<name>/SKILL.md` directory to its remote source URL.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SkillSourceRecord {
    /// Active installed skill directory name under `.agents/skills/`.
    pub(crate) skill_name: String,
    /// Configured remote source URL used for initial fetch and re-fetch overwrites.
    pub(crate) source_url: String,
    /// Target `.agents` installation scope owning this skill directory.
    #[get(type(copy))]
    pub(crate) scope: SkillInstallScope,
    /// Timestamp string recording when the skill was most recently fetched.
    pub(crate) fetched_at: String,
    /// Original upstream skill name before any automatic collision rename.
    pub(crate) original_name: String,
    /// Whether this URL skill participates in automatic background synchronization checks.
    #[get(type(copy))]
    pub(crate) auto_sync: bool,
}

/// Persistent JSON registry storing URL source provenance for managed `.agents` skills without polluting `.agents/skills/`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SkillSourceRegistry {
    /// Schema version for backward-compatible evolution.
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Ordered URL source records keyed logically by `(skill_name, scope)`.
    pub(crate) records: Vec<SkillSourceRecord>,
}

/// Unified descriptor representing either a locally authored or URL-managed `.agents/skills/<name>/SKILL.md` skill.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ManagedSkillItem {
    /// Canonical `.agents` skill name matching its folder and YAML frontmatter `name`.
    pub(crate) name: String,
    /// Concise Tier 0 discovery description extracted from frontmatter or leading heading.
    pub(crate) description: String,
    /// `.agents` installation scope (`GlobalDotAgents` or `WorkspaceDotAgents`).
    #[get(type(copy))]
    pub(crate) scope: SkillInstallScope,
    /// Absolute filesystem path to the skill directory (`.agents/skills/<name>`).
    pub(crate) dir_path: String,
    /// Absolute filesystem path to the skill entry document (`.agents/skills/<name>/SKILL.md`).
    pub(crate) skill_md_path: String,
    /// Remote source URL when this skill was installed or synced from a URL (`None` for purely local skills).
    #[get(skip)]
    #[new(skip)]
    pub(crate) source_url: Option<String>,
    /// Timestamp of the last successful remote fetch (`None` for purely local skills).
    #[get(skip)]
    #[new(skip)]
    pub(crate) fetched_at: Option<String>,
    /// `true` when this skill is currently loaded into active Tier 1 working context.
    #[get(type(copy))]
    #[new(skip)]
    pub(crate) is_active: bool,
    /// `true` when another skill with the same name exists in the opposite `.agents` scope.
    #[get(type(copy))]
    #[new(skip)]
    pub(crate) has_duplicate_across_scopes: bool,
}

/// Actionable name collision descriptor carrying both existing and incoming skill details for zero-refetch resolution.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SkillNameConflict {
    /// Colliding canonical skill name.
    pub(crate) skill_name: String,
    /// Target `.agents` installation scope where the collision occurred.
    #[get(type(copy))]
    pub(crate) scope: SkillInstallScope,
    /// Absolute path to the existing `SKILL.md` file on disk.
    pub(crate) existing_path: String,
    /// Tier 0 description extracted from the existing `SKILL.md`.
    pub(crate) existing_description: String,
    /// Previously recorded remote URL of the existing skill, or `None` for a local skill.
    #[get(skip)]
    #[new(skip)]
    pub(crate) existing_source_url: Option<String>,
    /// Remote URL of the incoming skill being fetched.
    pub(crate) incoming_source_url: String,
    /// Tier 0 description extracted from the incoming `SKILL.md`.
    #[new(skip)]
    pub(crate) incoming_description: String,
    /// Short truncated Markdown preview of the incoming skill body for user inspection.
    #[new(skip)]
    pub(crate) incoming_content_preview: String,
    /// Suggested collision-free automatic rename (for example `<name>-2`).
    pub(crate) suggested_rename: String,
    /// Full raw Markdown payload already fetched from `incoming_source_url` to avoid redundant network refetches.
    pub(crate) incoming_raw_markdown: String,
}
