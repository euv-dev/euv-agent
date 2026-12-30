use super::*;

/// Live streaming state accumulated for a running child sub-agent conversation thread.
#[derive(Clone, Data, Debug, Default)]
pub struct SubagentChildLiveState {
    /// Accumulated streaming Markdown body text emitted by the child sub-agent.
    pub(crate) streaming_text: String,
    /// Accumulated streaming reasoning trace emitted by the child sub-agent.
    pub(crate) streaming_reasoning: String,
    /// Live call records accumulated during child sub-agent execution.
    pub(crate) live_calls: Vec<AgentCallRecord>,
    /// Live dynamic UI blocks mounted during child sub-agent execution.
    pub(crate) mounted_blocks: Vec<DynamicUiBlock>,
    /// Chronological streaming timeline recorded in arrival order.
    pub(crate) live_timeline: Vec<ChatTimelineSegment>,
}

/// Headless coordinator managing recursive sub-agent child threads, live streaming state, finalization parity, and cycle-safe subtree traversal.
#[derive(Clone, Debug, Default)]
pub struct SubagentTreeCoordinator {
    /// Active live streaming state keyed by child conversation thread identifier.
    pub(crate) live_children: BTreeMap<String, SubagentChildLiveState>,
    /// Monotonic sequence counter for generated child thread identifiers.
    pub(crate) next_thread_seq: u64,
    /// Monotonic sequence counter for generated child message identifiers.
    pub(crate) next_msg_seq: u64,
}
