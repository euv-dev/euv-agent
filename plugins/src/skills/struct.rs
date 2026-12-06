use super::*;

/// Optional first-party plugin owning external skills, progressive 3-tier rules, and local MCP inspection.
#[derive(Clone, Debug, Getter)]
pub struct SkillsPlugin {
    /// Immutable validated manifest for `builtin.skills`.
    pub(crate) manifest: PluginManifest,
}
