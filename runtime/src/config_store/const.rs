#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_TMP_EXT: &str = "tmp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_STORE_PART_EXT: &str = "part";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LEGACY_MODELS_FILE_NAME: &str = "models.json";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LEGACY_SCHEDULES_FILE_NAME: &str = "schedules.json";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SECRETS_UNIX_FILE_MODE: u32 = 0o600;
