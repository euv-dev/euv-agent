#[cfg(not(target_arch = "wasm32"))]
use super::*;

/// Process-wide in-memory cache of `secrets.json` keyed by path and `(mtime_nanos, len)` to avoid disk reads on idle ticks.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SECRET_VAULT_CACHE: OnceLock<RwLock<BTreeMap<PathBuf, SecretVaultCacheEntry>>> =
    OnceLock::new();

/// Process-wide monotonic counter producing collision-free sibling temporary filenames during atomic writes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static ATOMIC_WRITE_SEQ: AtomicU64 = AtomicU64::new(0);
