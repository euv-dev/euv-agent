use super::*;

/// Compact descriptor grouping metadata fields for constructing a first-party [`PluginManifest`].
#[derive(Clone, Data, Debug, New)]
pub(crate) struct FirstPartyManifestSeed {
    /// Stable reverse-dot plugin identifier.
    pub(crate) id: String,
    /// Human-readable plugin display name.
    pub(crate) name: String,
    /// Single-sentence summary shown in Plugins Manager and Command Palette.
    pub(crate) description: String,
    /// Functional grouping category.
    #[get(type(copy))]
    pub(crate) category: PluginCategory,
    /// Vector icon key mapped by the native UI shell.
    pub(crate) icon: String,
    /// Lock policy governing disable and uninstall restrictions.
    #[get(type(copy))]
    pub(crate) lock_policy: PluginLockPolicy,
    /// Default enabled state on initial launch.
    #[get(type(copy))]
    pub(crate) default_enabled: bool,
}
