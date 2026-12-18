/// Default HTTP tool request timeout in milliseconds.
pub const DEFAULT_HTTP_TOOL_TIMEOUT_MS: u64 = 15_000;

/// Minimum allowed HTTP tool request timeout in milliseconds.
pub const MIN_HTTP_TOOL_TIMEOUT_MS: u64 = 1_000;

/// Maximum allowed HTTP tool request timeout in milliseconds.
pub const MAX_HTTP_TOOL_TIMEOUT_MS: u64 = 120_000;

/// Default HTTP/SSE MCP bridge request timeout in milliseconds.
pub const DEFAULT_MCP_HTTP_TIMEOUT_MS: u64 = 10_000;

/// Maximum characters retained from an external HTTP or MCP tool response body.
pub const MAX_HTTP_TOOL_RESPONSE_CHARS: usize = 65_536;

pub(crate) const PLUGIN_EXEC_DEFAULT_WORKSPACE: &str = "workspace";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_ORIGIN_PREFIX: &str = "plugin:";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_HTTP_METHOD_GET: &str = "GET";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_HTTP_METHOD_POST: &str = "POST";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_HTTP_METHOD_PUT: &str = "PUT";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_HTTP_METHOD_DELETE: &str = "DELETE";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_HTTP_SCHEME_PREFIX: &str = "http://";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_HTTPS_SCHEME_PREFIX: &str = "https://";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_HEADER_CONTENT_TYPE_LOWER: &str = "content-type";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_JSONRPC_VERSION: &str = "2.0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_METHOD_TOOLS_CALL: &str = "tools/call";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_KEY_JSONRPC: &str = "jsonrpc";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_KEY_METHOD: &str = "method";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_KEY_PARAMS: &str = "params";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_TRANSPORT_SSE_TAG: &str = "sse";

/// JSON root object keys containing MCP server maps inside local MCP config files.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CFG_ROOT_KEYS: [&str; 2] = ["mcpServers", "servers"];

/// Alternate camel-case URL key in local MCP JSON config entries.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CFG_KEY_SERVER_URL: &str = "serverUrl";

/// Alternate HTTP URL key in local MCP JSON config entries.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CFG_KEY_HTTP_URL: &str = "httpUrl";

/// Transport protocol key in local MCP JSON config entries.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CFG_KEY_TRANSPORT: &str = "transport";

/// Environment map key in local MCP JSON config entries (only key names are recorded).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CFG_KEY_ENV: &str = "env";

/// File extension accepted when lazily reading MCP JSON configuration files on cold cache.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_CFG_EXT_JSON: &str = "json";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_CLI_STATUS_KEY: &str = "status";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_CLI_STATUS_APPROVAL: &str = "requires_approval";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_CLI_STATUS_DENIED: &str = "denied";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_CLI_APPROVAL_ID_KEY: &str = "approval_id";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_CLI_REASON_KEY: &str = "reason";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_CLI_COMMAND_KEY: &str = "command";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_SHELL_SINGLE_QUOTE_ESC: &str = "'\\''";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_UNSAFE_PROGRAM_TOKENS: [&str; 10] =
    [";", "&&", "||", "|", "`", "$(", "\n", "\r", ">", "<"];

#[cfg(target_arch = "wasm32")]
pub(crate) const FEATURE_NAME_RUNTIME_CLI: &str = "cli_tool_bridge";

#[cfg(target_arch = "wasm32")]
pub(crate) const FEATURE_NAME_RUNTIME_HTTP: &str = "http_tool_bridge";

#[cfg(target_arch = "wasm32")]
pub(crate) const FEATURE_NAME_RUNTIME_MCP: &str = "mcp_tool_bridge";
