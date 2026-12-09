use super::*;

/// Declarative `euv` component rendering the terminal and YOLO command execution panel.
#[component(retention = Freeze)]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct TerminalPanel {
    /// Shared reactive agent client state backing this view.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
