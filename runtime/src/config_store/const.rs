#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_EUV_AGENT_DATA_DIR: &str = "EUV_AGENT_DATA_DIR";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_TMP_EXT: &str = "tmp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_PART_EXT: &str = "part";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_TMP_SEGMENT: &str = ".tmp.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_CORRUPT_SEGMENT: &str = ".corrupt.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_BAK_SUFFIX: &str = ".bak";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_SWAP_BAK_SEGMENT: &str = ".bak.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LEGACY_MODELS_FILE_NAME: &str = "models.json";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LEGACY_SCHEDULES_FILE_NAME: &str = "schedules.json";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SECRETS_UNIX_FILE_MODE: u32 = 0o600;
