use super::*;

/// GUI-free conversation participant role shared by GUI and CLI frontends and `threads.json`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationRole {
    /// Human end-user message.
    User,
    /// AI assistant reply supporting Markdown, reasoning, tool calls, and citations.
    #[default]
    Assistant,
    /// System or client status notice.
    System,
}

/// GUI-free tool execution pill status shared by GUI and CLI frontends and `threads.json`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationToolStatus {
    /// Queued and awaiting execution.
    #[default]
    Pending,
    /// Actively executing.
    Running,
    /// Completed successfully.
    Succeeded,
    /// Terminated with an error.
    Failed,
}
