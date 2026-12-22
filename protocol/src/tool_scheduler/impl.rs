use super::*;

/// Default bounded concurrency configuration (`max_concurrency=8`, `max_per_mcp_server=4`, `parallel_enabled=true`).
impl Default for ToolScheduleConfig {
    /// Builds the default parallel tool and MCP scheduling configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default configuration.
    fn default() -> Self {
        Self::new(
            TOOL_SCHED_DEFAULT_MAX_CONCURRENCY,
            TOOL_SCHED_DEFAULT_MAX_PER_MCP_SERVER,
            true,
        )
    }
}

/// Sanitization helpers on [`ToolScheduleConfig`].
impl ToolScheduleConfig {
    /// Returns a clamped configuration guaranteed to stay within safe concurrency bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Raw configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Clamped configuration.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        Self::new(
            self.get_max_concurrency()
                .clamp(1, TOOL_SCHED_HARD_MAX_CONCURRENCY),
            self.get_max_per_mcp_server()
                .clamp(1, TOOL_SCHED_HARD_MAX_PER_MCP_SERVER),
            self.get_parallel_enabled(),
        )
    }
}

/// Canonical resource path normalization and MCP verb classification helpers on [`ToolResourceKey`].
impl ToolResourceKey {
    /// Normalizes a workspace-relative path for deterministic file/directory conflict detection.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw path string.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized forward-slash path.
    #[must_use]
    pub fn normalize_path(raw: &str) -> String {
        normalize_resource_path(raw)
    }

    /// Classifies an MCP tool name into `ParallelRead`, `ResourceWrite`, or `ExclusiveBarrier`.
    ///
    /// # Arguments
    ///
    /// - `&str` - MCP tool function name.
    ///
    /// # Returns
    ///
    /// - `ToolConcurrencyMode` - Resolved concurrency classification.
    #[must_use]
    pub fn classify_mcp_tool(tool_name: &str) -> ToolConcurrencyMode {
        classify_mcp_tool_concurrency(tool_name)
    }
}

/// Compilation entrypoint on [`ToolExecutionPlan`].
impl ToolExecutionPlan {
    /// Compiles an ordered batch of [`ToolCallDescriptor`]s into a hazard-safe DAG execution plan with topological waves and cycle detection.
    ///
    /// # Arguments
    ///
    /// - `Vec<ToolCallDescriptor>` - Classified tool call descriptors in LLM emission order.
    /// - `ToolScheduleConfig` - Active scheduling configuration.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Compiled execution plan or cycle/dependency error.
    pub fn compile(
        descriptors: Vec<ToolCallDescriptor>,
        cfg: ToolScheduleConfig,
    ) -> Result<Self, String> {
        compile_tool_execution_plan(descriptors, cfg.sanitized())
    }
}

/// Construction helpers on [`ToolScheduleStats`].
impl ToolScheduleStats {
    /// Constructs a [`ToolScheduleStats`] snapshot from grouped call counts, wave/parallelism metrics, and wall-clock timing tuples.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize, usize, usize)` - Tuple `(total_calls, executed_calls, worker_calls, main_thread_calls)`.
    /// - `(usize, usize)` - Tuple `(wave_count, max_parallelism_observed)`.
    /// - `(u64, u64, u64)` - Tuple `(sum_tool_duration_ms, wall_duration_ms, saved_ms)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated execution telemetry snapshot.
    #[must_use]
    pub fn from_summary(
        counts: (usize, usize, usize, usize),
        wave_and_par: (usize, usize),
        timing_ms: (u64, u64, u64),
    ) -> Self {
        let (total_calls, executed_calls, worker_calls, main_thread_calls): (
            usize,
            usize,
            usize,
            usize,
        ) = counts;
        let (wave_count, max_parallelism_observed): (usize, usize) = wave_and_par;
        let (sum_tool_duration_ms, wall_duration_ms, saved_ms): (u64, u64, u64) = timing_ms;
        Self {
            total_calls,
            executed_calls,
            worker_calls,
            main_thread_calls,
            wave_count,
            max_parallelism_observed,
            sum_tool_duration_ms,
            wall_duration_ms,
            saved_ms,
        }
    }
}
