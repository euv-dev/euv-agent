use super::*;

/// Declarative `euv` component rendering the Antigravity Swarm coordination panel.
#[component(retention = Freeze)]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct SwarmPanel {
    /// Shared reactive agent client state backing this view.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
