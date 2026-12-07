use super::*;

/// Portable PC-Mobile peer interop settings stored inside `config.json` with a second-level secret reference for the pairing token.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PeerClientConfig {
    /// Local host bridge bind address (e.g. `127.0.0.1:7878`).
    pub(crate) host_bind_addr: String,
    /// Remote peer bridge endpoint URL (e.g. `http://127.0.0.1:7878`).
    pub(crate) remote_endpoint: String,
    /// Second-level secret reference (`{secret:peer.pairing_token}`) or `{env:...}` reference for the pairing token.
    pub(crate) pairing_token_ref: String,
}

/// Single portable client configuration file (`~/.euv-agent/config.json`) unifying all non-secret settings with second-level secret vault indexing.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ClientConfigBundle {
    /// Bundle schema version (`1`).
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Relative (next to `config.json`) or absolute path to the separate local secrets file (default `"secrets.json"`).
    pub(crate) secrets_file: String,
    /// Deep UI appearance, density, layout, persona, and telemetry preferences.
    pub(crate) preferences: UserPreferences,
    /// Custom LLM provider profiles and active model selection (API keys stored strictly as `{secret:...}` or `{env:...}` references).
    pub(crate) models: ModelConfigStore,
    /// Microkernel plugin enablement overrides and dynamically imported external plugin records.
    pub(crate) plugins: PluginRegistryConfig,
    /// Built-in TTS & STT voice model selection and runtime settings (API key stored strictly as `{secret:...}` or `{env:...}`).
    pub(crate) voice: VoiceConfig,
    /// Recurring scheduled agent tasks.
    pub(crate) schedules: Vec<ScheduledAgentTask>,
    /// PC-Mobile peer interop host/remote settings (pairing token stored strictly as `{secret:...}` or `{env:...}`).
    pub(crate) peer: PeerClientConfig,
    /// Configured sub-agent profiles and multi-agent collaboration concurrency/handoff limits.
    pub(crate) subagents: SubAgentConfigStore,
}

/// Separate local secrets vault (`~/.euv-agent/secrets.json`, `0600` on Unix) holding actual API keys and tokens indexed by `{secret:<key_id>}`.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SecretVaultStore {
    /// Vault schema version (`1`).
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Map from canonical secret key identifiers (e.g. `model.openai.api_key`) to secret values.
    pub(crate) secrets: BTreeMap<String, String>,
}
