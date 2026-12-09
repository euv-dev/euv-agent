use super::*;

/// Lifecycle status of a persisted in-flight agent task checkpoint across cold restarts.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum TaskCheckpointStatus {
    /// Task was actively running when the checkpoint was written.
    #[default]
    Running,
    /// Task was still `Running` when the app restarted cold and requires user resume or dismissal.
    InterruptedOnColdStart,
    /// User chose to resume this interrupted task after cold start.
    Resumed,
    /// User dismissed this interrupted task checkpoint.
    Dismissed,
}
