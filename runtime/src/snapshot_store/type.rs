use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SnapshotIoLock = RwLock<()>;
