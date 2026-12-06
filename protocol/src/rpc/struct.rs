use super::*;

/// Device identity and runtime status exchanged between paired PC and Mobile clients.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PeerDeviceInfo {
    /// Stable device identifier string.
    pub(crate) device_id: String,
    /// Human-readable device label.
    pub(crate) display_name: String,
    /// Host operating system category.
    #[get(type(copy))]
    pub(crate) platform: DevicePlatform,
    /// Active workspace directory path on this device.
    pub(crate) workspace_root: String,
    /// Reachable peer bridge HTTP URL.
    pub(crate) bridge_url: String,
    /// Active permission policy mode.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// `true` when YOLO mode is active on this node.
    #[get(type(copy))]
    pub(crate) yolo_enabled: bool,
}

/// Connection configuration linking this device to a remote PC or Mobile peer node.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PeerConnectionConfig {
    /// Target remote peer HTTP base URL (for example `"http://192.168.1.10:47890"`).
    pub(crate) endpoint_url: String,
    /// Shared secret pairing token sent in `X-Agent-Token`.
    pub(crate) auth_token: String,
    /// `true` when the last ping or RPC handshake succeeded.
    #[get(type(copy))]
    pub(crate) connected: bool,
    /// Latest identity snapshot reported by the remote peer.
    #[get(skip)]
    pub(crate) remote_device: Option<PeerDeviceInfo>,
}

/// Single ordered synchronization event broadcast across paired devices.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PeerSyncEvent {
    /// Monotonic event sequence number.
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Formatted creation timestamp.
    pub(crate) timestamp: String,
    /// Device identifier that originated the event.
    pub(crate) origin_device: String,
    /// Categorized event kind.
    #[get(type(copy))]
    pub(crate) kind: PeerSyncEventKind,
    /// Short human-readable summary.
    pub(crate) summary: String,
    /// Optional structured JSON details payload.
    pub(crate) payload_json: String,
}

/// Hierarchical workspace file or directory entry rendered by `EuvTree`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct FileTreeNode {
    /// Basename of this file or directory.
    pub(crate) name: String,
    /// Normalized workspace-relative path using `/` separators.
    pub(crate) rel_path: String,
    /// `true` when this node represents a directory.
    #[get(type(copy))]
    pub(crate) is_dir: bool,
    /// File byte size (`0` for directories).
    #[get(type(copy))]
    pub(crate) size_bytes: u64,
    /// Sorted child entries (directories before files).
    pub(crate) children: Vec<Self>,
}

/// Decoded UTF-8 source code file preview payload.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct FilePreviewPayload {
    /// Normalized workspace-relative path.
    pub(crate) rel_path: String,
    /// Detected language tag for `EuvCodeBlock` syntax highlighting.
    pub(crate) language: String,
    /// File text content.
    pub(crate) content: String,
    /// Total line count in `content`.
    #[get(type(copy))]
    pub(crate) line_count: usize,
    /// Original file size in bytes.
    #[get(type(copy))]
    pub(crate) size_bytes: u64,
    /// `true` when truncated at `max_bytes`.
    #[get(type(copy))]
    pub(crate) truncated: bool,
}

/// Before-and-after file diff summary rendered by `EuvDiffViewer`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct FileDiffPayload {
    /// Workspace-relative file path.
    pub(crate) rel_path: String,
    /// Previous file content before edit.
    pub(crate) old_text: String,
    /// Updated file content after edit.
    pub(crate) new_text: String,
    /// Count of inserted lines.
    #[get(type(copy))]
    pub(crate) added_lines: usize,
    /// Count of deleted lines.
    #[get(type(copy))]
    pub(crate) removed_lines: usize,
}

/// Outcome of a permission-checked workspace file write operation.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct FileWriteOutcome {
    /// Workspace-relative file path written.
    pub(crate) rel_path: String,
    /// Bytes written to disk (`0` if gated or denied).
    #[get(type(copy))]
    pub(crate) bytes_written: usize,
    /// Computed before/after diff payload.
    pub(crate) diff: FileDiffPayload,
    /// Permission verdict applied to the write request.
    #[get(type(copy))]
    pub(crate) verdict: PermissionVerdict,
    /// Optional pending approval identifier when `RequireApproval` was returned.
    #[get(skip)]
    pub(crate) approval_id: Option<String>,
}

/// Outcome of executing a shell command, `git clone`, or agent harness CLI command.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct CommandExecutionOutcome {
    /// Full command string evaluated or executed.
    pub(crate) command: String,
    /// Effective working directory used during execution.
    pub(crate) cwd: String,
    /// Process exit code (`0` on success, `-1` when blocked or failed to spawn).
    #[get(type(copy))]
    pub(crate) exit_code: i32,
    /// Captured standard output text.
    pub(crate) stdout: String,
    /// Captured standard error text.
    pub(crate) stderr: String,
    /// Execution duration in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Permission verdict evaluated prior to spawning.
    #[get(type(copy))]
    pub(crate) verdict: PermissionVerdict,
    /// Optional pending approval identifier when `RequireApproval` paused execution.
    #[new(skip)]
    #[get(skip)]
    pub(crate) approval_id: Option<String>,
}
