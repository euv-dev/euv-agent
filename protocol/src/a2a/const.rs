/// Supported Agent2Agent (A2A) protocol version advertised in agent cards.
pub const A2A_PROTOCOL_VERSION: &str = "0.3.0";

/// JSON-RPC version string mandated by the A2A specification.
pub const A2A_JSONRPC_VERSION: &str = "2.0";

/// Primary well-known HTTP path serving the A2A Agent Card (`/.well-known/agent.json`).
pub const A2A_WELL_KNOWN_AGENT_PATH: &str = "/.well-known/agent.json";

/// Fallback A2A v0.3 well-known HTTP path serving the Agent Card (`/.well-known/agent-card.json`).
pub const A2A_WELL_KNOWN_AGENT_CARD_PATH: &str = "/.well-known/agent-card.json";

/// Default HTTP JSON-RPC endpoint path served by the local A2A server.
pub const A2A_DEFAULT_RPC_PATH: &str = "/a2a";

/// Default local bind address for the built-in A2A server (`127.0.0.1:9420`).
pub const A2A_DEFAULT_BIND_ADDR: &str = "127.0.0.1:9420";

/// Persistent JSON filename storing A2A server config and registered remote peers under `~/.euv-agent/`.
pub const A2A_PEERS_FILE_NAME: &str = "a2a_peers.json";

/// Schema version for persisted `a2a_peers.json` configuration files.
pub const A2A_PEERS_SCHEMA_VERSION: u32 = 1;

/// Default MIME mode supported by A2A agents for text input and output.
pub const A2A_MIME_TEXT_PLAIN: &str = "text/plain";

/// Default local A2A agent display name.
pub const A2A_DEFAULT_AGENT_NAME: &str = "Euv Agent";

/// Default local A2A agent card description.
pub const A2A_DEFAULT_AGENT_DESCRIPTION: &str = "Cross-platform native Rust autonomous coding agent supporting A2A v0.3 JSON-RPC and SSE streaming.";

/// Default local A2A agent version advertised in the Agent Card.
pub const A2A_DEFAULT_AGENT_VERSION: &str = "0.1.0";

/// Default A2A message kind discriminator per A2A v0.3 specification.
pub const A2A_KIND_MESSAGE: &str = "message";

/// Default A2A task kind discriminator per A2A v0.3 specification.
pub const A2A_KIND_TASK: &str = "task";

/// Default A2A status-update SSE event kind discriminator.
pub const A2A_KIND_STATUS_UPDATE: &str = "status-update";

/// Default A2A artifact-update SSE event kind discriminator.
pub const A2A_KIND_ARTIFACT_UPDATE: &str = "artifact-update";

/// JSON-RPC method name for synchronous A2A message sending (v0.3).
pub const A2A_METHOD_MESSAGE_SEND: &str = "message/send";

/// Legacy A2A v0.2 alias for synchronous task message sending.
pub const A2A_METHOD_TASKS_SEND: &str = "tasks/send";

/// JSON-RPC method name for SSE streaming A2A message execution (v0.3).
pub const A2A_METHOD_MESSAGE_STREAM: &str = "message/stream";

/// Legacy A2A v0.2 alias for SSE streaming task execution.
pub const A2A_METHOD_TASKS_SEND_SUBSCRIBE: &str = "tasks/sendSubscribe";

/// JSON-RPC method name retrieving an A2A task snapshot by identifier.
pub const A2A_METHOD_TASKS_GET: &str = "tasks/get";

/// JSON-RPC method name requesting cancellation of an active A2A task.
pub const A2A_METHOD_TASKS_CANCEL: &str = "tasks/cancel";

/// JSON-RPC method name returning the authenticated extended Agent Card.
pub const A2A_METHOD_EXTENDED_CARD: &str = "agent/authenticatedExtendedCard";

/// Standard JSON-RPC 2.0 parse error code.
pub const A2A_RPC_ERR_PARSE: i32 = -32700;

/// Standard JSON-RPC 2.0 invalid request error code.
pub const A2A_RPC_ERR_INVALID_REQUEST: i32 = -32600;

/// Standard JSON-RPC 2.0 method not found error code.
pub const A2A_RPC_ERR_METHOD_NOT_FOUND: i32 = -32601;

/// Standard JSON-RPC 2.0 invalid params error code.
pub const A2A_RPC_ERR_INVALID_PARAMS: i32 = -32602;

/// Standard JSON-RPC 2.0 internal error code.
pub const A2A_RPC_ERR_INTERNAL: i32 = -32603;

/// A2A specification error code returned when a referenced task ID does not exist.
pub const A2A_RPC_ERR_TASK_NOT_FOUND: i32 = -32001;

/// A2A specification error code returned when a terminal task cannot be canceled.
pub const A2A_RPC_ERR_TASK_NOT_CANCELABLE: i32 = -32002;

/// A2A specification error code returned when Bearer authentication fails.
pub const A2A_RPC_ERR_UNAUTHORIZED: i32 = -32003;

/// Canonical string token for `A2aTaskState::Submitted`.
pub(crate) const A2A_STATE_SUBMITTED: &str = "submitted";

/// Canonical string token for `A2aTaskState::Working`.
pub(crate) const A2A_STATE_WORKING: &str = "working";

/// Canonical string token for `A2aTaskState::InputRequired`.
pub(crate) const A2A_STATE_INPUT_REQUIRED: &str = "input-required";

/// Canonical string token for `A2aTaskState::Completed`.
pub(crate) const A2A_STATE_COMPLETED: &str = "completed";

/// Canonical string token for `A2aTaskState::Failed`.
pub(crate) const A2A_STATE_FAILED: &str = "failed";

/// Canonical string token for `A2aTaskState::Canceled`.
pub(crate) const A2A_STATE_CANCELED: &str = "canceled";

/// Canonical string token for `A2aTaskState::Rejected`.
pub(crate) const A2A_STATE_REJECTED: &str = "rejected";

/// Canonical string token for `A2aTaskState::AuthRequired`.
pub(crate) const A2A_STATE_AUTH_REQUIRED: &str = "auth-required";

/// Alternate British spelling alias accepted during loose task state parsing.
pub(crate) const A2A_STATE_CANCELLED_ALIAS: &str = "cancelled";

/// JSON field key `kind` used by A2A v0.3 parts.
pub(crate) const A2A_JKEY_KIND: &str = "kind";

/// Legacy JSON field key `type` used by A2A v0.2 parts.
pub(crate) const A2A_JKEY_TYPE: &str = "type";

/// JSON field key `text` for text parts.
pub(crate) const A2A_JKEY_TEXT: &str = "text";

/// JSON field key `file` for file parts.
pub(crate) const A2A_JKEY_FILE: &str = "file";

/// JSON field key `data` for structured data parts.
pub(crate) const A2A_JKEY_DATA: &str = "data";
