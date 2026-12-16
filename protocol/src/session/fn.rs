use super::*;

/// Returns the default wall-clock timeout in seconds for a scheduled task (`1800s` / `30m`).
///
/// # Returns
///
/// - `u64` - Default scheduled task timeout in seconds.
#[must_use]
pub(crate) fn default_schedule_timeout_secs() -> u64 {
    SCHEDULE_TIMEOUT_DEFAULT_SECS
}

/// Returns the default maximum automatic retry count for a scheduled task (`2`).
///
/// # Returns
///
/// - `u32` - Default retry ceiling.
#[must_use]
pub(crate) fn default_schedule_max_retries() -> u32 {
    SCHEDULE_MAX_RETRIES_DEFAULT
}

/// Returns the default base exponential-backoff delay in seconds (`30s`).
///
/// # Returns
///
/// - `u64` - Default base retry backoff delay in seconds.
#[must_use]
pub(crate) fn default_schedule_retry_backoff_secs() -> u64 {
    SCHEDULE_RETRY_BACKOFF_DEFAULT_SECS
}

/// Clamps a scheduled task timeout duration into the supported `[10, 86400]` second range.
///
/// # Arguments
///
/// - `u64` - Requested timeout in seconds.
///
/// # Returns
///
/// - `u64` - Clamped timeout in seconds.
#[must_use]
pub(crate) fn clamp_schedule_timeout_secs(secs: u64) -> u64 {
    secs.clamp(SCHEDULE_TIMEOUT_MIN_SECS, SCHEDULE_TIMEOUT_MAX_SECS)
}

/// Clamps a scheduled task retry ceiling into the supported `[0, 5]` range.
///
/// # Arguments
///
/// - `u32` - Requested maximum retries.
///
/// # Returns
///
/// - `u32` - Clamped retry ceiling.
#[must_use]
pub(crate) fn clamp_schedule_max_retries(retries: u32) -> u32 {
    retries.min(SCHEDULE_MAX_RETRIES_MAX)
}

/// Clamps a scheduled task base retry backoff delay into the supported `[5, 3600]` second range.
///
/// # Arguments
///
/// - `u64` - Requested base retry backoff in seconds.
///
/// # Returns
///
/// - `u64` - Clamped base retry backoff in seconds.
#[must_use]
pub(crate) fn clamp_schedule_retry_backoff_secs(secs: u64) -> u64 {
    secs.clamp(
        SCHEDULE_RETRY_BACKOFF_MIN_SECS,
        SCHEDULE_RETRY_BACKOFF_MAX_SECS,
    )
}

/// Computes the exponential-backoff retry delay (`base * 2^failed_attempt`) clamped to prevent overflow.
///
/// # Arguments
///
/// - `u64` - Base retry backoff delay in seconds.
/// - `u32` - Zero-based index of the attempt that just failed (`0` for the initial run).
///
/// # Returns
///
/// - `u64` - Backoff delay in seconds before the next retry attempt.
#[must_use]
pub(crate) fn compute_schedule_retry_backoff_secs(
    base_backoff_secs: u64,
    failed_attempt: u32,
) -> u64 {
    let clamped_base: u64 = clamp_schedule_retry_backoff_secs(base_backoff_secs);
    let shift: u32 = failed_attempt.min(16);
    let multiplier: u64 = 1u64 << shift;
    clamped_base
        .saturating_mul(multiplier)
        .min(SCHEDULE_TIMEOUT_MAX_SECS)
}
