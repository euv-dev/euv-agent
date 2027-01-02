/// Current schema version for `~/.euv-agent/threads.json` persistence bundles.
pub const CONVERSATION_BUNDLE_VERSION: u32 = 1;

/// Default display title assigned to newly created or untitled conversation threads.
pub const CONVERSATION_DEFAULT_THREAD_TITLE: &str = "New Conversation";

/// Maximum UTF-8 byte budget retained per persisted tool-call argument or output field.
pub const CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES: usize = 8_192;

/// Markdown body prefix identifying delegated sub-agent completion reports.
pub const CONVERSATION_SUBAGENT_REPORT_PREFIX: &str = "**Sub-agent";

/// Wire string representation for [`ConversationRole::User`].
pub const CONVERSATION_ROLE_USER: &str = "user";

/// Wire string representation for [`ConversationRole::Assistant`].
pub const CONVERSATION_ROLE_ASSISTANT: &str = "assistant";

/// Wire string representation for [`ConversationRole::System`].
pub const CONVERSATION_ROLE_SYSTEM: &str = "system";

/// Wire string representation for [`ConversationToolStatus::Pending`].
pub const CONVERSATION_TOOL_STATUS_PENDING: &str = "pending";

/// Wire string representation for [`ConversationToolStatus::Running`].
pub const CONVERSATION_TOOL_STATUS_RUNNING: &str = "running";

/// Wire string representation for [`ConversationToolStatus::Succeeded`].
pub const CONVERSATION_TOOL_STATUS_SUCCEEDED: &str = "succeeded";

/// Wire string representation for [`ConversationToolStatus::Failed`].
pub const CONVERSATION_TOOL_STATUS_FAILED: &str = "failed";

/// Ellipsis suffix appended when truncating oversized persisted call payloads.
pub(crate) const CONVERSATION_ELLIPSIS: &str = "...";
