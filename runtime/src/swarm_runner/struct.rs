use super::*;

/// Internal mutable state guarded by [`RwLock`] inside [`AsyncSubAgentScheduler`].
#[derive(Debug, Default)]
pub(crate) struct AsyncSubAgentSchedulerInner {
    /// Configured and dynamically created sub-agent profiles plus concurrency guardrails.
    pub(crate) store: SubAgentConfigStore,
    /// Ordered history of scheduled, running, and completed async sub-agent tasks.
    pub(crate) tasks: Vec<AsyncSubAgentTaskRecord>,
    /// Cooperative cancellation flags indexed by task identifier.
    pub(crate) cancel_flags: HashMap<String, Arc<AtomicBool>>,
    /// FIFO inbox holding newly finished task records until drained by the host UI or session.
    pub(crate) completed_inbox: VecDeque<AsyncSubAgentTaskRecord>,
    /// Monotonic sequence counter assigning `task-1`, `task-2`, ... identifiers.
    pub(crate) next_task_seq: u64,
}

/// Lock-free-reader asynchronous sub-agent scheduler backed by `tokio::sync::RwLock`, `Notify`, and `Semaphore` (zero `std::sync::Mutex`).
#[derive(Clone)]
pub struct AsyncSubAgentScheduler {
    /// Shared async read-write state for profiles, tasks, cancellation flags, and completed inbox.
    pub(crate) inner: Arc<RwLock<AsyncSubAgentSchedulerInner>>,
    /// Reactive wakeup notifier signaled whenever any task changes state or finishes.
    pub(crate) state_notify: Arc<Notify>,
    /// Optional registered live LLM + tool work executor replacing the fallback echo stub when configured by the host client.
    pub(crate) work_executor: Arc<RwLock<Option<SubAgentWorkExecutor>>>,
    /// Dynamic semaphore holder capping simultaneous running sub-agents to `max_concurrent_agents`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) concurrency_sem: Arc<RwLock<Arc<Semaphore>>>,
}

/// Weakly held profile lookup handle derived from [`AsyncSubAgentScheduler`] without retaining the scheduler or its registered work executor.
#[derive(Clone, Debug)]
pub struct SubAgentProfileLookup {
    /// Weak reference to the owning scheduler's synchronized profile store.
    pub(crate) inner: Weak<RwLock<AsyncSubAgentSchedulerInner>>,
}
