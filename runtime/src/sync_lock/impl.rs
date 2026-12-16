use super::*;

/// Static associated API wrappers on `AgentSafeSync`.
impl AgentSafeSync {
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
    pub fn clamp_f32(value: f32, bound_a: f32, bound_b: f32) -> f32 {
        safe_clamp_f32(value, bound_a, bound_b)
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
    pub fn rwlock_read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
        safe_rwlock_read(lock)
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
    pub fn rwlock_write<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
        safe_rwlock_write(lock)
    }
}
