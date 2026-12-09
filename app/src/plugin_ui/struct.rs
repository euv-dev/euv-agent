use super::*;

/// Declarative `euv` component dispatching the active center workbench plugin view by `view_id`.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct PluginView {
    /// Target built-in or external plugin view identifier.
    pub(crate) view_id: String,
    /// Shared reactive agent client state backing the view.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// `true` when mounted inside a compact mobile viewport.
    #[get(type(copy))]
    pub(crate) is_compact: bool,
    /// Current logical viewport height in pixels.
    #[get(type(copy))]
    pub(crate) vp_height: f32,
}

/// Declarative `euv` component rendering dynamic external and secondary built-in plugin views (`view.voice`, `view.memory`, `view.deepsearch`, `view.replay`).
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct DynamicPluginView {
    /// Shared reactive agent client state backing plugin snapshots.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Target plugin view identifier.
    pub(crate) view_id: String,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
