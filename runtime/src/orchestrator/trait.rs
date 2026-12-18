use super::*;

/// Pluggable execution contract allowing LLM turns, sub-agents, sandboxed tools, and approval gates to share one scheduler.
pub trait WorkflowExecutor: Send + Sync {
    /// Executes a single workflow node synchronously (defaults to an unsupported error).
    ///
    /// # Arguments
    ///
    /// - `WorkflowExecutionContext` - Node descriptor, dependency outputs, flags, and cancel handles.
    ///
    /// # Returns
    ///
    /// - `Result<WorkflowNodeOutput, String>` - Node output (with optional dynamic expansion) or error.
    fn execute_sync(
        &self,
        context: WorkflowExecutionContext,
    ) -> Result<WorkflowNodeOutput, String> {
        let _: WorkflowExecutionContext = context;
        Err(ORCH_ERR_SYNC_NOT_SUPPORTED.to_string())
    }

    /// Executes a single workflow node asynchronously (defaults to returning an immediately ready [`execute_sync`](Self::execute_sync) result).
    ///
    /// # Arguments
    ///
    /// - `WorkflowExecutionContext` - Node descriptor, dependency outputs, flags, and cancel handles.
    ///
    /// # Returns
    ///
    /// - `WorkflowExecFuture` - Future resolving to the node output or error.
    fn execute_async(&self, context: WorkflowExecutionContext) -> WorkflowExecFuture {
        let outcome: Result<WorkflowNodeOutput, String> = self.execute_sync(context);
        Box::pin(async move { outcome })
    }

    /// Reports whether [`execute_async`](Self::execute_async) is natively non-blocking (`false` offloads [`execute_sync`](Self::execute_sync) to `spawn_blocking`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for true async executors.
    fn is_async(&self) -> bool {
        false
    }
}
