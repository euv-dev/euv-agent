use super::*;

/// Semantic category identifying how a [`WorkflowNode`] is handled by a caller's executor.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum WorkflowNodeKind {
    /// Single or multi-step LLM conversation turn.
    LlmTurn,
    /// Delegated sub-agent execution.
    SubAgent,
    /// Sandboxed tool or shell command invocation.
    SandboxTool,
    /// Interactive human-approval gate.
    HumanApproval,
    /// Synchronization join barrier across upstream dependencies.
    Barrier,
    /// Caller-defined payload node.
    #[default]
    Custom,
}

/// Declarative predicate evaluated once all dependencies of a [`WorkflowNode`] reach terminal states.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum WorkflowCondition {
    /// Always runs (subject to dependency failure propagation).
    #[default]
    Always,
    /// Always skips the node.
    Never,
    /// Runs only when every listed dependency succeeded.
    AllDepsSucceeded,
    /// Runs when at least one listed dependency succeeded (or the node has no dependencies).
    AnyDepSucceeded,
    /// Runs when the specified node reached [`WorkflowNodeState::Succeeded`].
    DepSucceeded(String),
    /// Runs when the specified node reached [`WorkflowNodeState::Failed`].
    DepFailed(String),
    /// Runs when the specified node succeeded and its text output contains `needle`.
    DepOutputContains {
        /// Upstream node identifier to inspect.
        node_id: String,
        /// Required substring.
        needle: String,
    },
    /// Runs when the specified node succeeded and its text output equals `expected`.
    DepOutputEquals {
        /// Upstream node identifier to inspect.
        node_id: String,
        /// Required exact text output.
        expected: String,
    },
    /// Runs when the specified node succeeded and JSON `output_data[key]` equals `expected`.
    DepJsonEquals {
        /// Upstream node identifier to inspect.
        node_id: String,
        /// Top-level JSON object field name.
        key: String,
        /// Required JSON value.
        expected: Value,
    },
    /// Runs when the named workflow context flag is `true`.
    ContextFlag(String),
    /// Logical conjunction of all nested conditions (empty evaluates to `true`).
    All(Vec<WorkflowCondition>),
    /// Logical disjunction of all nested conditions (empty evaluates to `false`).
    Any(Vec<WorkflowCondition>),
    /// Logical negation of the nested condition.
    Not(Box<WorkflowCondition>),
}

/// Downstream propagation behavior when a node exhausts retries and ends in [`WorkflowNodeState::Failed`].
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum WorkflowFailurePolicy {
    /// Skips downstream dependents unless they opt in via `allow_failed_deps`, `DepFailed`, or a fallback edge.
    #[default]
    FailDependents,
    /// Allows downstream dependents to continue running despite this node's failure.
    ContinueOnError,
    /// Immediately cancels the entire workflow on terminal failure of this node.
    AbortWorkflow,
}

/// Lifecycle state of a single node within a [`WorkflowEngine`] run.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum WorkflowNodeState {
    /// Waiting for upstream dependencies or dynamic readiness evaluation.
    #[default]
    Pending,
    /// All dependencies satisfied; waiting for global and lane concurrency capacity.
    Queued,
    /// Currently executing on the worker pool or runtime.
    Running,
    /// Waiting for its exponential backoff timer before re-entering the ready queue.
    Retrying,
    /// Completed successfully (terminal).
    Succeeded,
    /// Failed after exhausting retries or failing validation on expansion (terminal).
    Failed,
    /// Bypassed due to a false condition, unused fallback, or failed dependency (terminal).
    Skipped,
    /// Stopped by explicit cancellation or a cancelled upstream dependency (terminal).
    Cancelled,
}

/// Aggregate execution status of a [`WorkflowEngine`] instance.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum WorkflowStatus {
    /// Created and validated, not yet started.
    #[default]
    Pending,
    /// Actively dispatching or waiting on nodes/retries.
    Running,
    /// Paused; no new nodes dispatch until [`WorkflowEngine::resume`] is called.
    Paused,
    /// Every node terminated without unrecovered non-`ContinueOnError` failures (terminal).
    Succeeded,
    /// At least one node failed without `ContinueOnError` or a succeeding fallback (terminal).
    Failed,
    /// Whole-workflow cancellation completed (terminal).
    Cancelled,
}

/// Structured lifecycle event kind emitted by [`WorkflowEngine`].
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum WorkflowEventKind {
    /// Node entered the priority-ready queue.
    Queued,
    /// Node was dispatched for execution.
    Started,
    /// Node failed and was scheduled for retry after backoff.
    Retrying,
    /// Node completed successfully.
    Succeeded,
    /// Node terminated in failure.
    Failed,
    /// Node was skipped.
    Skipped,
    /// Node was cancelled.
    Cancelled,
    /// New nodes or edges were appended dynamically to the DAG.
    Expanded,
    /// Workflow paused dispatching.
    Paused,
    /// Workflow resumed dispatching.
    Resumed,
    /// Workflow reached a terminal status.
    Completed,
}

/// Structural or guardrail error returned when validating a [`WorkflowGraph`] or dynamic expansion.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum WorkflowValidationError {
    /// Graph contains zero nodes.
    EmptyGraph,
    /// A node identifier is empty or whitespace-only.
    EmptyNodeId,
    /// Two nodes share the same identifier.
    DuplicateNode(String),
    /// A node depends on or falls back to itself.
    SelfDependency(String),
    /// A node references a dependency identifier not present in the graph.
    MissingDependency {
        /// Node declaring the missing edge.
        node_id: String,
        /// Missing dependency identifier.
        dependency_id: String,
    },
    /// A node references a fallback node identifier not present in the graph.
    MissingFallback {
        /// Primary node declaring the fallback.
        node_id: String,
        /// Missing fallback node identifier.
        fallback_id: String,
    },
    /// Directed cycle detected; contains the closed cycle path (`[a, b, ..., a]`).
    CycleDetected(Vec<String>),
    /// Node count exceeds `WorkflowLimits::max_nodes`.
    MaxNodesExceeded {
        /// Observed node count.
        count: usize,
        /// Configured limit.
        limit: usize,
    },
    /// Longest directed path length exceeds `WorkflowLimits::max_depth`.
    MaxDepthExceeded {
        /// Observed maximum depth.
        depth: usize,
        /// Configured limit.
        limit: usize,
    },
    /// Out-degree of a single node exceeds `WorkflowLimits::max_fan_out`.
    MaxFanOutExceeded {
        /// Node exceeding the fan-out cap.
        node_id: String,
        /// Observed dependent count.
        fan_out: usize,
        /// Configured limit.
        limit: usize,
    },
    /// A dynamic expansion attempted to attach a new dependency to a node no longer in `Pending`.
    EdgeTargetNotPending {
        /// Source dependency identifier.
        from: String,
        /// Target node identifier that already started or terminated.
        to: String,
    },
    /// Checkpoint JSON deserialization or schema version validation failed.
    InvalidCheckpoint(String),
}
