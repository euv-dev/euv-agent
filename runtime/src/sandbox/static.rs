use super::*;

/// Monotonic per-process counter appended to private sandbox temp directories and atomic write staging files.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SB_UNIQUE_TEMP_SEQ: AtomicU64 = AtomicU64::new(1);
