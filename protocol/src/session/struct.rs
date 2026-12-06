use super::*;

/// Single persisted agent conversation message with optional parsed native dynamic UI blocks.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AgentMessageRecord {
    /// Stable message identifier.
    pub(crate) id: String,
    /// Role tag (`user`, `assistant`, or `system`).
    pub(crate) role: String,
    /// Visible author display label.
    pub(crate) author: String,
    /// Formatted timestamp string.
    pub(crate) timestamp: String,
    /// Raw Markdown text (may include fenced `euv-ui` blocks).
    pub(crate) markdown: String,
    /// Extracted native dynamic UI blocks associated with this message.
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Originating device identifier (PC or Mobile).
    pub(crate) origin_device: String,
}

/// Serializable full workspace session snapshot synchronizing PC and Mobile views.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct WorkspaceSessionSnapshot {
    /// Active local or remote workspace root directory.
    pub(crate) workspace_root: String,
    /// Currently previewed or edited file relative path.
    pub(crate) active_file: String,
    /// Active permission policy mode.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Active mainstream agent CLI harness.
    #[get(type(copy))]
    pub(crate) harness: AgentHarnessKind,
    /// Ordered conversation turns.
    pub(crate) messages: Vec<AgentMessageRecord>,
    /// Progressive 3-tier rule and skill disclosure state (zero built-ins).
    pub(crate) progressive: ProgressiveContextState,
    /// Active Antigravity Swarm session state.
    pub(crate) swarm: SwarmSession,
}
