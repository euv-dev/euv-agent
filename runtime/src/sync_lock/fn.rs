use super::*;

/// Acquires a shared read guard on `lock` without ever panicking inside a `CurrentThread` Tokio runtime (`block_in_place` is used strictly when `RuntimeFlavor::MultiThread`).
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to read.
///
/// # Returns
///
/// - `RwLockReadGuard<'_, T>` - Acquired shared read guard.
pub fn safe_rwlock_read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    if let Ok(guard) = lock.try_read() {
        return guard;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        match Handle::try_current() {
            Ok(handle) if handle.runtime_flavor() == RuntimeFlavor::MultiThread => {
                block_in_place(|| lock.blocking_read())
            }
            Ok(_) => loop {
                if let Ok(guard) = lock.try_read() {
                    return guard;
                }
                yield_now();
                if let Ok(guard) = lock.try_read() {
                    return guard;
                }
                sleep(Duration::from_micros(SAFE_RWLOCK_CURRENT_THREAD_BACKOFF_US));
            },
            Err(_) => lock.blocking_read(),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        loop {
            if let Ok(guard) = lock.try_read() {
                return guard;
            }
        }
    }
}

/// Acquires an exclusive write guard on `lock` without ever panicking inside a `CurrentThread` Tokio runtime (`block_in_place` is used strictly when `RuntimeFlavor::MultiThread`).
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to write.
///
/// # Returns
///
/// - `RwLockWriteGuard<'_, T>` - Acquired exclusive write guard.
pub fn safe_rwlock_write<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    if let Ok(guard) = lock.try_write() {
        return guard;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        match Handle::try_current() {
            Ok(handle) if handle.runtime_flavor() == RuntimeFlavor::MultiThread => {
                block_in_place(|| lock.blocking_write())
            }
            Ok(_) => loop {
                if let Ok(guard) = lock.try_write() {
                    return guard;
                }
                yield_now();
                if let Ok(guard) = lock.try_write() {
                    return guard;
                }
                sleep(Duration::from_micros(SAFE_RWLOCK_CURRENT_THREAD_BACKOFF_US));
            },
            Err(_) => lock.blocking_write(),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        loop {
            if let Ok(guard) = lock.try_write() {
                return guard;
            }
        }
    }
}

/// Attempts to acquire a shared read guard on `lock` cleanly across both native (blocking safely on all Tokio flavors and OS threads) and WebAssembly (`try_read().ok()`, zero panics).
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to read.
///
/// # Returns
///
/// - `Option<RwLockReadGuard<'_, T>>` - Shared read guard (`Some` unconditionally on native; `None` only on re-entrant `wasm32` contention).
#[must_use]
pub fn try_safe_rwlock_read<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        Some(safe_rwlock_read(lock))
    }
    #[cfg(target_arch = "wasm32")]
    {
        lock.try_read().ok()
    }
}

/// Attempts to acquire an exclusive write guard on `lock` cleanly across both native (blocking safely on all Tokio flavors and OS threads) and WebAssembly (`try_write().ok()`, zero panics).
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to write.
///
/// # Returns
///
/// - `Option<RwLockWriteGuard<'_, T>>` - Exclusive write guard (`Some` unconditionally on native; `None` only on re-entrant `wasm32` contention).
#[must_use]
pub fn try_safe_rwlock_write<T>(lock: &RwLock<T>) -> Option<RwLockWriteGuard<'_, T>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        Some(safe_rwlock_write(lock))
    }
    #[cfg(target_arch = "wasm32")]
    {
        lock.try_write().ok()
    }
}
