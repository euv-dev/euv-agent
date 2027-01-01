use super::*;

/// Normalized remote skill URL plan containing ordered raw `SKILL.md` fetch candidates and an inferred fallback slug.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct NormalizedSkillUrl {
    /// Original trimmed URL provided by the user.
    pub(crate) original_url: String,
    /// Ordered list of direct raw `SKILL.md` candidate URLs to attempt.
    pub(crate) candidate_urls: Vec<String>,
    /// Sanitized fallback skill name inferred from URL segments when frontmatter omits `name`.
    pub(crate) inferred_skill_name: String,
    /// `true` when `original_url` targets a GitHub repository root (enabling shallow `git clone` fallback).
    #[get(type(copy))]
    pub(crate) is_github_repo_root: bool,
}

/// Hermetic `.agents` skill manager coordinating workspace `.agents/skills/`, global `~/.agents/skills/`, and external URL source metadata.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct DotAgentsSkillStore {
    /// Active workspace root directory containing `<workspace>/.agents/skills/`.
    pub(crate) workspace_root: PathBuf,
    /// Optional user home directory containing `~/.agents/skills/`.
    #[get(skip)]
    pub(crate) user_home: Option<PathBuf>,
    /// Persistent JSON path storing URL source metadata (default `~/.euv-agent/skill_sources.json`).
    pub(crate) sources_registry_path: PathBuf,
}

/// Process-wide cached sparse skill router keyed by a deterministic FNV-1a catalog fingerprint.
pub(crate) struct CachedSkillRouter {
    /// Deterministic 64-bit FNV-1a fingerprint of the indexed `discovered` skill slice.
    pub(crate) fingerprint: u64,
    /// Pre-indexed sparse trigram/token router ready for shared read-locked queries.
    pub(crate) router: SparseIndexRouter,
}
