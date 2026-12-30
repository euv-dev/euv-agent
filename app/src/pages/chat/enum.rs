/// Visual tone variants for unified composer toolbar action chips.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ComposerChipTone {
    /// Default idle surface tone (`card` background, `border` stroke, `foreground` label and icon).
    #[default]
    Neutral,
    /// Solid primary emphasis for active recording or speech playback states.
    PrimaryActive,
    /// Subtle warning tint for active `Send: Interrupt` dispatch mode.
    WarningActive,
    /// Subtle primary tint for clearable queued prompt counters.
    AccentQueue,
}

/// Grouped render unit emitted from a chat timeline after collapsing consecutive tool-call bursts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChatTimelineRenderUnit {
    /// Non-call timeline segment referenced by its original index in the slice.
    Segment(usize),
    /// Single isolated tool, MCP, skill, or client-control call rendered directly as one card.
    SingleCall(String),
    /// Consecutive run of two or more tool calls collapsed into one compact expandable summary drawer.
    CallBurst {
        /// Stable group key persisted in `expanded_call_group_ids`.
        group_id: String,
        /// Ordered call record identifiers belonging to this consecutive burst.
        call_ids: Vec<String>,
    },
}

/// Auto-scroll policy resolved for the chat timeline when new messages or streaming tokens arrive.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SmartScrollAction {
    /// Active turn still fits inside the viewport, so auto-scroll tracks the bottom anchor.
    #[default]
    FollowBottom,
    /// Active turn grew taller than the viewport, so the viewport holds at the turn start to protect unread prose.
    HoldTurnStart,
    /// User manually scrolled up into history, so automatic viewport movement stays paused.
    UserScrolledAway,
}

/// Hierarchical layer tier for nodes rendered inside the live Agent Call Topology Graph.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TopologyNodeLayer {
    /// Layer 0 root coordinator or active primary model agent.
    #[default]
    Coordinator,
    /// Layer 1 delegated Swarm workers, subagents, and remote A2A peer agents.
    AgentPeer,
    /// Layer 2 MCP servers, progressive skills, plugins, and workspace tool domains.
    ToolDomain,
}

/// Aggregate execution status indicator displayed on an Agent Call Topology Graph node.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TopologyNodeStatus {
    /// Node is registered or discovered with no active or recent calls.
    #[default]
    Idle,
    /// Node currently has an in-flight call or actively running Swarm worker.
    Running,
    /// Node has a call paused waiting for interactive user approval.
    AwaitingApproval,
    /// All recorded calls for this node completed cleanly.
    Succeeded,
    /// One or more calls for this node failed, were cancelled, or the worker was killed.
    Failed,
}

/// Filter category selected in the detached Calls Inspector drawer segmented control.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ChatCallsInspectorFilter {
    /// Display every merged live and persisted execution record.
    #[default]
    All,
    /// Display workspace, plugin, and client-control tool calls.
    Tools,
    /// Display MCP server tool calls.
    Mcp,
    /// Display progressive skill loads.
    Skills,
    /// Display only failed or cancelled execution records.
    Errors,
}
