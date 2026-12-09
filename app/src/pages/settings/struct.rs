use super::*;

/// Declarative `euv` component rendering the settings and peer interop modal body.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct SettingsModalBody {
    /// Shared reactive agent client state backing this view.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
