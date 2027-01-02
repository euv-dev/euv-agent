use super::*;

/// Stateless namespace struct hosting tool/MCP hazard classification, DAG compilation, and dynamic ready-queue hybrid parallel/serial execution.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolExecutionScheduler;

/// Debug-safe cloneable handle storing an optional lock-free [`SharedPluginDispatcher`] inside [`AgentRuntimeEngine`].
#[derive(Clone, Default)]
pub struct ParallelPluginDispatcherHandle {
    /// Optional thread-safe plugin and MCP tool dispatcher.
    pub(crate) dispatcher: Option<SharedPluginDispatcher>,
}

/// Internal queue and live thread counter for [`DagWorkerPool`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DagWorkerPoolState {
    /// Pending worker tasks awaiting pickup by persistent pool threads.
    pub(crate) queue: VecDeque<DagPoolJob>,
    /// Number of persistent OS threads spawned so far (capped by `max_workers`).
    pub(crate) spawned: usize,
    /// Number of persistent worker threads currently idle waiting on the condvar.
    pub(crate) idle: usize,
}

/// Process-wide persistent bounded worker thread pool eliminating per-turn OS thread creation in [`execute_tool_plan_dag`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DagWorkerPool {
    /// Shared queue mutex and wakeup condvar.
    pub(crate) shared: Arc<(Mutex<DagWorkerPoolState>, Condvar)>,
    /// Maximum persistent worker threads permitted.
    pub(crate) max_workers: usize,
}

/// Stack-allocated completion barrier ensuring all scoped pool workers finish before borrowed references are dropped.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DagScopeBarrier {
    /// Remaining active worker jobs in the current scoped batch.
    pub(crate) pending: Mutex<usize>,
    /// Notification condvar signaled when `pending` reaches zero.
    pub(crate) done: Condvar,
}

/// RAII drop guard that unconditionally blocks until every scoped job on [`DagWorkerPool`] completes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DagScopeBarrierGuard<'a> {
    /// Borrowed completion barrier anchored on the caller's stack.
    pub(crate) barrier: &'a DagScopeBarrier,
}

/// Shared mutable state coordinating the zero-spin dynamic ready-queue DAG worker pool.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DagSchedulerState<T> {
    /// Remaining unsatisfied dependency count per node.
    pub(crate) remaining_deps: Vec<usize>,
    /// FIFO ready queue of worker-thread-eligible node indices.
    pub(crate) worker_ready: VecDeque<usize>,
    /// FIFO ready queue of coordinator-thread-only node indices.
    pub(crate) main_ready: VecDeque<usize>,
    /// Active in-flight count indexed by interned `u16` MCP server identifier.
    pub(crate) mcp_inflight: Vec<usize>,
    /// Currently executing node count across worker and coordinator threads.
    pub(crate) active_inflight: usize,
    /// Peak simultaneous in-flight count observed across the batch.
    pub(crate) max_parallelism: usize,
    /// Total completed node count.
    pub(crate) completed_count: usize,
    /// Count of nodes executed on worker threads.
    pub(crate) worker_executed: usize,
    /// Count of nodes executed on the coordinator thread.
    pub(crate) main_executed: usize,
    /// Sum of individual node execution durations in milliseconds.
    pub(crate) sum_duration_ms: u64,
    /// Indexed execution outputs aligned `0..N` with original call order.
    pub(crate) results: Vec<Option<T>>,
    /// Set to `true` when cancellation or approval pause halts further dispatch.
    pub(crate) halted: bool,
}
