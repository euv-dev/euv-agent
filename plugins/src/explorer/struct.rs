use super::*;

/// Optional first-party plugin providing the Code Explorer right pane, syntax viewer, and fullscreen diff.
#[derive(Clone, Debug, Getter)]
pub struct ExplorerPlugin {
    /// Immutable validated manifest for `builtin.explorer`.
    pub(crate) manifest: PluginManifest,
}
