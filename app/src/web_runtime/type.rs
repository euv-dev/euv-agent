use super::*;

/// Concurrent per-thread map of in-flight WebAssembly streaming LLM turns keyed by thread ID (`ZERO std::sync::Mutex`).
pub type WebActiveThreadRunMap = Rc<RefCell<BTreeMap<String, WebActiveThreadRun>>>;

/// Snapshot tuple emitted by one WebAssembly incremental stream event (`text`, `reasoning`, `calls`, `blocks`, `timeline`, `tool_hint`, `elapsed_secs`).
pub(crate) type WebStreamTickSnapshot = (
    String,
    String,
    Vec<AgentCallRecord>,
    Vec<DynamicUiBlock>,
    Vec<ChatTimelineSegment>,
    String,
    u64,
);
