use super::*;

/// Execution approval posture aligned with mainstream agent permission models including YOLO.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum PermissionMode {
    /// Prompt before any mutating file edit, repository clone, or shell command.
    #[default]
    AskAlways,
    /// Strict read-only inspection; mutating commands, writes, and clones are denied.
    PlanReadOnly,
    /// Auto-approve workspace file edits while prompting for shell commands and git operations.
    AcceptEdits,
    /// Auto-approve safe workspace reads, edits, clones, and swarm controls; prompt on mutating shell.
    AutoSafe,
    /// Unattended YOLO mode: unconditionally auto-approves all operations with full audit logging.
    Yolo,
}

/// Functional category evaluated by the permission policy engine.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum OperationCategory {
    /// Reading source files or metadata in the workspace.
    #[default]
    ReadWorkspace,
    /// Listing directory trees in the workspace.
    ListDirectory,
    /// Searching code symbols or text patterns.
    SearchCode,
    /// Creating or modifying workspace files.
    EditFile,
    /// Read-only git queries such as status, log, or diff.
    GitRead,
    /// Cloning a git repository into the workspace.
    GitClone,
    /// Mutating git actions such as commit, checkout, push, or reset.
    GitWrite,
    /// Read-only shell inspection commands.
    ShellReadOnly,
    /// General or mutating shell commands and agent CLI invocations.
    ShellMutating,
    /// Cross-device peer RPC and bridge sync operations.
    NetworkPeer,
    /// Antigravity Swarm spawn, board broadcast, or worker termination actions.
    SwarmControl,
}

/// Outcome returned when evaluating an operation against the active permission policy.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum PermissionVerdict {
    /// Operation may proceed immediately.
    Allow,
    /// Operation must wait for explicit user approval (or switching to YOLO).
    #[default]
    RequireApproval,
    /// Operation is denied under current policy rules.
    Deny,
}

/// Target mainstream agent CLI harness whose permission flags are generated dynamically.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum AgentHarnessKind {
    /// Direct local or remote workspace shell and runtime execution.
    #[default]
    Native,
    /// Anthropic Claude Code CLI (`claude`).
    ClaudeCode,
    /// OpenAI Codex CLI (`codex`).
    Codex,
    /// Google Gemini CLI (`gemini`).
    GeminiCli,
    /// Google Antigravity CLI (`agy`).
    Antigravity,
    /// OpenCode CLI (`opencode`).
    OpenCode,
}
