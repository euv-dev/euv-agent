use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SNAPSHOT_IO_LOCK: OnceLock<SnapshotIoLock> = OnceLock::new();
