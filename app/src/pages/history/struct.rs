use super::*;

/// Lightweight metadata projection of an `AgentConversationThread` used by the history sidebar without cloning message payloads.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub(crate) struct ThreadSidebarRowMeta {
    /// Conversation thread identifier.
    pub(crate) id: String,
    /// Conversation display title.
    pub(crate) title: String,
    /// Formatted last-updated timestamp label.
    pub(crate) updated_at: String,
    /// Number of messages currently in the thread.
    #[get(type(copy))]
    pub(crate) message_count: usize,
    /// Persisted terminal/active run status fallback when runtime status map has no live entry.
    #[get(type(copy))]
    pub(crate) last_run_status: ThreadRunStatus,
    /// Persisted run duration in seconds fallback.
    #[get(type(copy))]
    pub(crate) last_run_duration_secs: u64,
    /// Execution target (`Local` or `RemotePc`) determining sidebar grouping and badge.
    pub(crate) execution_target: ThreadExecutionTarget,
    /// Optional parent conversation thread identifier linking sub-agent threads into a recursive tree.
    #[new(skip)]
    pub(crate) parent_thread_id: Option<String>,
    /// Optional delegated sub-agent roster name rendered as a subtle tree badge on child rows.
    #[new(skip)]
    pub(crate) subagent_name: Option<String>,
}

/// Declarative `euv` component rendering the conversation history sidebar pane.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct HistoryPane {
    /// Shared reactive agent client state backing this view.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
