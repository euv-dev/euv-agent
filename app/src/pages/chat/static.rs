use super::*;

thread_local! {
    /// Thread-local single-slot cache of the most recently computed topology DAG layout keyed by `(graph_fingerprint, bounds_bits)`.
    pub(crate) static TOPOLOGY_DAG_LAYOUT_CACHE: RefCell<Option<TopologyDagLayoutCacheEntry>> =
        const { RefCell::new(None) };
}
