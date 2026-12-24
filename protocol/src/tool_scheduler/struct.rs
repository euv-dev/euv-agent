use super::*;

/// Single resource access claim declared by a scheduled tool invocation.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolResourceAccess {
    /// Target resource key.
    #[get(pub)]
    #[set(pub)]
    pub(crate) resource: ToolResourceKey,
    /// Shared read vs exclusive write lock mode.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) access: ResourceAccessKind,
}

/// Classification descriptor produced before scheduling a single tool call in an LLM step batch.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolCallDescriptor {
    /// Original 0-based position inside the LLM assistant turn's `tool_calls` array.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) index: usize,
    /// Stable provider tool call identifier (used for explicit `depends_on` matching).
    #[get(pub)]
    #[set(pub)]
    pub(crate) call_id: String,
    /// Canonical tool function name (or unwrapped target tool for `mcp_invoke`).
    #[get(pub)]
    #[set(pub)]
    pub(crate) tool_name: String,
    /// High-level concurrency posture (`ParallelRead`, `ResourceWrite`, or `ExclusiveBarrier`).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) mode: ToolConcurrencyMode,
    /// Whether the tool may execute on a background worker thread (`false` forces coordinator-thread execution).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) worker_thread_safe: bool,
    /// Optional MCP server name governing per-server concurrency throttling.
    #[new(skip)]
    #[get(pub)]
    #[set(pub)]
    pub(crate) mcp_server: Option<String>,
    /// Declared resource access claims used for RAW/WAR/WAW hazard analysis.
    #[new(skip)]
    #[get(pub)]
    #[set(pub)]
    pub(crate) resources: Vec<ToolResourceAccess>,
    /// Optional explicit prerequisite call IDs or 0-based indices (`"0"`, `"call_1"`, etc.).
    #[new(skip)]
    #[get(pub)]
    #[set(pub)]
    pub(crate) explicit_depends_on: Vec<String>,
}

/// Single node inside a compiled [`ToolExecutionPlan`] DAG.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolPlanNode {
    /// Original tool call classification descriptor.
    #[get(pub)]
    #[set(pub)]
    pub(crate) descriptor: ToolCallDescriptor,
    /// Transitive-reduced prerequisite node indices that must complete before this node runs.
    #[get(pub)]
    #[set(pub)]
    pub(crate) dependencies: Vec<usize>,
    /// Downstream node indices waiting on this node.
    #[get(pub)]
    #[set(pub)]
    pub(crate) dependents: Vec<usize>,
    /// Topological wave level (`0` = immediately runnable at `t = 0`).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) wave_index: usize,
}

/// Topological execution wave grouping independent nodes for observability and inspection.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolExecutionWave {
    /// 0-based topological wave number.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) wave_index: usize,
    /// Original node indices belonging to this wave in ascending order.
    #[get(pub)]
    #[set(pub)]
    pub(crate) node_indices: Vec<usize>,
    /// Whether this wave executes concurrently (`node_indices.len() > 1`).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) is_parallel: bool,
}

/// Complete compiled dependency DAG and topological wave plan for a batch of tool/MCP calls.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolExecutionPlan {
    /// Ordered plan nodes aligned `0..N` with the original LLM tool call array.
    #[get(pub)]
    #[set(pub)]
    pub(crate) nodes: Vec<ToolPlanNode>,
    /// Topological waves derived from the DAG.
    #[get(pub)]
    #[set(pub)]
    pub(crate) waves: Vec<ToolExecutionWave>,
    /// Critical path depth (minimum wave count required to finish the batch).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) critical_path_len: usize,
    /// Theoretical peak parallelism across waves.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) max_wave_width: usize,
}

/// Runtime concurrency configuration governing the dynamic ready-queue DAG executor.
#[derive(Clone, Copy, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolScheduleConfig {
    /// Maximum number of concurrent worker threads executing tools simultaneously.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) max_concurrency: usize,
    /// Maximum number of concurrent in-flight requests allowed per MCP server.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) max_per_mcp_server: usize,
    /// When `false`, forces all nodes to execute strictly sequentially (useful for diagnostics or single-threaded hosts).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) parallel_enabled: bool,
}

/// Wall-clock and parallelism telemetry produced after executing a [`ToolExecutionPlan`].
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ToolScheduleStats {
    /// Total tool calls present in the batch.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) total_calls: usize,
    /// Number of calls that actually executed before cancellation or approval pause.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) executed_calls: usize,
    /// Number of calls executed on parallel background workers.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) worker_calls: usize,
    /// Number of calls executed on the coordinator thread.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) main_thread_calls: usize,
    /// Topological wave count of the compiled DAG.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) wave_count: usize,
    /// Peak simultaneous in-flight tool count observed at runtime.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) max_parallelism_observed: usize,
    /// Sum of individual tool execution durations in milliseconds (equivalent serial time).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) sum_tool_duration_ms: u64,
    /// Actual end-to-end wall-clock duration in milliseconds.
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) wall_duration_ms: u64,
    /// Wall-clock milliseconds saved via parallel execution (`sum_tool_duration_ms - wall_duration_ms`).
    #[get(pub, type(copy))]
    #[set(pub)]
    pub(crate) saved_ms: u64,
}
