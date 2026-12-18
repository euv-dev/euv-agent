use super::*;

/// Structured Antigravity (`/swarm`) subcommand payload.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum SwarmCommand {
    /// Inspect swarm roster, states, and shared board.
    Status,
    /// Set the active swarm title (coordinator-only).
    Title(String),
    /// Spawn one worker, `count` homogeneous copies, or sharded `tasks` workers.
    Add {
        /// Base roster name (`<= 24` chars).
        name: String,
        /// Workspace isolation mode (`inherit`, `share`, or `branch`).
        workspace: SwarmWorkspaceMode,
        /// Public assignment brief posted on the board.
        brief: String,
        /// Number of homogeneous copies (`1` for a single worker).
        count: usize,
        /// Optional per-worker sharded slice targets.
        tasks: Vec<String>,
        /// Optional member name to fork conversation history from.
        fork: Option<String>,
    },
    /// Post a public message (with optional `@mention` or `@all`) onto the swarm board.
    Post {
        /// Roster sender name (`coordinator` or worker).
        sender: String,
        /// Public message body.
        message: String,
    },
    /// Permanently terminate a worker and clean up its isolated workspace.
    Kill(String),
    /// List configured model choices for swarm coordination.
    Models,
}

/// Unified command representation aligned with Claude Code, Codex, Gemini CLI, Antigravity, Cursor, and OpenCode.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AgentCommand {
    /// Toggle or explicitly set YOLO auto-approve permission mode.
    Yolo(Option<bool>),
    /// Inspect or switch the active permission policy mode.
    Permissions(Option<PermissionMode>),
    /// Switch to read-only plan mode or inspect/create an orchestrator workflow plan (`/plan [spec]`).
    Plan(Option<String>),
    /// Inspect or switch the active model identifier.
    Model(Option<String>),
    /// Configure and activate a custom model profile directly via `/model set <base_url> <model_id> [api_key] [wire_api]`.
    ConfigureModel {
        /// API base URL endpoint.
        base_url: String,
        /// Target model identifier.
        model_id: String,
        /// Optional API key (may be empty for local endpoints).
        api_key: String,
        /// Selected HTTP wire protocol dialect.
        wire_api: ProviderWireApi,
    },
    /// Open custom model and provider configuration management.
    Models,
    /// Inspect or set the reasoning effort tier.
    Effort(Option<String>),
    /// Inspect or switch the target mainstream agent CLI harness.
    Harness(Option<AgentHarnessKind>),
    /// Compact conversation history or configure automatic compaction thresholds (`/compact [threshold|auto|keep|window|status]`).
    Compact(Option<String>),
    /// Inspect or mutate the active Mission Charter and coordination metrics (`/charter` or `/coord`).
    Charter(Option<String>),
    /// Clear active conversation turns (after capturing an automatic safety snapshot).
    Clear,
    /// Create and switch to a fresh conversation thread without deleting the active session.
    NewSession,
    /// Display runtime, permission, progressive loading, and peer sync status.
    Status,
    /// Display current workspace diff or diff for a target file.
    Diff(Option<String>),
    /// Clone a remote or local Git repository into the workspace.
    CloneRepo {
        /// Git repository URL or local path.
        url: String,
        /// Optional destination directory name.
        target_dir: Option<String>,
    },
    /// List directory entries or tree from workspace root or `path`.
    ListDir(Option<String>),
    /// Read and preview a source code file in the workspace.
    ReadFile(String),
    /// Modify a workspace file with updated contents.
    EditFile {
        /// Workspace-relative file path.
        path: String,
        /// Replacement file content.
        content: String,
    },
    /// Execute a shell command (`!<cmd>`, `/exec <cmd>`, or `/run <cmd>`).
    ExecShell(String),
    /// Execute an orchestrator workflow plan (`/run workflow [args]`).
    RunWorkflow(Option<String>),
    /// Execute a git command (`/git <args>`).
    Git(String),
    /// Search workspace code for a text pattern.
    Search(String),
    /// Inspect discovered progressive rules.
    Rules,
    /// Inspect persistent memory or discovered progressive rules.
    Memory(Option<String>),
    /// Inspect discovered Tier 0 skills.
    Skills,
    /// Inspect discovered local MCP servers (read-only).
    Mcp,
    /// Lazily load a discovered skill into Tier 1.
    LoadSkill(String),
    /// Unload an active Tier 1 skill back to Tier 0 metadata.
    UnloadSkill(String),
    /// Rescan external workspace and user directories for rules and skills.
    ReloadRules,
    /// Execute an Antigravity Swarm orchestration command.
    Swarm(SwarmCommand),
    /// Connect to a remote PC or Mobile peer bridge endpoint.
    ConnectPeer {
        /// Peer HTTP bridge base URL.
        endpoint: String,
        /// Optional pairing token.
        token: Option<String>,
    },
    /// Disconnect from the remote peer bridge.
    DisconnectPeer,
    /// Start or reconfigure the local PC/Mobile interop bridge server.
    HostPeer {
        /// Optional bind address (`host:port`).
        bind_addr: Option<String>,
        /// Optional shared pairing token.
        token: Option<String>,
    },
    /// Display peer connection and synchronization status.
    Peers,
    /// Open Settings and Peer Interop configuration modal.
    Settings,
    /// Toggle or explicitly set Light/Dark UI theme mode.
    Theme(Option<String>),
    /// Inspect or switch the active UI locale (`/lang [auto|en|zh-cn|...]`).
    Lang(Option<String>),
    /// Inspect or switch the active local workspace directory (`/workspace [path]`).
    Workspace(Option<String>),
    /// Save, list, or delete point-in-time session snapshots (`/snapshot [label|save|list|delete <id>]`).
    Snapshot(Option<String>),
    /// List persisted point-in-time session snapshots for the active thread.
    Snapshots,
    /// Roll back the active session to a historical snapshot (`/rollback [id|latest|N]`).
    Rollback(Option<String>),
    /// Inspect or configure the execution sandbox (`/sandbox [status|mode|audit|check]`).
    Sandbox(Option<String>),
    /// Cancel the active LLM turn and/or orchestrator workflow (`/cancel [node_id]`).
    Cancel(Option<String>),
    /// Retry the most recent failed user turn (`/retry [prompt]`).
    Retry(Option<String>),
    /// Export the current conversation or open the export dialog (`/export [format]`).
    Export(Option<String>),
    /// List, enable, disable, or open plugins (`/plugins [list|enable <id>|disable <id>]`).
    Plugins(Option<String>),
    /// Check, download, install, or restore GitHub Release updates (`/update [subcmd]`).
    Update(Option<String>),
    /// Display mainstream command reference.
    Help,
    /// Plain user prompt passed cleanly without any built-in prompt injection.
    Prompt(String),
}
