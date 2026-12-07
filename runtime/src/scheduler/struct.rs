use super::*;

/// Structured output returned by a scheduled task executor upon successful completion.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct ScheduleRunOutput {
    /// Concise output summary persisted in the task's execution history.
    pub(crate) output_preview: String,
    /// Updated checkpoint summary persisted for injection into the subsequent scheduled run.
    pub(crate) checkpoint_summary: String,
}

/// Thread-safe handle allowing long-running scheduled task executors to publish incremental progress events.
#[derive(Clone, Debug)]
pub struct ScheduleProgressSink {
    /// Parent scheduled task identifier.
    pub(crate) task_id: String,
    /// Active execution attempt identifier.
    pub(crate) run_id: String,
    /// Shared engine state guarded by `tokio::sync::RwLock`.
    pub(crate) inner: Arc<RwLock<ScheduleEngineInner>>,
}

/// Execution context passed to each scheduled task invocation running on the background scheduler runtime.
#[derive(Clone, Data, Debug)]
pub struct ScheduleRunContext {
    /// Stable identifier of the scheduled task being executed.
    pub(crate) task_id: String,
    /// Unique identifier assigned to this execution attempt.
    pub(crate) run_id: String,
    /// Human-readable task name.
    pub(crate) task_name: String,
    /// Configured agent prompt or slash command.
    pub(crate) prompt: String,
    /// Persisted checkpoint summary carried forward from the prior successful run.
    pub(crate) checkpoint_summary: String,
    /// Optional dedicated conversation thread identifier isolating background output from foreground chat.
    #[get(skip)]
    pub(crate) dedicated_thread_id: Option<String>,
    /// Zero-based retry attempt index (`0` for the primary attempt, `1..=max_retries` for automatic retries).
    #[get(type(copy))]
    pub(crate) retry_attempt: u32,
    /// Effective wall-clock timeout in seconds for this run.
    #[get(type(copy))]
    pub(crate) timeout_secs: u64,
    /// Cooperative cancellation flag set on explicit cancel or timeout deadline expiration.
    #[get(skip)]
    pub(crate) cancel_flag: Arc<AtomicBool>,
    /// Incremental progress event publisher bound to this run.
    #[get(skip)]
    pub(crate) progress_sink: ScheduleProgressSink,
}

/// Active in-flight execution handle tracked per scheduled task for cooperative cancellation and overlap control.
#[derive(Clone, Debug)]
pub(crate) struct ActiveRunHandle {
    /// Unique execution attempt identifier.
    pub(crate) run_id: String,
    /// Cooperative cancellation flag shared with the executing closure.
    pub(crate) cancel_flag: Arc<AtomicBool>,
    /// Asynchronous wakeup signal fired immediately when cancellation is requested.
    pub(crate) cancel_notify: Arc<Notify>,
}

/// Internal mutable state protected exclusively by `tokio::sync::RwLock` inside [`LongRunningScheduleEngine`].
#[derive(Debug)]
pub(crate) struct ScheduleEngineInner {
    /// Ordered list of managed scheduled tasks synchronized with persistent configuration.
    pub(crate) tasks: Vec<ScheduledAgentTask>,
    /// In-flight execution handles grouped by task identifier.
    pub(crate) active_runs: HashMap<String, Vec<ActiveRunHandle>>,
    /// Task identifiers with one coalesced follow-up execution pending under `QueueOne`.
    pub(crate) queued_follow_ups: HashSet<String>,
    /// Next 1-based retry attempt armed per task identifier after a failed or timed-out run.
    pub(crate) pending_retries: HashMap<String, u32>,
    /// Bounded FIFO queue of unread lifecycle events awaiting UI or state polling.
    pub(crate) events: VecDeque<ScheduleEngineEvent>,
    /// Monotonic run identifier sequence counter.
    pub(crate) next_run_seq: u64,
}

/// Parameters required to dispatch a prepared scheduled run onto the background runtime.
#[derive(Clone, Debug)]
pub(crate) struct PreparedRunDispatch {
    /// Prepared execution context handed to the task closure.
    pub(crate) ctx: ScheduleRunContext,
    /// Active cancellation handle registered in `ScheduleEngineInner`.
    pub(crate) handle: ActiveRunHandle,
    /// Formatted wall-clock start timestamp.
    pub(crate) started_at: String,
    /// Unix epoch timestamp in seconds when this run was dispatched.
    pub(crate) base_epoch_secs: u64,
    /// Effective wall-clock deadline in milliseconds for timeout enforcement.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) deadline_ms: u64,
}

/// Production-grade agent-internal orchestrator for long-running scheduled tasks built strictly on Tokio primitives.
#[derive(Clone, Debug)]
pub struct LongRunningScheduleEngine {
    /// Shared mutable scheduler state guarded by `tokio::sync::RwLock`.
    pub(crate) inner: Arc<RwLock<ScheduleEngineInner>>,
    /// Configured maximum number of concurrent background runs (`1..=16`).
    pub(crate) max_concurrent_runs: usize,
    /// Optional engine-wide hard timeout cap in milliseconds (used to bound deadlines in constrained environments).
    pub(crate) timeout_cap_ms: Option<u64>,
    /// Asynchronous wakeup notifier signaled whenever tasks change or a run finishes.
    pub(crate) state_notify: Arc<Notify>,
    /// Dedicated background Tokio runtime isolating long-running executions from foreground UI and chat.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) runtime: Option<Arc<Runtime>>,
    /// Tokio concurrency semaphore capping simultaneous background task executions.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) semaphore: Arc<Semaphore>,
}
