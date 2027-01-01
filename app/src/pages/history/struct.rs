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

/// Retained per-row visual handles enabling O(1) in-place active thread restyling without rebuilding the history list.
pub(crate) struct HistoryRowVisuals {
    /// Root clickable row node.
    pub(crate) item_node: NodeId,
    /// Title text node whose font weight toggles on active state changes.
    pub(crate) title_text_node: NodeId,
    /// Shared resting background color read by hover/press effects.
    pub(crate) idle_bg_cell: Rc<Cell<Color>>,
    /// Shared pressed background color read by hover/press effects.
    pub(crate) press_bg_cell: Rc<Cell<Color>>,
    /// Resting background when this row is active.
    pub(crate) active_idle_bg: Color,
    /// Resting background when this row is inactive.
    pub(crate) inactive_idle_bg: Color,
    /// Pressed background when this row is active.
    pub(crate) active_press_bg: Color,
    /// Pressed background when this row is inactive.
    pub(crate) inactive_press_bg: Color,
    /// Whether this row is in approval-waiting state (always emphasized).
    pub(crate) is_approval: bool,
    /// Whether this row is multi-selected.
    pub(crate) is_selected: bool,
}
