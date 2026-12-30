/// Default hidden configuration directory name stored under the user home directory.
pub const SESSION_DATA_DIR_NAME: &str = ".euv-agent";

/// Canonical filename for the unified portable configuration bundle.
pub const FILE_CONFIG_JSON: &str = "config.json";

/// Canonical filename for the owner-only local secrets vault.
pub const FILE_SECRETS_JSON: &str = "secrets.json";

/// Canonical filename for legacy or mirrored model provider profiles.
pub const FILE_MODELS_JSON: &str = "models.json";

/// Canonical filename for persisted conversation threads shared with the GUI.
pub const FILE_THREADS_JSON: &str = "threads.json";

/// Canonical filename for persisted paired remote PC profiles.
pub const FILE_PAIRED_PCS_JSON: &str = "paired_pcs.json";

/// Canonical filename for persisted scheduled agent tasks.
pub const FILE_SCHEDULES_JSON: &str = "schedules.json";

/// Canonical filename for persisted user preferences.
pub const FILE_PREFERENCES_JSON: &str = "preferences.json";

/// Canonical filename for persisted voice configuration.
pub const FILE_VOICE_JSON: &str = "voice.json";

/// Virtual directory label used by isolated in-memory storage paths.
pub(crate) const VIRTUAL_MEMORY_DATA_DIR: &str = ":memory:";

/// Unix file permission mode (`0o600`) applied to files containing bearer tokens.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PAIRED_PCS_UNIX_MODE: u32 = 0o600;
