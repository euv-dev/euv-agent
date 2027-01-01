use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SNAPSHOT_IO_LOCK_TABLE: OnceLock<SnapshotIoLockShards> = OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static EXPERIENCE_IO_LOCK: OnceLock<SnapshotIoLock> = OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static TRANSCRIPT_TAIL_CACHE: OnceLock<TranscriptTailCache> = OnceLock::new();
