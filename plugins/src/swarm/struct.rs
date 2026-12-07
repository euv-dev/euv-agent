use super::*;

/// Optional first-party plugin owning Multi-Agent Antigravity Swarm orchestration, dynamic sub-agent configuration, async scheduling, and the shared `@mention` board.
#[derive(Clone, Debug, Getter)]
pub struct SwarmPlugin {
    /// Immutable validated manifest for `builtin.swarm`.
    pub(crate) manifest: PluginManifest,
    /// Shared lock-free-reader async sub-agent scheduler (`tokio::sync::RwLock` + `Notify` + `Semaphore`).
    pub(crate) scheduler: AsyncSubAgentScheduler,
    /// Active shared Swarm roster and chronological message board session.
    pub(crate) session: SwarmSession,
    /// Persistent local JSON path backing user sub-agent configurations (`subagents.json`).
    pub(crate) config_path: PathBuf,
}
