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

/// Exact cancellation sentinel matched by `ReleaseUpdateController` when a streaming download is cancelled.
pub const HTTP_ERR_DOWNLOAD_CANCELLED: &str = "download cancelled";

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

/// Additional platform-specific lowercase transport error substrings treated as retryable before response output starts.
pub(crate) const HTTP_EXTRA_TRANSIENT_ERROR_MARKERS: [&str; 4] =
    ["would block", "eagain", "non-blocking socket", "write zero"];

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

/// Magic byte prefix identifying GGUF quantized model checkpoints (`GGUF`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAGIC_GGUF: &[u8] = b"GGUF";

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

/// Lowercase file suffix matching `.gguf` quantized neural checkpoints.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_GGUF: &str = ".gguf";

/// Lowercase file suffix matching `.wav` PCM audio assets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXT_SUFFIX_WAV: &str = ".wav";

/// Default connect and proxy-fallback timeout in seconds for streaming HTTP GET transfers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_CONNECT_TIMEOUT_SECS: u64 = 30;

/// Default total timeout in seconds for buffered proxy-fallback HTTP GET transfers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_PROXY_TIMEOUT_SECS: u64 = 180;

/// Maximum number of HTTP 3xx redirects followed by streaming GET downloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_MAX_REDIRECTS: usize = 8;

/// Chunk size in bytes used when streaming HTTP GET responses directly to disk.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_BUF_BYTES: usize = 16_384;

/// Maximum consecutive socket read idle timeouts (`~250ms` each) before aborting a stalled stream.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_MAX_IDLE_TIMEOUTS: usize = 240;

/// Default `User-Agent` header sent by streaming HTTP GET requests (required by GitHub Releases API).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_USER_AGENT: &str = "euv-updater/1.0";

/// Lowercase header name indicating `chunked` transfer encoding.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_HEADER_TRANSFER_ENCODING: &str = "transfer-encoding";

/// Lowercase header name carrying HTTP redirect destinations.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_HEADER_LOCATION: &str = "location";

/// Lowercase header name carrying HTTP 206 byte range coordinates and total length.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_HEADER_CONTENT_RANGE: &str = "content-range";

/// Byte-unit prefix required in HTTP `Content-Range` response headers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_CONTENT_RANGE_BYTES_PREFIX: &str = "bytes ";

/// Diagnostic returned when an HTTP 206 response omits or violates `Content-Range` bounds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ERR_INVALID_CONTENT_RANGE: &str =
    "invalid HTTP 206 Content-Range response header";

/// Header name for client `User-Agent` identification.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_HEADER_USER_AGENT: &str = "User-Agent";

/// Header name for HTTP `Accept` negotiation.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_HEADER_ACCEPT: &str = "Accept";

/// Lowercase token matching `Transfer-Encoding: chunked`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ENCODING_CHUNKED: &str = "chunked";

/// Default wildcard `Accept` value for streaming binary downloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ACCEPT_ANY: &str = "*/*";

/// GitHub REST API JSON `Accept` header value.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ACCEPT_GITHUB_JSON: &str = "application/vnd.github+json";

/// GitHub REST API binary asset `Accept` header value.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ACCEPT_GITHUB_ASSET: &str = "application/octet-stream";

/// URL host marker identifying GitHub REST API endpoints.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_GITHUB_API_HOST: &str = "api.github.com";

/// URL path marker identifying GitHub REST API endpoints.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_GITHUB_API_MARKER: &str = "/repos/";

/// URL path marker identifying release metadata endpoints.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_RELEASES_MARKER: &str = "/releases";

/// URL path marker identifying direct release asset downloads (must not request API JSON).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_DOWNLOAD_MARKER: &str = "/releases/download/";

/// URL path marker identifying GitHub API release asset endpoints.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_ASSETS_MARKER: &str = "/releases/assets/";

/// Prefix identifying protocol-relative redirect `Location` targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_PROTOCOL_REL_PREFIX: &str = "//";

/// HTTPS URL scheme prefix used when resolving protocol-relative redirects.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_SCHEME_HTTPS: &str = "https";

/// HTTP URL scheme prefix used when resolving protocol-relative redirects.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_SCHEME_HTTP: &str = "http";

/// Suffix appended to temporary partial files during atomic streaming downloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_GET_PART_SUFFIX: &str = "part";

/// Lowercase header name matching `Connection: close`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ERR_TOO_MANY_REDIRECTS: &str = "HTTP GET exceeded maximum redirect depth";

/// Diagnostic returned when an HTTP 3xx response omits a `Location` header.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ERR_MISSING_REDIRECT_LOCATION: &str =
    "HTTP redirect response missing Location header";

/// Diagnostic returned when a streaming HTTP GET stalls without bytes arriving.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_ERR_STREAM_STALLED: &str = "streaming HTTP GET timed out waiting for data";
