use super::*;

/// Immutable request bundle describing a local or remote streaming agent turn to dispatch.
#[derive(Clone, Data, Debug, Default, New)]
pub struct TurnDispatchRequest {
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Outbound protocol conversation history ready for upstream provider dispatch.
    pub(crate) history: Vec<LlmChatMessage>,
    /// Resolved runtime model provider profile (with resolved secrets in memory).
    pub(crate) profile: ModelProviderProfile,
    /// Effective permission posture enforced for this turn.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Effective local workspace root directory path.
    pub(crate) workspace_root: PathBuf,
    /// Optional user-configured custom system persona text.
    #[new(skip)]
    #[get(skip)]
    pub(crate) custom_system_persona: Option<String>,
    /// Current compaction-proof Mission Charter synchronized with the turn.
    #[new(skip)]
    pub(crate) charter: TaskCharter,
    /// Estimated context window occupancy percentage (`0..=100`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) occupancy_pct: u8,
    /// Configured automatic compaction threshold percentage (`0..=100`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) compact_threshold_pct: u8,
    /// Optional per-session frozen prompt snapshot pinning prefix stability.
    #[new(skip)]
    #[get(skip)]
    pub(crate) prompt_snapshot: Option<FrozenPromptSnapshot>,
    /// Optional paired remote PC profile when executing on a remote host.
    #[new(skip)]
    #[get(skip)]
    pub(crate) remote_peer: Option<PairedPcProfile>,
    /// Model selection directive forwarded on remote PC turns (`RemoteDefault`, `RemoteProfile`, or AEAD `EphemeralForwarded`).
    #[new(skip)]
    pub(crate) remote_model_selection: RemoteChatModelSelection,
}

/// Live streaming accumulator tracked per active turn until terminal completion.
#[derive(Clone, Data, Debug, Default)]
pub struct TurnLiveProgress {
    /// Accumulated streamed assistant Markdown text.
    pub(crate) streaming_text: String,
    /// Accumulated streamed assistant reasoning text.
    pub(crate) streaming_reasoning: String,
    /// Live call records started or completed during this turn.
    pub(crate) live_calls: Vec<AgentCallRecord>,
    /// Live dynamic UI blocks mounted during this turn.
    pub(crate) mounted_blocks: Vec<DynamicUiBlock>,
    /// Chronological streaming timeline recorded in arrival order.
    pub(crate) live_timeline: Vec<ChatTimelineSegment>,
    /// Latest system-free conversation checkpoint emitted after completed tool rounds.
    pub(crate) last_checkpoint_convo: Vec<LlmChatMessage>,
    /// Active model identifier executing this turn.
    pub(crate) model_id: String,
    /// Active provider display name recorded in analytics telemetry.
    pub(crate) provider_name: String,
    /// Optional paired remote PC identifier when running remotely.
    #[get(skip)]
    pub(crate) remote_pc_id: Option<String>,
    /// Whether this turn is executing on a paired remote PC.
    #[get(type(copy))]
    pub(crate) is_remote: bool,
}

/// Active background native worker handle for one in-flight streaming agent turn.
#[cfg(not(target_arch = "wasm32"))]
pub struct ActiveSessionRun {
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Monotonic per-thread run generation used to discard stale events after cancellation.
    pub(crate) generation: u64,
    /// Cooperative cancellation flag polled between SSE chunks and tool rounds.
    pub(crate) cancel_flag: Arc<AtomicBool>,
    /// Live streaming event receiver fed by the background turn worker thread.
    pub(crate) event_rx: Receiver<LlmStreamEvent>,
    /// Monotonic wall-clock start instant for duration calculation.
    pub(crate) started_at: Instant,
    /// Incremental accumulated streaming state for this turn.
    pub(crate) progress: TurnLiveProgress,
}

/// Headless orchestrator managing concurrent local and remote streaming agent turns, cancellations, and mid-turn retry checkpoints.
#[derive(Default)]
pub struct TurnOrchestrator {
    /// Active background turns keyed by conversation thread identifier.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) active_runs: BTreeMap<String, ActiveSessionRun>,
    /// Monotonic per-thread generation counters incremented on every spawn and cancel.
    pub(crate) generation_counters: BTreeMap<String, u64>,
    /// Mid-turn failure retry checkpoints keyed by conversation thread identifier.
    pub(crate) failed_checkpoints: BTreeMap<String, FailedTurnResumeCheckpoint>,
}
