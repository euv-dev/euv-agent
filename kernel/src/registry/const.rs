/// Root hidden configuration directory name under user home (`~/.euv-agent`).
pub const KERNEL_CONFIG_DIR_NAME: &str = ".euv-agent";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONFIG_TMP_EXT: &str = "tmp";

#[cfg(all(test, not(target_arch = "wasm32")))]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_EUV_AGENT_HOME: &str = "EUV_AGENT_HOME";

#[cfg(all(test, not(target_arch = "wasm32")))]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_HOME: &str = "HOME";

#[cfg(all(test, not(target_arch = "wasm32")))]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_USERPROFILE: &str = "USERPROFILE";
pub(crate) const RUNTIME_IMPORT_STAMP: &str = "runtime";
pub(crate) const ERR_PLUGIN_NOT_RELOADABLE: &str =
    "only dynamically imported external plugins support hot reload";
pub(crate) const ERR_PLUGIN_NO_RELOAD_SOURCE: &str =
    "external plugin has neither a manifest path nor inline JSON available for reload";
pub(crate) const LOG_MSG_REFUSED_TAMPERED_CORE: &str =
    "Refused persisted disable override for mandatory locked core plugin";
