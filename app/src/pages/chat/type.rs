use super::*;

/// Saved reasoning positions keyed by message identity.
pub(crate) type ReasoningScrollMap = Rc<RefCell<BTreeMap<String, (NodeId, Point)>>>;

/// Persistent per-segment streaming Markdown or reasoning text signals keyed by timeline segment index.
pub(crate) type StreamingSegmentTextMap = Rc<RefCell<BTreeMap<usize, Signal<String>>>>;

/// Persistent per-segment active-tail streaming flags keyed by timeline segment index.
pub(crate) type StreamingSegmentBoolMap = Rc<RefCell<BTreeMap<usize, Signal<bool>>>>;

/// Unpositioned topology nodes, directed edges, and live-active state shared by graph builders.
pub(crate) type TopologyParts = (
    BTreeMap<String, AgentTopologyNode>,
    BTreeMap<(String, String), AgentTopologyEdge>,
    bool,
);

/// Cached mounted message subtree nodes paired with their render fingerprint, keyed by message ID.
pub(crate) type MessageSubtreeCache = Rc<RefCell<HashMap<String, (u64, Vec<NodeId>)>>>;

/// Cached `(fingerprint, bounds_bits, layout_map)` entry avoiding redundant DAG layout allocations during hover and paint.
pub(crate) type TopologyDagLayoutCacheEntry = (u64, [u32; 4], BTreeMap<String, Rect>);
