use super::*;

/// Organization attribution advertised inside an [`A2aAgentCard`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aAgentProvider {
    /// Owning organization or project name.
    pub(crate) organization: String,
    /// Public homepage or documentation URL for the provider.
    pub(crate) url: String,
}

/// Feature flags advertised by an A2A server inside its [`A2aAgentCard`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aAgentCapabilities {
    /// Whether the server supports `message/stream` SSE streaming.
    #[get(type(copy))]
    pub(crate) streaming: bool,
    /// Whether the server supports asynchronous webhook push notifications.
    #[get(type(copy))]
    #[serde(alias = "push_notifications")]
    pub(crate) push_notifications: bool,
    /// Whether tasks retain full status and message transition history.
    #[get(type(copy))]
    #[serde(alias = "state_transition_history")]
    pub(crate) state_transition_history: bool,
}

/// Capability descriptor for one discrete skill exposed by an A2A agent.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aAgentSkill {
    /// Stable machine-readable skill identifier.
    pub(crate) id: String,
    /// Human-readable display title of the skill.
    pub(crate) name: String,
    /// Concise summary explaining when and how to delegate to this skill.
    pub(crate) description: String,
    /// Searchable classification tags for discovery and routing.
    #[new(skip)]
    pub(crate) tags: Vec<String>,
    /// Example prompts demonstrating valid invocations of this skill.
    #[new(skip)]
    pub(crate) examples: Vec<String>,
    /// Supported MIME input modes overriding card defaults when non-empty.
    #[new(skip)]
    #[serde(alias = "input_modes")]
    pub(crate) input_modes: Vec<String>,
    /// Supported MIME output modes overriding card defaults when non-empty.
    #[new(skip)]
    #[serde(alias = "output_modes")]
    pub(crate) output_modes: Vec<String>,
}

/// Standard A2A Agent Card served at `/.well-known/agent.json` and `/.well-known/agent-card.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aAgentCard {
    /// Display name of the agent.
    pub(crate) name: String,
    /// Human-readable description of the agent's responsibilities.
    pub(crate) description: String,
    /// Base JSON-RPC endpoint URL for sending messages and task operations.
    pub(crate) url: String,
    /// Semantic version string of the agent implementation.
    pub(crate) version: String,
    /// Supported A2A protocol specification version (defaults to `"0.3.0"`).
    #[serde(alias = "protocol_version")]
    pub(crate) protocol_version: String,
    /// Optional provider organization attribution.
    #[get(skip)]
    pub(crate) provider: Option<A2aAgentProvider>,
    /// Declared transport and protocol feature flags.
    pub(crate) capabilities: A2aAgentCapabilities,
    /// Default supported input MIME content types.
    #[serde(alias = "default_input_modes")]
    pub(crate) default_input_modes: Vec<String>,
    /// Default supported output MIME content types.
    #[serde(alias = "default_output_modes")]
    pub(crate) default_output_modes: Vec<String>,
    /// Advertised skills exposed by this agent.
    pub(crate) skills: Vec<A2aAgentSkill>,
    /// Whether `agent/authenticatedExtendedCard` is supported.
    #[get(type(copy))]
    #[serde(alias = "supports_authenticated_extended_card")]
    pub(crate) supports_authenticated_extended_card: bool,
}

/// File metadata and payload descriptor carried inside [`A2aPart::File`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aFileContent {
    /// Optional original filename.
    #[get(skip)]
    pub(crate) name: Option<String>,
    /// Optional MIME media type string.
    #[get(skip)]
    #[serde(alias = "mime_type")]
    pub(crate) mime_type: Option<String>,
    /// Optional Base64-encoded inline binary content.
    #[get(skip)]
    pub(crate) bytes: Option<String>,
    /// Optional external URI referencing the file payload.
    #[get(skip)]
    pub(crate) uri: Option<String>,
}

/// Conversational message exchanged in an A2A `message/send`, `message/stream`, or task history payload.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aMessage {
    /// Unique identifier for this message.
    #[serde(alias = "message_id")]
    pub(crate) message_id: String,
    /// Participant role (`user` or `agent`).
    #[get(type(copy))]
    pub(crate) role: A2aRole,
    /// Ordered typed content parts belonging to this message.
    pub(crate) parts: Vec<A2aPart>,
    /// Optional task identifier associated with this message.
    #[get(skip)]
    #[serde(alias = "task_id")]
    pub(crate) task_id: Option<String>,
    /// Optional conversation context identifier associated with this message.
    #[get(skip)]
    #[serde(alias = "context_id")]
    pub(crate) context_id: Option<String>,
    /// A2A v0.3 discriminator (`"message"`).
    pub(crate) kind: String,
}

/// Named deliverable output artifact produced during execution of an [`A2aTask`].
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aArtifact {
    /// Stable artifact identifier within the parent task.
    #[serde(alias = "artifact_id")]
    pub(crate) artifact_id: String,
    /// Human-readable artifact title.
    pub(crate) name: String,
    /// Optional summary describing this artifact.
    #[get(skip)]
    pub(crate) description: Option<String>,
    /// Ordered content parts forming the artifact output.
    pub(crate) parts: Vec<A2aPart>,
}

/// Snapshot of an [`A2aTask`]'s lifecycle state, optional agent message, and ISO-8601 timestamp.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aTaskStatus {
    /// Current lifecycle state of the task.
    #[get(type(copy))]
    pub(crate) state: A2aTaskState,
    /// Optional latest agent status message.
    #[get(skip)]
    pub(crate) message: Option<A2aMessage>,
    /// Timestamp string recording when this status was produced.
    pub(crate) timestamp: String,
}

/// Complete A2A protocol task resource returned by `message/send`, `tasks/get`, and `tasks/cancel`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aTask {
    /// Unique task identifier.
    pub(crate) id: String,
    /// Conversation context identifier grouping related tasks (supports v0.2 `sessionId` alias).
    #[serde(alias = "context_id", alias = "sessionId")]
    pub(crate) context_id: String,
    /// Current task lifecycle status and optional status message.
    pub(crate) status: A2aTaskStatus,
    /// Deliverable artifacts emitted by this task.
    pub(crate) artifacts: Vec<A2aArtifact>,
    /// Ordered conversational message history recorded for this task.
    pub(crate) history: Vec<A2aMessage>,
    /// A2A v0.3 discriminator (`"task"`).
    pub(crate) kind: String,
}

/// Standard JSON-RPC 2.0 error object returned in [`A2aJsonRpcResponse`].
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct A2aJsonRpcError {
    /// Numeric JSON-RPC / A2A error code.
    #[get(type(copy))]
    pub(crate) code: i32,
    /// Concise human-readable error message.
    pub(crate) message: String,
    /// Optional structured diagnostic payload.
    #[get(skip)]
    pub(crate) data: Option<serde_json::Value>,
}

/// Standard JSON-RPC 2.0 request envelope used by all A2A RPC calls.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct A2aJsonRpcRequest {
    /// Protocol version string (`"2.0"`).
    pub(crate) jsonrpc: String,
    /// Caller-supplied correlation identifier (string, integer, or null).
    pub(crate) id: serde_json::Value,
    /// Target A2A RPC method name (`message/send`, `message/stream`, `tasks/get`, `tasks/cancel`, etc.).
    pub(crate) method: String,
    /// Structured JSON parameter object for the method.
    pub(crate) params: serde_json::Value,
}

/// Standard JSON-RPC 2.0 response envelope returned by A2A servers.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct A2aJsonRpcResponse {
    /// Protocol version string (`"2.0"`).
    pub(crate) jsonrpc: String,
    /// Matching request correlation identifier.
    pub(crate) id: serde_json::Value,
    /// Successful JSON result payload when the call succeeded.
    #[get(skip)]
    pub(crate) result: Option<serde_json::Value>,
    /// Error object when the call failed.
    #[get(skip)]
    pub(crate) error: Option<A2aJsonRpcError>,
}

/// Persisted remote A2A peer registration entry stored in `~/.euv-agent/a2a_peers.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aPeerProfile {
    /// Stable local identifier slug for this remote peer.
    pub(crate) id: String,
    /// Human-readable peer display name.
    pub(crate) name: String,
    /// Base URL or JSON-RPC endpoint URL of the remote A2A agent.
    pub(crate) url: String,
    /// Optional Bearer authentication token sent in `Authorization: Bearer <token>`.
    #[serde(alias = "bearer_token")]
    pub(crate) bearer_token: String,
    /// Whether this remote peer is enabled for LLM discovery and delegation.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Last discovered [`A2aAgentCard`] cached for offline inspection.
    #[get(skip)]
    pub(crate) card: Option<A2aAgentCard>,
    /// Timestamp string of the most recent successful Agent Card discovery.
    #[serde(alias = "last_discovered_at")]
    pub(crate) last_discovered_at: String,
}

/// Persisted local A2A server configuration stored alongside registered peers in `~/.euv-agent/a2a_peers.json`.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aServerConfig {
    /// Whether the local A2A server is configured to run.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Local TCP socket bind address (default `"127.0.0.1:9420"`).
    #[serde(alias = "bind_addr")]
    pub(crate) bind_addr: String,
    /// Optional shared Bearer authentication token required on incoming JSON-RPC calls.
    #[serde(alias = "auth_token")]
    pub(crate) auth_token: String,
    /// Advertised agent display name in the local Agent Card.
    #[serde(alias = "agent_name")]
    pub(crate) agent_name: String,
    /// Advertised agent description in the local Agent Card.
    #[serde(alias = "agent_description")]
    pub(crate) agent_description: String,
}

/// Root persistent JSON document saved at `~/.euv-agent/a2a_peers.json`.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct A2aPeerStore {
    /// Schema version for forward-compatible evolution.
    #[get(type(copy))]
    #[serde(alias = "schema_version")]
    pub(crate) schema_version: u32,
    /// Local A2A server configuration.
    pub(crate) server: A2aServerConfig,
    /// Registered remote A2A peer profiles.
    pub(crate) peers: Vec<A2aPeerProfile>,
}
