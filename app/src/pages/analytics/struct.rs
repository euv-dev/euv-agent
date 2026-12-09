use super::*;

/// Declarative `euv` component rendering the interactive Token & Prompt Cache Analytics Dashboard with `PageRetention::Freeze` retention.
#[component(retention = Freeze)]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct AnalyticsDashboardView {
    /// Reactive analytics snapshot signal.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) snapshot_sig: Option<Signal<AnalyticsDashboardSnapshot>>,
    /// Reactive granularity selector signal (`Day`, `Week`, `Month`, `Year`).
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) gran_sig: Option<Signal<AnalyticsGranularity>>,
    /// Reactive optional model filter signal.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) model_filter_sig: Option<Signal<Option<String>>>,
    /// Reactive available models list signal.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) available_models_sig: Option<Signal<Vec<String>>>,
    /// Callback invoked when clicking a conversation breakdown row.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_select_thread: Option<AnalyticsSelectThreadHandler>,
    /// Callback invoked when clicking the manual refresh control.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_refresh: Option<AnalyticsRefreshHandler>,
    /// Callback invoked when clicking Fullscreen on any analytics chart card.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_open_fullscreen: Option<AnalyticsOpenFullscreenHandler>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering the unified fullscreen live data chart viewer.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct ChartFullscreenModal {
    /// Shared reactive agent client state backing the live chart data and overlay stack.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
