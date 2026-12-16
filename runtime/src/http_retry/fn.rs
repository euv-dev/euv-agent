use super::*;

/// Returns `true` when HTTP status `code` is a transient retryable error (`408`, `429`, `500`, `502`, `503`, `504`).
///
/// # Arguments
///
/// - `u16` - Upstream HTTP status code.
///
/// # Returns
///
/// - `bool` - `true` when retrying the request is safe and expected to recover.
#[must_use]
pub(crate) fn is_retryable_http_status(code: u16) -> bool {
    if HTTP_NON_RETRYABLE_STATUS_CODES.contains(&code) {
        return false;
    }
    HTTP_RETRYABLE_STATUS_CODES.contains(&code)
}

/// Returns `true` when a transport or formatted HTTP error message indicates a transient retryable failure.
///
/// # Arguments
///
/// - `&str` - Error diagnostic string.
///
/// # Returns
///
/// - `bool` - `true` when the error reflects a transient transport drop or retryable HTTP status.
#[must_use]
pub(crate) fn is_retryable_transport_error(message: &str) -> bool {
    let lower: String = message.to_ascii_lowercase();
    for code in HTTP_NON_RETRYABLE_STATUS_CODES.iter() {
        let marker: String = format!("http {code}");
        if lower.contains(&marker) {
            return false;
        }
    }
    for code in HTTP_RETRYABLE_STATUS_CODES.iter() {
        let marker: String = format!("http {code}");
        if lower.contains(&marker) {
            return true;
        }
    }
    HTTP_TRANSIENT_ERROR_MARKERS
        .iter()
        .any(|marker: &&str| lower.contains(*marker))
}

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
pub(crate) fn classify_http_failure(status: Option<u16>, error_text: &str) -> HttpRetryDisposition {
    if let Some(code) = status {
        if is_retryable_http_status(code) {
            return HttpRetryDisposition::Retryable;
        }
        return HttpRetryDisposition::NonRetryable;
    }
    if is_retryable_transport_error(error_text) {
        HttpRetryDisposition::Retryable
    } else {
        HttpRetryDisposition::NonRetryable
    }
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
pub(crate) fn parse_retry_after_secs(header_value: &str, cap_secs: u64) -> Option<u64> {
    let trimmed: &str = header_value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let effective_cap: u64 = cap_secs.max(1);
    if let Ok(whole) = trimmed.parse::<u64>() {
        return Some(whole.clamp(1, effective_cap));
    }
    if let Ok(float_secs) = trimmed.parse::<f64>()
        && float_secs.is_finite()
        && float_secs > 0.0
    {
        let rounded: u64 = float_secs.ceil() as u64;
        return Some(rounded.clamp(1, effective_cap));
    }
    None
}

/// Extracts a concise human-readable error message from a JSON or plain-text upstream HTTP error body.
///
/// # Arguments
///
/// - `&str` - Raw response body text.
/// - `usize` - Maximum UTF-8 characters to retain.
///
/// # Returns
///
/// - `String` - Extracted structured error detail (`error.message`, `message`, `detail`, `msg`, `error_description`) or bounded text snippet.
#[must_use]
pub(crate) fn extract_structured_http_error(body: &str, max_chars: usize) -> String {
    let limit: usize = max_chars.max(32);
    let trimmed: &str = body.trim();
    if trimmed.is_empty() {
        return HTTP_ERR_EMPTY_BODY.to_string();
    }
    if looks_like_html_document(trimmed.as_bytes()) {
        return HTTP_ERR_HTML_UPSTREAM_SUMMARY.to_string();
    }
    if let Ok(parsed) = from_str::<Value>(trimmed) {
        let extracted: Option<&str> = parsed
            .get(HTTP_ERR_JKEY_ERROR)
            .and_then(|err_val: &Value| {
                err_val
                    .get(HTTP_ERR_JKEY_MESSAGE)
                    .and_then(|v: &Value| v.as_str())
                    .or_else(|| err_val.as_str())
            })
            .or_else(|| {
                parsed
                    .get(HTTP_ERR_JKEY_MESSAGE)
                    .and_then(|v: &Value| v.as_str())
            })
            .or_else(|| {
                parsed
                    .get(HTTP_ERR_JKEY_DETAIL)
                    .and_then(|v: &Value| v.as_str())
            })
            .or_else(|| {
                parsed
                    .get(HTTP_ERR_JKEY_MSG)
                    .and_then(|v: &Value| v.as_str())
            })
            .or_else(|| {
                parsed
                    .get(HTTP_ERR_JKEY_ERROR_DESC)
                    .and_then(|v: &Value| v.as_str())
            });
        if let Some(msg) = extracted {
            let clean: &str = msg.trim();
            if !clean.is_empty() {
                return clean.chars().take(limit).collect();
            }
        }
    }
    trimmed.chars().take(limit).collect()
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
pub(crate) fn format_http_status_error(url: &str, status: u16, body: &str) -> String {
    let detail: String = extract_structured_http_error(body, HTTP_ERROR_SNIPPET_MAX_CHARS);
    format!("Upstream HTTP {status} from `{url}`: {detail}")
}

/// Returns `true` when `bytes` begins with an HTML document signature such as `<!doctype html` or `<html`.
///
/// # Arguments
///
/// - `&[u8]` - Leading response bytes to inspect.
///
/// # Returns
///
/// - `bool` - `true` when payload appears to be an HTML document rather than binary data.
#[must_use]
pub(crate) fn looks_like_html_document(bytes: &[u8]) -> bool {
    let sample_len: usize = bytes.len().min(512);
    let sample: Cow<'_, str> = String::from_utf8_lossy(&bytes[..sample_len]);
    let trimmed: String = sample.trim_start().to_ascii_lowercase();
    HTTP_HTML_ERROR_SIGNATURES
        .iter()
        .any(|sig: &&str| trimmed.starts_with(*sig))
}

/// Infers the expected [`BinaryAssetKind`] from a destination filename extension.
///
/// # Arguments
///
/// - `&Path` - Destination asset path on disk.
///
/// # Returns
///
/// - `BinaryAssetKind` - Matching container/model magic validation kind.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn infer_binary_asset_kind_from_path(path: &Path) -> BinaryAssetKind {
    let lower_name: String = path
        .file_name()
        .and_then(|name: &OsStr| name.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if lower_name.ends_with(EXT_SUFFIX_BZ2) {
        return BinaryAssetKind::TarBz2;
    }
    if lower_name.ends_with(EXT_SUFFIX_GZ) || lower_name.ends_with(EXT_SUFFIX_TGZ) {
        return BinaryAssetKind::TarGz;
    }
    if lower_name.ends_with(EXT_SUFFIX_ZIP) {
        return BinaryAssetKind::Zip;
    }
    if lower_name.ends_with(EXT_SUFFIX_ONNX) {
        return BinaryAssetKind::Onnx;
    }
    if lower_name.ends_with(EXT_SUFFIX_WAV) {
        return BinaryAssetKind::Wav;
    }
    BinaryAssetKind::AnyBinary
}

/// Validates a downloaded binary payload for non-emptiness, optional `Content-Length`, HTML error-page rejection, and container/model magic headers.
///
/// # Arguments
///
/// - `&[u8]` - Downloaded payload bytes (full payload or leading chunk when `expected_content_length` is `None`).
/// - `Option<u64>` - Expected full payload byte length from `Content-Length` or `Content-Range`, when known.
/// - `BinaryAssetKind` - Expected binary container or model format.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when payload passes all integrity checks, or descriptive rejection error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn validate_binary_download_payload(
    bytes: &[u8],
    expected_content_length: Option<u64>,
    kind: BinaryAssetKind,
) -> Result<(), String> {
    if bytes.is_empty() {
        return Err(HTTP_ERR_EMPTY_BODY.to_string());
    }
    if looks_like_html_document(bytes) {
        return Err(HTTP_ERR_HTML_DISGUISED_BINARY.to_string());
    }
    if let Some(expected) = expected_content_length
        && (bytes.len() as u64) != expected
    {
        return Err(format!(
            "{HTTP_ERR_CONTENT_LENGTH_MISMATCH}: expected {expected} bytes, got {}",
            bytes.len()
        ));
    }
    let magic_ok: bool = match kind {
        BinaryAssetKind::AnyBinary => true,
        BinaryAssetKind::TarBz2 => bytes.starts_with(MAGIC_BZIP2),
        BinaryAssetKind::TarGz => bytes.starts_with(MAGIC_GZIP),
        BinaryAssetKind::Zip => bytes.starts_with(MAGIC_ZIP),
        BinaryAssetKind::Wav => {
            bytes.len() >= 12 && bytes.starts_with(MAGIC_RIFF) && &bytes[8..12] == MAGIC_WAVE
        }
        BinaryAssetKind::Onnx => {
            let trimmed_start: Option<u8> = bytes
                .iter()
                .copied()
                .find(|b: &u8| !b.is_ascii_whitespace());
            trimmed_start != Some(b'{') && trimmed_start != Some(b'<')
        }
    };
    if !magic_ok {
        return Err(HTTP_ERR_INVALID_MAGIC_HEADER.to_string());
    }
    Ok(())
}

/// Sleeps for `total_ms` milliseconds while polling `cancel_flag` every `poll_ms` milliseconds for immediate cooperative abort.
///
/// # Arguments
///
/// - `u64` - Total sleep duration in milliseconds.
/// - `u64` - Polling slice interval in milliseconds.
/// - `&AtomicBool` - Cooperative cancellation flag.
///
/// # Returns
///
/// - `bool` - `true` if cancelled before sleep elapsed, `false` if full backoff elapsed normally.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn sleep_with_cancel_polling(
    total_ms: u64,
    poll_ms: u64,
    cancel_flag: &AtomicBool,
) -> bool {
    let step: u64 = poll_ms.max(1);
    let mut remaining: u64 = total_ms;
    while remaining > 0 {
        if cancel_flag.load(Ordering::Acquire) {
            return true;
        }
        let slice_ms: u64 = remaining.min(step);
        sleep(Duration::from_millis(slice_ms));
        remaining = remaining.saturating_sub(slice_ms);
    }
    cancel_flag.load(Ordering::Acquire)
}

/// Executes a synchronous native HTTP request closure with unified exponential backoff, `Retry-After` support, 50ms cancel polling, and immediate fast-fail on non-retryable 4xx errors.
///
/// # Arguments
///
/// - `&HttpRetryPolicy` - Retry count, backoff, and `Retry-After` policy.
/// - `&AtomicBool` - Cooperative cancellation flag checked before each attempt and during sleeps.
/// - `&str` - Target request URL used in formatted error diagnostics.
/// - `BuildFn` - Closure constructing and sending one `http-request` attempt.
///
/// # Returns
///
/// - `Result<HttpResponse, String>` - Successful or non-retryable [`HttpResponse`] (HTTP 2xx guaranteed when `Ok`), or structured error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn send_http_with_retry<BuildFn>(
    policy: &HttpRetryPolicy,
    cancel_flag: &AtomicBool,
    url: &str,
    mut build_and_send: BuildFn,
) -> Result<HttpResponse, String>
where
    BuildFn: FnMut() -> Result<HttpResponse, RequestError>,
{
    let mut attempt: usize = 0;
    loop {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(HTTP_ERR_CANCELLED.to_string());
        }
        match build_and_send() {
            Ok(resp) => {
                let status_usize: usize = resp.get_status_code();
                let status_u16: u16 = u16::try_from(status_usize).unwrap_or(500);
                if (200..300).contains(&status_u16) {
                    return Ok(resp);
                }
                let retry_after: Option<u64> =
                    resp.get_header(HTTP_HEADER_RETRY_AFTER)
                        .and_then(|val: &str| {
                            parse_retry_after_secs(val, policy.get_retry_after_cap_secs())
                        });
                let err_body: String = resp.text();
                let err_msg: String = format_http_status_error(url, status_u16, &err_body);
                if attempt >= policy.get_max_retries()
                    || classify_http_failure(Some(status_u16), &err_msg)
                        == HttpRetryDisposition::NonRetryable
                {
                    return Err(err_msg);
                }
                let delay_ms: u64 = policy.compute_backoff_ms(attempt, retry_after);
                attempt = attempt.saturating_add(1);
                if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), cancel_flag) {
                    return Err(HTTP_ERR_CANCELLED.to_string());
                }
            }
            Err(req_err) => {
                let err_msg: String = format!("HTTP request to `{url}` failed: {req_err}");
                if attempt >= policy.get_max_retries()
                    || classify_http_failure(None, &err_msg) == HttpRetryDisposition::NonRetryable
                {
                    return Err(err_msg);
                }
                let delay_ms: u64 = policy.compute_backoff_ms(attempt, None);
                attempt = attempt.saturating_add(1);
                if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), cancel_flag) {
                    return Err(HTTP_ERR_CANCELLED.to_string());
                }
            }
        }
    }
}
