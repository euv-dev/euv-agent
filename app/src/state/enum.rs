use super::*;

/// Responsive viewport layout tiers adapting the single-page Codex workspace to Desktop, Tablet, and Mobile screens.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum WorkspaceViewportMode {
    /// Desktop / PC layout (`width >= 1024px`): persistent Left Conversation History + Center Stage + persistent Right Code Tree.
    #[default]
    Desktop,
    /// Tablet layout (`768px <= width < 1024px`): Center Stage + persistent Right Code Tree + slide-over Left Conversation History drawer.
    Tablet,
    /// Mobile phone layout (`width < 768px`): safe-area-aware single-pane layout with bottom History / Chat / Files / Code / Tools switcher.
    Mobile,
}

/// Active primary view inside the unified Center Stage without leaving the single workspace page.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum WorkspaceCenterView {
    /// Primary Codex-style Agent Chat conversation stream, inline Dynamic AI UI, and Composer.
    #[default]
    Chat,
    /// Recurring scheduled tasks that periodically wake up and invoke the agent.
    Schedules,
    /// Command execution console, Local/Remote target switcher, 5-tier YOLO/permission policy, and virtualized log viewer.
    Terminal,
    /// Antigravity Swarm orchestration console, Kanban lanes, and shared `@mention` board.
    Swarm,
    /// Progressive 3-tier external rule and skill inspector confirming strictly zero built-ins.
    Skills,
}

/// Sub-mode inside the read-only Code Viewer Modal (`Preview` or `Diff`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum CodeStageMode {
    /// Read-only syntax-highlighted Eva code preview with line numbers (default when clicking a file).
    #[default]
    Preview,
    /// Read-only unified/side-by-side Git diff viewer comparing `HEAD` against the current file.
    Diff,
}

/// Active primary pane on compact Mobile viewports (`width < 768px`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum MobileWorkspacePane {
    /// Conversation history thread list.
    History,
    /// Active agent conversation and composer.
    #[default]
    Chat,
    /// Compact read-only local Skills & MCP inspector.
    Tools,
}

/// Stack-managed modal and drawer layers closed strictly one-by-one in LIFO order.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum OverlayLayer {
    /// Tablet slide-over Conversation History drawer.
    TabletHistoryDrawer,
    /// Mobile slide-over Code Explorer drawer.
    MobileFilesDrawer,
    /// Settings & Peer Interop configuration modal.
    SettingsModal,
    /// Read-only Code & Git Diff viewer (wide modal on Desktop/Tablet, fullscreen page on Mobile).
    CodeViewer,
    /// Unified `Cmd+K` Command Palette fuzzy-searching enabled plugin commands, views, models, and files.
    CommandPalette,
    /// Full-featured custom-drawn GPU Real-Time Open-Source Voice Call overlay.
    VoiceCallOverlay,
    /// Responsive privacy-redacted Conversation Export sheet/modal.
    ExportModal,
    /// Cross-platform Attach File picker sheet/modal with workspace file listing and native OS picker trigger.
    AttachModal,
    /// Fullscreen 2D-scrollable live Agent Call Topology graph viewer.
    TopologyFullscreenModal,
    /// Unified fullscreen live data chart viewer for analytics and dynamic AI chart blocks.
    ChartFullscreenModal,
}

/// Data chart kind currently expanded inside the unified fullscreen chart viewer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AnalyticsFullscreenChartKind {
    /// Daily token and cost four-series trend chart.
    TokenTrend,
    /// Square 24h x 7d activity heatmap.
    ActivityHeatmap,
    /// Model usage and cache hit distribution chart.
    ModelDistribution,
    /// Sessions and cost breakdown chart.
    SessionsBreakdown,
}

/// Active expandable drawer tab inside the slim Chat Agent Context & Trace Strip.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ChatInspectorTab {
    /// Discovered and actively loaded progressive Skills list.
    Skills,
    /// Configured and plugin-bridged MCP servers and exposed tools list.
    Mcp,
    /// Chronological execution trace of MCP calls, workspace/plugin tool calls, client-control actions, and skill loads.
    Calls,
    /// Compaction-proof Mission Charter, milestones, constraints, blackboard leases/facts, and coordination savings telemetry.
    Charter,
    /// Real-time GPU-vector directed call graph across Coordinator, Swarm workers, A2A peers, MCP servers, and tool domains.
    Topology,
    /// Point-in-time session snapshots and one-click reversible rollback controls.
    Snapshots,
}

/// Quick category filter applied inside the Chat Execution Trace Drawer.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ChatTraceFilter {
    /// Display all execution records regardless of category.
    #[default]
    All,
    /// Display only MCP server tool invocations (`AgentCallCategory::McpCall`).
    Mcp,
    /// Display workspace, plugin, and client-control tool invocations (`ToolCall` and `ClientControl`).
    Tools,
    /// Display only progressive skill activations (`AgentCallCategory::SkillLoad`).
    Skills,
}

/// Asynchronous event emitted by background voice TTS, STT, model download, and provider probe threads.
#[derive(Clone, Debug, PartialEq)]
pub enum VoiceAsyncEvent {
    /// Background TTS playback launch or synthesis completed.
    SynthesisFinished {
        /// Monotonic TTS generation token allowing stale or cancelled completions to be discarded cleanly.
        generation: u64,
        /// Synthesis/playback outcome or error diagnostic.
        outcome: Result<VoiceSynthesisResult, String>,
    },
    /// Background STT transcription completed.
    TranscriptionFinished {
        /// Monotonic STT generation token allowing superseded transcriptions to be discarded cleanly.
        generation: u64,
        /// Transcription output or error diagnostic.
        outcome: Result<VoiceTranscriptionResult, String>,
        /// Whether recognized text should be inserted into the active chat composer draft.
        apply_to_composer: bool,
    },
    /// Incremental live progress update emitted during a model or runtime download.
    DownloadProgress {
        /// Target model identifier or runtime tracking key.
        model_id: String,
        /// Human-readable live progress summary (e.g. `"42% (28 / 67 MB)"`).
        message: String,
    },
    /// Background portable `sherpa-onnx` voice runtime installation completed.
    RuntimeInstallFinished(Result<PathBuf, String>),
    /// Background local neural model weight download completed.
    ModelDownloadFinished {
        /// Downloaded catalog model identifier.
        model_id: String,
        /// Final local weight file path or error diagnostic.
        outcome: Result<PathBuf, String>,
    },
    /// Background upstream provider `/models` discovery completed.
    ModelDiscoveryFinished {
        /// Normalized provider base URL queried.
        base_url: String,
        /// Discovered model identifiers or error diagnostic.
        outcome: Result<Vec<String>, String>,
    },
    /// Background provider connectivity probe completed.
    ModelConnectionTested(ModelConnectionTestResult),
    /// Native desktop folder picker dialog completed with an optional selected directory path.
    WorkspacePicked(Result<Option<String>, String>),
    /// Native desktop file picker dialog completed with an optional selected attachment file path.
    AttachmentPicked(Result<Option<String>, String>),
    /// Background remote A2A Agent Card discovery completed.
    A2aDiscovered {
        /// Queried remote A2A base URL.
        url: String,
        /// Optional friendly peer name to register and persist on success.
        save_name: Option<String>,
        /// Optional Bearer token used during discovery.
        bearer_token: String,
        /// Decoded Agent Card or discovery error diagnostic.
        outcome: Result<A2aAgentCard, String>,
    },
    /// Background remote A2A task send/stream invocation completed.
    A2aTaskFinished {
        /// Target peer label or URL.
        peer_label: String,
        /// Delegated user prompt summary.
        message: String,
        /// Resulting `(A2aTask, streamed_events_count)` or error diagnostic.
        outcome: Result<(A2aTask, usize), String>,
    },
    /// Background remote PC QR/URI pairing claim completed.
    PairPcClaimed(Result<PairedPcProfile, String>),
    /// Background remote PC QR/URI pairing claim completed with its initial sanitized remote model catalog.
    PairPcClaimedWithCatalog(Result<(PairedPcProfile, RemoteModelCatalogResponse), String>),
    /// Background LAN full-configuration overwrite export fetch completed.
    ConfigSyncFetched(Result<Box<FullConfigTransferEnvelope>, String>),
    /// Background approved tool or file write execution completed off the UI thread.
    ApprovalResolved {
        /// Owning conversation thread identifier.
        owner_thread_id: String,
        /// Resolved approval identifier (`apr-...`).
        approval_id: String,
        /// Whether execution was approved (`true`) or denied (`false`).
        approve: bool,
        /// Whether approval also promoted permission mode to YOLO.
        switch_to_yolo: bool,
        /// Whether the owning thread targets a paired remote PC.
        is_remote_owner: bool,
        /// Matching suspended LLM tool call descriptor when originated by an LLM turn.
        pending_llm_match: Option<LlmPendingApproval>,
        /// Completed local or remote RPC execution response.
        response: AgentRpcResponse,
    },
    /// Background MCP server `tools/list` probe completed.
    McpToolsDiscovered {
        /// Logical MCP server identifier that was probed.
        server_name: String,
        /// Sorted discovered tool names or transport/protocol error diagnostic.
        outcome: Result<Vec<String>, String>,
    },
    /// Background distributed signaling server `/health` probe completed.
    SignalHealthChecked {
        /// Normalized signaling server base URL that was probed.
        server_url: String,
        /// Decoded health response or HTTP/transport error diagnostic.
        outcome: Result<SignalHealthResponse, String>,
    },
    /// Background remote `.agents` skill download and installation completed.
    #[cfg(not(target_arch = "wasm32"))]
    SkillInstallFinished {
        /// Remote `SKILL.md` URL requested.
        url: String,
        /// Target managed `.agents` install scope.
        scope: SkillInstallScope,
        /// Installation outcome or error diagnostic.
        outcome: Result<SkillFetchOutcome, String>,
    },
}

/// Typed outcome returned by the unified single-scanner QR protocol dispatcher (`handle_scanned_qr_payload`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum QrScanDispatchOutcome {
    /// Accepted an `euv-agent://pair` (or legacy `euv-pair://v1`) payload and started asynchronous PC claim handshake.
    RemotePairStarted,
    /// Completed a synchronous remote PC pairing claim handshake.
    RemotePairCompleted,
    /// Accepted an `euv-agent://config-sync` payload and started asynchronous LAN config fetch.
    FullConfigSyncStarted,
    /// Applied an inline or LAN [`FullConfigTransferEnvelope`] overwriting all local configs live.
    FullConfigOverwritten,
    /// Accepted an `euv-agent://signal` invite URI or `XXXX-XXXX` join code and started distributed signaling join.
    DistributedSignalStarted,
}

/// Active audio energy source driving the real-time 60fps Voice Call orb visualizer.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum OrbAudioSource {
    /// No active audio energy above noise floor.
    #[default]
    Silent,
    /// Live user microphone input energy.
    Mic,
    /// Live AI TTS voice output energy.
    Tts,
}

/// Completed off-thread remote peer RPC or connection handshake payload drained non-blockingly on the UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) enum RemoteAsyncRpcOutcome {
    /// Completed remote `ReadFile` preview request.
    OpenFilePreview {
        /// Workspace-relative file path requested.
        rel_path: String,
        /// Optional paired PC identifier whose reachability should be synced.
        pc_id: Option<String>,
        /// Decoded RPC response or transport error.
        outcome: Result<AgentRpcResponse, String>,
    },
    /// Completed remote `WriteFile` request.
    WriteFile {
        /// Workspace-relative file path written.
        rel_path: String,
        /// Optional paired PC identifier whose reachability should be synced.
        pc_id: Option<String>,
        /// Decoded RPC response or transport error.
        outcome: Result<AgentRpcResponse, String>,
    },
    /// Completed remote `GitClone` request.
    CloneRepository {
        /// Optional paired PC identifier whose reachability should be synced.
        pc_id: Option<String>,
        /// Decoded RPC response or transport error.
        outcome: Result<AgentRpcResponse, String>,
    },
    /// Completed remote `ExecuteCommand` request.
    RunCommand {
        /// Shell command text executed remotely.
        command: String,
        /// Workspace directory snapshot captured before execution.
        cwd_before: String,
        /// Optional paired PC identifier whose reachability should be synced.
        pc_id: Option<String>,
        /// Decoded RPC response or transport error.
        outcome: Result<AgentRpcResponse, String>,
    },
    /// Completed remote `ScanProgressiveRules` request.
    ScanProgressiveRules {
        /// Optional paired PC identifier whose reachability should be synced.
        pc_id: Option<String>,
        /// Decoded RPC response or transport error.
        outcome: Result<AgentRpcResponse, String>,
    },
    /// Completed remote `SetPermissionMode` request.
    SetPermissionMode {
        /// Target permission mode sent to the remote peer.
        mode: PermissionMode,
        /// Whether the initiating thread targets a paired remote PC.
        is_remote_thread: bool,
        /// Optional paired PC identifier whose reachability should be synced.
        pc_id: Option<String>,
        /// Decoded RPC response or transport error.
        outcome: Result<AgentRpcResponse, String>,
    },
    /// Completed background remote peer `GetDeviceInfo` connection handshake.
    ConnectPeer {
        /// Trimmed remote peer HTTP/HTTPS base URL.
        endpoint_url: String,
        /// Raw user-entered remote pairing token or secret reference.
        auth_token: String,
        /// Resolved runtime secret token used for the handshake.
        resolved_token: String,
        /// Whether to append a chat reply turn (used for `/connect`).
        emit_chat_reply: bool,
        /// Verified remote device identity or connection/auth error.
        outcome: Result<PeerDeviceInfo, String>,
    },
    /// Completed background `GET /api/v1/models` sanitized remote model catalog fetch.
    FetchRemoteModels {
        /// Paired PC device identifier whose catalog was queried.
        pc_id: String,
        /// Fresh catalog response (`Some`), `304 Not Modified` (`None`), or transport error.
        outcome: Result<Option<RemoteModelCatalogResponse>, String>,
    },
    /// Completed background `POST /api/v1/ephemeral-models/revoke` lease revocation request.
    RevokeEphemeralLease {
        /// Paired PC device identifier that held the ephemeral lease.
        pc_id: String,
        /// Ephemeral lease identifier requested for immediate RAM revocation.
        lease_id: String,
        /// `Ok(true)` when the remote host revoked an active lease, `Ok(false)` when already gone, or transport error.
        outcome: Result<bool, String>,
    },
}

/// High-level media category resolved for a staged chat attachment.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum AttachmentMediaKind {
    /// Raster or vector image resource (`image/*`).
    Image,
    /// Video container or stream (`video/*`).
    Video,
    /// Audio file (`audio/*`).
    Audio,
    /// PDF document (`application/pdf`).
    Pdf,
    /// UTF-8 plain text, source code, or structured text document.
    Text,
    /// Generic non-UTF-8 binary file or archive.
    Binary,
}

/// Rich non-text resource payload extracted from the native desktop OS clipboard on paste.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum NativeClipboardMedia {
    /// Clipboard currently contains no file or media payload (fall back to plain text paste).
    None,
    /// Clipboard carries one or more copied local file, image, video, or directory paths.
    Files(Vec<PathBuf>),
    /// Clipboard carries raw binary image or media bytes without a backing path on disk.
    Binary {
        /// Suggested display filename including extension.
        filename: String,
        /// Canonical MIME content type (for example `"image/png"`).
        mime_type: String,
        /// Raw media payload bytes.
        bytes: Vec<u8>,
    },
}
