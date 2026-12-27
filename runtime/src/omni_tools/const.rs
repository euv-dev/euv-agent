/// Maximum HTTP redirects followed by `web_fetch` and `web_search`.
#[cfg(not(target_arch = "wasm32"))]
pub const MAX_WEB_REDIRECTS: usize = 6;

/// Maximum characters returned by `git_diff` before clean truncation.
pub const MAX_GIT_DIFF_CHARS: usize = 32_000;

/// Maximum commit count allowed by `git_log`.
pub const MAX_GIT_LOG_LIMIT: usize = 100;

/// HTTP read timeout in milliseconds for web fetch and web search requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_HTTP_TIMEOUT_MS: u64 = 15_000;

/// HTTP connect timeout in milliseconds for web fetch and web search requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_HTTP_CONNECT_TIMEOUT_MS: u64 = 8_000;

/// HTTP redirect status codes handled by `web_fetch` and `web_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_HTTP_REDIRECT_STATUSES: [usize; 5] = [301, 302, 303, 307, 308];

/// HTTP `User-Agent` header name.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_HEADER_USER_AGENT: &str = "User-Agent";

/// HTTP `Accept` header name.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_HEADER_ACCEPT: &str = "Accept";

/// HTTP `User-Agent` header value for web fetch and web search requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_WEB_USER_AGENT: &str = "Mozilla/5.0 (compatible; euv-agent/0.1)";

/// HTTP `Accept` header value for web fetch and web search requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_WEB_ACCEPT: &str = "text/html,application/json,text/plain;q=0.9,*/*;q=0.8";

/// Default DuckDuckGo HTML search endpoint used when no override is provided.
pub(crate) const DEFAULT_WEB_SEARCH_ENDPOINT: &str = "https://html.duckduckgo.com/html/";

/// HTTP scheme prefix for URL validation.
pub(crate) const OMNI_HTTP_SCHEME: &str = "http://";

/// HTTPS scheme prefix for URL validation.
pub(crate) const OMNI_HTTPS_SCHEME: &str = "https://";

/// Content-Type marker identifying HTML payloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_CONTENT_TYPE_HTML: &str = "html";

/// Content-Type marker identifying JSON payloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_CONTENT_TYPE_JSON: &str = "json";

/// Session-local config folder used when `AgentRuntimeEngine::user_home()` is unset.
pub(crate) const OMNI_SESSION_CONFIG_DIR: &str = ".euv-agent";

/// Timestamp format recorded on memory entries and conversation exports.
pub(crate) const OMNI_TIMESTAMP_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

/// BM25 term-frequency saturation constant `k1`.
pub(crate) const BM25_K1: f64 = 1.5;

/// BM25 document-length normalization constant `b`.
pub(crate) const BM25_B: f64 = 0.75;

/// Diagnostic error returned when an HTTP or HTTPS URL is invalid.
pub(crate) const ERR_OMNI_INVALID_URL: &str =
    "URL must start with http:// or https:// without whitespace";

/// Diagnostic error returned when HTTP redirects loop or exceed [`MAX_WEB_REDIRECTS`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_OMNI_TOO_MANY_REDIRECTS: &str =
    "HTTP redirect limit exceeded or redirect loop detected";

/// Diagnostic error returned when a search query is empty.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_OMNI_EMPTY_QUERY: &str = "search query must not be empty";

/// Diagnostic error returned on WebAssembly for unsupported native capabilities.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_OMNI_WASM_UNSUPPORTED: &str = "this omni tool is unavailable on WebAssembly";

/// Diagnostic error returned when clipboard access is unsupported on the current target OS.
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub(crate) const ERR_CLIPBOARD_UNSUPPORTED: &str =
    "OS clipboard access is unavailable on this platform";

/// Diagnostic error returned when a memory key or content field is empty.
pub(crate) const ERR_MEMORY_EMPTY_INPUT: &str = "memory key and content must not be empty";

/// Diagnostic error returned when the memory lock cannot be acquired.
pub(crate) const ERR_MEMORY_LOCK_UNAVAILABLE: &str = "memory store lock is currently unavailable";

/// Diagnostic error returned when deleting or moving a forbidden path (workspace root or `.git`).
pub(crate) const ERR_OMNI_FORBIDDEN_PATH: &str =
    "path is empty, forbidden, or points outside workspace";

/// Diagnostic error returned when `delete_file` targets a directory instead of a file.
pub(crate) const ERR_OMNI_DELETE_NOT_FILE: &str =
    "delete_file only deletes regular files, not directories";

/// Diagnostic error returned when `move_file` source path does not exist.
pub(crate) const ERR_OMNI_MOVE_SOURCE_MISSING: &str = "source path does not exist";

/// Diagnostic error returned when an image file header cannot be recognized.
pub(crate) const ERR_IMAGE_UNRECOGNIZED: &str =
    "unrecognized or corrupted PNG/JPEG/GIF/WebP image header";

/// Diagnostic error returned when a mutating file tool is blocked in ReadOnly or Plan mode.
pub(crate) const ERR_OMNI_READ_ONLY_DENIED: &str =
    "mutating file operation blocked in ReadOnly/Plan mode";

/// Diagnostic error returned when an outbound HTTP omni tool is blocked by a `DenyAll` sandbox network policy.
pub(crate) const ERR_OMNI_NETWORK_DENIED: &str = "network egress is denied by sandbox policy";

/// Diagnostic error returned when an outbound HTTP omni tool URL lacks a verifiable host under a restricted sandbox network policy.
pub(crate) const ERR_OMNI_NETWORK_HOST_MISSING: &str =
    "target URL host could not be verified under sandbox network policy";

/// Protected Git metadata directory segment rejected by workspace file delete/move tools.
pub(crate) const GIT_META_DIR_NAME: &str = ".git";

/// Executable name for Git CLI invocations.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_CMD: &str = "git";

/// Direct macOS Git binary locations checked before `/usr/bin/git` to bypass the slow `xcrun` cache shim inside Seatbelt.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const OMNI_MACOS_DIRECT_GIT_PATHS: [&str; 4] = [
    "/opt/homebrew/bin/git",
    "/usr/local/bin/git",
    "/Library/Developer/CommandLineTools/usr/bin/git",
    "/Applications/Xcode.app/Contents/Developer/usr/bin/git",
];

/// Git `status` subcommand.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_STATUS: &str = "status";

/// Git porcelain v1 output flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_PORCELAIN: &str = "--porcelain=v1";

/// Git branch header flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_BRANCH: &str = "-b";

/// Git `diff` subcommand.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_DIFF: &str = "diff";

/// Git staged diff flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_CACHED: &str = "--cached";

/// Git path separator flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_SEP: &str = "--";

/// Git `log` subcommand.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_LOG: &str = "log";

/// Git log count flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_COUNT: &str = "-n";

/// Git structured pretty format using ASCII unit separator `0x1f`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_LOG_PRETTY: &str = "--pretty=format:%H%x1f%h%x1f%an%x1f%aI%x1f%s";

/// Git status branch prefix in `--porcelain=v1 -b` output.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_BRANCH_PREFIX: &str = "## ";

/// macOS clipboard paste binary name.
#[cfg(target_os = "macos")]
pub(crate) const CMD_PBPASTE: &str = "pbpaste";

/// macOS clipboard copy binary name.
#[cfg(target_os = "macos")]
pub(crate) const CMD_PBCOPY: &str = "pbcopy";

/// macOS AppleScript runner binary name.
#[cfg(target_os = "macos")]
pub(crate) const CMD_OSASCRIPT: &str = "osascript";

/// macOS AppleScript inline expression flag.
#[cfg(target_os = "macos")]
pub(crate) const ARG_OSASCRIPT_E: &str = "-e";

/// Linux Wayland clipboard paste binary name.
#[cfg(target_os = "linux")]
pub(crate) const CMD_WL_PASTE: &str = "wl-paste";

/// Linux Wayland clipboard copy binary name.
#[cfg(target_os = "linux")]
pub(crate) const CMD_WL_COPY: &str = "wl-copy";

/// Linux X11 clipboard utility binary name.
#[cfg(target_os = "linux")]
pub(crate) const CMD_XCLIP: &str = "xclip";

/// Linux `xclip` selection flag.
#[cfg(target_os = "linux")]
pub(crate) const ARG_XCLIP_SELECTION: &str = "-selection";

/// Linux `xclip` clipboard selection target.
#[cfg(target_os = "linux")]
pub(crate) const ARG_XCLIP_CLIPBOARD: &str = "clipboard";

/// Linux `xclip` output flag.
#[cfg(target_os = "linux")]
pub(crate) const ARG_XCLIP_OUT: &str = "-o";

/// Linux `xclip` input flag.
#[cfg(target_os = "linux")]
pub(crate) const ARG_XCLIP_IN: &str = "-i";

/// Linux `xsel` X11 clipboard utility fallback binary name.
#[cfg(target_os = "linux")]
pub(crate) const CMD_XSEL: &str = "xsel";

/// Linux `xsel` clipboard selection flag.
#[cfg(target_os = "linux")]
pub(crate) const ARG_XSEL_CLIPBOARD: &str = "--clipboard";

/// Linux `xsel` output flag.
#[cfg(target_os = "linux")]
pub(crate) const ARG_XSEL_OUT: &str = "--output";

/// Linux `xsel` input flag.
#[cfg(target_os = "linux")]
pub(crate) const ARG_XSEL_IN: &str = "--input";

/// Linux desktop notification binary name.
#[cfg(target_os = "linux")]
pub(crate) const CMD_NOTIFY_SEND: &str = "notify-send";

/// Windows PowerShell binary name.
#[cfg(target_os = "windows")]
pub(crate) const CMD_POWERSHELL: &str = "powershell";

/// Windows PowerShell no-profile flag.
#[cfg(target_os = "windows")]
pub(crate) const ARG_PS_NO_PROFILE: &str = "-NoProfile";

/// Windows PowerShell command flag.
#[cfg(target_os = "windows")]
pub(crate) const ARG_PS_COMMAND: &str = "-Command";

/// Windows PowerShell clipboard read cmdlet.
#[cfg(target_os = "windows")]
pub(crate) const PS_GET_CLIPBOARD: &str = "Get-Clipboard";

/// Windows PowerShell clipboard write pipeline reading from stdin.
#[cfg(target_os = "windows")]
pub(crate) const PS_SET_CLIPBOARD: &str = "$input | Set-Clipboard";

/// PNG 8-byte file magic signature.
pub(crate) const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// PNG IHDR chunk four-byte tag.
pub(crate) const PNG_IHDR_TAG: [u8; 4] = *b"IHDR";

/// GIF87a header magic bytes.
pub(crate) const GIF87A_MAGIC: [u8; 6] = *b"GIF87a";

/// GIF89a header magic bytes.
pub(crate) const GIF89A_MAGIC: [u8; 6] = *b"GIF89a";

/// RIFF container magic bytes for WebP.
pub(crate) const RIFF_MAGIC: [u8; 4] = *b"RIFF";

/// WEBP four-byte container marker.
pub(crate) const WEBP_MAGIC: [u8; 4] = *b"WEBP";

/// WebP lossy VP8 chunk tag.
pub(crate) const WEBP_CHUNK_VP8: [u8; 4] = *b"VP8 ";

/// WebP lossless VP8L chunk tag.
pub(crate) const WEBP_CHUNK_VP8L: [u8; 4] = *b"VP8L";

/// WebP extended VP8X chunk tag.
pub(crate) const WEBP_CHUNK_VP8X: [u8; 4] = *b"VP8X";

/// Standard RFC 4648 base64 encoding alphabet.
pub(crate) const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// HTML tags whose entire inner subtree is stripped during Markdown extraction.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_STRIP_BLOCKS: [&str; 4] = ["script", "style", "noscript", "svg"];

/// HTML comment opening delimiter.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_COMMENT_OPEN: &str = "<!--";

/// HTML comment closing delimiter.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_COMMENT_CLOSE: &str = "-->";

/// HTML `<title` opening marker.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_TITLE_OPEN: &str = "<title";

/// HTML `</title>` closing marker.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_TITLE_CLOSE: &str = "</title>";

/// HTML `<a` anchor tag prefix.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ANCHOR_OPEN: &str = "<a";

/// HTML `</a>` closing tag marker.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ANCHOR_CLOSE: &str = "</a>";

/// HTML `href=` attribute prefix.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ATTR_HREF: &str = "href=";

/// DuckDuckGo search result anchor class marker.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DDG_RESULT_ANCHOR_CLASS: &str = "result__a";

/// DuckDuckGo search result snippet class marker.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DDG_RESULT_SNIPPET_CLASS: &str = "result__snippet";

/// DuckDuckGo outbound redirect query parameter key.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DDG_UDDG_PARAM: &str = "uddg=";

/// Default export heading fallback when conversation title is blank.
#[cfg(test)]
pub(crate) const DEFAULT_EXPORT_TITLE: &str = "Conversation Export";

/// JSON schema field key `"type"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_TYPE: &str = "type";

/// JSON schema field key `"function"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_FUNCTION: &str = "function";

/// JSON schema field key `"name"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_NAME: &str = "name";

/// JSON schema field key `"description"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_DESCRIPTION: &str = "description";

/// JSON schema field key `"parameters"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_PARAMETERS: &str = "parameters";

/// JSON schema field key `"properties"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_PROPERTIES: &str = "properties";

/// JSON schema field key `"required"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_REQUIRED: &str = "required";

/// JSON schema field key `"items"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JKEY_ITEMS: &str = "items";

/// JSON schema type `"object"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JVAL_OBJECT: &str = "object";

/// JSON schema type `"function"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JVAL_FUNCTION: &str = "function";

/// JSON schema type `"string"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JVAL_STRING: &str = "string";

/// JSON schema type `"integer"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JVAL_INTEGER: &str = "integer";

/// JSON schema type `"boolean"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JVAL_BOOLEAN: &str = "boolean";

/// JSON schema type `"array"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JVAL_ARRAY: &str = "array";

/// Common JSON result key `"ok"`.
pub(crate) const OMNI_KEY_OK: &str = "ok";

/// Common JSON result key `"error"`.
pub(crate) const OMNI_KEY_ERROR: &str = "error";

/// Common JSON argument/result key `"url"`.
pub(crate) const OMNI_KEY_URL: &str = "url";

/// Common JSON argument/result key `"query"`.
pub(crate) const OMNI_KEY_QUERY: &str = "query";

/// Common JSON argument key `"max_chars"`.
pub(crate) const OMNI_KEY_MAX_CHARS: &str = "max_chars";

/// Common JSON argument key `"max_results"`.
pub(crate) const OMNI_KEY_MAX_RESULTS: &str = "max_results";

/// Common JSON argument key `"endpoint"`.
pub(crate) const OMNI_KEY_ENDPOINT: &str = "endpoint";

/// Common JSON argument key `"path"`.
pub(crate) const OMNI_KEY_PATH: &str = "path";

/// Common JSON argument key `"staged"`.
pub(crate) const OMNI_KEY_STAGED: &str = "staged";

/// Common JSON argument key `"limit"`.
pub(crate) const OMNI_KEY_LIMIT: &str = "limit";

/// Common JSON argument key `"from"`.
pub(crate) const OMNI_KEY_FROM: &str = "from";

/// Common JSON argument key `"to"`.
pub(crate) const OMNI_KEY_TO: &str = "to";

/// Common JSON argument key `"include_base64"`.
pub(crate) const OMNI_KEY_INCLUDE_BASE64: &str = "include_base64";

/// Common JSON argument key `"key"`.
pub(crate) const OMNI_KEY_KEY: &str = "key";

/// Common JSON argument key `"content"`.
pub(crate) const OMNI_KEY_CONTENT: &str = "content";

/// Common JSON argument key `"tags"`.
pub(crate) const OMNI_KEY_TAGS: &str = "tags";

/// Common JSON argument key `"id_or_key"`.
pub(crate) const OMNI_KEY_ID_OR_KEY: &str = "id_or_key";

/// Common JSON argument key `"text"`.
pub(crate) const OMNI_KEY_TEXT: &str = "text";

/// Common JSON argument key `"title"`.
pub(crate) const OMNI_KEY_TITLE: &str = "title";

/// Common JSON argument key `"body"`.
pub(crate) const OMNI_KEY_BODY: &str = "body";

/// Common JSON result key `"results"`.
pub(crate) const OMNI_KEY_RESULTS: &str = "results";

/// Common JSON result key `"hits"`.
pub(crate) const OMNI_KEY_HITS: &str = "hits";

/// Common JSON result key `"snippet"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_KEY_SNIPPET: &str = "snippet";

/// Common JSON result key `"diff"`.
pub(crate) const OMNI_KEY_DIFF: &str = "diff";

/// Common JSON result key `"commits"`.
pub(crate) const OMNI_KEY_COMMITS: &str = "commits";

/// Common JSON result key `"deleted"`.
pub(crate) const OMNI_KEY_DELETED: &str = "deleted";

/// Common JSON result key `"moved"`.
pub(crate) const OMNI_KEY_MOVED: &str = "moved";

/// Common JSON result key `"entry"`.
pub(crate) const OMNI_KEY_ENTRY: &str = "entry";

/// Common JSON result key `"sent"`.
pub(crate) const OMNI_KEY_SENT: &str = "sent";

/// Common JSON export key `"exported_at"`.
#[cfg(test)]
pub(crate) const OMNI_KEY_EXPORTED_AT: &str = "exported_at";

/// Common JSON export key `"message_count"`.
#[cfg(test)]
pub(crate) const OMNI_KEY_MESSAGE_COUNT: &str = "message_count";

/// Common JSON export key `"messages"`.
#[cfg(test)]
pub(crate) const OMNI_KEY_MESSAGES: &str = "messages";

/// Fallback JSON object literal returned when serialization fails.
pub(crate) const OMNI_EMPTY_JSON_OBJ: &str = "{}";

/// Tool description for `web_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_WEB_SEARCH: &str =
    "Search the web and return structured titles, URLs, and snippets.";

/// Tool description for `web_fetch`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_WEB_FETCH: &str =
    "Fetch an http(s) webpage following redirects and convert HTML to clean readable Markdown.";

/// Tool description for `git_status`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_GIT_STATUS: &str =
    "Inspect structured read-only Git branch and working tree status for the active workspace.";

/// Tool description for `git_diff`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_GIT_DIFF: &str =
    "Inspect structured read-only Git unified diff for the active workspace or a specific path.";

/// Tool description for `git_log`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_GIT_LOG: &str =
    "Inspect recent read-only Git commits (hash, author, date, subject) in the active workspace.";

/// Tool description for `delete_file`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_DELETE_FILE: &str =
    "Delete a regular file strictly inside the active workspace (rejects path traversal and .git).";

/// Tool description for `move_file`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_MOVE_FILE: &str =
    "Move or rename a file strictly inside the active workspace (rejects path traversal and .git).";

/// Tool description for `inspect_image`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_INSPECT_IMAGE: &str = "Read PNG/JPEG/GIF/WebP binary headers (dimensions, MIME, byte size) and optional bounded base64 data URI.";

/// Tool description for `memory_save`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_MEMORY_SAVE: &str =
    "Persist a cross-session long-term memory entry keyed by semantic key with optional tags.";

/// Tool description for `memory_search`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_MEMORY_SEARCH: &str =
    "Search cross-session long-term memories ranked by BM25 keyword relevance.";

/// Tool description for `memory_delete`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_MEMORY_DELETE: &str =
    "Delete a persisted cross-session long-term memory entry by ID or key.";

/// Tool description for `clipboard_read`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_CLIPBOARD_READ: &str =
    "Read UTF-8 text currently stored in the host operating system clipboard.";

/// Tool description for `clipboard_write`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_CLIPBOARD_WRITE: &str =
    "Write UTF-8 text into the host operating system clipboard.";

/// Tool description for `send_notification`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_SEND_NOTIFICATION: &str =
    "Send a native desktop notification with a title and body message.";

/// Parameter description for `query`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_QUERY: &str = "Search query string.";

/// Parameter description for `max_results`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_MAX_RESULTS: &str = "Maximum number of search results (default 8).";

/// Parameter description for `endpoint`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_ENDPOINT: &str =
    "Optional custom search HTTP(S) endpoint URL override.";

/// Parameter description for `url`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_URL: &str = "Target http:// or https:// URL to fetch.";

/// Parameter description for `max_chars`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_MAX_CHARS: &str = "Maximum output characters (default 16000).";

/// Parameter description for `path`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_PATH: &str = "Workspace-relative file path.";

/// Parameter description for `staged`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_STAGED: &str = "When true, inspect staged (--cached) changes.";

/// Parameter description for `limit`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_LIMIT: &str = "Maximum number of items to return.";

/// Parameter description for `from`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_FROM: &str = "Workspace-relative source path.";

/// Parameter description for `to`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_TO: &str = "Workspace-relative destination path.";

/// Parameter description for `include_base64`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_INCLUDE_BASE64: &str =
    "When true, include bounded data:<mime>;base64,... URI for multimodal vision.";

/// Parameter description for `key`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_KEY: &str = "Unique semantic key for the memory entry.";

/// Parameter description for `content`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_CONTENT: &str = "Long-term memory text body to store.";

/// Parameter description for `tags`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_TAGS: &str = "Optional list of string tags for retrieval.";

/// Parameter description for `id_or_key`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_ID_OR_KEY: &str = "Memory entry ID or key to delete.";

/// Parameter description for `text`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_TEXT: &str = "UTF-8 text to write to the clipboard.";

/// Parameter description for `title`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_TITLE: &str = "Notification title text.";

/// Parameter description for `body`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_BODY: &str = "Notification body message text.";

/// HTML entity `&amp;`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ENT_AMP: &str = "&amp;";

/// HTML entity `&lt;`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ENT_LT: &str = "&lt;";

/// HTML entity `&gt;`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ENT_GT: &str = "&gt;";

/// HTML entity `&quot;`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ENT_QUOT: &str = "&quot;";

/// HTML entity `&apos;`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ENT_APOS: &str = "&apos;";

/// HTML entity `&nbsp;`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ENT_NBSP: &str = "&nbsp;";

/// HTML entity `&#39;`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ENT_SQ: &str = "&#39;";

/// HTML doctype prefix used when sniffing HTML responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_DOCTYPE_MARKER: &str = "<!doctype";

/// HTML root tag prefix used when sniffing HTML responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_ROOT_MARKER: &str = "<html";

/// Block-level HTML tag names normalized into newline boundaries during Markdown conversion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_BLOCK_TAGS: [&str; 12] = [
    "p",
    "div",
    "section",
    "article",
    "main",
    "header",
    "footer",
    "blockquote",
    "table",
    "tr",
    "pre",
    "br",
];

/// Data URI scheme prefix for inline base64 image payloads.
pub(crate) const DATA_URI_PREFIX: &str = "data:";

/// Data URI base64 separator.
pub(crate) const DATA_URI_BASE64_SEP: &str = ";base64,";

/// Alternate JSON search result URL field key `"link"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SEARCH_KEY_LINK: &str = "link";

/// Alternate JSON search result snippet field key `"description"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SEARCH_KEY_DESCRIPTION: &str = "description";

/// Truncation suffix appended when `git_diff` output exceeds [`MAX_GIT_DIFF_CHARS`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GIT_DIFF_TRUNCATED_NOTE: &str = "\n... [diff truncated]";

/// Markdown collapsible thinking block opening wrapper used in conversation exports.
#[cfg(test)]
pub(crate) const EXPORT_THINKING_OPEN: &str = "<details>\n<summary>Thinking</summary>\n\n";

/// Markdown collapsible thinking block closing wrapper used in conversation exports.
#[cfg(test)]
pub(crate) const EXPORT_THINKING_CLOSE: &str = "\n\n</details>\n\n";

/// Markdown horizontal rule separator between exported messages.
#[cfg(test)]
pub(crate) const EXPORT_SEPARATOR: &str = "\n---\n\n";

/// Fallback author label when an exported message has an empty author string.
#[cfg(test)]
pub(crate) const EXPORT_FALLBACK_AUTHOR: &str = "Unknown";

/// Tool key `"permission_denied"` for read-only mode denials.
pub(crate) const OMNI_ERR_CODE_DENIED: &str = "permission_denied";

/// JSON key `"code"` on structured tool error payloads.
pub(crate) const OMNI_KEY_CODE: &str = "code";

/// Unreserved punctuation bytes exempt from query percent-encoding.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const URL_UNRESERVED_PUNCT: &[u8] = b"-_.~";

/// Valid tag-name boundary bytes following an opening HTML tag prefix.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTML_TAG_BOUNDARY_BYTES: &[u8] = b">/ \t\r\n";

/// Maximum directory entries visited during a single `glob_files` scan inside a project workspace.
pub(crate) const GLOB_MAX_VISITED_ENTRIES: usize = 20_000;

/// Reduced entry visit budget enforced when `glob_files` scans an un-scoped user home or filesystem root.
pub(crate) const GLOB_HOME_MAX_VISITED_ENTRIES: usize = 2_000;

/// Maximum directory recursion depth during a normal project `glob_files` scan.
pub(crate) const GLOB_MAX_DEPTH: usize = 16;

/// Reduced recursion depth enforced when `glob_files` scans an un-scoped user home or filesystem root.
pub(crate) const GLOB_HOME_MAX_DEPTH: usize = 3;

/// Blocked cloud metadata and internal SSRF hostnames rejected by `http_request_call`.
pub(crate) const SSRF_BLOCKED_HOSTS: [&str; 4] = [
    "metadata.google.internal",
    "metadata.azure.com",
    "metadata.internal",
    "metadata",
];

/// Supported HTTP method literal `GET`.
pub(crate) const OMNI_HTTP_METHOD_GET: &str = "GET";

/// Supported HTTP method literal `POST`.
pub(crate) const OMNI_HTTP_METHOD_POST: &str = "POST";

/// Supported HTTP method literal `PUT`.
pub(crate) const OMNI_HTTP_METHOD_PUT: &str = "PUT";

/// Supported HTTP method literal `DELETE`.
pub(crate) const OMNI_HTTP_METHOD_DELETE: &str = "DELETE";

/// JSON key `pattern` for `glob_files`.
pub(crate) const OMNI_KEY_PATTERN: &str = "pattern";

/// JSON key `files` returned by `glob_files`.
pub(crate) const OMNI_KEY_FILES: &str = "files";

/// JSON key `count` returned by `glob_files`.
pub(crate) const OMNI_KEY_COUNT: &str = "count";

/// JSON key `truncated` returned by `glob_files` and `http_request_call`.
pub(crate) const OMNI_KEY_TRUNCATED: &str = "truncated";

/// JSON key `method` for `http_request_call`.
pub(crate) const OMNI_KEY_METHOD: &str = "method";

/// JSON key `headers` for `http_request_call`.
pub(crate) const OMNI_KEY_HEADERS: &str = "headers";

/// JSON key `status` returned by `http_request_call`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_KEY_STATUS: &str = "status";

/// JSON key `rate` for `speak_text`.
pub(crate) const OMNI_KEY_RATE: &str = "rate";

/// JSON key `model_id` returned by `speak_text`.
pub(crate) const OMNI_KEY_MODEL_ID: &str = "model_id";

/// JSON key `spoken` returned by `speak_text`.
pub(crate) const OMNI_KEY_SPOKEN: &str = "spoken";

/// JSON key `text_chars` returned by `speak_text`.
pub(crate) const OMNI_KEY_TEXT_CHARS: &str = "text_chars";

/// JSON schema type literal `number`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_JVAL_NUMBER: &str = "number";

/// Tool description for `glob_files`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_GLOB_FILES: &str =
    "Find workspace files matching a bounded glob pattern supporting *, **, and ?.";

/// Tool description for `http_request_call`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_HTTP_REQUEST_CALL: &str = "Execute a structured HTTP GET, POST, PUT, or DELETE request with optional headers and JSON/text body under SSRF and permission guards.";

/// Tool description for `speak_text`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_SPEAK_TEXT: &str =
    "Synthesize and speak text aloud via the active warm Taiwanese Breeze2 TTS engine.";

/// Parameter description for `glob_files.pattern`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_GLOB_PATTERN: &str =
    "Glob pattern supporting *, **, and ? (for example '**/*.rs' or 'src/???.rs').";

/// Parameter description for `http_request_call.method`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_HTTP_METHOD: &str = "HTTP method: GET, POST, PUT, or DELETE.";

/// Parameter description for `http_request_call.headers`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_HTTP_HEADERS: &str =
    "Optional map of HTTP request header key-value strings.";

/// Parameter description for `http_request_call.body`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_HTTP_BODY: &str =
    "Optional JSON object/array or plain text request body for POST/PUT/DELETE.";

/// Parameter description for `speak_text.text`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_SPEAK_TEXT: &str = "Plain text to synthesize and speak aloud.";

/// Parameter description for `speak_text.rate`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_SPEAK_RATE: &str =
    "Optional speech rate multiplier (0.5 to 2.0, default 1.0).";

/// Error returned when `glob_files` receives an empty glob pattern.
pub(crate) const ERR_GLOB_EMPTY_PATTERN: &str = "glob pattern must not be empty";

/// Error returned when `glob_files` subdirectory escapes workspace root.
pub(crate) const ERR_GLOB_PATH_ESCAPE: &str = "glob subdirectory points outside workspace";

/// Error returned when `http_request_call` targets a blocked SSRF or private network host.
pub(crate) const ERR_HTTP_SSRF_BLOCKED: &str =
    "target host is blocked by SSRF private-network and metadata protection";

/// Error returned when `http_request_call` receives an unsupported HTTP method.
pub(crate) const ERR_HTTP_UNSUPPORTED_METHOD: &str =
    "unsupported HTTP method; expected GET, POST, PUT, or DELETE";

/// Error returned when `http_request_call` attempts a mutating request in `PlanReadOnly` mode.
pub(crate) const ERR_HTTP_READ_ONLY_DENIED: &str =
    "mutating HTTP requests (POST/PUT/DELETE) are blocked in PlanReadOnly mode";

/// Error returned when `speak_text` receives empty text.
pub(crate) const ERR_SPEAK_EMPTY_TEXT: &str = "speak_text requires non-empty text";

/// JSON key `edits` for `multi_edit_file`.
pub(crate) const OMNI_KEY_EDITS: &str = "edits";

/// JSON key `old_text` for `multi_edit_file`.
pub(crate) const OMNI_KEY_OLD_TEXT: &str = "old_text";

/// JSON key `new_text` for `multi_edit_file`.
pub(crate) const OMNI_KEY_NEW_TEXT: &str = "new_text";

/// JSON key `replace_all` for `multi_edit_file`.
pub(crate) const OMNI_KEY_REPLACE_ALL: &str = "replace_all";

/// JSON key `applied_edits` returned by `multi_edit_file`.
pub(crate) const OMNI_KEY_APPLIED_EDITS: &str = "applied_edits";

/// JSON key `total_replacements` returned by `multi_edit_file`.
pub(crate) const OMNI_KEY_TOTAL_REPLACEMENTS: &str = "total_replacements";

/// JSON key `bytes_written` returned by `multi_edit_file`.
pub(crate) const OMNI_KEY_BYTES_WRITTEN: &str = "bytes_written";

/// JSON key `patch` for `apply_patch`.
pub(crate) const OMNI_KEY_PATCH: &str = "patch";

/// JSON key `files_added` returned by `apply_patch`.
pub(crate) const OMNI_KEY_FILES_ADDED: &str = "files_added";

/// JSON key `files_updated` returned by `apply_patch`.
pub(crate) const OMNI_KEY_FILES_UPDATED: &str = "files_updated";

/// JSON key `files_deleted` returned by `apply_patch`.
pub(crate) const OMNI_KEY_FILES_DELETED: &str = "files_deleted";

/// JSON key `start_line` for `batch_read_files`.
pub(crate) const OMNI_KEY_START_LINE: &str = "start_line";

/// JSON key `end_line` for `batch_read_files`.
pub(crate) const OMNI_KEY_END_LINE: &str = "end_line";

/// JSON key `total_lines` returned by `batch_read_files`.
pub(crate) const OMNI_KEY_TOTAL_LINES: &str = "total_lines";

/// JSON key `max_items` for `file_outline`.
pub(crate) const OMNI_KEY_MAX_ITEMS: &str = "max_items";

/// JSON key `items` returned by `file_outline`.
pub(crate) const OMNI_KEY_ITEMS: &str = "items";

/// JSON key `exists` returned by `file_stat`.
pub(crate) const OMNI_KEY_EXISTS: &str = "exists";

/// JSON key `is_file` returned by `file_stat`.
pub(crate) const OMNI_KEY_IS_FILE: &str = "is_file";

/// JSON key `is_dir` returned by `file_stat`.
pub(crate) const OMNI_KEY_IS_DIR: &str = "is_dir";

/// JSON key `byte_len` returned by `file_stat`.
pub(crate) const OMNI_KEY_BYTE_LEN: &str = "byte_len";

/// JSON key `line_count` returned by `file_stat`.
pub(crate) const OMNI_KEY_LINE_COUNT: &str = "line_count";

/// JSON key `is_binary` returned by `file_stat`.
pub(crate) const OMNI_KEY_IS_BINARY: &str = "is_binary";

/// JSON key `language` returned by `file_stat`.
pub(crate) const OMNI_KEY_LANGUAGE: &str = "language";

/// JSON key `readonly` returned by `file_stat`.
pub(crate) const OMNI_KEY_READONLY: &str = "readonly";

/// JSON key `modified_unix_secs` returned by `file_stat`.
pub(crate) const OMNI_KEY_MODIFIED_UNIX_SECS: &str = "modified_unix_secs";

/// JSON key `created` returned by `create_directory`.
pub(crate) const OMNI_KEY_CREATED: &str = "created";

/// JSON key `copied_bytes` returned by `copy_file`.
pub(crate) const OMNI_KEY_COPIED_BYTES: &str = "copied_bytes";

/// JSON key `overwrite` for `copy_file`.
pub(crate) const OMNI_KEY_OVERWRITE: &str = "overwrite";

/// JSON key `current` returned by `git_branch`.
pub(crate) const OMNI_KEY_CURRENT: &str = "current";

/// JSON key `branches` returned by `git_branch`.
pub(crate) const OMNI_KEY_BRANCHES: &str = "branches";

/// JSON key `rev` for `git_show`.
pub(crate) const OMNI_KEY_REV: &str = "rev";

/// JSON key `output` returned by `git_show`.
pub(crate) const OMNI_KEY_OUTPUT: &str = "output";

/// JSON key `question` for `ask_user_question`.
pub(crate) const OMNI_KEY_QUESTION: &str = "question";

/// JSON key `options` for `ask_user_question`.
pub(crate) const OMNI_KEY_OPTIONS: &str = "options";

/// JSON key `multi_select` for `ask_user_question`.
pub(crate) const OMNI_KEY_MULTI_SELECT: &str = "multi_select";

/// JSON key `awaiting_user_input` returned by `ask_user_question`.
pub(crate) const OMNI_KEY_AWAITING_USER_INPUT: &str = "awaiting_user_input";

/// JSON key `scope_warning` returned by `glob_files` on broad home-root scans.
pub(crate) const OMNI_KEY_SCOPE_WARNING: &str = "scope_warning";

/// Internal operation tag representing a file addition in `apply_patch`.
pub(crate) const PATCH_OP_ADD: u8 = 0;

/// Internal operation tag representing a file update in `apply_patch`.
pub(crate) const PATCH_OP_UPDATE: u8 = 1;

/// Internal operation tag representing a file deletion in `apply_patch`.
pub(crate) const PATCH_OP_DELETE: u8 = 2;

/// Codex patch directive prefix used to detect directive boundaries during parsing.
pub(crate) const PATCH_CODEX_DIRECTIVE_PREFIX: &str = "*** ";

/// Codex patch envelope opening marker.
pub(crate) const PATCH_BEGIN_MARKER: &str = "*** Begin Patch";

/// Codex patch envelope closing marker.
pub(crate) const PATCH_END_MARKER: &str = "*** End Patch";

/// Codex patch directive adding a new workspace file.
pub(crate) const PATCH_ADD_FILE_PREFIX: &str = "*** Add File:";

/// Codex patch directive updating an existing workspace file.
pub(crate) const PATCH_UPDATE_FILE_PREFIX: &str = "*** Update File:";

/// Codex patch directive deleting an existing workspace file.
pub(crate) const PATCH_DELETE_FILE_PREFIX: &str = "*** Delete File:";

/// Codex patch trailing EOF marker line.
pub(crate) const PATCH_END_OF_FILE_MARKER: &str = "*** End of File";

/// Unified diff source-file header prefix.
pub(crate) const PATCH_UNIFIED_OLD_PREFIX: &str = "--- ";

/// Unified diff destination-file header prefix.
pub(crate) const PATCH_UNIFIED_NEW_PREFIX: &str = "+++ ";

/// Unified diff and Codex patch hunk header prefix.
pub(crate) const PATCH_UNIFIED_HUNK_PREFIX: &str = "@@";

/// Unified diff null device marker indicating file creation or deletion.
pub(crate) const PATCH_DEV_NULL: &str = "/dev/null";

/// Unified diff no-newline marker line ignored during hunk parsing.
pub(crate) const PATCH_NO_NEWLINE_MARKER: &str = "\\ No newline at end of file";

/// Git `branch` subcommand.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_BRANCH_CMD: &str = "branch";

/// Git branch list flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_LIST: &str = "--list";

/// Git disable-color flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_NO_COLOR: &str = "--no-color";

/// Git `show` subcommand.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_SHOW: &str = "show";

/// Git show diffstat flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_STAT: &str = "--stat";

/// Git show patch flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_PATCH: &str = "--patch";

/// Default Git revision inspected by `git_show` when omitted.
pub(crate) const OMNI_GIT_DEFAULT_REV: &str = "HEAD";

/// Truncation suffix appended when `git_show` output exceeds [`MAX_GIT_DIFF_CHARS`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GIT_SHOW_TRUNCATED_NOTE: &str = "\n... [git show output truncated]";

/// Error returned when `multi_edit_file` receives an empty `edits` array.
pub(crate) const ERR_MULTI_EDIT_EMPTY: &str = "multi_edit_file requires a non-empty edits array";

/// Error returned when an item in `multi_edit_file.edits` omits `old_text`.
pub(crate) const ERR_MULTI_EDIT_EMPTY_OLD: &str =
    "each edit item requires a non-empty old_text string";

/// Error returned when `multi_edit_file` targets a non-existent file.
pub(crate) const ERR_MULTI_EDIT_MISSING_FILE: &str =
    "target file does not exist for multi_edit_file";

/// Error returned when `apply_patch` receives an empty patch string.
pub(crate) const ERR_PATCH_EMPTY: &str = "patch text must not be empty";

/// Error returned when `apply_patch` parses zero valid file operations.
pub(crate) const ERR_PATCH_NO_OPS: &str = "patch contains no recognized file operations";

/// Error returned when a patch hunk does not match target file content.
pub(crate) const ERR_PATCH_HUNK_MISMATCH: &str =
    "patch hunk context did not match target file contents";

/// Error returned when `apply_patch` targets a missing file for update or delete.
pub(crate) const ERR_PATCH_TARGET_MISSING: &str = "patch target file does not exist";

/// Error returned when `batch_read_files` receives an empty `files` array.
pub(crate) const ERR_BATCH_READ_EMPTY: &str = "batch_read_files requires a non-empty files array";

/// Error returned when `copy_file` source path does not exist.
pub(crate) const ERR_COPY_SOURCE_MISSING: &str = "copy_file source file does not exist";

/// Error returned when `copy_file` source path points to a directory.
pub(crate) const ERR_COPY_SOURCE_IS_DIR: &str =
    "copy_file only copies regular files, not directories";

/// Error returned when `copy_file` destination exists without `overwrite: true`.
pub(crate) const ERR_COPY_DEST_EXISTS: &str =
    "copy_file destination already exists; pass overwrite: true to replace";

/// Error returned when `git_show` receives a malformed or flag-like revision argument.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_GIT_INVALID_REV: &str =
    "git_show revision must be a non-empty ref without whitespace or leading dash";

/// Error returned when `ask_user_question` receives an empty question.
pub(crate) const ERR_ASK_USER_EMPTY_QUESTION: &str =
    "ask_user_question requires a non-empty question";

/// Error returned when `ask_user_question` receives fewer than two non-empty options.
pub(crate) const ERR_ASK_USER_EMPTY_OPTIONS: &str =
    "ask_user_question requires at least two non-empty options";

/// Tool description for `multi_edit_file`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_MULTI_EDIT_FILE: &str = "Apply multiple exact search-and-replace hunks sequentially to a single workspace file and commit atomically (all-or-nothing).";

/// Tool description for `apply_patch`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_APPLY_PATCH: &str = "Apply a multi-file unified diff or Codex `*** Begin Patch` patch strictly inside the workspace with all-or-nothing pre-validation.";

/// Tool description for `batch_read_files`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_BATCH_READ_FILES: &str = "Read up to 16 workspace files (optionally with 1-based start_line/end_line ranges) in a single bounded call.";

/// Tool description for `file_outline`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_FILE_OUTLINE: &str = "Extract structural symbols (functions, structs, enums, traits, impls, classes, headings) and 1-based line numbers from a workspace file.";

/// Tool description for `file_stat`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_FILE_STAT: &str = "Inspect metadata (exists, is_file, is_dir, byte_len, line_count, is_binary, language, readonly, modified_unix_secs) for a workspace path.";

/// Tool description for `create_directory`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_CREATE_DIRECTORY: &str =
    "Create a directory (and any missing parents) strictly inside the active workspace.";

/// Tool description for `copy_file`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_COPY_FILE: &str = "Copy a regular file strictly inside the active workspace without overwriting unless overwrite is true.";

/// Tool description for `git_branch`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_GIT_BRANCH: &str =
    "List local Git branches and identify the active branch in the workspace (read-only).";

/// Tool description for `git_show`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_GIT_SHOW: &str = "Inspect a specific Git commit's metadata, diffstat, and bounded patch in the workspace (read-only).";

/// Tool description for `ask_user_question`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DESC_TOOL_ASK_USER_QUESTION: &str = "Ask the user a structured multiple-choice clarifying question when genuinely blocked on an ambiguous requirement.";

/// Parameter description for `multi_edit_file.edits`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_EDITS: &str =
    "Ordered array of `{ old_text, new_text, replace_all? }` edits applied sequentially.";

/// Parameter description for `multi_edit_file.edits[].old_text`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_OLD_TEXT: &str = "Exact substring to locate and replace.";

/// Parameter description for `multi_edit_file.edits[].new_text`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_NEW_TEXT: &str = "Replacement text string.";

/// Parameter description for `multi_edit_file.edits[].replace_all`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_REPLACE_ALL: &str =
    "When true, replace every occurrence of old_text instead of requiring a unique match.";

/// Parameter description for `apply_patch.patch`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_PATCH: &str =
    "Unified diff (`--- a/...` / `+++ b/...`) or Codex `*** Begin Patch` patch text.";

/// Parameter description for `batch_read_files.files`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_BATCH_FILES: &str =
    "Ordered array of `{ path, start_line?, end_line? }` entries (max 16 files).";

/// Parameter description for `batch_read_files.files[].start_line`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_START_LINE: &str = "Optional 1-based inclusive starting line number.";

/// Parameter description for `batch_read_files.files[].end_line`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_END_LINE: &str = "Optional 1-based inclusive ending line number.";

/// Parameter description for `file_outline.max_items`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_MAX_ITEMS: &str =
    "Optional maximum symbol entries to return (default 200).";

/// Parameter description for `create_directory.path`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_DIR_PATH: &str = "Workspace-relative directory path to create.";

/// Parameter description for `copy_file.overwrite`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_OVERWRITE: &str =
    "When true, overwrite an existing destination file (default false).";

/// Parameter description for `git_show.rev`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_GIT_REV: &str =
    "Git commit hash, tag, or ref to inspect (default HEAD).";

/// Parameter description for `ask_user_question.question`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_QUESTION: &str = "Clear concise question to present to the user.";

/// Parameter description for `ask_user_question.options`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_OPTIONS: &str =
    "Ordered list of at least two concrete option labels for the user to choose from.";

/// Parameter description for `ask_user_question.multi_select`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_OMNI_MULTI_SELECT: &str =
    "When true, allow the user to pick multiple options (default false).";
