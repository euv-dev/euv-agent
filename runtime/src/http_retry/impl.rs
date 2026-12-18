use super::*;

/// Default construction for [`HttpRetryPolicy`].
impl Default for HttpRetryPolicy {
    /// Returns the default API retry policy (`3` retries, `400ms` base backoff, `50ms` cancel polling, `30s` `Retry-After` cap).
    ///
    /// # Returns
    ///
    /// - `Self` - Default API retry policy.
    fn default() -> Self {
        Self::default_api()
    }
}

/// Inherent implementation of [`HttpRetryPolicy`].
impl HttpRetryPolicy {
    /// Creates the default retry policy for AI provider, MCP, A2A, bridge, and skill API requests.
    ///
    /// # Returns
    ///
    /// - `Self` - Standard API retry policy.
    #[must_use]
    pub fn default_api() -> Self {
        Self {
            max_retries: HTTP_RETRY_DEFAULT_MAX_RETRIES,
            base_backoff_ms: HTTP_RETRY_BASE_BACKOFF_MS,
            max_backoff_ms: HTTP_RETRY_MAX_BACKOFF_MS,
            cancel_poll_ms: HTTP_RETRY_CANCEL_POLL_MS,
            retry_after_cap_secs: HTTP_RETRY_AFTER_CAP_SECS,
        }
    }

    /// Creates the default retry policy for resumable binary model, plugin, and runtime asset downloads.
    ///
    /// # Returns
    ///
    /// - `Self` - Download-tuned retry policy with 4 bounded retries.
    #[must_use]
    pub fn default_download() -> Self {
        Self {
            max_retries: HTTP_RETRY_DOWNLOAD_MAX_RETRIES,
            base_backoff_ms: HTTP_RETRY_BASE_BACKOFF_MS,
            max_backoff_ms: HTTP_RETRY_MAX_BACKOFF_MS,
            cancel_poll_ms: HTTP_RETRY_CANCEL_POLL_MS,
            retry_after_cap_secs: HTTP_RETRY_AFTER_CAP_SECS,
        }
    }

    /// Computes the bounded retry delay in milliseconds for zero-based `attempt`, applying deterministic jitter and honoring any parsed `Retry-After` header.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based retry attempt index (`0` before the first retry).
    /// - `Option<u64>` - Optional parsed `Retry-After` delay in seconds.
    ///
    /// # Returns
    ///
    /// - `u64` - Effective backoff sleep duration in milliseconds.
    #[must_use]
    pub fn compute_backoff_ms(&self, attempt: usize, retry_after_secs: Option<u64>) -> u64 {
        let cap_ms: u64 = self.get_max_backoff_ms().max(self.get_base_backoff_ms());
        if let Some(secs) = retry_after_secs {
            let capped_secs: u64 = secs.clamp(1, self.get_retry_after_cap_secs().max(1));
            return capped_secs.saturating_mul(1_000);
        }
        let shift: u32 = u32::try_from(attempt.min(10)).unwrap_or(10);
        let exp_ms: u64 = self
            .get_base_backoff_ms()
            .saturating_mul(1u64.checked_shl(shift).unwrap_or(1024));
        let jitter_seed: u64 = ((attempt as u64).wrapping_mul(2_654_435_761)) ^ 0x9e37_79b9;
        let jitter_span: u64 = (exp_ms / 4).max(1);
        let jitter_ms: u64 = jitter_seed % jitter_span;
        exp_ms.saturating_add(jitter_ms).min(cap_ms)
    }
}

/// Static associated API wrappers on `HttpRetryPolicy`.
impl HttpRetryPolicy {
    /// Classifies an HTTP status and/or transport diagnostic into [`HttpRetryDisposition`].
    ///
    /// # Arguments
    ///
    /// - `Option<u16>` - Upstream HTTP status code when a response was received.
    /// - `&str` - Transport or formatted error diagnostic text.
    ///
    /// # Returns
    ///
    /// - `HttpRetryDisposition` - `Retryable` for transient faults or `NonRetryable` for immediate fast-fail.
    #[must_use]
    pub fn classify_failure(status: Option<u16>, error_text: &str) -> HttpRetryDisposition {
        classify_http_failure(status, error_text)
    }

    /// Formats a consistent upstream HTTP status failure diagnostic with extracted structured error detail.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target request URL.
    /// - `u16` - Upstream HTTP status code.
    /// - `&str` - Raw upstream error body.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted diagnostic string containing status code, URL, and structured detail.
    #[must_use]
    pub fn format_status_error(url: &str, status: u16, body: &str) -> String {
        format_http_status_error(url, status, body)
    }

    /// Parses an HTTP `Retry-After` header seconds value clamped safely to `1..=cap_secs`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `Retry-After` header value.
    /// - `u64` - Maximum safe delay cap in seconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Parsed delay in seconds clamped to `1..=cap_secs`, or `None` if absent/unparseable.
    #[must_use]
    pub fn parse_retry_after_secs(header_value: &str, cap_secs: u64) -> Option<u64> {
        parse_retry_after_secs(header_value, cap_secs)
    }

    /// Streams an HTTP/HTTPS `GET` request directly to `dest_path` (atomically via a `.part` file) or into memory with progress and cooperative cancellation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Absolute `http://` or `https://` URL to fetch.
    /// - `Option<&Path>` - Optional destination file path (`None` buffers bytes in memory).
    /// - `&dyn Fn(u64, u64)` - Progress callback invoked with `(downloaded_bytes, total_bytes)`.
    /// - `&AtomicBool` - Cooperative cancellation flag.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Empty vector when written to disk, or response bytes when `None`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn stream_get(
        url: &str,
        dest_path: Option<&Path>,
        on_progress: &dyn Fn(u64, u64),
        cancel_flag: &AtomicBool,
    ) -> Result<Vec<u8>, String> {
        stream_http_get(url, dest_path, on_progress, cancel_flag)
    }
}
