use super::*;

/// Declarative specification for one registered client route in `AGENT_ROUTES`.
#[derive(Clone, Copy, Debug, Getter)]
pub struct AgentRouteSpec {
    /// Canonical route path string (for example `"/"` or `"/swarm"`).
    #[get(type(copy))]
    pub(crate) path: &'static str,
    /// Human-readable navigation label.
    #[get(type(copy))]
    pub(crate) label: &'static str,
    /// Sidebar grouping section label.
    #[get(type(copy))]
    pub(crate) section: &'static str,
    /// Pure-component page mount function.
    #[get(type(copy))]
    pub(crate) mount: fn(&AgentClientState, ThemeTokens) -> NodeId,
}

/// Typed `#[component(retention = Freeze)]` wrapper mounting one active route lazily inside `EuvRouterOutlet`.
#[derive(Clone, CustomDebug, Getter, New)]
pub struct AgentPage {
    /// Target route path from `AGENT_ROUTES`.
    #[get(type(copy))]
    pub(crate) path: &'static str,
    /// Shared reactive client state.
    pub(crate) state: AgentClientState,
    /// Active design tokens at first mount.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
