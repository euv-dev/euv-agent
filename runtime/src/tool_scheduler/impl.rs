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

/// RAII drop implementation blocking until all scoped jobs submitted to [`DagWorkerPool`] finish.
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Drop`] for [`DagScopeBarrierGuard`].
impl Drop for DagScopeBarrierGuard<'_> {
    /// Waits on `barrier.done` until `barrier.pending == 0`.
    fn drop(&mut self) {
        let Self { barrier } = self;
        let mut guard: MutexGuard<'_, usize> = barrier
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        while *guard > 0 {
            guard = barrier
                .done
                .wait(guard)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Persistent bounded worker thread pool methods for [`DagWorkerPool`].
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`DagWorkerPool`].
impl DagWorkerPool {
    /// Returns the process-wide persistent bounded worker pool capped at `TOOL_SCHED_MAX_CONCURRENCY`.
    ///
    /// # Returns
    ///
    /// - `&'static Self` - Shared persistent DAG worker pool.
    #[must_use]
    pub(crate) fn global() -> &'static Self {
        DAG_WORKER_POOL.get_or_init(|| Self {
            shared: Arc::new((
                Mutex::new(DagWorkerPoolState {
                    queue: VecDeque::new(),
                    spawned: 0,
                    idle: 0,
                }),
                Condvar::new(),
            )),
            max_workers: TOOL_SCHED_HARD_MAX_CONCURRENCY.max(1),
        })
    }

    /// Submits a one-shot `'static` job to the persistent pool, lazily spawning OS threads up to `max_workers`.
    ///
    /// # Arguments
    ///
    /// - `DagPoolJob` - Boxed one-shot worker closure.
    pub(crate) fn submit(&self, job: DagPoolJob) {
        let Self {
            shared,
            max_workers,
        } = self;
        let should_spawn: bool = {
            let mut guard: MutexGuard<'_, DagWorkerPoolState> =
                shared.0.lock().unwrap_or_else(PoisonError::into_inner);
            guard.queue.push_back(job);
            if guard.idle < guard.queue.len() && guard.spawned < *max_workers {
                guard.spawned = guard.spawned.saturating_add(1);
                true
            } else {
                false
            }
        };
        if should_spawn {
            let shared_clone: Arc<(Mutex<DagWorkerPoolState>, Condvar)> = Arc::clone(shared);
            let _: JoinHandle<()> = spawn(move || {
                loop {
                    let next_job: DagPoolJob = {
                        let mut guard: MutexGuard<'_, DagWorkerPoolState> = shared_clone
                            .0
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner);
                        loop {
                            if let Some(task) = guard.queue.pop_front() {
                                break task;
                            }
                            guard.idle = guard.idle.saturating_add(1);
                            guard = shared_clone
                                .1
                                .wait(guard)
                                .unwrap_or_else(PoisonError::into_inner);
                            guard.idle = guard.idle.saturating_sub(1);
                        }
                    };
                    let _: Result<(), Box<dyn Any + Send>> =
                        catch_unwind(AssertUnwindSafe(next_job));
                }
            });
        }
        shared.1.notify_one();
    }
}

/// Public static scheduling APIs on [`ToolExecutionScheduler`] for classifying, planning, and running hybrid parallel/serial agent & MCP tool DAGs.
impl ToolExecutionScheduler {
    /// Builds an O(1) name-keyed lookup index over `plugin_tools` for batch tool scheduling classification.
    ///
    /// # Arguments
    ///
    /// - `&[PluginToolSpec]` - Active plugin tool specifications.
    ///
    /// # Returns
    ///
    /// - `HashMap<&str, &PluginToolSpec>` - Borrowed name-to-spec lookup table.
    #[must_use]
    pub fn build_plugin_index(plugin_tools: &[PluginToolSpec]) -> HashMap<&str, &PluginToolSpec> {
        let mut index: HashMap<&str, &PluginToolSpec> = HashMap::with_capacity(plugin_tools.len());
        for spec in plugin_tools.iter() {
            let _: Option<&PluginToolSpec> = index.insert(spec.get_name().as_str(), spec);
        }
        index
    }

    /// Classifies a single tool or MCP invocation using a prebuilt O(1) `plugin_index` table.
    ///
    /// # Arguments
    ///
    /// - `usize` - 0-based tool call index within the assistant turn.
    /// - `&str` - Tool call identifier.
    /// - `&str` - Invoked tool function name.
    /// - `&str` - Normalized JSON arguments string.
    /// - `&HashMap<&str, &PluginToolSpec>` - Prebuilt name-to-spec lookup index.
    /// - `bool` - Whether a lock-free thread-safe plugin dispatcher is available for worker-thread MCP calls.
    ///
    /// # Returns
    ///
    /// - `ToolCallDescriptor` - Classified tool call descriptor.
    #[must_use]
    pub fn classify_call_indexed(
        index: usize,
        call_id: &str,
        tool_name: &str,
        normalized_args_json: &str,
        plugin_index: &HashMap<&str, &PluginToolSpec>,
        has_parallel_plugin_dispatcher: bool,
    ) -> ToolCallDescriptor {
        classify_tool_call_with_index(
            index,
            call_id,
            tool_name,
            normalized_args_json,
            plugin_index,
            has_parallel_plugin_dispatcher,
        )
    }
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
