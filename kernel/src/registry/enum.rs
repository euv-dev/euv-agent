/// Result of O(1) slash command trigger resolution against [`PluginRegistry`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum CommandLookupOutcome {
    /// Trigger belongs to an enabled plugin ready for immediate O(1) dispatch.
    Enabled {
        /// Owning enabled plugin identifier.
        plugin_id: String,
    },
    /// Trigger belongs to a currently disabled optional plugin (enables 1-click "Enable & Retry" UX).
    Disabled {
        /// Owning disabled plugin identifier.
        plugin_id: String,
        /// Human-readable plugin name for user-facing hint cards.
        plugin_name: String,
    },
    /// No registered plugin owns this slash trigger.
    #[default]
    NotFound,
}
