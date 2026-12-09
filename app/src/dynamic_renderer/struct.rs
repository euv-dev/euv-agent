use super::*;

/// Declarative `euv` component rendering a validated [`DynamicUiBlock`] inside native chat or plugin surfaces.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct DynamicUiBlockView {
    /// Dynamic UI block specification to render.
    #[prop(custom)]
    pub(crate) block: Option<DynamicUiBlock>,
    /// Shared reactive agent client state receiving interactive callbacks.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering an interactive tool/command approval gate card.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct ApprovalGateCard {
    /// Unique approval request identifier.
    pub(crate) approval_id: String,
    /// Human-readable approval heading.
    pub(crate) title: String,
    /// Command or filesystem path requesting authorization.
    pub(crate) command_or_path: String,
    /// Risk assessment summary shown to the operator.
    pub(crate) risk_summary: String,
    /// Whether the `/yolo` shortcut button is offered.
    #[get(type(copy))]
    pub(crate) allow_yolo_shortcut: bool,
    /// Shared reactive agent client state handling approval decisions.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering the pending approval dock above the chat composer.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct PendingApprovalDock {
    /// Shared reactive agent client state holding pending approval requests.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering a streaming dynamic UI placeholder card while block payloads arrive.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct StreamingUiPlaceholder {
    /// Dynamic UI block tag currently streaming.
    pub(crate) tag: String,
    /// Byte count received so far for the streaming payload.
    #[get(type(copy))]
    pub(crate) bytes_received: usize,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering a webview surface launch card.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct WebviewSurfaceCard {
    /// Display card title.
    pub(crate) title: String,
    /// Target URL to preview or open in the webview sheet.
    pub(crate) url: String,
    /// Requested logical height hint in pixels.
    #[get(type(copy))]
    pub(crate) height_px: f32,
    /// Shared reactive agent client state controlling the webview overlay.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering a live sandboxed dynamic `EuvDynamicNode` mini-app.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct LiveEuvAppView {
    /// Unique live app identifier.
    pub(crate) app_id: String,
    /// Display title for the live app container.
    pub(crate) title: String,
    /// Initial reactive key-value state map.
    pub(crate) initial_state: BTreeMap<String, Value>,
    /// Declarative dynamic component tree root.
    #[prop(custom)]
    pub(crate) root: Option<EuvDynamicNode>,
    /// Named sandboxed event handler pipelines.
    pub(crate) handlers: BTreeMap<String, Vec<DynamicLogicOp>>,
    /// Shared reactive agent client state.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
