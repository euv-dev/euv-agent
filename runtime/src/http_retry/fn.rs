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
        .chain(HTTP_EXTRA_TRANSIENT_ERROR_MARKERS.iter())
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
    if lower_name.ends_with(EXT_SUFFIX_GGUF) {
        return BinaryAssetKind::Gguf;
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
        BinaryAssetKind::Gguf => bytes.starts_with(MAGIC_GGUF),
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

/// Copies an HTTP response body from `reader` directly to `dest_file` (or into an in-memory buffer) while reporting cumulative byte progress.
///
/// # Arguments
///
/// - `&mut R` - Body stream reader (raw or chunk-decoded).
/// - `(u64, Option<u64>, Option<u64>)` - Tuple of `(initial_offset, expected_chunk_len, total_file_len_hint)`.
/// - `Option<&mut File>` - Optional open temporary destination file receiving streamed bytes.
/// - `&dyn Fn(u64, u64)` - Progress callback invoked with `(downloaded_bytes, total_bytes)`.
/// - `&AtomicBool` - Cooperative cancellation flag.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Empty vector when written to disk, or accumulated response bytes when in memory.
#[cfg(not(target_arch = "wasm32"))]
fn copy_stream_body<R>(
    reader: &mut R,
    bounds: (u64, Option<u64>, Option<u64>),
    mut dest_file: Option<&mut File>,
    on_progress: &dyn Fn(u64, u64),
    cancel_flag: &AtomicBool,
) -> Result<Vec<u8>, String>
where
    R: Read,
{
    let (initial_offset, expected_len, total_override): (u64, Option<u64>, Option<u64>) = bounds;
    let total_hint: u64 = total_override
        .or_else(|| expected_len.map(|n: u64| initial_offset.saturating_add(n)))
        .unwrap_or(0);
    let mut mem_buf: Vec<u8> = Vec::new();
    let mut chunk: [u8; STREAM_GET_BUF_BYTES] = [0u8; STREAM_GET_BUF_BYTES];
    let mut downloaded: u64 = 0;
    loop {
        if let Some(limit) = expected_len
            && downloaded >= limit
        {
            break;
        }
        let max_read: usize = match expected_len {
            Some(limit) => usize::try_from(limit.saturating_sub(downloaded))
                .unwrap_or(STREAM_GET_BUF_BYTES)
                .min(STREAM_GET_BUF_BYTES),
            None => STREAM_GET_BUF_BYTES,
        };
        if max_read == 0 {
            break;
        }
        if cancel_flag.load(Ordering::Acquire) {
            if let Some(file) = dest_file.as_deref_mut() {
                let _: io::Result<()> = file.flush();
            }
            return Err(HTTP_ERR_DOWNLOAD_CANCELLED.to_string());
        }
        let n: usize = reader
            .read(&mut chunk[..max_read])
            .map_err(|err: io::Error| {
                if let Some(file) = dest_file.as_deref_mut() {
                    let _: io::Result<()> = file.flush();
                }
                if cancel_flag.load(Ordering::Acquire) {
                    HTTP_ERR_DOWNLOAD_CANCELLED.to_string()
                } else if err.kind() == ErrorKind::TimedOut {
                    HTTP_ERR_STREAM_STALLED.to_string()
                } else {
                    format!("read streaming HTTP body failed: {err}")
                }
            })?;
        if cancel_flag.load(Ordering::Acquire) {
            if let Some(file) = dest_file.as_deref_mut() {
                let _: io::Result<()> = file.flush();
            }
            return Err(HTTP_ERR_DOWNLOAD_CANCELLED.to_string());
        }
        if n == 0 {
            break;
        }
        let slice_bytes: &[u8] = &chunk[..n];
        if let Some(file) = dest_file.as_deref_mut() {
            file.write_all(slice_bytes)
                .map_err(|err: io::Error| format!("write streamed download failed: {err}"))?;
        } else {
            mem_buf.extend_from_slice(slice_bytes);
        }
        downloaded = downloaded.saturating_add(n as u64);
        on_progress(initial_offset.saturating_add(downloaded), total_hint);
    }
    if let Some(limit) = expected_len
        && downloaded < limit
    {
        if let Some(file) = dest_file.as_deref_mut() {
            let _: io::Result<()> = file.flush();
        }
        return Err(HTTP_ERR_CONTENT_LENGTH_MISMATCH.to_string());
    }
    if let Some(file) = dest_file {
        file.flush()
            .and_then(|()| file.sync_all())
            .map_err(|err: io::Error| format!("flush streamed download failed: {err}"))?;
    }
    Ok(mem_buf)
}

/// Computes the deterministic sibling `<dest>.part` path matching `ReleaseUpdateController`.
///
/// # Arguments
///
/// - `&Path` - Final destination file path.
///
/// # Returns
///
/// - `PathBuf` - Sibling `<dest>.part` path in the destination directory.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn stream_part_path_for(target: &Path) -> PathBuf {
    let part_name: String = format!(
        "{}.{STREAM_GET_PART_SUFFIX}",
        target
            .file_name()
            .and_then(|n: &OsStr| n.to_str())
            .unwrap_or(STREAM_GET_PART_SUFFIX)
    );
    target
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(part_name)
}

/// Parses an HTTP 206 `Content-Range` header (`bytes <start>-<end>/<total|*>`) into validated `(start, total_opt)`.
///
/// # Arguments
///
/// - `&str` - Raw `Content-Range` header value.
///
/// # Returns
///
/// - `Option<(u64, Option<u64>)>` - Parsed `(range_start, optional_total_len)` when valid, or `None` when malformed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_stream_content_range(header_val: &str) -> Option<(u64, Option<u64>)> {
    let trimmed: &str = header_val.trim();
    let prefix_len: usize = HTTP_CONTENT_RANGE_BYTES_PREFIX.len();
    let lower_prefix_ok: bool =
        trimmed
            .as_bytes()
            .get(..prefix_len)
            .is_some_and(|head: &[u8]| {
                head.eq_ignore_ascii_case(HTTP_CONTENT_RANGE_BYTES_PREFIX.as_bytes())
            });
    if !lower_prefix_ok {
        return None;
    }
    let spec: &str = trimmed.get(prefix_len..)?.trim();
    let (range_part, total_part): (&str, &str) = spec.split_once('/')?;
    let (start_str, end_str): (&str, &str) = range_part.split_once('-')?;
    let start: u64 = start_str.trim().parse::<u64>().ok()?;
    let end: u64 = end_str.trim().parse::<u64>().ok()?;
    if end < start {
        return None;
    }
    let total_trimmed: &str = total_part.trim();
    if total_trimmed == "*" {
        return Some((start, None));
    }
    let total: u64 = total_trimmed.parse::<u64>().ok()?;
    if end >= total {
        return None;
    }
    Some((start, Some(total)))
}

/// Returns `true` when `url` contains a `/releases` path segment (optionally followed by `/`, `?`, `#`, or end of string).
///
/// # Arguments
///
/// - `&str` - Candidate request URL to inspect.
///
/// # Returns
///
/// - `bool` - `true` when the URL targets a releases metadata endpoint.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn has_releases_path_marker(url: &str) -> bool {
    let mut rest: &str = url;
    while let Some(idx) = rest.find(STREAM_GET_RELEASES_MARKER) {
        let after: &str = &rest[idx + STREAM_GET_RELEASES_MARKER.len()..];
        if after.is_empty()
            || after.starts_with('/')
            || after.starts_with('?')
            || after.starts_with('#')
        {
            return true;
        }
        rest = after;
    }
    false
}

/// Selects the appropriate HTTP `Accept` header for `url`, avoiding GitHub JSON negotiation on binary/download URLs.
///
/// # Arguments
///
/// - `&str` - Target request URL for the current hop.
/// - `bool` - `true` when streaming directly to a destination file on disk.
///
/// # Returns
///
/// - `&'static str` - Appropriate `Accept` media-type header value.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn select_stream_get_accept(url: &str, is_file_download: bool) -> &'static str {
    let is_github_api: bool =
        url.contains(STREAM_GET_GITHUB_API_HOST) || url.contains(STREAM_GET_GITHUB_API_MARKER);
    if is_github_api && url.contains(STREAM_GET_ASSETS_MARKER) {
        return if is_file_download {
            HTTP_ACCEPT_GITHUB_ASSET
        } else {
            HTTP_ACCEPT_GITHUB_JSON
        };
    }
    if is_file_download || url.contains(STREAM_GET_DOWNLOAD_MARKER) {
        return HTTP_ACCEPT_ANY;
    }
    if is_github_api || has_releases_path_marker(url) {
        return HTTP_ACCEPT_GITHUB_JSON;
    }
    HTTP_ACCEPT_ANY
}

/// Executes a buffered fallback HTTP GET via [`HttpClient`] for proxy schemes unsupported by direct HTTP tunneling (for example SOCKS or authenticated proxies).
///
/// # Arguments
///
/// - `&str` - Absolute `http://` or `https://` target URL.
/// - `Option<&Path>` - Optional destination file path.
/// - `&dyn Fn(u64, u64)` - Progress callback invoked with final byte counts.
/// - `&AtomicBool` - Cooperative cancellation flag.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Empty vector when written to `dest_path`, or response bytes when `None`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn buffered_proxy_http_get(
    url: &str,
    dest_path: Option<&Path>,
    on_progress: &dyn Fn(u64, u64),
    cancel_flag: &AtomicBool,
) -> Result<Vec<u8>, String> {
    let accept_val: &str = select_stream_get_accept(url, dest_path.is_some());
    let client: HttpClient = HttpClient::builder()
        .timeout(STREAM_GET_PROXY_TIMEOUT_SECS.saturating_mul(1_000))
        .connect_timeout(STREAM_GET_CONNECT_TIMEOUT_SECS.saturating_mul(1_000))
        .redirect(STREAM_GET_MAX_REDIRECTS)
        .decode(false)
        .build();
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_download();
    let resp: HttpResponse = send_http_with_retry(&policy, cancel_flag, url, || {
        let mut req: RequestBuilder = client.get(url);
        let _: &mut RequestBuilder = req.header(HTTP_HEADER_USER_AGENT, STREAM_GET_USER_AGENT);
        let _: &mut RequestBuilder = req.header(HTTP_HEADER_ACCEPT, accept_val);
        req.send()
    })?;
    let status: u16 = u16::try_from(resp.get_status_code()).unwrap_or(500);
    if !(200..300).contains(&status) {
        return Err(format_http_status_error(url, status, &resp.text()));
    }
    let body: &[u8] = resp.bytes();
    let total: u64 = body.len() as u64;
    if let Some(target) = dest_path {
        AgentConfigStore::write_file_atomically(target, body, None, false)?;
        on_progress(total, total);
        return Ok(Vec::new());
    }
    on_progress(total, total);
    Ok(body.to_vec())
}

/// Executes one redirect-following streaming HTTP/HTTPS `GET` attempt, supporting `<dest>.part` HTTP `Range` resumption (`206` append, `200` truncate, `416` stale reset) and cooperative cancellation.
///
/// # Arguments
///
/// - `&str` - Absolute `http://` or `https://` URL to fetch.
/// - `Option<&Path>` - Optional destination file path (`None` buffers response bytes in memory).
/// - `&dyn Fn(u64, u64)` - Progress callback invoked with `(downloaded_bytes, total_bytes)`.
/// - `&AtomicBool` - Cooperative cancellation flag.
/// - `u64` - Maximum `Retry-After` seconds cap honored on retryable HTTP statuses.
///
/// # Returns
///
/// - `Result<Vec<u8>, StreamGetAttemptError>` - Success payload, or structured failure metadata `(error_message, optional_http_status, optional_retry_after_secs, should_reset_range_immediately)`.
#[cfg(not(target_arch = "wasm32"))]
fn stream_http_get_attempt(
    url: &str,
    dest_path: Option<&Path>,
    on_progress: &dyn Fn(u64, u64),
    cancel_flag: &AtomicBool,
    retry_after_cap_secs: u64,
) -> Result<Vec<u8>, StreamGetAttemptError> {
    if cancel_flag.load(Ordering::Acquire) {
        return Err((HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false));
    }
    let part_path_opt: Option<PathBuf> = dest_path.map(stream_part_path_for);
    let resume_offset: u64 = part_path_opt
        .as_deref()
        .and_then(|p: &Path| fs::metadata(p).ok())
        .map(|meta: Metadata| meta.len())
        .unwrap_or(0);
    let mut current_url: String = url.trim().to_string();
    for _ in 0..=STREAM_GET_MAX_REDIRECTS {
        if cancel_flag.load(Ordering::Acquire) {
            return Err((HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false));
        }
        let parsed: ParsedStreamUrl =
            parse_stream_http_url(&current_url).map_err(|err: String| (err, None, None, false))?;
        let accept_val: &str = select_stream_get_accept(&current_url, dest_path.is_some());
        let connect_timeout: Duration = Duration::from_secs(STREAM_GET_CONNECT_TIMEOUT_SECS);
        let (mut stream, use_absolute_uri): (LiveHttpStream, bool) = if let Some(proxy_raw) =
            resolve_http_proxy_url_for_target(&parsed)
        {
            let parsed_proxy: Option<ParsedStreamUrl> = if proxy_raw.contains('@') {
                None
            } else {
                parse_stream_http_url(&proxy_raw)
                    .ok()
                    .filter(|p: &ParsedStreamUrl| !p.is_https)
            };
            if let Some(proxy_spec) = parsed_proxy {
                let proxied: LiveHttpStream = connect_live_http_stream_via_http_proxy(
                    &parsed,
                    &proxy_spec,
                    connect_timeout,
                    cancel_flag,
                )
                .map_err(|err: String| {
                    if cancel_flag.load(Ordering::Acquire) {
                        (HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false)
                    } else {
                        (err, None, None, false)
                    }
                })?;
                (proxied, !parsed.is_https)
            } else {
                return buffered_proxy_http_get(&current_url, dest_path, on_progress, cancel_flag)
                    .map_err(|err: String| {
                        if cancel_flag.load(Ordering::Acquire) || err == HTTP_ERR_CANCELLED {
                            (HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false)
                        } else {
                            (err, None, None, false)
                        }
                    });
            }
        } else {
            let live: LiveHttpStream = connect_live_http_stream(&parsed, connect_timeout)
                .map_err(|err: String| (err, None, None, false))?;
            (live, false)
        };
        let req_target: &str = if use_absolute_uri {
            current_url.as_str()
        } else {
            parsed.path_and_query.as_str()
        };
        let range_line: String = if dest_path.is_some() && resume_offset > 0 {
            format!("Range: bytes={resume_offset}-\r\n")
        } else {
            String::new()
        };
        let req_head: String = if use_absolute_uri {
            format!(
                "GET {req_target} HTTP/1.1\r\nHost: {}\r\nUser-Agent: {STREAM_GET_USER_AGENT}\r\nAccept: {accept_val}\r\nAccept-Encoding: identity\r\n{range_line}Proxy-Connection: close\r\nConnection: close\r\n\r\n",
                parsed.host_header
            )
        } else {
            format!(
                "GET {req_target} HTTP/1.1\r\nHost: {}\r\nUser-Agent: {STREAM_GET_USER_AGENT}\r\nAccept: {accept_val}\r\nAccept-Encoding: identity\r\n{range_line}Connection: close\r\n\r\n",
                parsed.host_header
            )
        };
        let write_timeout: Duration = Duration::from_secs(STREAM_GET_CONNECT_TIMEOUT_SECS);
        write_all_with_cancel(&mut stream, req_head.as_bytes(), cancel_flag, write_timeout)
            .map_err(|err: io::Error| {
                if cancel_flag.load(Ordering::Acquire) {
                    (HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false)
                } else {
                    (
                        format!("write HTTP GET request failed: {err}"),
                        None,
                        None,
                        false,
                    )
                }
            })?;
        flush_with_cancel(&mut stream, cancel_flag, write_timeout).map_err(|err: io::Error| {
            if cancel_flag.load(Ordering::Acquire) {
                (HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false)
            } else {
                (
                    format!("flush HTTP GET request failed: {err}"),
                    None,
                    None,
                    false,
                )
            }
        })?;
        let idle_timeout: Duration =
            Duration::from_millis((STREAM_GET_MAX_IDLE_TIMEOUTS as u64).saturating_mul(250));
        let cancel_reader: CancelAwareStreamReader<'_, LiveHttpStream> = CancelAwareStreamReader {
            inner: stream,
            cancel_flag,
            idle_timeout,
        };
        let mut reader: BufReader<CancelAwareStreamReader<'_, LiveHttpStream>> =
            BufReader::new(cancel_reader);
        let (status, headers): (u16, HashMap<String, String>) =
            match read_http_response_head(&mut reader) {
                Ok(pair) => {
                    if cancel_flag.load(Ordering::Acquire) {
                        return Err((HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false));
                    }
                    pair
                }
                Err(err) => {
                    if cancel_flag.load(Ordering::Acquire) {
                        return Err((HTTP_ERR_DOWNLOAD_CANCELLED.to_string(), None, None, false));
                    }
                    return Err((err, None, None, false));
                }
            };
        let is_redirect: bool = (301..=303).contains(&status) || status == 307 || status == 308;
        if is_redirect {
            let Some(location) = headers.get(HTTP_HEADER_LOCATION) else {
                return Err((
                    HTTP_ERR_MISSING_REDIRECT_LOCATION.to_string(),
                    None,
                    None,
                    false,
                ));
            };
            let loc_trimmed: &str = location.trim();
            current_url = if loc_trimmed.starts_with(STREAM_GET_PROTOCOL_REL_PREFIX) {
                let scheme: &str = if parsed.is_https {
                    STREAM_GET_SCHEME_HTTPS
                } else {
                    STREAM_GET_SCHEME_HTTP
                };
                format!("{scheme}:{loc_trimmed}")
            } else {
                resolve_stream_redirect_url(&parsed, loc_trimmed)
            };
            continue;
        }
        if status == 416
            && resume_offset > 0
            && let Some(part_path) = part_path_opt.as_deref()
        {
            let _: io::Result<()> = fs::remove_file(part_path);
            return Err((
                format_http_status_error(&current_url, status, ""),
                Some(status),
                None,
                true,
            ));
        }
        let is_chunked: bool = headers
            .get(HTTP_HEADER_TRANSFER_ENCODING)
            .is_some_and(|v: &String| v.to_ascii_lowercase().contains(HTTP_ENCODING_CHUNKED));
        let expected_len: Option<u64> = if is_chunked {
            None
        } else {
            headers
                .get(HTTP_HEADER_CONTENT_LENGTH)
                .and_then(|v: &String| v.trim().parse::<u64>().ok())
        };
        if !(200..300).contains(&status) {
            let retry_after: Option<u64> = headers
                .get(HTTP_HEADER_RETRY_AFTER)
                .and_then(|v: &String| parse_retry_after_secs(v.as_str(), retry_after_cap_secs));
            let mut err_buf: Vec<u8> = vec![0u8; HTTP_ERROR_SNIPPET_MAX_CHARS.saturating_mul(2)];
            let read_n: usize = reader.read(&mut err_buf).unwrap_or(0);
            let err_text: String = String::from_utf8_lossy(&err_buf[..read_n]).into_owned();
            return Err((
                format_http_status_error(&current_url, status, &err_text),
                Some(status),
                retry_after,
                false,
            ));
        }
        if status == 206 && resume_offset == 0 {
            return Err((
                HTTP_ERR_INVALID_CONTENT_RANGE.to_string(),
                Some(status),
                None,
                false,
            ));
        }
        if let (Some(target), Some(part_path)) = (dest_path, part_path_opt.as_deref()) {
            if let Some(parent) = target.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent).map_err(|err: io::Error| {
                    (
                        format!("create download parent dir failed: {err}"),
                        None,
                        None,
                        false,
                    )
                })?;
            }
            let (effective_offset, total_override, append_mode): (u64, Option<u64>, bool) =
                if status == 206 && resume_offset > 0 {
                    let parsed_range: Option<(u64, Option<u64>)> = headers
                        .get(HTTP_HEADER_CONTENT_RANGE)
                        .and_then(|v: &String| parse_stream_content_range(v.as_str()));
                    let valid_range: Option<Option<u64>> = match parsed_range {
                        Some((start, total_opt)) if start == resume_offset => {
                            let len_matches: bool = match (total_opt, expected_len) {
                                (Some(total), Some(exp)) => {
                                    resume_offset.saturating_add(exp) == total
                                }
                                _ => true,
                            };
                            if len_matches { Some(total_opt) } else { None }
                        }
                        _ => None,
                    };
                    if let Some(total_opt) = valid_range {
                        (resume_offset, total_opt, true)
                    } else {
                        let _: io::Result<()> = fs::remove_file(part_path);
                        return Err((
                            HTTP_ERR_INVALID_CONTENT_RANGE.to_string(),
                            Some(status),
                            None,
                            true,
                        ));
                    }
                } else {
                    (0, expected_len, false)
                };
            let initial_total: u64 = total_override
                .or_else(|| expected_len.map(|n: u64| effective_offset.saturating_add(n)))
                .unwrap_or(0);
            if initial_total > 0 {
                on_progress(effective_offset, initial_total);
            }
            let mut file: File = if append_mode {
                OpenOptions::new().create(true).append(true).open(part_path)
            } else {
                OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .open(part_path)
            }
            .map_err(|err: io::Error| {
                (
                    format!("open temp download file failed: {err}"),
                    None,
                    None,
                    false,
                )
            })?;
            let copy_bounds: (u64, Option<u64>, Option<u64>) = (
                effective_offset,
                if is_chunked { None } else { expected_len },
                total_override,
            );
            let copy_res: Result<Vec<u8>, String> = if is_chunked {
                let mut chunked: HttpChunkedReader<
                    BufReader<CancelAwareStreamReader<'_, LiveHttpStream>>,
                > = HttpChunkedReader::new(reader);
                copy_stream_body(
                    &mut chunked,
                    copy_bounds,
                    Some(&mut file),
                    on_progress,
                    cancel_flag,
                )
            } else {
                copy_stream_body(
                    &mut reader,
                    copy_bounds,
                    Some(&mut file),
                    on_progress,
                    cancel_flag,
                )
            };
            drop(file);
            if let Err(err) = copy_res {
                return Err((err, None, None, false));
            }
            if let Some(expected_total) = total_override {
                let part_len: u64 = fs::metadata(part_path)
                    .map(|meta: Metadata| meta.len())
                    .unwrap_or(0);
                if part_len != expected_total {
                    return Err((
                        HTTP_ERR_CONTENT_LENGTH_MISMATCH.to_string(),
                        None,
                        None,
                        false,
                    ));
                }
            }
            let rename_res: io::Result<()> = match fs::rename(part_path, target) {
                Ok(()) => Ok(()),
                Err(first_err) => {
                    #[cfg(windows)]
                    {
                        let _: io::Result<()> = fs::remove_file(target);
                        fs::rename(part_path, target).or(Err(first_err))
                    }
                    #[cfg(not(windows))]
                    {
                        Err(first_err)
                    }
                }
            };
            rename_res.map_err(|err: io::Error| {
                let _: io::Result<()> = fs::remove_file(part_path);
                (
                    format!("commit streamed download failed: {err}"),
                    None,
                    None,
                    false,
                )
            })?;
            let final_len: u64 = fs::metadata(target)
                .map(|meta: Metadata| meta.len())
                .unwrap_or_else(|_| initial_total);
            on_progress(final_len, final_len);
            return Ok(Vec::new());
        }
        if let Some(total_len) = expected_len
            && total_len > 0
        {
            on_progress(0, total_len);
        }
        let body_bytes: Vec<u8> = if is_chunked {
            let mut chunked: HttpChunkedReader<
                BufReader<CancelAwareStreamReader<'_, LiveHttpStream>>,
            > = HttpChunkedReader::new(reader);
            copy_stream_body(
                &mut chunked,
                (0, None, None),
                None,
                on_progress,
                cancel_flag,
            )
            .map_err(|err: String| (err, None, None, false))?
        } else {
            copy_stream_body(
                &mut reader,
                (0, expected_len, expected_len),
                None,
                on_progress,
                cancel_flag,
            )
            .map_err(|err: String| (err, None, None, false))?
        };
        let final_len: u64 = body_bytes.len() as u64;
        on_progress(final_len, final_len);
        return Ok(body_bytes);
    }
    Err((HTTP_ERR_TOO_MANY_REDIRECTS.to_string(), None, None, false))
}

/// Streams an HTTP/HTTPS `GET` request directly to `dest_path` (atomically via a sibling `<dest>.part` file with HTTP `Range` resumption and bounded transient retries) or into memory, reusing the crate's TLS/socket stack, streaming through `http://` proxies (via HTTP `CONNECT` for HTTPS), and following redirects.
///
/// Falls back cleanly to [`HttpClient`] only for non-HTTP proxy schemes (such as `socks5://`) or proxies with embedded credentials.
///
/// # Arguments
///
/// - `&str` - Absolute `http://` or `https://` URL to fetch.
/// - `Option<&Path>` - Optional destination file path; when `Some`, bytes stream straight to disk and `Ok(Vec::new())` is returned.
/// - `&dyn Fn(u64, u64)` - Progress callback invoked with `(downloaded_bytes, total_bytes)`.
/// - `&AtomicBool` - Cooperative cancellation flag aborting stalled or in-flight transfers.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Empty vector when written to `dest_path`, or response bytes when `None`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stream_http_get(
    url: &str,
    dest_path: Option<&Path>,
    on_progress: &dyn Fn(u64, u64),
    cancel_flag: &AtomicBool,
) -> Result<Vec<u8>, String> {
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_download();
    let mut attempt: usize = 0;
    let mut range_reset_used: bool = false;
    loop {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(HTTP_ERR_DOWNLOAD_CANCELLED.to_string());
        }
        match stream_http_get_attempt(
            url,
            dest_path,
            on_progress,
            cancel_flag,
            policy.get_retry_after_cap_secs(),
        ) {
            Ok(bytes) => return Ok(bytes),
            Err((err_msg, status_opt, retry_after_opt, reset_range)) => {
                if cancel_flag.load(Ordering::Acquire) || err_msg == HTTP_ERR_DOWNLOAD_CANCELLED {
                    return Err(HTTP_ERR_DOWNLOAD_CANCELLED.to_string());
                }
                if reset_range && !range_reset_used {
                    range_reset_used = true;
                    continue;
                }
                let resumable_trunc: bool =
                    dest_path.is_some() && err_msg == HTTP_ERR_CONTENT_LENGTH_MISMATCH;
                let retryable: bool = resumable_trunc
                    || classify_http_failure(status_opt, &err_msg)
                        == HttpRetryDisposition::Retryable;
                if attempt >= policy.get_max_retries() || !retryable {
                    return Err(err_msg);
                }
                let delay_ms: u64 = policy.compute_backoff_ms(attempt, retry_after_opt);
                attempt = attempt.saturating_add(1);
                if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), cancel_flag) {
                    return Err(HTTP_ERR_DOWNLOAD_CANCELLED.to_string());
                }
            }
        }
    }
}
