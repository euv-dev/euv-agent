use super::*;

/// Thread-safe callback invoked by `send_notification` to emit clickable cross-platform OS notifications.
pub type OmniNotificationHandler = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>;
