/// Tool name for web search returning structured hits.
pub const TOOL_WEB_SEARCH: &str = "web_search";

/// Tool name for fetching and extracting readable Markdown from an HTTP or HTTPS URL.
pub const TOOL_WEB_FETCH: &str = "web_fetch";

/// Tool name for structured read-only Git repository status inspection.
pub const TOOL_GIT_STATUS: &str = "git_status";

/// Tool name for structured read-only Git diff inspection.
pub const TOOL_GIT_DIFF: &str = "git_diff";

/// Tool name for structured read-only Git commit log inspection.
pub const TOOL_GIT_LOG: &str = "git_log";

/// Tool name for workspace-bounded file deletion.
pub const TOOL_DELETE_FILE: &str = "delete_file";

/// Tool name for workspace-bounded file rename or move.
pub const TOOL_MOVE_FILE: &str = "move_file";

/// Tool name for binary image header inspection and optional bounded base64 encoding.
pub const TOOL_INSPECT_IMAGE: &str = "inspect_image";

/// Tool name for persisting a cross-session long-term memory entry.
pub const TOOL_MEMORY_SAVE: &str = "memory_save";

/// Tool name for BM25-ranked cross-session long-term memory search.
pub const TOOL_MEMORY_SEARCH: &str = "memory_search";

/// Tool name for deleting a long-term memory entry by ID or key.
pub const TOOL_MEMORY_DELETE: &str = "memory_delete";

/// Tool name for reading UTF-8 text from the host operating system clipboard.
pub const TOOL_CLIPBOARD_READ: &str = "clipboard_read";

/// Tool name for writing UTF-8 text to the host operating system clipboard.
pub const TOOL_CLIPBOARD_WRITE: &str = "clipboard_write";

/// Tool name for sending a native desktop notification.
pub const TOOL_SEND_NOTIFICATION: &str = "send_notification";

/// Tool name for fast bounded workspace glob pattern file discovery.
pub const TOOL_GLOB_FILES: &str = "glob_files";

/// Tool name for structured HTTP GET/POST/PUT/DELETE API calls with SSRF and permission guards.
pub const TOOL_HTTP_REQUEST_CALL: &str = "http_request_call";

/// Tool name for speaking text aloud via the active warm Taiwanese Breeze2 TTS engine.
pub const TOOL_SPEAK_TEXT: &str = "speak_text";

/// Tool name for applying multiple atomic search-and-replace edits to one workspace file.
pub const TOOL_MULTI_EDIT_FILE: &str = "multi_edit_file";

/// Tool name for applying a multi-file unified diff or Codex patch inside the workspace.
pub const TOOL_APPLY_PATCH: &str = "apply_patch";

/// Tool name for reading multiple bounded workspace file slices in a single batch call.
pub const TOOL_BATCH_READ_FILES: &str = "batch_read_files";

/// Tool name for extracting structural symbols and headings with line numbers from a workspace file.
pub const TOOL_FILE_OUTLINE: &str = "file_outline";

/// Tool name for inspecting metadata of a workspace file or directory without reading full content.
pub const TOOL_FILE_STAT: &str = "file_stat";

/// Tool name for creating a directory strictly inside the active workspace.
pub const TOOL_CREATE_DIRECTORY: &str = "create_directory";

/// Tool name for copying a regular file strictly inside the active workspace.
pub const TOOL_COPY_FILE: &str = "copy_file";

/// Tool name for read-only Git branch listing inside the active workspace.
pub const TOOL_GIT_BRANCH: &str = "git_branch";

/// Tool name for read-only Git commit metadata and bounded diff inspection (`git show`).
pub const TOOL_GIT_SHOW: &str = "git_show";

/// Tool name for asking the user a structured clarifying question with candidate choices.
pub const TOOL_ASK_USER_QUESTION: &str = "ask_user_question";

/// Default maximum character limit returned by `web_fetch`.
pub const DEFAULT_WEB_FETCH_MAX_CHARS: usize = 16_000;

/// Default maximum number of results returned by `web_search`.
pub const DEFAULT_WEB_SEARCH_MAX_RESULTS: usize = 8;

/// Default maximum commit entries returned by `git_log`.
pub const DEFAULT_GIT_LOG_LIMIT: usize = 20;

/// Default maximum memory search results returned by `memory_search`.
pub const DEFAULT_MEMORY_SEARCH_LIMIT: usize = 8;

/// Default maximum matched paths returned by `glob_files`.
pub const DEFAULT_GLOB_MAX_RESULTS: usize = 100;

/// Hard upper bound on matched paths returned by `glob_files`.
pub const MAX_GLOB_RESULTS: usize = 500;

/// Maximum UTF-8 response body byte length returned by `http_request_call`.
pub const DEFAULT_HTTP_CALL_MAX_BYTES: usize = 65_536;

/// Default maximum byte length eligible for inline base64 data URI encoding in `inspect_image`.
pub const DEFAULT_IMAGE_BASE64_MAX_BYTES: usize = 524_288;

/// Default JSON-RPC timeout in milliseconds for MCP transport operations.
pub const DEFAULT_MCP_CLIENT_TIMEOUT_MS: u64 = 15_000;

/// Default filename for persistent cross-session long-term memory under `~/.euv-agent/`.
pub const OMNI_MEMORY_FILE_NAME: &str = "memory.json";

/// MCP JSON-RPC protocol revision advertised as baseline fallback during `initialize`.
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// Preferred latest MCP JSON-RPC protocol revision advertised first during `initialize`.
pub const MCP_PROTOCOL_VERSION_LATEST: &str = "2025-03-26";

/// MCP client product identifier advertised during `initialize`.
pub const MCP_CLIENT_NAME: &str = "euv-agent";

/// MCP client semantic version advertised during `initialize`.
pub const MCP_CLIENT_VERSION: &str = "0.1.0";

/// Canonical MIME type for PNG images.
pub const IMAGE_MIME_PNG: &str = "image/png";

/// Canonical MIME type for JPEG images.
pub const IMAGE_MIME_JPEG: &str = "image/jpeg";

/// Canonical MIME type for GIF images.
pub const IMAGE_MIME_GIF: &str = "image/gif";

/// Canonical MIME type for WebP images.
pub const IMAGE_MIME_WEBP: &str = "image/webp";

/// Fallback MIME type for unrecognized binary image payloads.
pub const IMAGE_MIME_UNKNOWN: &str = "application/octet-stream";

/// Canonical label for stdio-based MCP transport.
pub const MCP_TRANSPORT_STDIO_LABEL: &str = "stdio";

/// Canonical label for HTTP/SSE-based MCP transport.
pub const MCP_TRANSPORT_HTTP_LABEL: &str = "http";

/// Alternate SSE label normalized to HTTP MCP transport.
pub(crate) const MCP_TRANSPORT_SSE_ALIAS: &str = "sse";

/// Alternate hyphenated Streamable HTTP label normalized to HTTP MCP transport.
pub(crate) const MCP_TRANSPORT_STREAMABLE_HTTP: &str = "streamable-http";

/// Alternate camel-case Streamable HTTP label normalized to HTTP MCP transport.
pub(crate) const MCP_TRANSPORT_STREAMABLE_HTTP_CAMEL: &str = "streamablehttp";

/// Alternate OpenCode remote transport label normalized to HTTP MCP transport.
pub(crate) const MCP_TRANSPORT_REMOTE: &str = "remote";

/// HTTP scheme prefix used when inferring HTTP MCP transport from a target string.
pub(crate) const MCP_HTTP_SCHEME_PREFIX: &str = "http://";

/// HTTPS scheme prefix used when inferring HTTP MCP transport from a target string.
pub(crate) const MCP_HTTPS_SCHEME_PREFIX: &str = "https://";

/// File extension for Markdown conversation exports.
pub(crate) const EXPORT_EXT_MARKDOWN: &str = "md";

/// File extension for JSON conversation exports.
pub(crate) const EXPORT_EXT_JSON: &str = "json";

/// Alternate full label matching Markdown conversation export.
pub(crate) const EXPORT_LABEL_MARKDOWN: &str = "markdown";

/// File extension for PNG images.
pub(crate) const IMAGE_EXT_PNG: &str = "png";

/// File extension for JPEG images.
pub(crate) const IMAGE_EXT_JPEG: &str = "jpg";

/// File extension for GIF images.
pub(crate) const IMAGE_EXT_GIF: &str = "gif";

/// File extension for WebP images.
pub(crate) const IMAGE_EXT_WEBP: &str = "webp";

/// Fallback file extension for unknown image formats.
pub(crate) const IMAGE_EXT_UNKNOWN: &str = "bin";
