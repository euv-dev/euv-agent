use super::*;

/// Lifecycle state of an Agent2Agent (A2A) protocol task across v0.2 and v0.3 specifications.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum A2aTaskState {
    /// Task has been received and queued by the remote agent.
    #[default]
    Submitted,
    /// Remote agent is actively executing the task.
    Working,
    /// Remote agent requires additional user input before continuing.
    #[serde(alias = "input_required")]
    InputRequired,
    /// Task completed successfully with final status and optional artifacts.
    Completed,
    /// Task terminated with an execution error.
    Failed,
    /// Task was explicitly canceled prior to completion.
    #[serde(alias = "cancelled")]
    Canceled,
    /// Task was rejected by the remote agent before execution.
    Rejected,
    /// Task requires additional authentication credentials to proceed.
    #[serde(alias = "auth_required")]
    AuthRequired,
}

/// Conversational participant role inside an A2A [`A2aMessage`].
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "lowercase")]
pub enum A2aRole {
    /// Originating caller or delegating client agent.
    #[default]
    User,
    /// Responding remote A2A agent.
    Agent,
}

/// Typed content part carried inside an [`A2aMessage`] or [`A2aArtifact`].
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum A2aPart {
    /// Plain UTF-8 or Markdown text payload.
    Text {
        /// UTF-8 text content of this message or artifact part.
        #[serde(default)]
        text: String,
    },
    /// Embedded or URI-referenced binary/text file attachment.
    File {
        /// Structured file metadata and inline/URI content descriptor.
        #[serde(default)]
        file: A2aFileContent,
    },
    /// Arbitrary structured JSON payload exchanged between agents.
    Data {
        /// Structured JSON object or value carried by the part.
        #[serde(default)]
        data: serde_json::Value,
    },
}

/// Real-time Server-Sent Events (SSE) payload emitted during A2A `message/stream` execution.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum A2aStreamEvent {
    /// Incremental or terminal task lifecycle status update.
    #[serde(rename = "status-update")]
    StatusUpdate {
        /// Identifier of the task whose status changed.
        #[serde(default, rename = "taskId", alias = "task_id")]
        task_id: String,
        /// Conversation context identifier grouping related tasks.
        #[serde(default, rename = "contextId", alias = "context_id")]
        context_id: String,
        /// Updated task status payload.
        #[serde(default)]
        status: A2aTaskStatus,
        /// Whether this event terminates the SSE stream.
        #[serde(default, rename = "final", alias = "is_final")]
        is_final: bool,
    },
    /// Incremental or final artifact chunk produced by the remote agent.
    #[serde(rename = "artifact-update")]
    ArtifactUpdate {
        /// Identifier of the task that produced this artifact update.
        #[serde(default, rename = "taskId", alias = "task_id")]
        task_id: String,
        /// Conversation context identifier grouping related tasks.
        #[serde(default, rename = "contextId", alias = "context_id")]
        context_id: String,
        /// Artifact payload produced by the task.
        #[serde(default)]
        artifact: A2aArtifact,
        /// Whether this chunk appends to a previously emitted artifact with the same ID.
        #[serde(default)]
        append: bool,
        /// Whether this chunk completes the artifact stream.
        #[serde(default, rename = "lastChunk", alias = "last_chunk")]
        last_chunk: bool,
    },
}
