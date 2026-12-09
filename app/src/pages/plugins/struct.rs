use super::*;

/// Declarative `euv` component rendering the plugins center management panel.
#[component(retention = Freeze)]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct PluginsPanel {
    /// Shared reactive agent client state backing this view.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
