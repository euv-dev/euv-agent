use super::*;

/// Deferred operation payload stored while waiting for interactive user approval.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeferredOperation {
    /// Pending atomic file write awaiting confirmation.
    WriteFile {
        /// Target file path (workspace-relative or absolute).
        path: String,
        /// Proposed replacement content.
        content: String,
        /// Originating device identifier.
        origin_device: String,
        /// When `true`, approved execution runs with one-shot sandbox bypass.
        bypass_sandbox: bool,
    },
    /// Pending git clone awaiting confirmation.
    GitClone {
        /// Repository URL or local bare path.
        url: String,
        /// Optional destination directory name.
        target_dir: Option<String>,
        /// Originating device identifier.
        origin_device: String,
        /// When `true`, approved execution runs with one-shot sandbox bypass.
        bypass_sandbox: bool,
    },
    /// Pending shell or agent harness command awaiting confirmation.
    ExecuteCommand {
        /// Raw command text.
        command: String,
        /// Optional relative or absolute working directory.
        cwd: Option<String>,
        /// Target harness.
        harness: AgentHarnessKind,
        /// Originating device identifier.
        origin_device: String,
        /// When `true`, approved execution runs with one-shot sandbox bypass.
        bypass_sandbox: bool,
    },
    /// Pending file read that crossed a sandbox boundary and awaits confirmation.
    ReadFile {
        /// Target file path (workspace-relative or absolute).
        path: String,
        /// When `true`, approved execution runs with one-shot sandbox bypass.
        bypass_sandbox: bool,
    },
    /// Pending directory listing that crossed a sandbox boundary and awaits confirmation.
    ListDirectory {
        /// Target directory path (workspace-relative or absolute).
        path: String,
        /// When `true`, approved execution runs with one-shot sandbox bypass.
        bypass_sandbox: bool,
    },
    /// Pending omni tool invocation awaiting user permission or sandbox escalation approval.
    OmniTool {
        /// Canonical omni tool function name.
        tool_name: String,
        /// Serialized JSON tool argument object.
        args_json: String,
        /// When `true`, approved execution runs with one-shot sandbox bypass.
        bypass_sandbox: bool,
    },
}
