use super::*;

/// Bounded exponential retry backoff policy with deterministic hash-based jitter.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowRetryPolicy {
    /// Maximum automatic retry attempts after the initial attempt (`0` disables retries).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_retries: u32,
    /// Base delay in milliseconds for retry attempt `0`.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) base_backoff_ms: u64,
    /// Upper cap in milliseconds for exponential backoff and jitter.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_backoff_ms: u64,
    /// Symmetric jitter band expressed in basis points (`0..=10_000`, e.g. `2000` = `+/-20%`).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) jitter_ratio_bps: u16,
}

/// Single task vertex in a [`WorkflowGraph`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowNode {
    /// Unique non-empty identifier within the workflow graph.
    #[serde(default)]
    pub(crate) id: String,
    /// Semantic node category for routing inside [`WorkflowExecutor`].
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) kind: WorkflowNodeKind,
    /// Human-readable display label.
    #[serde(default)]
    pub(crate) label: String,
    /// Arbitrary JSON payload forwarded to the executor.
    #[serde(default)]
    pub(crate) payload: Value,
    /// Identifiers of upstream nodes that must terminate before this node is evaluated.
    #[serde(default)]
    pub(crate) dependencies: Vec<String>,
    /// Scheduling priority (higher runs first; ties break by insertion order and identifier).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) priority: i32,
    /// Optional per-attempt wall-clock timeout in milliseconds.
    #[get(skip)]
    #[serde(default)]
    pub(crate) timeout_ms: Option<u64>,
    /// Retry policy applied when an attempt fails or times out.
    #[serde(default)]
    pub(crate) retry: WorkflowRetryPolicy,
    /// Optional concurrency lane key (`""` is constrained only by the global concurrency limit).
    #[serde(default)]
    pub(crate) lane: String,
    /// Predicate evaluated once dependencies settle.
    #[serde(default)]
    pub(crate) condition: WorkflowCondition,
    /// Behavior when this node terminates in failure.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) failure_policy: WorkflowFailurePolicy,
    /// Optional fallback node identifier triggered only if this node ends in [`WorkflowNodeState::Failed`].
    #[get(skip)]
    #[serde(default)]
    pub(crate) fallback_node_id: Option<String>,
    /// When `true`, failed or skipped dependencies do not automatically skip this node.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) allow_failed_deps: bool,
}

/// Structural and concurrency guardrails protecting the scheduler from runaway graphs.
#[derive(Clone, Copy, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowLimits {
    /// Maximum total vertices including dynamically expanded subtasks.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_nodes: usize,
    /// Maximum longest directed path length.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_depth: usize,
    /// Maximum outbound dependents from any single node.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_fan_out: usize,
    /// Maximum simultaneously executing nodes globally (clamped to `>= 1`).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_global_concurrency: usize,
    /// Default per-lane concurrency cap for non-empty lanes without an explicit override (`0` = unlimited).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) default_lane_concurrency: usize,
    /// Maximum retained lifecycle events in the engine ring buffer.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_events: usize,
}

/// Directed dependency edge (`from` must complete before `to`).
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct WorkflowEdge {
    /// Upstream dependency node identifier.
    #[serde(default)]
    pub(crate) from: String,
    /// Downstream dependent node identifier.
    #[serde(default)]
    pub(crate) to: String,
}

/// Atomic dynamic graph patch appended by a completed node or external caller.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowExpansion {
    /// Newly spawned follow-up nodes.
    #[serde(default)]
    pub(crate) nodes: Vec<WorkflowNode>,
    /// Additional directed dependency edges targeting new or still-`Pending` existing nodes.
    #[serde(default)]
    pub(crate) edges: Vec<WorkflowEdge>,
}

/// Serializable directed acyclic graph representing a workflow plan.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowGraph {
    /// Stable workflow identifier.
    #[serde(default)]
    pub(crate) id: String,
    /// Human-readable workflow title.
    #[serde(default)]
    pub(crate) title: String,
    /// Ordered list of workflow vertices.
    #[serde(default)]
    pub(crate) nodes: Vec<WorkflowNode>,
    /// Arbitrary caller metadata persisted with checkpoints.
    #[serde(default)]
    pub(crate) metadata: BTreeMap<String, Value>,
    /// Initial boolean context flags inspected by [`WorkflowCondition::ContextFlag`].
    #[serde(default)]
    pub(crate) flags: BTreeMap<String, bool>,
}

/// Output returned by a succeeding [`WorkflowExecutor`] call.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowNodeOutput {
    /// Primary text output forwarded to downstream dependents.
    #[serde(default)]
    pub(crate) text: String,
    /// Optional structured JSON payload forwarded to downstream dependents.
    #[serde(default)]
    pub(crate) data: Value,
    /// Optional follow-up subtasks and edges atomically validated and spliced into the running DAG.
    #[serde(default)]
    pub(crate) expansion: WorkflowExpansion,
    /// Context flag updates merged into the workflow before scheduling downstream nodes.
    #[serde(default)]
    pub(crate) set_flags: BTreeMap<String, bool>,
}

/// Per-node runtime execution record captured in snapshots and checkpoints.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowNodeRecord {
    /// Node identifier.
    #[serde(default)]
    pub(crate) node_id: String,
    /// Current lifecycle state.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) state: WorkflowNodeState,
    /// Total execution attempts started (`0` before first dispatch).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) attempts: u32,
    /// Monotonic insertion sequence number for deterministic priority tie-breaking.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) insertion_seq: u64,
    /// Recorded text output after success.
    #[serde(default)]
    pub(crate) output_text: String,
    /// Recorded JSON payload after success.
    #[serde(default)]
    pub(crate) output_data: Value,
    /// Most recent error message from failure, timeout, or cancellation.
    #[get(skip)]
    #[serde(default)]
    pub(crate) error: Option<String>,
    /// Unix epoch timestamp in milliseconds when the latest attempt started.
    #[get(skip)]
    #[serde(default)]
    pub(crate) started_at_ms: Option<u64>,
    /// Unix epoch timestamp in milliseconds when the node reached a terminal state.
    #[get(skip)]
    #[serde(default)]
    pub(crate) finished_at_ms: Option<u64>,
    /// Scheduled Unix epoch timestamp in milliseconds for the next retry attempt.
    #[get(skip)]
    #[serde(default)]
    pub(crate) next_retry_at_ms: Option<u64>,
    /// Cumulative elapsed milliseconds spent executing the latest attempt.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) elapsed_ms: u64,
}

/// Structured lifecycle event emitted by [`WorkflowEngine`].
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowEvent {
    /// Strictly increasing 1-based sequence number.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) seq: u64,
    /// Unix epoch timestamp in milliseconds when emitted.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) timestamp_ms: u64,
    /// Owning workflow identifier.
    #[serde(default)]
    pub(crate) workflow_id: String,
    /// Associated node identifier for node-scoped events.
    #[get(skip)]
    #[serde(default)]
    pub(crate) node_id: Option<String>,
    /// Lifecycle transition kind.
    #[get(type(copy))]
    pub(crate) kind: WorkflowEventKind,
    /// 1-based attempt number when applicable (`0` for workflow-scoped events).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) attempt: u32,
    /// Concise human-readable event detail.
    #[serde(default)]
    pub(crate) detail: String,
}

/// Deterministic progress and state snapshot for UI, slash commands (`/status`), and tests.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowSnapshot {
    /// Workflow identifier.
    #[serde(default)]
    pub(crate) workflow_id: String,
    /// Workflow title.
    #[serde(default)]
    pub(crate) title: String,
    /// Aggregate workflow status.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) status: WorkflowStatus,
    /// Total vertices currently in the graph.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) total_nodes: usize,
    /// Count of `Pending` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) pending_nodes: usize,
    /// Count of `Queued` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) queued_nodes: usize,
    /// Count of `Running` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) running_nodes: usize,
    /// Count of `Retrying` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) retrying_nodes: usize,
    /// Count of `Succeeded` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) succeeded_nodes: usize,
    /// Count of `Failed` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) failed_nodes: usize,
    /// Count of `Skipped` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) skipped_nodes: usize,
    /// Count of `Cancelled` nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) cancelled_nodes: usize,
    /// Whether dispatching is currently paused.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) paused: bool,
    /// Integer terminal completion percentage (`0..=100`).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) progress_percent: u8,
    /// All node records sorted deterministically by `(insertion_seq, node_id)`.
    #[serde(default)]
    pub(crate) nodes: Vec<WorkflowNodeRecord>,
    /// Current workflow boolean context flags.
    #[serde(default)]
    pub(crate) flags: BTreeMap<String, bool>,
}

/// Serializable point-in-time checkpoint supporting session snapshot persistence and lossless rollback.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowCheckpoint {
    /// Schema version (`WORKFLOW_CHECKPOINT_VERSION`).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) version: u32,
    /// Unix epoch timestamp in milliseconds when the checkpoint was created.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) created_at_ms: u64,
    /// Full graph including any dynamically expanded nodes and edges.
    #[serde(default)]
    pub(crate) graph: WorkflowGraph,
    /// Active scheduler limits.
    #[serde(default)]
    pub(crate) limits: WorkflowLimits,
    /// Per-lane concurrency overrides.
    #[serde(default)]
    pub(crate) lane_limits: BTreeMap<String, usize>,
    /// Aggregate workflow status at capture time.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) status: WorkflowStatus,
    /// Whether the engine was paused at capture time.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) paused: bool,
    /// Whether whole-workflow cancellation had been requested.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) cancelled: bool,
    /// Per-node runtime records keyed by node identifier.
    #[serde(default)]
    pub(crate) records: BTreeMap<String, WorkflowNodeRecord>,
    /// Active boolean context flags.
    #[serde(default)]
    pub(crate) flags: BTreeMap<String, bool>,
    /// Sorted identifiers of explicitly cancelled nodes.
    #[serde(default)]
    pub(crate) cancelled_nodes: Vec<String>,
    /// Next 1-based event sequence number.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) next_event_seq: u64,
    /// Next insertion sequence number for dynamically expanded nodes.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) next_insertion_seq: u64,
    /// Buffered lifecycle events at capture time.
    #[serde(default)]
    pub(crate) recent_events: Vec<WorkflowEvent>,
}

/// Execution context supplied to [`WorkflowExecutor`] for one node attempt.
#[derive(Clone, Data, Debug)]
pub struct WorkflowExecutionContext {
    /// Owning workflow identifier.
    pub(crate) workflow_id: String,
    /// Cloned node specification.
    pub(crate) node: WorkflowNode,
    /// Zero-based attempt index (`0` for the first run, `1..=max_retries` for retries).
    #[get(type(copy))]
    pub(crate) attempt: u32,
    /// Text outputs of all succeeded upstream dependencies keyed by node identifier.
    pub(crate) dependency_outputs: BTreeMap<String, String>,
    /// Structured JSON outputs of all succeeded upstream dependencies keyed by node identifier.
    pub(crate) dependency_data: BTreeMap<String, Value>,
    /// Snapshot of workflow boolean context flags at dispatch time.
    pub(crate) flags: BTreeMap<String, bool>,
    /// Shared cooperative cancellation flag set on cancel or timeout.
    #[get(skip)]
    pub(crate) cancel_flag: Arc<AtomicBool>,
    /// Shared notifier signaled immediately on cancel or timeout.
    #[get(skip)]
    pub(crate) cancel_notify: Arc<Notify>,
}

/// Scheduler configuration combining [`WorkflowLimits`] with explicit per-lane concurrency caps.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkflowSchedulerConfig {
    /// Structural and global concurrency limits.
    #[serde(default)]
    pub(crate) limits: WorkflowLimits,
    /// Explicit per-lane concurrency ceilings keyed by non-empty lane name.
    #[serde(default)]
    pub(crate) lane_limits: BTreeMap<String, usize>,
}

/// Closure adapter implementing synchronous [`WorkflowExecutor`].
pub struct WorkflowSyncFnExecutor {
    /// Wrapped thread-safe callback.
    pub(crate) func: WorkflowSyncCallback,
}

/// Closure adapter implementing asynchronous [`WorkflowExecutor`].
pub struct WorkflowAsyncFnExecutor {
    /// Wrapped thread-safe async callback.
    pub(crate) func: WorkflowAsyncCallback,
}

/// Internal mutable state of [`WorkflowEngine`] protected exclusively by `tokio::sync::RwLock`.
#[derive(Debug)]
pub(crate) struct WorkflowEngineState {
    /// Active workflow graph (including dynamic expansions).
    pub(crate) graph: WorkflowGraph,
    /// Validated limits.
    pub(crate) limits: WorkflowLimits,
    /// Explicit per-lane caps.
    pub(crate) lane_limits: BTreeMap<String, usize>,
    /// Aggregate workflow status.
    pub(crate) status: WorkflowStatus,
    /// Whether dispatching is paused.
    pub(crate) paused: bool,
    /// Whether whole-workflow cancellation has been requested.
    pub(crate) cancelled: bool,
    /// Per-node runtime records.
    pub(crate) records: BTreeMap<String, WorkflowNodeRecord>,
    /// Mutable workflow boolean flags.
    pub(crate) flags: BTreeMap<String, bool>,
    /// Node identifiers explicitly cancelled.
    pub(crate) cancelled_nodes: HashSet<String>,
    /// Cancellation handles for currently executing nodes.
    pub(crate) active_cancels: HashMap<String, ActiveCancelHandleSet>,
    /// Bounded FIFO lifecycle event buffer.
    pub(crate) events: VecDeque<WorkflowEvent>,
    /// Next 1-based event sequence number.
    pub(crate) next_event_seq: u64,
    /// Next monotonic insertion sequence number.
    pub(crate) next_insertion_seq: u64,
    /// Monotonic state change counter eliminating lost wakeups in the reactive scheduler loop.
    pub(crate) state_version: u64,
}

/// Internal dispatch ticket created while locking state and executed outside the lock.
#[derive(Debug)]
pub(crate) struct DispatchedNode {
    /// Prepared execution context.
    pub(crate) context: WorkflowExecutionContext,
    /// Supervisor wake notifier fired by cancellation or worker completion.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) supervisor_wake: Arc<Notify>,
    /// Optional per-attempt timeout in milliseconds.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) timeout_ms: Option<u64>,
    /// 1-based attempt number recorded on this dispatch.
    pub(crate) attempt_number: u32,
}

/// Internal completion payload delivered from a node supervisor to the main scheduler loop.
#[derive(Debug)]
pub(crate) struct NodeCompletion {
    /// Node identifier.
    pub(crate) node_id: String,
    /// 1-based attempt number.
    pub(crate) attempt_number: u32,
    /// Whether the node stopped due to explicit cancellation (suppresses retries).
    pub(crate) cancelled: bool,
    /// Elapsed milliseconds spent executing the attempt.
    pub(crate) elapsed_ms: u64,
    /// Execution result.
    pub(crate) outcome: Result<WorkflowNodeOutput, String>,
}

/// RAII guard guaranteeing a panicking async worker writes an error and wakes its supervisor.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct WorkerPanicGuard {
    /// Shared result slot polled by the supervisor.
    pub(crate) slot: Arc<RwLock<Option<Result<WorkflowNodeOutput, String>>>>,
    /// Supervisor notifier awakened if the worker unwinds without storing a result.
    pub(crate) wake: Arc<Notify>,
}

/// Deadlock-free, priority-aware, dynamic DAG workflow scheduler built on `tokio::sync::RwLock`.
#[derive(Clone, Debug)]
pub struct WorkflowEngine {
    /// Shared mutable scheduler state guarded exclusively by `tokio::sync::RwLock`.
    pub(crate) inner: Arc<RwLock<WorkflowEngineState>>,
    /// Reactive wakeup notifier signaled on pause, resume, cancel, expand, and node completion.
    pub(crate) notify: Arc<Notify>,
}
