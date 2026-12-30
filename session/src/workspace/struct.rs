use super::*;

/// Strictly secret-free model catalog descriptor representing either a local profile or a paired remote host model.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct CategorizedModelEntry {
    /// Stable profile identifier on its owning device.
    pub(crate) profile_id: String,
    /// Human-readable display name shown in CLI and GUI pickers.
    pub(crate) display_name: String,
    /// Upstream model identifier configured on this profile.
    pub(crate) model_id: String,
    /// Upstream HTTP wire protocol dialect.
    #[get(type(copy))]
    pub(crate) wire_api: ProviderWireApi,
    /// Context window token capacity.
    #[get(type(copy))]
    pub(crate) context_window: u32,
    /// `true` when this model resides on a paired remote PC rather than locally.
    #[get(type(copy))]
    pub(crate) is_remote: bool,
    /// Owning paired PC device identifier when `is_remote == true`.
    #[get(skip)]
    pub(crate) peer_id: Option<String>,
    /// `true` when this entry is currently active for the active thread.
    #[get(type(copy))]
    pub(crate) is_active: bool,
    /// `true` when a non-empty API key reference or credential is configured (never exposes the secret itself).
    #[get(type(copy))]
    pub(crate) has_api_key: bool,
}

/// Categorized local-vs-remote model catalog exposed to both GUI pickers and CLI `/models` output with zero secrets.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct CategorizedModelCatalog {
    /// Sanitized local model profiles configured on this device.
    pub(crate) local_models: Vec<CategorizedModelEntry>,
    /// Sanitized remote model profiles advertised by the active paired PC.
    pub(crate) remote_models: Vec<CategorizedModelEntry>,
    /// Active paired PC device identifier when connected.
    #[get(skip)]
    pub(crate) active_peer_id: Option<String>,
    /// Active paired PC human-readable display name when connected.
    #[get(skip)]
    pub(crate) active_peer_name: Option<String>,
    /// Active thread model origin (`Local` vs `Remote`).
    pub(crate) active_model_source: ThreadModelSource,
    /// Active thread model profile identifier.
    pub(crate) active_model_profile_id: String,
}

/// Zero-sized namespace struct providing deterministic 3-tier session configuration resolution, secret resolution, and categorized model catalogs.
#[derive(Clone, Copy, Debug, Default)]
pub struct SessionConfigResolver;

/// Zero-sized namespace struct providing plugin registry bootstrap, effective sandbox policies, privacy-sanitized exports, and snapshot/rollback helpers.
#[derive(Clone, Copy, Debug, Default)]
pub struct SessionWorkspaceServices;
