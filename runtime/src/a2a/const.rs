/// Built-in LLM tool name listing registered remote A2A peers and discovered skills.
pub const TOOL_A2A_LIST_PEERS: &str = "a2a_list_peers";

/// Built-in LLM tool name discovering a remote A2A Agent Card via `/.well-known/agent.json`.
pub const TOOL_A2A_DISCOVER_AGENT: &str = "a2a_discover_agent";

/// Built-in LLM tool name delegating a task to a remote A2A agent via `message/send` or `message/stream`.
pub const TOOL_A2A_SEND_TASK: &str = "a2a_send_task";

/// Built-in LLM tool name polling status and artifacts of a remote A2A task via `tasks/get`.
pub const TOOL_A2A_GET_TASK: &str = "a2a_get_task";

/// Built-in LLM tool name canceling a running remote A2A task via `tasks/cancel`.
pub const TOOL_A2A_CANCEL_TASK: &str = "a2a_cancel_task";

/// Tool prefix identifying built-in A2A protocol delegation tools.
pub const PREFIX_A2A: &str = "a2a_";

/// Execution trace source label attached to all A2A tool invocations in the Chat Calls inspector.
pub const CALL_SOURCE_A2A: &str = "a2a";

/// Isolated headless session config directory name used when `user_home` is absent.
pub(crate) const A2A_SESSION_CONFIG_DIR: &str = ".euv-agent-session";

/// Default HTTP client timeout in seconds for A2A discovery and JSON-RPC calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HTTP_TIMEOUT_SECS: u64 = 60;

/// Socket I/O timeout in seconds for incoming local A2A server connections.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_SERVER_IO_TIMEOUT_SECS: u64 = 30;

/// Maximum redirects allowed when fetching a remote A2A Agent Card.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_MAX_REDIRECTS: usize = 5;

/// HTTP `Accept` header requesting SSE or JSON responses for A2A streaming calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_ACCEPT_STREAM: &str = "text/event-stream, application/json";

/// HTTP `Accept` header requesting JSON responses for standard A2A calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_ACCEPT_JSON: &str = "application/json";

/// HTTP `Authorization` header key.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HEADER_AUTHORIZATION: &str = "Authorization";

/// Lowercase HTTP `authorization` header lookup key.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HEADER_AUTHORIZATION_LOWER: &str = "authorization";

/// HTTP `Accept` header key.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HEADER_ACCEPT: &str = "Accept";

/// HTTP `Content-Type` header key.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HEADER_CONTENT_TYPE: &str = "Content-Type";

/// HTTP `Bearer ` prefix for RFC 6750 Bearer token authentication.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_BEARER_PREFIX: &str = "Bearer ";

/// Lowercase `bearer ` prefix for case-insensitive Bearer scheme parsing.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_BEARER_PREFIX_LOWER: &str = "bearer ";

/// HTTP status line for 200 OK responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HTTP_200: &str = "200 OK";

/// HTTP status line for 204 No Content CORS preflight responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HTTP_204: &str = "204 No Content";

/// HTTP status line for 400 Bad Request responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HTTP_400: &str = "400 Bad Request";

/// HTTP status line for 401 Unauthorized responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HTTP_401: &str = "401 Unauthorized";

/// HTTP status line for 404 Not Found responses.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_HTTP_404: &str = "404 Not Found";

/// Root HTTP path accepted for A2A JSON-RPC POST requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_ROOT_PATH: &str = "/";

/// SSE `data:` prefix emitted on streamed A2A frames.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_SSE_DATA_PREFIX: &str = "data:";

/// SSE event stream MIME content type.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_MIME_EVENT_STREAM: &str = "text/event-stream";

/// JSON MIME content type.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_MIME_JSON: &str = "application/json";

/// HTTP scheme prefix for local endpoint formatting.
pub(crate) const A2A_HTTP_SCHEME: &str = "http://";

/// HTTPS scheme prefix for URL validation.
pub(crate) const A2A_HTTPS_SCHEME: &str = "https://";

/// Default artifact display name emitted by the local A2A server.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_DEFAULT_ARTIFACT_NAME: &str = "agent-response";

/// Default skill identifier advertised when a workspace has no discovered `.agents` skills yet.
pub(crate) const A2A_CORE_SKILL_ID: &str = "workspace-agent";

/// Default skill title advertised in the local A2A Agent Card.
pub(crate) const A2A_CORE_SKILL_NAME: &str = "Workspace Coding Agent";

/// Default skill description advertised in the local A2A Agent Card.
pub(crate) const A2A_CORE_SKILL_DESC: &str =
    "Inspects workspace files, runs verified tools, and responds to delegated A2A tasks.";

/// Default timestamp format string used on A2A task status records.
pub(crate) const A2A_TIMESTAMP_FMT: &str = "%Y-%m-%dT%H:%M:%SZ";

/// Error returned on WebAssembly where native A2A TCP servers and synchronous HTTP clients are unavailable.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_A2A_WASM_UNSUPPORTED: &str =
    "A2A native TCP server and synchronous HTTP client are unavailable on WebAssembly";

/// Error returned when a supplied A2A URL is empty or lacks `http://` / `https://`.
pub(crate) const ERR_A2A_INVALID_URL: &str =
    "A2A URL must start with `http://` or `https://` and include a valid host";

/// Error returned when Bearer authentication fails on incoming A2A server requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_A2A_UNAUTHORIZED: &str = "unauthorized: invalid or missing Bearer token";

/// Error returned when an incoming JSON-RPC envelope is malformed.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_A2A_INVALID_JSONRPC: &str =
    "invalid JSON-RPC 2.0 request: expected `jsonrpc: \"2.0\"` and non-empty `method`";

/// Error returned when `message/send` or `message/stream` omits message text.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_A2A_MISSING_MESSAGE: &str =
    "invalid params: expected non-empty `message` with text parts";

/// Error returned when `tasks/get` or `tasks/cancel` omits a task ID.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_A2A_MISSING_TASK_ID: &str = "invalid params: missing required task `id`";

/// Error returned when `tasks/cancel` targets a task already in a terminal state.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_A2A_TASK_TERMINAL: &str = "task is already in a terminal state";

/// Error returned when a streaming fallback JSON-RPC response omits `result`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_A2A_STREAM_NO_RESULT: &str = "A2A stream response omitted `result`";

/// Error returned when an SSE stream closes without emitting any valid A2A events.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_A2A_STREAM_EMPTY: &str = "A2A SSE stream produced zero valid events";

/// JSON key `id`.
pub(crate) const A2A_KEY_ID: &str = "id";

/// JSON key `taskId`.
pub(crate) const A2A_KEY_TASK_ID: &str = "taskId";

/// JSON key `task_id`.
pub(crate) const A2A_KEY_TASK_ID_SNAKE: &str = "task_id";

/// JSON key `contextId`.
pub(crate) const A2A_KEY_CONTEXT_ID: &str = "contextId";

/// JSON key `context_id`.
pub(crate) const A2A_KEY_CONTEXT_ID_SNAKE: &str = "context_id";

/// JSON key `sessionId` (v0.2 compatibility).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_KEY_SESSION_ID: &str = "sessionId";

/// JSON key `message`.
pub(crate) const A2A_KEY_MESSAGE: &str = "message";

/// JSON key `parts`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const A2A_KEY_PARTS: &str = "parts";

/// JSON key `peer`.
pub(crate) const A2A_KEY_PEER: &str = "peer";

/// JSON key `peers`.
pub(crate) const A2A_KEY_PEERS: &str = "peers";

/// JSON key `url`.
pub(crate) const A2A_KEY_URL: &str = "url";

/// JSON key `bearer_token`.
pub(crate) const A2A_KEY_BEARER_TOKEN: &str = "bearer_token";

/// JSON key `save_name`.
pub(crate) const A2A_KEY_SAVE_NAME: &str = "save_name";

/// JSON key `stream`.
pub(crate) const A2A_KEY_STREAM: &str = "stream";

/// JSON key `state`.
pub(crate) const A2A_KEY_STATE: &str = "state";

/// JSON key `output`.
pub(crate) const A2A_KEY_OUTPUT: &str = "output";

/// JSON key `events_count`.
pub(crate) const A2A_KEY_EVENTS_COUNT: &str = "events_count";

/// JSON key `card`.
pub(crate) const A2A_KEY_CARD: &str = "card";

/// JSON key `saved`.
pub(crate) const A2A_KEY_SAVED: &str = "saved";

/// JSON key `count`.
pub(crate) const A2A_KEY_COUNT: &str = "count";

/// JSON key `task`.
pub(crate) const A2A_KEY_TASK: &str = "task";

/// JSON key `error`.
pub(crate) const A2A_KEY_ERROR: &str = "error";

/// JSON key `name`.
pub(crate) const A2A_KEY_NAME: &str = "name";

/// JSON key `skills`.
pub(crate) const A2A_KEY_SKILLS: &str = "skills";

/// JSON key `ok`.
pub(crate) const A2A_KEY_OK: &str = "ok";

/// Tool schema description for `a2a_list_peers`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_DESC_A2A_LIST_PEERS: &str = "List all registered remote A2A (Agent2Agent) peer agents, their URLs, enabled status, and cached Agent Card skills.";

/// Tool schema description for `a2a_discover_agent`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_DESC_A2A_DISCOVER_AGENT: &str = "Discover a remote A2A agent by fetching its Agent Card from /.well-known/agent.json (or /.well-known/agent-card.json) and optionally saving it as a named peer.";

/// Tool schema description for `a2a_send_task`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_DESC_A2A_SEND_TASK: &str = "Delegate a message/task to a remote A2A peer (by registered peer name/id or direct http(s) URL) using JSON-RPC message/send or SSE message/stream.";

/// Tool schema description for `a2a_get_task`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_DESC_A2A_GET_TASK: &str = "Query the latest lifecycle status, messages, and artifacts of a remote A2A task via tasks/get.";

/// Tool schema description for `a2a_cancel_task`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_DESC_A2A_CANCEL_TASK: &str =
    "Request cancellation of an in-progress remote A2A task via tasks/cancel.";

/// Parameter description for `a2a_discover_agent.url`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_URL: &str =
    "Remote A2A agent base URL (for example http://127.0.0.1:9420).";

/// Parameter description for `a2a_discover_agent.bearer_token`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_TOKEN: &str =
    "Optional Bearer authentication token for protected A2A endpoints.";

/// Parameter description for `a2a_discover_agent.save_name`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_SAVE_NAME: &str =
    "Optional friendly name to register and persist the discovered peer in a2a_peers.json.";

/// Parameter description for `a2a_send_task.peer` / `a2a_get_task.peer` / `a2a_cancel_task.peer`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_PEER: &str =
    "Registered A2A peer name/id or direct remote A2A http(s) endpoint URL.";

/// Parameter description for `a2a_send_task.message`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_MESSAGE: &str =
    "Natural-language task instruction or question to delegate to the remote A2A agent.";

/// Parameter description for optional `task_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_TASK_ID: &str = "Remote A2A task identifier.";

/// Parameter description for optional `context_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_CONTEXT_ID: &str =
    "Optional conversation context identifier for multi-turn A2A tasks.";

/// Parameter description for optional `stream` flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDESC_A2A_STREAM: &str =
    "When true, uses JSON-RPC message/stream SSE streaming instead of unary message/send.";
