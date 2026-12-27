use super::*;

/// Process-wide optional cross-platform notification handler registered by the host UI runtime.
pub(crate) static OMNI_NOTIFICATION_HANDLER: OnceLock<RwLock<Option<OmniNotificationHandler>>> =
    OnceLock::new();
