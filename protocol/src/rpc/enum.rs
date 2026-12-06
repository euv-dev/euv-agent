use super::*;

/// Host operating system category identifying PC desktop vs mobile devices during peer interop.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum DevicePlatform {
    /// Apple macOS desktop.
    #[default]
    MacOs,
    /// Microsoft Windows desktop.
    Windows,
    /// Linux desktop or workstation.
    Linux,
    /// Apple iOS mobile device.
    Ios,
    /// Apple iPadOS tablet device.
    IpadOs,
    /// Android mobile or tablet device.
    Android,
    /// HarmonyOS device.
    HarmonyOs,
    /// Browser WebAssembly host.
    Web,
}

/// Execution target selector allowing either PC or Mobile to execute locally or remotely on its paired peer.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum ExecutionTarget {
    /// Execute directly on the current device.
    #[default]
    Local,
    /// Forward execution over the authenticated peer bridge to the connected device.
    RemotePeer,
}

/// Event category broadcast over the PC <-> Mobile live synchronization stream.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum PeerSyncEventKind {
    /// A shell or agent harness command completed.
    #[default]
    CommandFinished,
    /// A Git repository was cloned into the workspace.
    RepoCloned,
    /// A source code file was modified or saved.
    FileModified,
    /// Active permission mode or YOLO flag changed.
    PermissionChanged,
    /// Progressive Tier 0/1/2 rule or skill state updated.
    RuleLoaded,
    /// Antigravity Swarm roster or board changed.
    SwarmUpdated,
    /// Shared conversation message arrived from a peer.
    ChatUpdated,
}

/// Bidirectional RPC request contract supported identically by PC and Mobile nodes.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AgentRpcRequest {
    /// Liveness check returning peer timestamp.
    Ping,
    /// Query device identity, platform, workspace root, and YOLO/permission status.
    GetDeviceInfo,
    /// Recursively list workspace directory tree entries.
    ListDirectory {
        /// Relative subdirectory path (`""` for workspace root).
        path: String,
        /// Maximum recursion depth.
        max_depth: usize,
    },
    /// Read a source code file for syntax-highlighted preview.
    ReadFile {
        /// Workspace-relative file path.
        path: String,
        /// Maximum UTF-8 byte length to read.
        max_bytes: usize,
    },
    /// Compute an in-memory unified diff without writing to disk.
    DiffFile {
        /// Workspace-relative file path.
        path: String,
        /// Candidate updated file contents.
        proposed_content: String,
    },
    /// Atomically write updated source code to a workspace file (permission-gated).
    WriteFile {
        /// Workspace-relative file path.
        path: String,
        /// Full replacement UTF-8 file contents.
        content: String,
        /// Originating device identifier.
        origin_device: String,
    },
    /// Clone a Git repository into the target workspace (permission-gated).
    GitClone {
        /// Repository URL or local bare path.
        url: String,
        /// Optional destination folder name inside workspace.
        target_dir: Option<String>,
        /// Originating device identifier.
        origin_device: String,
    },
    /// Execute a shell or mainstream agent harness command (permission-gated).
    ExecuteCommand {
        /// Command string to execute.
        command: String,
        /// Optional workspace-relative working directory.
        cwd: Option<String>,
        /// Target agent CLI harness (`Native`, `ClaudeCode`, `Codex`, `GeminiCli`, `Antigravity`, `OpenCode`).
        harness: AgentHarnessKind,
        /// Originating device identifier.
        origin_device: String,
    },
    /// Update the active permission policy mode (including YOLO toggle).
    SetPermissionMode {
        /// Next permission mode.
        mode: PermissionMode,
    },
    /// Approve or reject a pending gated operation, optionally promoting to YOLO mode.
    ResolveApproval {
        /// Pending approval identifier.
        approval_id: String,
        /// `true` to approve and execute, `false` to reject.
        approve: bool,
        /// When `true`, also switches the node into YOLO mode.
        switch_to_yolo: bool,
    },
    /// Trigger Tier 0 metadata-only scan of mainstream agent rules and skills.
    ScanProgressiveRules {
        /// Optional workspace root override.
        workspace_root: Option<String>,
    },
    /// Load a discovered skill's Tier 1 Markdown body on demand.
    LoadProgressiveSkill {
        /// Discovered skill identifier.
        skill_id: String,
    },
    /// Lazily load a Tier 2 auxiliary resource inside an active Tier 1 skill.
    LoadProgressiveResource {
        /// Active skill identifier.
        skill_id: String,
        /// Safe relative path inside the skill root.
        rel_path: String,
    },
    /// Unload an active Tier 1 skill back to Tier 0 metadata.
    UnloadProgressiveSkill {
        /// Active skill identifier.
        skill_id: String,
    },
    /// Fetch current Antigravity Swarm session state.
    SwarmStatus,
    /// Dispatch an Antigravity Swarm orchestration command.
    SwarmDispatch {
        /// Structured swarm command.
        command: SwarmCommand,
        /// Roster actor name (`coordinator` or worker).
        actor: String,
    },
    /// Synchronize a chat turn across connected PC and Mobile clients.
    PushChatMessage {
        /// Sender display name.
        sender: String,
        /// Message Markdown payload.
        content: String,
    },
    /// Poll peer synchronization events strictly newer than `after_seq`.
    PollEvents {
        /// Last seen monotonic sequence number.
        after_seq: u64,
    },
}

/// Typed response returned by a local runtime or remote peer bridge.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum AgentRpcResponse {
    /// Successful liveness response.
    Pong {
        /// Peer clock timestamp string.
        timestamp: String,
    },
    /// Peer device identity and status snapshot.
    DeviceInfo(PeerDeviceInfo),
    /// Workspace directory tree payload.
    DirectoryTree(FileTreeNode),
    /// Source file content and language metadata.
    FilePreview(FilePreviewPayload),
    /// Atomic file edit result and diff summary.
    FileWriteResult(FileWriteOutcome),
    /// Non-destructive file diff preview.
    DiffResult(FileDiffPayload),
    /// Shell, git clone, or harness command execution outcome.
    CommandResult(CommandExecutionOutcome),
    /// Current permission policy and audit snapshot.
    PermissionState(PermissionPolicy),
    /// Current Tier 0/1/2 progressive disclosure state.
    ProgressiveState(ProgressiveContextState),
    /// Current Antigravity Swarm session state.
    SwarmState(SwarmSession),
    /// Incremental synchronization events since `after_seq`.
    Events {
        /// Ordered synchronization events newer than the requested sequence cursor.
        items: Vec<PeerSyncEvent>,
    },
    /// Structured RPC error payload.
    Error {
        /// Machine-readable error code.
        code: String,
        /// Human-readable error explanation.
        message: String,
    },
}
