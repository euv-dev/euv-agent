/// Spin-backoff microsecond delay when acquiring a contended `tokio::sync::RwLock` from a `CurrentThread` Tokio runtime without calling `block_in_place`.
pub const SAFE_RWLOCK_CURRENT_THREAD_BACKOFF_US: u64 = 50;
