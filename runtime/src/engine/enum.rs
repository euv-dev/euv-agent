use super::*;

/// Deferred operation payload stored while waiting for interactive user approval.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeferredOperation {
    /// Pending atomic file write awaiting confirmation.
    WriteFile {
        /// Workspace-relative file path.
        path: String,
        /// Proposed replacement content.
        content: String,
        /// Originating device identifier.
        origin_device: String,
    },
    /// Pending git clone awaiting confirmation.
    GitClone {
        /// Repository URL or local bare path.
        url: String,
        /// Optional destination directory name.
        target_dir: Option<String>,
        /// Originating device identifier.
        origin_device: String,
    },
    /// Pending shell or agent harness command awaiting confirmation.
    ExecuteCommand {
        /// Raw command text.
        command: String,
        /// Optional relative working directory.
        cwd: Option<String>,
        /// Target harness.
        harness: AgentHarnessKind,
        /// Originating device identifier.
        origin_device: String,
    },
}
