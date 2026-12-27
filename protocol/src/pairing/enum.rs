use super::*;

/// Execution target binding a chat thread either to the local device or to a paired remote PC.
#[derive(Clone, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ThreadExecutionTarget {
    /// Execute chat turns, workspace reads/writes, and tools locally on this device.
    #[default]
    Local,
    /// Proxy chat turns, approvals, and workspace actions to a paired remote PC host.
    RemotePc {
        /// Stable paired PC device identifier referencing [`PairedPcProfile`].
        pc_id: String,
        /// Cached human-readable PC display name for badges and headers.
        pc_name: String,
    },
}

/// JSON-serializable Server-Sent Events wire envelope mirroring [`LlmStreamEvent`] across the PC-mobile proxy.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum RemoteStreamEvent {
    /// Incremental assistant Markdown text delta emitted by the remote PC turn.
    Delta(String),
    /// Incremental model reasoning or thinking delta emitted by the remote PC turn.
    ReasoningDelta(String),
    /// Notification that the remote PC started executing a named tool.
    ToolStarted(String),
    /// Structured live notification emitted when a remote tool, MCP, client-control, or skill call starts.
    CallStarted(AgentCallRecord),
    /// Structured live notification emitted when a remote tool, MCP, client-control, or skill call finishes.
    CallFinished(AgentCallRecord),
    /// Live notification emitted when the active [`TaskCharter`] mutates on the remote PC.
    CharterUpdated(TaskCharter),
    /// Live notification emitted when [`CoordinationMetrics`] advance on the remote PC.
    MetricsUpdated(CoordinationMetrics),
    /// Live notification emitted when the remote PC mounts a dynamic UI block.
    DynamicUiMounted(DynamicUiBlock),
    /// Live notification emitted when the remote PC commits or refreshes a frozen prompt epoch.
    PromptEpochRefreshed(Box<FrozenPromptSnapshot>),
    /// Incremental system-free conversation checkpoint emitted after completed tool rounds or before a mid-turn error.
    TurnCheckpoint(Vec<LlmChatMessage>),
    /// Live notification emitted when a remote harness subagent starts executing.
    SubagentStarted(SubagentLifecycleEvent),
    /// Live notification emitted when a remote harness subagent finishes executing.
    SubagentFinished(SubagentLifecycleEvent),
    /// Terminal completion payload carrying either the finalized [`LlmAgentTurnResult`] or an error string.
    Completed(Box<Result<LlmAgentTurnResult, String>>),
}

/// Discriminated QR payload protocol parsed by the unified single-scanner entry point.
#[derive(Clone, Debug, PartialEq)]
pub enum EuvAgentQrProtocol {
    /// Cross-device remote control pairing (`euv-agent://pair?...` or legacy `euv-pair://v1?...`).
    RemoteControlPair(PeerPairingPayload),
    /// Authenticated LAN full-configuration overwrite transfer (`euv-agent://config-sync?...`).
    FullConfigSyncLan(ConfigSyncQrPayload),
    /// Self-contained compressed inline full-configuration overwrite transfer (`euv-agent://config-inline?z=...`).
    FullConfigSyncInline(Box<FullConfigTransferEnvelope>),
    /// Distributed multi-agent signaling network invitation (`euv-agent://signal?...` or `XXXX-XXXX` join code).
    DistributedSignalInvite(SignalInviteQrPayload),
}
