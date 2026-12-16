use super::*;

/// Attempts a shared read acquisition for a bounded number of immediate retries.
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to read.
///
/// # Returns
///
/// - `Option<RwLockReadGuard<'_, T>>` - Acquired guard, or `None` when contention persists.
fn try_read_bounded<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
    for _ in 0..SAFE_RWLOCK_MAX_TRY_ATTEMPTS {
        if let Ok(guard) = lock.try_read() {
            return Some(guard);
        }
    }
    None
}

/// Attempts an exclusive write acquisition for a bounded number of immediate retries.
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to write.
///
/// # Returns
///
/// - `Option<RwLockWriteGuard<'_, T>>` - Acquired guard, or `None` when contention persists.
fn try_write_bounded<T>(lock: &RwLock<T>) -> Option<RwLockWriteGuard<'_, T>> {
    for _ in 0..SAFE_RWLOCK_MAX_TRY_ATTEMPTS {
        if let Ok(guard) = lock.try_write() {
            return Some(guard);
        }
    }
    None
}

/// Acquires a shared read guard on `lock` without ever panicking inside a `CurrentThread` Tokio runtime (`block_in_place` is used strictly when `RuntimeFlavor::MultiThread`).
/// WebAssembly retries are bounded before delegating to Tokio's blocking acquisition.
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to read.
///
/// # Returns
///
/// - `RwLockReadGuard<'_, T>` - Acquired shared read guard.
pub(crate) fn safe_rwlock_read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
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
        if let Some(guard) = try_read_bounded(lock) {
            return guard;
        }
        lock.blocking_read()
    }
}

/// Acquires an exclusive write guard on `lock` without ever panicking inside a `CurrentThread` Tokio runtime (`block_in_place` is used strictly when `RuntimeFlavor::MultiThread`).
/// WebAssembly retries are bounded before delegating to Tokio's blocking acquisition.
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to write.
///
/// # Returns
///
/// - `RwLockWriteGuard<'_, T>` - Acquired exclusive write guard.
pub(crate) fn safe_rwlock_write<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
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
        if let Some(guard) = try_write_bounded(lock) {
            return guard;
        }
        lock.blocking_write()
    }
}

/// Attempts to acquire a shared read guard on `lock` without blocking on any Tokio runtime flavor or WebAssembly.
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to read.
///
/// # Returns
///
/// - `Option<RwLockReadGuard<'_, T>>` - Shared read guard when available within bounded retries, or `None` on persistent contention.
#[must_use]
pub(crate) fn try_safe_rwlock_read<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
    try_read_bounded(lock)
}

/// Attempts to acquire an exclusive write guard on `lock` without blocking on any Tokio runtime flavor or WebAssembly.
///
/// # Arguments
///
/// - `&RwLock<T>` - Target `tokio::sync::RwLock` to write.
///
/// # Returns
///
/// - `Option<RwLockWriteGuard<'_, T>>` - Exclusive write guard when available within bounded retries, or `None` on persistent contention.
#[must_use]
pub(crate) fn try_safe_rwlock_write<T>(lock: &RwLock<T>) -> Option<RwLockWriteGuard<'_, T>> {
    try_write_bounded(lock)
}

/// Clamps `value` between `bound_a` and `bound_b` without panicking on non-finite values or inverted bounds.
///
/// # Arguments
///
/// - `f32` - Candidate floating-point value to clamp.
/// - `f32` - First bound, automatically ordered against the second bound.
/// - `f32` - Second bound, automatically ordered against the first bound.
///
/// # Returns
///
/// - `f32` - Finite clamped score; non-finite bounds fall back to the remaining finite bound or zero.
#[must_use]
pub(crate) fn safe_clamp_f32(value: f32, bound_a: f32, bound_b: f32) -> f32 {
    let finite_a: Option<f32> = bound_a.is_finite().then_some(bound_a);
    let finite_b: Option<f32> = bound_b.is_finite().then_some(bound_b);
    let (lo, hi): (f32, f32) = match (finite_a, finite_b) {
        (Some(a), Some(b)) if a <= b => (a, b),
        (Some(a), Some(b)) => (b, a),
        (Some(a), None) | (None, Some(a)) => (a, a),
        (None, None) => (0.0, 0.0),
    };
    if value.is_nan() {
        lo
    } else if value.is_infinite() {
        if value.is_sign_positive() { hi } else { lo }
    } else {
        value.clamp(lo, hi)
    }
}
