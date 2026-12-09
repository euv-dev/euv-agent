use super::*;

/// Configurable retry policy shared across native and WebAssembly HTTP clients.
#[derive(Clone, Copy, Data, Debug, Eq, PartialEq)]
pub struct HttpRetryPolicy {
    /// Maximum automatic retry attempts after the initial request fails.
    #[get(type(copy))]
    pub(crate) max_retries: usize,
    /// Base backoff duration in milliseconds for retry attempt `0`.
    #[get(type(copy))]
    pub(crate) base_backoff_ms: u64,
    /// Maximum backoff cap in milliseconds across exponential steps.
    #[get(type(copy))]
    pub(crate) max_backoff_ms: u64,
    /// Cancellation polling cadence in milliseconds during backoff sleeps.
    #[get(type(copy))]
    pub(crate) cancel_poll_ms: u64,
    /// Safe upper bound in seconds honored for `Retry-After` response headers.
    #[get(type(copy))]
    pub(crate) retry_after_cap_secs: u64,
}
