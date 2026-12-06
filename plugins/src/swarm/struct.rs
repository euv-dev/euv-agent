use super::*;

/// Optional first-party plugin owning Multi-Agent Antigravity Swarm orchestration and the shared board.
#[derive(Clone, Debug, Getter)]
pub struct SwarmPlugin {
    /// Immutable validated manifest for `builtin.swarm`.
    pub(crate) manifest: PluginManifest,
}
