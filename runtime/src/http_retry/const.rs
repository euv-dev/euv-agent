/// Default maximum automatic retry attempts for transient network and 408/429/5xx HTTP errors.
pub const HTTP_RETRY_DEFAULT_MAX_RETRIES: usize = 3;

/// Default maximum automatic retry attempts for binary asset and range-chunk downloads.
pub const HTTP_RETRY_DOWNLOAD_MAX_RETRIES: usize = 4;

/// Base exponential backoff delay in milliseconds before the first retry.
pub const HTTP_RETRY_BASE_BACKOFF_MS: u64 = 400;

/// Maximum exponential backoff cap in milliseconds.
pub const HTTP_RETRY_MAX_BACKOFF_MS: u64 = 15_000;

/// Cooperative cancellation polling interval in milliseconds during retry backoff sleeps.
pub const HTTP_RETRY_CANCEL_POLL_MS: u64 = 50;

/// Maximum safe `Retry-After` honor cap in seconds preventing unbounded stalls.
pub const HTTP_RETRY_AFTER_CAP_SECS: u64 = 30;

/// Maximum characters preserved when formatting extracted upstream HTTP error diagnostics.
pub const HTTP_ERROR_SNIPPET_MAX_CHARS: usize = 360;

/// Retryable upstream HTTP status codes (`408`, `429`, `500`, `502`, `503`, `504`).
pub const HTTP_RETRYABLE_STATUS_CODES: [u16; 6] = [408, 429, 500, 502, 503, 504];

/// Non-retryable client HTTP status codes that must fast-fail immediately with zero retries.
pub const HTTP_NON_RETRYABLE_STATUS_CODES: [u16; 5] = [400, 401, 403, 404, 422];

/// HTTP header name parsed for server-directed retry delays on HTTP 429/503 responses.
pub const HTTP_HEADER_RETRY_AFTER: &str = "retry-after";

/// HTTP header name inspected for expected downloaded binary byte lengths.
pub const HTTP_HEADER_CONTENT_LENGTH: &str = "content-length";

/// Lowercase transport error substrings treated as transient retryable network failures.
pub const HTTP_TRANSIENT_ERROR_MARKERS: [&str; 15] = [
    "timed out",
    "timeout",
    "connection reset",
    "connection refused",
    "connection closed",
    "connection aborted",
    "broken pipe",
    "unexpected eof",
    "early eof",
    "dns",
    "temporarily unavailable",
    "network unreachable",
    "try again",
    "failed to fetch",
    "networkerror",
];

/// Lowercase HTML document prefixes used to reject error pages disguised as binary assets.
pub const HTTP_HTML_ERROR_SIGNATURES: [&str; 6] = [
    "<!doctype html",
    "<html",
    "<head",
    "<body",
    "<title",
    "<script",
];

/// Diagnostic returned when an HTTP retry loop aborts because cancellation was signaled.
pub const HTTP_ERR_CANCELLED: &str = "HTTP request cancelled by caller";

/// Diagnostic returned when an expected response body is empty or truncated.
pub const HTTP_ERR_EMPTY_BODY: &str = "empty or truncated upstream HTTP response body";

/// Diagnostic returned when a binary download receives an HTML error page instead of asset bytes.
pub const HTTP_ERR_HTML_DISGUISED_BINARY: &str =
    "server returned HTML error page instead of binary payload";

/// Diagnostic returned when downloaded bytes do not match the server-declared `Content-Length`.
pub const HTTP_ERR_CONTENT_LENGTH_MISMATCH: &str =
    "downloaded binary truncated relative to Content-Length";

/// Diagnostic returned when a downloaded archive or model fails magic header validation.
pub const HTTP_ERR_INVALID_MAGIC_HEADER: &str =
    "downloaded binary failed archive or model magic header validation";

/// Diagnostic returned when an HTTP 4xx/5xx body is an HTML gateway error page.
pub(crate) const HTTP_ERR_HTML_UPSTREAM_SUMMARY: &str = "upstream returned HTML error page";

/// JSON key `error` inspected during structured upstream error extraction.
pub(crate) const HTTP_ERR_JKEY_ERROR: &str = "error";

/// JSON key `message` inspected during structured upstream error extraction.
pub(crate) const HTTP_ERR_JKEY_MESSAGE: &str = "message";

/// JSON key `detail` inspected during structured upstream error extraction.
pub(crate) const HTTP_ERR_JKEY_DETAIL: &str = "detail";

/// JSON key `msg` inspected during structured upstream error extraction.
pub(crate) const HTTP_ERR_JKEY_MSG: &str = "msg";

/// JSON key `error_description` inspected during structured upstream error extraction.
pub(crate) const HTTP_ERR_JKEY_ERROR_DESC: &str = "error_description";

/// Magic byte prefix identifying bzip2 archives (`BZh`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAGIC_BZIP2: &[u8] = b"BZh";

/// Magic byte prefix identifying gzip archives (`0x1F 0x8B`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAGIC_GZIP: &[u8] = &[0x1f, 0x8b];

/// Magic byte prefix identifying ZIP archives (`PK\x03\x04`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAGIC_ZIP: &[u8] = &[0x50, 0x4b, 0x03, 0x04];

/// Magic byte prefix identifying RIFF/WAVE audio payloads (`RIFF`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAGIC_RIFF: &[u8] = b"RIFF";

/// Secondary magic marker identifying WAVE payloads at byte offset 8 (`WAVE`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAGIC_WAVE: &[u8] = b"WAVE";

/// Lowercase file suffix matching `.tar.bz2` / `.bz2` archives.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_BZ2: &str = ".bz2";

/// Lowercase file suffix matching `.tar.gz` / `.tgz` / `.gz` archives.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_GZ: &str = ".gz";

/// Lowercase file suffix matching `.tgz` archives.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_TGZ: &str = ".tgz";

/// Lowercase file suffix matching `.zip` archives.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_ZIP: &str = ".zip";

/// Lowercase file suffix matching `.onnx` neural model weights.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_ONNX: &str = ".onnx";

/// Lowercase file suffix matching `.wav` PCM audio assets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_WAV: &str = ".wav";
