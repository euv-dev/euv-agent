use super::*;

/// Saved reasoning positions keyed by message identity.
pub(crate) type ReasoningScrollMap = Rc<RefCell<BTreeMap<String, (NodeId, Point)>>>;

/// Unpositioned topology nodes, directed edges, and live-active state shared by graph builders.
pub(crate) type TopologyParts = (
    BTreeMap<String, AgentTopologyNode>,
    BTreeMap<(String, String), AgentTopologyEdge>,
    bool,
);
