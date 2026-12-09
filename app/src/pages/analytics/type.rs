use super::*;

/// Callback invoked when a user selects a conversation thread row in the analytics dashboard.
pub type AnalyticsSelectThreadHandler = Rc<dyn Fn(&str)>;

/// Callback invoked when the user triggers a manual analytics refresh.
pub type AnalyticsRefreshHandler = Rc<dyn Fn()>;
