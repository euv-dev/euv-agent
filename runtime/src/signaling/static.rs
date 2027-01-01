use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static WS_NONCE_COUNTER: AtomicU64 = AtomicU64::new(1);

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static WS_MASK_PRNG_STATE: AtomicU64 = AtomicU64::new(0);
