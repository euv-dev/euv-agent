use super::*;

/// Saved reasoning positions keyed by message identity.
pub(crate) type ReasoningScrollMap = Rc<RefCell<BTreeMap<String, (NodeId, Point)>>>;

/// Persistent per-segment streaming Markdown or reasoning text signals keyed by timeline segment index.
pub(crate) type StreamingSegmentTextMap = Rc<RefCell<BTreeMap<usize, Signal<String>>>>;

/// Persistent per-segment active-tail streaming flags keyed by timeline segment index.
pub(crate) type StreamingSegmentBoolMap = Rc<RefCell<BTreeMap<usize, Signal<bool>>>>;

/// Mounted handles `(chip_root, icon_canvas, label_text, tone_signal)` for an in-place reactive inspector chip.
pub(crate) type InspectorChipNodes = (NodeId, NodeId, NodeId, Signal<ComposerChipTone>);

/// Unpositioned topology nodes, directed edges, and live-active state shared by graph builders.
pub(crate) type TopologyParts = (
    BTreeMap<String, AgentTopologyNode>,
    BTreeMap<(String, String), AgentTopologyEdge>,
    bool,
);
