use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SnapshotIoLock = RwLock<()>;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SnapshotIoLockShards = [SnapshotIoLock; SNAPSHOT_IO_LOCK_SHARDS];

#[cfg(not(target_arch = "wasm32"))]
pub(crate) type TranscriptTailCache = RwLock<HashMap<PathBuf, (u64, usize, usize, usize)>>;
