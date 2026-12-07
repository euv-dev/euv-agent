/// Canonical portable unified client configuration filename under `~/.euv-agent/`.
pub const CLIENT_CONFIG_FILE_NAME: &str = "config.json";

/// Canonical local secrets vault filename referenced via second-level index from `config.json`.
pub const SECRETS_VAULT_FILE_NAME: &str = "secrets.json";

/// Prefix for second-level secret vault references stored in `config.json` (`{secret:<key_id>}`).
pub const SECRET_REF_PREFIX: &str = "{secret:";

/// Suffix closing a second-level secret vault reference (`}`).
pub const SECRET_REF_SUFFIX: &str = "}";

/// Prefix for environment-variable secret references (`{env:<VAR_NAME>}`).
pub const ENV_REF_PREFIX: &str = "{env:";

/// Suffix closing an environment-variable secret reference (`}`).
pub const ENV_REF_SUFFIX: &str = "}";

/// Current schema version for `ClientConfigBundle` and `SecretVaultStore`.
pub const CLIENT_CONFIG_SCHEMA_VERSION: u32 = 1;

/// Canonical secret vault key storing the OpenAI-compatible voice API key.
pub const VOICE_API_KEY_SECRET_ID: &str = "voice.api_key";

/// Canonical secret vault key storing the PC-Mobile peer interop pairing token.
pub const PEER_TOKEN_SECRET_ID: &str = "peer.pairing_token";

/// Prefix for per-profile model API key identifiers in `secrets.json` (`model.<id>.api_key`).
pub const MODEL_SECRET_ID_PREFIX: &str = "model.";

/// Suffix for per-profile model API key identifiers in `secrets.json` (`model.<id>.api_key`).
pub const MODEL_SECRET_ID_SUFFIX: &str = ".api_key";

/// Default local peer bridge bind address stored in `PeerClientConfig`.
pub const DEFAULT_PEER_HOST_BIND_ADDR: &str = "127.0.0.1:7878";

/// Default remote peer HTTP endpoint stored in `PeerClientConfig`.
pub const DEFAULT_PEER_REMOTE_ENDPOINT: &str = "http://127.0.0.1:7878";
