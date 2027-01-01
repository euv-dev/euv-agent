use super::*;

/// Deterministic visual and telemetry node in the live Agent Call Topology Graph.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct AgentTopologyNode {
    /// Stable unique identifier for graph edges and interactive selection.
    pub(crate) id: String,
    /// Concise display label painted inside the node card.
    pub(crate) label: String,
    /// Short functional role badge (for example `Coordinator`, `Swarm`, `A2A`, `MCP`, or `Tool`).
    pub(crate) role_badge: String,
    /// Hierarchical layer placement controlling vertical band assignment.
    #[get(type(copy))]
    pub(crate) layer: TopologyNodeLayer,
    /// Current aggregate execution status controlling indicator color.
    #[get(type(copy))]
    pub(crate) status: TopologyNodeStatus,
    /// Total number of calls or delegations associated with this node.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) call_count: usize,
    /// Number of failed, cancelled, or killed executions associated with this node.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) failed_count: usize,
    /// Cumulative execution latency in milliseconds across calls targeting this node.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) total_duration_ms: u64,
    /// Most recent invoked tool name, delegation target, or role summary.
    #[new(skip)]
    pub(crate) latest_target: String,
    /// Concise preview of the latest output, error, or board message.
    #[new(skip)]
    pub(crate) latest_preview: String,
    /// Deterministic normalized horizontal center coordinate in `(0.0, 1.0)`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) norm_x: f32,
    /// Deterministic normalized vertical center coordinate in `(0.0, 1.0)`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) norm_y: f32,
    /// First 1-based chronological invocation sequence observed for this node (`0` for root coordinator).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) first_seq: usize,
}

/// Directed weighted call edge linking two nodes in the live Agent Call Topology Graph.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct AgentTopologyEdge {
    /// Source node identifier (caller or delegator).
    pub(crate) from_id: String,
    /// Destination node identifier (callee, peer, MCP server, or tool domain).
    pub(crate) to_id: String,
    /// Total directed invocations or messages along this edge.
    #[get(type(copy))]
    pub(crate) call_count: usize,
    /// `true` while an active running call or working delegation is traversing this edge.
    #[get(type(copy))]
    pub(crate) active_running: bool,
    /// Count of failed or cancelled calls along this edge.
    #[get(type(copy))]
    pub(crate) failed_count: usize,
    /// Cumulative latency in milliseconds across calls along this edge.
    #[get(type(copy))]
    pub(crate) total_duration_ms: u64,
    /// Latest call target or message label associated with this edge.
    pub(crate) latest_label: String,
    /// First 1-based chronological invocation sequence observed along this directed edge.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) first_seq: usize,
}

/// Layered directed graph snapshot rendered by the live GPU-vector Agent Call Topology inspector.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct AgentCallTopologyGraph {
    /// Ordered layer-sorted topology nodes with precomputed normalized `(x, y)` coordinates.
    pub(crate) nodes: Vec<AgentTopologyNode>,
    /// Directed call and delegation edges connecting nodes across layers.
    pub(crate) edges: Vec<AgentTopologyEdge>,
    /// `true` while any streaming call or Swarm worker is actively running.
    #[get(type(copy))]
    pub(crate) live_active: bool,
}

/// Memoized streaming OpenUI fence parse cache avoiding redundant full-buffer `DynamicUiBlock::parse_ai_response_segments` passes on trailing prose tokens.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct StreamingOpenUiParseCache {
    /// Byte offset immediately following the closing fence line of the last completed OpenUI block.
    #[get(type(copy))]
    pub(crate) closed_prefix_len: usize,
    /// Fast hash fingerprint of the cached closed OpenUI prefix bytes.
    #[get(type(copy))]
    pub(crate) closed_prefix_hash: u64,
    /// Byte offset at the end of the last complete newline-terminated trailing prose line already verified fence-free after `closed_prefix_len`.
    #[get(type(copy))]
    pub(crate) closed_tail_line_end: usize,
    /// Byte offset at the end of the last complete newline-terminated line already verified to contain no OpenUI fence header.
    #[get(type(copy))]
    pub(crate) scanned_line_end: usize,
    /// Sampled constant-time fingerprint of the already-scanned fence-free prefix `&clean_raw[..scanned_line_end]`.
    #[get(type(copy))]
    pub(crate) scanned_prefix_hash: u64,
    /// Whether `closed_blocks` reflects a completed OpenUI prefix ready for trailing-prose reuse.
    #[get(type(copy))]
    pub(crate) has_closed_ui: bool,
    /// Compiled Markdown prose extracted from `&clean_raw[..closed_prefix_len]`.
    pub(crate) closed_prefix_prose: String,
    /// Compiled native dynamic UI blocks extracted from `&clean_raw[..closed_prefix_len]`.
    pub(crate) closed_blocks: Vec<DynamicUiBlock>,
}

/// Declarative `euv` component rendering the primary Chat conversation, streaming Markdown, and composer panel with `PageRetention::Freeze` retention.
#[component(retention = Freeze)]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct ChatPanel {
    /// Shared reactive agent client state backing chat turns, attachments, and inspector traces.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// `true` when rendered inside a compact mobile viewport.
    #[get(type(copy))]
    pub(crate) is_compact: bool,
    /// Logical viewport height in pixels.
    #[get(type(copy))]
    pub(crate) vp_height: f32,
}

/// Declarative `euv` component rendering the interactive GPU-vector Agent Call Topology graph panel.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct AgentCallTopologyPanel {
    /// Layered directed topology graph snapshot to visualize.
    pub(crate) graph: AgentCallTopologyGraph,
    /// Shared reactive agent client state backing topology node selection.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// `true` when rendered inside a compact mobile viewport.
    #[get(type(copy))]
    pub(crate) is_compact: bool,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering the fullscreen 2D-scrollable live Agent Call Topology viewer.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct TopologyFullscreenModal {
    /// Shared reactive agent client state backing the live topology graph and overlay stack.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Zero-allocation [`fmt::Write`] sink forwarding formatted bytes directly into a [`DefaultHasher`].
pub(crate) struct HasherFmtSink<'a> {
    /// Target hasher receiving formatted byte slices without intermediate heap buffers.
    pub(crate) hasher: &'a mut DefaultHasher,
}
