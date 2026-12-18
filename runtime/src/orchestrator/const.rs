/// Default maximum workflow graph depth enforced during validation.
pub const ORCH_DEFAULT_MAX_DEPTH: usize = 64;

/// Default maximum total workflow nodes allowed including dynamic expansions.
pub const ORCH_DEFAULT_MAX_NODES: usize = 1024;

/// Default maximum buffered lifecycle events retained by a [`WorkflowEngine`].
pub const ORCH_DEFAULT_MAX_EVENTS: usize = 2048;

/// Default maximum outbound dependents allowed from any single workflow node.
pub const ORCH_DEFAULT_MAX_FAN_OUT: usize = 128;

/// Current serialization schema version emitted in [`WorkflowCheckpoint`].
pub const WORKFLOW_CHECKPOINT_VERSION: u32 = 1;

/// Default maximum simultaneously executing workflow nodes across all lanes.
pub const ORCH_DEFAULT_GLOBAL_CONCURRENCY: usize = 8;

/// Basis-point denominator (`10_000` = 100%) for retry jitter calculations.
pub(crate) const ORCH_BPS_DENOM: u128 = 10_000;

/// Maximum basis points (`10_000`) permitted for retry jitter.
pub(crate) const ORCH_MAX_JITTER_BPS: u16 = 10_000;

/// Maximum shift exponent applied when computing exponential retry backoff.
pub(crate) const ORCH_MAX_BACKOFF_SHIFT: u32 = 30;

/// Maximum percent value returned by [`WorkflowSnapshot::get_progress_percent`].
pub(crate) const ORCH_PERCENT_MAX: u128 = 100;

/// SplitMix64 mixing increment constant used for deterministic retry jitter.
pub(crate) const ORCH_SM64_INC: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 first mixing multiplier constant.
pub(crate) const ORCH_SM64_MUL1: u64 = 0xBF58_476D_1CE4_E5B9;

/// SplitMix64 second mixing multiplier constant.
pub(crate) const ORCH_SM64_MUL2: u64 = 0x94D0_49BB_1331_11EB;

/// Minimum worker thread count for the temporary blocking runtime used by `run_blocking`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ORCH_MIN_RT_WORKERS: usize = 2;

/// Maximum worker thread count for the temporary blocking runtime used by `run_blocking`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ORCH_MAX_RT_WORKERS: usize = 8;

/// Thread name assigned to temporary blocking-run Tokio workers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ORCH_RT_THREAD_NAME: &str = "euv-workflow-rt";

/// Error returned by the default [`WorkflowExecutor::execute_sync`] implementation.
pub(crate) const ORCH_ERR_SYNC_NOT_SUPPORTED: &str =
    "workflow executor does not implement synchronous execution";

/// Error recorded when a node executor panics on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ORCH_ERR_NODE_PANICKED: &str = "workflow node executor panicked";

/// Error recorded when a node is cancelled during execution.
pub(crate) const ORCH_ERR_NODE_CANCELLED: &str = "workflow node cancelled";

/// Error recorded when the blocking worker pool join fails on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ORCH_ERR_WORKER_JOIN: &str = "workflow blocking worker failed to complete";

/// Error recorded when no runnable nodes exist while pending nodes remain (defensive deadlock guard).
pub(crate) const ORCH_ERR_STALLED_GRAPH: &str =
    "workflow stalled with unresolved pending dependencies";

/// Error returned when a condition expression string is empty.
pub(crate) const ORCH_ERR_EMPTY_COND: &str = "condition expression cannot be empty";

/// Error returned when `contains:` or `eq:` lacks the required `:` separator.
pub(crate) const ORCH_ERR_COND_PAIR: &str =
    "condition expression requires `<node_id>:<value>` format";

/// Error returned when a checkpoint carries an unsupported schema version.
pub(crate) const ORCH_ERR_CKPT_VERSION: &str = "unsupported workflow checkpoint version";

/// Condition keyword matching [`WorkflowCondition::Always`].
pub(crate) const ORCH_COND_ALWAYS: &str = "always";

/// Condition keyword matching [`WorkflowCondition::Never`].
pub(crate) const ORCH_COND_NEVER: &str = "never";

/// Condition keyword matching [`WorkflowCondition::AllDepsSucceeded`].
pub(crate) const ORCH_COND_ALL_OK: &str = "all_ok";

/// Condition keyword matching [`WorkflowCondition::AnyDepSucceeded`].
pub(crate) const ORCH_COND_ANY_OK: &str = "any_ok";

/// Condition prefix matching [`WorkflowCondition::DepFailed`].
pub(crate) const ORCH_COND_FAILED_PREFIX: &str = "failed:";

/// Condition prefix matching [`WorkflowCondition::DepOutputContains`].
pub(crate) const ORCH_COND_CONTAINS_PREFIX: &str = "contains:";

/// Condition prefix matching [`WorkflowCondition::ContextFlag`].
pub(crate) const ORCH_COND_FLAG_PREFIX: &str = "flag:";

/// State label for `Pending`.
pub(crate) const ORCH_STATE_PENDING: &str = "pending";

/// State label for `Queued`.
pub(crate) const ORCH_STATE_QUEUED: &str = "queued";

/// State label for `Running`.
pub(crate) const ORCH_STATE_RUNNING: &str = "running";

/// State label for `Retrying`.
pub(crate) const ORCH_STATE_RETRYING: &str = "retrying";

/// State label for `Succeeded`.
pub(crate) const ORCH_STATE_SUCCEEDED: &str = "succeeded";

/// State label for `Failed`.
pub(crate) const ORCH_STATE_FAILED: &str = "failed";

/// State label for `Skipped`.
pub(crate) const ORCH_STATE_SKIPPED: &str = "skipped";

/// State label for `Cancelled`.
pub(crate) const ORCH_STATE_CANCELLED: &str = "cancelled";

/// Status label for `Paused`.
pub(crate) const ORCH_STATE_PAUSED: &str = "paused";

/// Event label for `Started`.
pub(crate) const ORCH_EV_STARTED: &str = "started";

/// Event label for `Expanded`.
pub(crate) const ORCH_EV_EXPANDED: &str = "expanded";

/// Event label for `Resumed`.
pub(crate) const ORCH_EV_RESUMED: &str = "resumed";

/// Event label for `Completed`.
pub(crate) const ORCH_EV_COMPLETED: &str = "completed";

/// Detail message emitted when a node is skipped because its dependency failed or was skipped.
pub(crate) const ORCH_DETAIL_DEP_FAILED: &str = "skipped because dependency did not succeed";

/// Detail message emitted when a fallback node is skipped because its primary node did not fail.
pub(crate) const ORCH_DETAIL_FALLBACK_UNUSED: &str = "skipped because primary node did not fail";

/// Detail message emitted when a node is skipped because its condition evaluated to `false`.
pub(crate) const ORCH_DETAIL_COND_FALSE: &str = "skipped because condition evaluated to false";

/// Detail message emitted when a node is cancelled due to a cancelled dependency.
pub(crate) const ORCH_DETAIL_DEP_CANCELLED: &str =
    "cancelled because upstream dependency was cancelled";

/// Detail message emitted when a node is cancelled by explicit node or workflow request.
pub(crate) const ORCH_DETAIL_CANCELLED: &str = "cancelled by request";

/// Detail message emitted when a workflow is paused.
pub(crate) const ORCH_DETAIL_PAUSED: &str = "workflow paused";

/// Detail message emitted when a workflow is resumed.
pub(crate) const ORCH_DETAIL_RESUMED: &str = "workflow resumed";

/// DFS color constant marking an unvisited node during cycle extraction.
pub(crate) const ORCH_DFS_UNVISITED: u8 = 0;

/// DFS color constant marking a node currently on the recursion stack.
pub(crate) const ORCH_DFS_VISITING: u8 = 1;

/// DFS color constant marking a completely explored node.
pub(crate) const ORCH_DFS_DONE: u8 = 2;

/// Separator used when formatting a detected cycle path.
pub(crate) const ORCH_CYCLE_SEP: &str = " -> ";
