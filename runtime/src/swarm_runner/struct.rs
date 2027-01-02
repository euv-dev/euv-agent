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
    /// Per-task resume notifiers signaled when a `Waiting` task is resumed or cancelled.
    pub(crate) resume_notifiers: HashMap<String, Arc<Notify>>,
    /// Human-readable waiting prompt recorded for tasks suspended in `Waiting`.
    pub(crate) waiting_reasons: HashMap<String, String>,
    /// Buffered terminal and waiting task records awaiting coordinator turn-boundary flush.
    pub(crate) coalesced_buffer: VecDeque<AsyncSubAgentTaskRecord>,
    /// Recent coalesced flush timestamps in Unix epoch milliseconds enforcing the 60-second window.
    pub(crate) recent_flush_epochs_ms: VecDeque<u64>,
    /// `true` while the parent coordinator is actively executing a turn and deferring delivery.
    pub(crate) in_turn: bool,
    /// Active non-overlapping handoff keys claimed by in-flight handoffs.
    pub(crate) active_handoff_keys: HashSet<String>,
    /// Reference count of active foreground reviews preventing premature task closure.
    pub(crate) active_foreground_reviews: usize,
    /// `true` while the human user is actively typing in the composer; defers background flushes to avoid stealing focus.
    pub(crate) user_typing: bool,
    /// `true` while context compaction is running; parks arriving background events until idle.
    pub(crate) compacting: bool,
    /// Bounded FIFO queue of live streaming events emitted by running async sub-agents.
    pub(crate) live_events: VecDeque<(String, LlmStreamEvent)>,
    /// Rich completed handover reports keyed by task ID or agent name awaiting final task merge.
    pub(crate) pending_handovers: HashMap<String, HandoverReport>,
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
    /// Optional live event listener invoked immediately whenever a background sub-agent emits a streaming event.
    pub(crate) live_event_listener: Arc<RwLock<Option<SubAgentLiveEventListener>>>,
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

/// Runtime guardrail enforcing a scoped sub-agent's `allowed_tools`, `max_tool_rounds`, `token_budget`, and delegation `depth`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SubAgentContractGuard {
    /// Normalized lowercase tool allowlist (empty inherits role-based tool filtering).
    pub(crate) allowed_tools: Vec<String>,
    /// Maximum tool-calling rounds permitted (`0` disables the round ceiling).
    #[get(type(copy))]
    pub(crate) max_tool_rounds: usize,
    /// Maximum total prompt and completion token budget (`0` disables the token ceiling).
    #[get(type(copy))]
    pub(crate) token_budget: u32,
    /// Delegation depth (`0` = root, `>= 1` denies nested sub-agent spawning).
    #[get(type(copy))]
    pub(crate) depth: u8,
    /// Number of tool-calling rounds recorded so far.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) rounds_used: usize,
    /// Cumulative prompt and completion tokens recorded so far.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) tokens_used: u64,
}

/// Namespace entry point exposing deterministic swarm handover ingestion and blackboard coordination helpers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SwarmRunner;
