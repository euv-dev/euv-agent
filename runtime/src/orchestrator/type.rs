use super::*;

/// Boxed, pinned `Send` future returned by asynchronous workflow node executors.
pub type WorkflowExecFuture =
    Pin<Box<dyn Future<Output = Result<WorkflowNodeOutput, String>> + Send + 'static>>;

/// Shared thread-safe handle to a pluggable [`WorkflowExecutor`].
pub type SharedWorkflowExecutor = Arc<dyn WorkflowExecutor>;

/// Synchronous callback signature wrapped by [`WorkflowSyncFnExecutor`].
pub type WorkflowSyncCallback =
    Arc<dyn Fn(WorkflowExecutionContext) -> Result<WorkflowNodeOutput, String> + Send + Sync>;

/// Asynchronous callback signature wrapped by [`WorkflowAsyncFnExecutor`].
pub type WorkflowAsyncCallback =
    Arc<dyn Fn(WorkflowExecutionContext) -> WorkflowExecFuture + Send + Sync>;

/// Active cancellation signal bundle `(cancel_flag, ctx_cancel_notify, supervisor_wake)`.
pub(crate) type ActiveCancelHandleSet = (Arc<AtomicBool>, Arc<Notify>, Arc<Notify>);

/// Result of one scheduler settle-and-dispatch pass `(to_spawn, next_wakeup_ms, state_version, finished)`.
pub(crate) type DispatchStepResult = (
    Vec<DispatchedNode>,
    Option<u64>,
    u64,
    Option<WorkflowSnapshot>,
);
