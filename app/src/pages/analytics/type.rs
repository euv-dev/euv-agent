use super::*;

/// Callback invoked when a user selects a conversation thread row in the analytics dashboard.
pub type AnalyticsSelectThreadHandler = Rc<dyn Fn(&str)>;

/// Callback invoked when the user triggers a manual analytics refresh.
pub type AnalyticsRefreshHandler = Rc<dyn Fn()>;

/// Callback invoked when the user clicks Fullscreen on any analytics chart card.
pub type AnalyticsOpenFullscreenHandler = Rc<dyn Fn(AnalyticsFullscreenChartKind)>;

/// Bundled action handlers `(select_thread, refresh, open_fullscreen)` for the analytics dashboard view.
pub type AnalyticsDashboardHandlers = (
    AnalyticsSelectThreadHandler,
    AnalyticsRefreshHandler,
    Option<AnalyticsOpenFullscreenHandler>,
);
