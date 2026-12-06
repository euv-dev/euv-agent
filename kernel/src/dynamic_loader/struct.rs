use super::*;

/// Runtime [`AgentPlugin`] implementation wrapping any dynamically imported `plugin.json` manifest.
#[derive(Clone, Data, Debug, New)]
pub struct ExternalDynamicPlugin {
    /// Validated manifest forced to [`PluginOrigin::ExternalDynamic`] and [`PluginLockPolicy::Optional`].
    pub(crate) manifest: PluginManifest,
    /// Original raw JSON string retained for persistence and portable/WASM reload.
    pub(crate) raw_manifest_json: String,
}

/// Summary returned after importing or updating an external dynamic plugin.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct DynamicImportOutcome {
    /// Validated manifest of the newly imported plugin.
    pub(crate) manifest: PluginManifest,
    /// `true` when this import replaced an existing external plugin with the same identifier.
    #[get(type(copy))]
    pub(crate) replaced_existing: bool,
}
