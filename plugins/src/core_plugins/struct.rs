use super::*;

/// Mandatory locked core plugin owning the dynamic Plugin Microkernel Manager and hot-import controls.
#[derive(Clone, Debug, Getter)]
pub struct CorePluginsPlugin {
    /// Immutable validated manifest for `core.plugins`.
    pub(crate) manifest: PluginManifest,
}
