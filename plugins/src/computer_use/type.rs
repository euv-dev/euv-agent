use super::*;

/// Parsed payload tuple returned by `parse_cu_batch_args`: `(steps, app_name, pid, max_depth, max_nodes)`.
pub(crate) type ParsedComputerUseBatchArgs = (
    Vec<ComputerUseBatchStep>,
    Option<String>,
    Option<u32>,
    usize,
    usize,
);

/// Execution result tuple returned by `ComputerUsePlugin::run_tool_with_cache`.
pub(crate) type ComputerUseToolExecution = (
    Option<ComputerUseReport>,
    Option<PluginToolCallResult>,
    Option<ComputerUseSnapshotCache>,
);
