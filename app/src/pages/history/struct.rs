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

/// Flattened visible row inside the recursive sidebar sub-session tree carrying rail continuity and status rollup metadata.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub(crate) struct FlattenedThreadTreeRow {
    /// Index of the thread metadata entry inside the active `ThreadSidebarRowMeta` slice.
    #[get(type(copy))]
    pub(crate) entry_index: usize,
    /// Zero-based tree nesting depth (`0` for root threads).
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Total count of reachable descendant sub-session threads.
    #[get(type(copy))]
    pub(crate) descendant_count: usize,
    /// Whether this thread's sub-session children are currently expanded.
    #[get(type(copy))]
    pub(crate) is_expanded: bool,
    /// Whether this row is the final sibling under its immediate parent.
    #[get(type(copy))]
    pub(crate) is_last_sibling: bool,
    /// Whether this row is the active thread or an ancestor of the active thread.
    #[get(type(copy))]
    pub(crate) is_on_active_path: bool,
    /// Per-ancestor continuation rail flags (`(continues_below, is_active_ancestor)` for depths `0..depth - 1`).
    #[new(skip)]
    pub(crate) ancestor_rails: Vec<(bool, bool)>,
    /// Highest-priority live or error status across hidden descendants when collapsed (`AwaitingApproval` > `Running` > `Failed`).
    #[get(type(copy))]
    #[new(skip)]
    pub(crate) collapsed_rollup_status: Option<ThreadRunStatus>,
}

/// Borrowed read-only lookup tables passed through recursive sidebar sub-session tree flattening.
#[derive(Clone, Copy, Data, Debug, New)]
pub(crate) struct ThreadTreeFlattenContext<'a> {
    /// Complete thread metadata slice for the sidebar.
    #[get(type(copy))]
    pub(crate) threads: &'a [ThreadSidebarRowMeta],
    /// Borrowed map of parent thread id to direct child metadata indices.
    #[get(type(copy))]
    pub(crate) children_by_parent: &'a HashMap<&'a str, Vec<usize>>,
    /// Set of currently expanded parent thread identifiers.
    #[get(type(copy))]
    pub(crate) expanded: &'a BTreeSet<String>,
    /// Borrowed set of thread identifiers on the active thread's ancestor chain.
    #[get(type(copy))]
    pub(crate) active_ancestors: &'a HashSet<&'a str>,
    /// Live runtime status and pending-approval map keyed by thread id.
    #[get(type(copy))]
    pub(crate) run_struct: &'a BTreeMap<String, (ThreadRunStatus, usize)>,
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
