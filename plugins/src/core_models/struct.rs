use super::*;

/// Mandatory locked core plugin owning Multi-Provider LLM streaming configuration and model selection.
#[derive(Clone, Debug, Getter)]
pub struct CoreModelsPlugin {
    /// Immutable validated manifest for `core.models`.
    pub(crate) manifest: PluginManifest,
}
