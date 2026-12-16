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
#[cfg(not(target_arch = "wasm32"))]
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

/// Protected Git metadata directory segment rejected by workspace file delete/move tools.
pub(crate) const GIT_META_DIR_NAME: &str = ".git";

/// Executable name for Git CLI invocations.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_CMD: &str = "git";

/// Git argument for working directory override.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OMNI_GIT_ARG_C: &str = "-C";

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

/// Directory names skipped during workspace glob discovery unless explicitly named in the pattern.
pub(crate) const GLOB_SKIP_DIRS: [&str; 5] = [".git", "target", "node_modules", ".next", "dist"];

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
