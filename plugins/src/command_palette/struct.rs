use super::*;

/// Optional first-party plugin owning the unified `Cmd+K` fuzzy command palette overlay.
#[derive(Clone, Debug, Getter)]
pub struct CommandPalettePlugin {
    /// Immutable validated manifest for `builtin.command_palette`.
    pub(crate) manifest: PluginManifest,
}
