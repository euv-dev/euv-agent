use super::*;

/// Thread-safe local session analytics store backed by `tokio::sync::RwLock` and atomic `~/.euv-agent/analytics.json` persistence.
#[derive(Clone, Debug)]
pub struct AnalyticsStore {
    /// Shared destination filesystem path for persisted usage events (`~/.euv-agent/analytics.json`).
    pub(crate) path: Arc<RwLock<PathBuf>>,
    /// Shared lock-free-reader event history capped at [`ANALYTICS_MAX_EVENTS`].
    pub(crate) events: Arc<RwLock<Vec<SessionUsageEvent>>>,
}
