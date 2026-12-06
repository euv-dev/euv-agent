use super::*;

/// Mandatory locked core plugin owning HITL approval gates and the 5-tier permission security policy.
#[derive(Clone, Debug, Getter)]
pub struct CorePermissionsPlugin {
    /// Immutable validated manifest for `core.permissions`.
    pub(crate) manifest: PluginManifest,
}
