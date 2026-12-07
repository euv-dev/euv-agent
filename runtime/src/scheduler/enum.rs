use super::*;

/// Internal terminal outcome produced by executing a single scheduled task run.
#[derive(Clone, Debug)]
pub(crate) enum RunOutcome {
    /// Execution completed successfully with output and optional checkpoint update.
    Succeeded(ScheduleRunOutput),
    /// Execution failed with a diagnostic error message.
    Failed(String),
    /// Execution exceeded its configured wall-clock timeout deadline.
    #[cfg(not(target_arch = "wasm32"))]
    TimedOut(String),
    /// Execution was explicitly cancelled before completion.
    Cancelled(String),
}
