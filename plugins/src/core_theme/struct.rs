use super::*;

/// Mandatory locked core plugin owning the 17-scheme design system and deep UI preferences.
#[derive(Clone, Debug, Getter)]
pub struct CoreThemePlugin {
    /// Immutable validated manifest for `core.theme`.
    pub(crate) manifest: PluginManifest,
}
