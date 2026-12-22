use super::*;

/// Manual `Debug` implementation avoiding closure formatting requirements on [`ParallelPluginDispatcherHandle`].
impl Debug for ParallelPluginDispatcherHandle {
    /// Formats whether a parallel plugin dispatcher is configured.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dispatcher handle.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting result.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self { dispatcher } = self;
        f.debug_struct("ParallelPluginDispatcherHandle")
            .field("configured", &dispatcher.is_some())
            .finish()
    }
}

/// Accessors for [`ParallelPluginDispatcherHandle`].
impl ParallelPluginDispatcherHandle {
    /// Wraps a [`SharedPluginDispatcher`] inside a handle.
    ///
    /// # Arguments
    ///
    /// - `Option<SharedPluginDispatcher>` - Optional thread-safe dispatcher.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed handle.
    #[must_use]
    pub fn from_option(dispatcher: Option<SharedPluginDispatcher>) -> Self {
        Self { dispatcher }
    }

    /// Returns a cloned [`SharedPluginDispatcher`] when configured.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dispatcher handle.
    ///
    /// # Returns
    ///
    /// - `Option<SharedPluginDispatcher>` - Cloned thread-safe dispatcher.
    #[must_use]
    pub fn clone_dispatcher(&self) -> Option<SharedPluginDispatcher> {
        let Self { dispatcher } = self;
        dispatcher.clone()
    }
}

/// Public static scheduling APIs on [`ToolExecutionScheduler`] for classifying, planning, and running hybrid parallel/serial agent & MCP tool DAGs.
impl ToolExecutionScheduler {
    /// Classifies a single tool or MCP invocation into a [`ToolCallDescriptor`] with canonical resource access locks and concurrency posture.
    ///
    /// # Arguments
    ///
    /// - `usize` - 0-based tool call index within the assistant turn.
    /// - `&str` - Tool call identifier.
    /// - `&str` - Invoked tool function name.
    /// - `&str` - Normalized JSON arguments string.
    /// - `&[PluginToolSpec]` - Active plugin tool specs inspected for MCP/HTTP transports.
    /// - `bool` - Whether a lock-free thread-safe plugin dispatcher is available for worker-thread MCP calls.
    ///
    /// # Returns
    ///
    /// - `ToolCallDescriptor` - Classified tool call descriptor.
    #[must_use]
    pub fn classify_call(
        index: usize,
        call_id: &str,
        tool_name: &str,
        normalized_args_json: &str,
        plugin_tools: &[PluginToolSpec],
        has_parallel_plugin_dispatcher: bool,
    ) -> ToolCallDescriptor {
        classify_tool_call_for_schedule(
            index,
            call_id,
            tool_name,
            normalized_args_json,
            plugin_tools,
            has_parallel_plugin_dispatcher,
        )
    }

    /// Compiles a batch of classified tool/MCP descriptors into a hazard-safe [`ToolExecutionPlan`] DAG.
    ///
    /// # Arguments
    ///
    /// - `Vec<ToolCallDescriptor>` - Classified tool call descriptors in LLM emission order.
    /// - `ToolScheduleConfig` - Concurrency configuration.
    ///
    /// # Returns
    ///
    /// - `Result<ToolExecutionPlan, String>` - Compiled DAG execution plan or cycle/reference error.
    pub fn plan_batch(
        descriptors: Vec<ToolCallDescriptor>,
        cfg: ToolScheduleConfig,
    ) -> Result<ToolExecutionPlan, String> {
        ToolExecutionPlan::compile(descriptors, cfg)
    }

    /// Executes a compiled [`ToolExecutionPlan`] using the dynamic ready-queue hybrid parallel/serial DAG engine.
    ///
    /// # Arguments
    ///
    /// - `&ToolExecutionPlan` - Compiled DAG execution plan.
    /// - `ToolScheduleConfig` - Concurrency and per-MCP-server throttling limits.
    /// - `&AtomicBool` - Cooperative cancellation flag.
    /// - `WorkerFn` - `Send + Sync` worker-thread executor returning `(output, duration_ms, should_halt_batch)`.
    /// - `MainFn` - Coordinator-thread executor returning `(output, duration_ms, should_halt_batch)`.
    ///
    /// # Returns
    ///
    /// - `(Vec<Option<T>>, ToolScheduleStats)` - Deterministic `0..N` outputs and wall-clock speedup telemetry.
    pub fn execute_dag<T, WorkerFn, MainFn>(
        plan: &ToolExecutionPlan,
        cfg: ToolScheduleConfig,
        cancel_flag: &AtomicBool,
        run_worker: WorkerFn,
        run_main: MainFn,
    ) -> (Vec<Option<T>>, ToolScheduleStats)
    where
        T: Send,
        WorkerFn: Fn(usize) -> (T, u64, bool) + Send + Sync,
        MainFn: FnMut(usize) -> (T, u64, bool),
    {
        execute_tool_plan_dag(plan, cfg, cancel_flag, run_worker, run_main)
    }
}
