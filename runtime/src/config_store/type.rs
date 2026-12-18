#[cfg(not(target_arch = "wasm32"))]
use super::*;

/// Cached `secrets.json` entry storing `(mtime_epoch_nanos, byte_len, parsed_vault)`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SecretVaultCacheEntry = (u128, u64, SecretVaultStore);
