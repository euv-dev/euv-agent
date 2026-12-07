use super::*;

/// Optional first-party Session Analytics plugin providing `/analytics`, `/stats`, `analytics_summary`, and the `view.analytics` multi-chart dashboard.
#[derive(Clone, Debug)]
pub struct AnalyticsPlugin {
    /// Validated static manifest declaring sidebar view, slash commands, and agent tools.
    pub(crate) manifest: PluginManifest,
    /// Shared `tokio::sync::RwLock`-backed local session analytics store.
    pub(crate) store: AnalyticsStore,
}
