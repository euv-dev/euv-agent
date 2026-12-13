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
    /// Active local execution permission posture (`AskAlways`, `AutoSafe`, `Yolo`, `PlanReadOnly`, `AcceptEdits`).
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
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

/// Complete cross-device configuration overwrite transfer envelope serialized over LAN QR sync or compressed inline QR payloads.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct FullConfigTransferEnvelope {
    /// Wire envelope schema version (`1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Unix UTC export timestamp in seconds.
    #[get(type(copy))]
    pub(crate) exported_at: u64,
    /// Human-readable source device display name.
    pub(crate) source_device: String,
    /// Unified portable client configuration bundle (models, preferences, theme/scheme/locale/output level, plugins, voice, schedules, peer, subagents).
    pub(crate) client_config: ClientConfigBundle,
    /// Full local secrets vault carrying provider API keys and peer tokens for atomic overwrite on the target device.
    pub(crate) secrets: SecretVaultStore,
    /// Explicit scheduled agent tasks snapshot mirrored alongside `client_config.schedules`.
    pub(crate) schedules: Vec<ScheduledAgentTask>,
    /// Paired remote PC profiles transferred to the target device.
    pub(crate) paired_pcs: Vec<PairedPcProfile>,
    /// Active local execution permission posture (`AskAlways`, `AutoSafe`, `Yolo`, `PlanReadOnly`, `AcceptEdits`).
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Persisted Agent2Agent (A2A) peer profiles.
    pub(crate) a2a_peers: Vec<A2aPeerProfile>,
    /// Persisted Model Context Protocol (MCP) server configurations.
    pub(crate) mcp_servers: Vec<McpServerSpec>,
}
