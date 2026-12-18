/// JSON-RPC protocol version literal `"2.0"`.
pub const MCP_CLIENT_JSONRPC_VERSION: &str = "2.0";

/// JSON-RPC method name for MCP handshake initialization.
pub const MCP_CLIENT_METHOD_INITIALIZE: &str = "initialize";

/// JSON-RPC notification name sent immediately after successful MCP initialization.
pub const MCP_CLIENT_METHOD_INITIALIZED: &str = "notifications/initialized";

/// JSON-RPC method name for discovering exposed MCP server tools.
pub const MCP_CLIENT_METHOD_TOOLS_LIST: &str = "tools/list";

/// JSON-RPC method name for invoking a specific MCP server tool.
pub const MCP_CLIENT_METHOD_TOOLS_CALL: &str = "tools/call";

/// Default maximum number of concurrent persistent `stdio` MCP server processes retained by [`McpStdioPool`].
pub const MCP_STDIO_POOL_DEFAULT_MAX_CONNS: usize = 16;

/// Default idle time-to-live in seconds before [`McpStdioPool`] evicts and reaps an unused `stdio` MCP server.
pub const MCP_STDIO_POOL_DEFAULT_IDLE_TTL_SECS: u64 = 300;

/// JSON-RPC request ID used for `initialize`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_REQ_ID_INITIALIZE: u64 = 1;

/// JSON-RPC request ID used for `tools/list` and `tools/call`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_REQ_ID_OPERATION: u64 = 2;

/// Maximum stdout lines scanned while waiting for a matching stdio JSON-RPC response.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_STDIO_MAX_LINES_PER_RPC: usize = 512;

/// HTTP `Content-Type` header name.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HTTP_HEADER_CONTENT_TYPE: &str = "Content-Type";

/// HTTP `Accept` header name.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HTTP_HEADER_ACCEPT: &str = "Accept";

/// HTTP `Mcp-Session-Id` header name used by Streamable HTTP MCP servers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HTTP_HEADER_SESSION_ID: &str = "Mcp-Session-Id";

/// HTTP `Content-Type` value for JSON-RPC requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HTTP_MIME_JSON: &str = "application/json";

/// HTTP `Accept` header accepting both JSON and Server-Sent Events responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HTTP_ACCEPT_BOTH: &str = "application/json, text/event-stream";

/// SSE frame data prefix.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_SSE_DATA_PREFIX: &str = "data:";

/// JSON-RPC key `"jsonrpc"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_JSONRPC: &str = "jsonrpc";

/// JSON-RPC key `"id"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_ID: &str = "id";

/// JSON-RPC key `"method"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_METHOD: &str = "method";

/// JSON-RPC key `"params"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_PARAMS: &str = "params";

/// JSON-RPC key `"result"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_RESULT: &str = "result";

/// JSON-RPC key `"error"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_ERROR: &str = "error";

/// JSON-RPC error subkey `"message"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_MESSAGE: &str = "message";

/// MCP `initialize` parameter key `"protocolVersion"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_PROTOCOL_VERSION: &str = "protocolVersion";

/// MCP `initialize` parameter key `"capabilities"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_CAPABILITIES: &str = "capabilities";

/// MCP `initialize` parameter key `"clientInfo"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_CLIENT_INFO: &str = "clientInfo";

/// MCP `clientInfo` key `"version"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_VERSION: &str = "version";

/// MCP `tools/list` result array key `"tools"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_TOOLS: &str = "tools";

/// MCP tool key `"name"`.
pub(crate) const MCP_CLI_KEY_NAME: &str = "name";

/// MCP tool key `"description"`.
pub(crate) const MCP_CLI_KEY_DESCRIPTION: &str = "description";

/// MCP tool schema key `"inputSchema"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_INPUT_SCHEMA: &str = "inputSchema";

/// MCP `tools/call` parameter key `"arguments"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_ARGUMENTS: &str = "arguments";

/// MCP `tools/call` result array key `"content"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_CONTENT: &str = "content";

/// MCP `tools/call` content text key `"text"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_TEXT: &str = "text";

/// MCP `tools/call` boolean error indicator `"isError"`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CLI_KEY_IS_ERROR: &str = "isError";

/// OpenAI tool schema key `"type"`.
pub(crate) const MCP_SCHEMA_KEY_TYPE: &str = "type";

/// OpenAI tool schema key `"function"`.
pub(crate) const MCP_SCHEMA_KEY_FUNCTION: &str = "function";

/// OpenAI tool schema key `"parameters"`.
pub(crate) const MCP_SCHEMA_KEY_PARAMETERS: &str = "parameters";

/// OpenAI tool schema key `"properties"`.
pub(crate) const MCP_SCHEMA_KEY_PROPERTIES: &str = "properties";

/// OpenAI tool schema value `"function"`.
pub(crate) const MCP_SCHEMA_VAL_FUNCTION: &str = "function";

/// OpenAI tool schema value `"object"`.
pub(crate) const MCP_SCHEMA_VAL_OBJECT: &str = "object";

/// Default empty JSON Schema object string when an MCP tool omits `inputSchema`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_DEFAULT_INPUT_SCHEMA_JSON: &str = r#"{"type":"object","properties":{}}"#;

/// Diagnostic error returned when an MCP server spec has an empty command or endpoint URL.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_MCP_EMPTY_TARGET: &str =
    "MCP server command or endpoint URL must not be empty";

/// Diagnostic error returned when an MCP tool invocation name is empty.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_MCP_EMPTY_TOOL_NAME: &str = "MCP tool name must not be empty";

/// Diagnostic error returned when an HTTP or SSE MCP body contains no valid JSON-RPC object.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_MCP_INVALID_RESPONSE: &str =
    "MCP response contained no valid JSON-RPC payload";

/// Diagnostic error returned when a stdio MCP server closes stdout before answering a request.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_MCP_STDIO_EOF: &str =
    "MCP stdio server closed stdout before returning response";

/// Diagnostic error returned when attempting to invoke a server on a shut-down [`McpStdioPool`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_MCP_POOL_SHUTDOWN: &str = "MCP stdio connection pool has been shut down";

/// FNV-1a 64-bit offset basis used to hash [`McpServerSpec`] transport configuration.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HASH_FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a 64-bit prime multiplier used to hash [`McpServerSpec`] transport configuration.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HASH_FNV_PRIME: u64 = 0x0100_0000_01b3;

/// Field separator byte injected between hashed [`McpServerSpec`] components.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_HASH_SEP_BYTE: u8 = 0xff;

/// Diagnostic error returned on WebAssembly for unsupported native MCP client transports.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_MCP_WASM_UNSUPPORTED: &str =
    "MCP client transports are unavailable on WebAssembly";
