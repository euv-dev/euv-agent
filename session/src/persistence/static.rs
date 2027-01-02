use super::*;

/// Process-wide serialization lock preventing concurrent native filesystem read/write races on `threads.json` and `paired_pcs.json`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static PERSISTENCE_IO_LOCK: OnceLock<RwLock<()>> = OnceLock::new();
