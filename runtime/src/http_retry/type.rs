/// Failure tuple returned by a single streaming HTTP `GET` attempt: `(error_message, optional_http_status, optional_retry_after_secs, should_reset_range_immediately)`.
pub(crate) type StreamGetAttemptError = (String, Option<u16>, Option<u64>, bool);
