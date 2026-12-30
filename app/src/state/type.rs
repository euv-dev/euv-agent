use super::*;

/// Result type returned by a background custom-model agent turn execution.
pub type LlmTurnOutcome = Result<LlmAgentTurnResult, String>;

/// Non-blocking shared slot holding a legacy test-injected background streaming LLM receiver tagged with its monotonic generation counter.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingLlmTurnSlot = Rc<RefCell<Option<(u64, Receiver<LlmStreamEvent>)>>>;

/// Shared cooperative cancellation flag slot used by voice-call capture and legacy test shims.
#[cfg(not(target_arch = "wasm32"))]
pub type LlmCancelFlagSlot = Rc<RefCell<Option<Arc<AtomicBool>>>>;

/// Concurrent per-thread map of in-flight background LLM streams keyed by thread ID (`ZERO std::sync::Mutex`).
#[cfg(not(target_arch = "wasm32"))]
pub type ActiveThreadRunMap = Rc<RefCell<BTreeMap<String, ActiveThreadRun>>>;

/// Partial rich artifacts (`call_records`, `dynamic_blocks`, `timeline`) preserved from a cancelled turn.
pub(crate) type CancelledRunRichParts = (
    Vec<AgentCallRecord>,
    Vec<DynamicUiBlock>,
    Vec<ChatTimelineSegment>,
);

/// Extracted partial output payload from a cancelled background LLM run (`text_parts`, `rich_parts`, `voice_call_bound`).
pub(crate) type CancelledRunPayload = ((String, String, String), CancelledRunRichParts, bool);

/// Cloned live UI hydration snapshot for an active running thread (`author`, `text`, `reasoning`, `calls`, `queued_prompts`, `dynamic_blocks`, `live_timeline`).
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) type ActiveThreadLiveSnapshot = (
    String,
    String,
    String,
    Vec<AgentCallRecord>,
    Vec<String>,
    Vec<DynamicUiBlock>,
    Vec<ChatTimelineSegment>,
);

/// Result payload returned by a background `LiveEuvApp` HTTP GET fetch.
#[cfg(not(target_arch = "wasm32"))]
pub type DynamicFetchResult = Result<String, String>;

/// Channel pair carrying a background `LiveEuvApp` HTTP GET fetch result to the UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub type DynamicFetchChannel = (Sender<DynamicFetchResult>, Receiver<DynamicFetchResult>);

/// UI-thread completion callback invoked when a dynamic `LiveEuvApp` background `HttpFetch` finishes.
#[cfg(not(target_arch = "wasm32"))]
pub type DynamicFetchCallback = Rc<dyn Fn(DynamicFetchResult)>;

/// Single in-flight dynamic `LiveEuvApp` HTTP GET entry pairing a non-blocking receiver with its reactive callback.
#[cfg(not(target_arch = "wasm32"))]
pub type DynamicFetchEntry = (Receiver<DynamicFetchResult>, DynamicFetchCallback);

/// Non-blocking UI-thread queue of in-flight dynamic `LiveEuvApp` HTTP GET channels paired with their reactive state callbacks.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingDynamicFetchSlot = Rc<RefCell<Vec<DynamicFetchEntry>>>;

/// Thread-safe shared handle to the microkernel [`PluginRegistry`] used across UI and background LLM turns.
pub type SharedPluginRegistry = Arc<RwLock<PluginRegistry>>;

/// Mirrored remote-control turn payload `(thread_id, user_prompt, assistant_reply, assistant_reasoning)`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RemoteMirrorTurn = (String, String, String, String);

/// Non-blocking UI-thread receiver draining mirrored mobile remote-control turns onto the controlled PC client.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RemoteMirrorReceiver = Rc<RefCell<Receiver<RemoteMirrorTurn>>>;

/// Channel pair carrying mirrored remote-control turns from the background bridge worker to the PC UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RemoteMirrorChannel = (Sender<RemoteMirrorTurn>, Receiver<RemoteMirrorTurn>);

/// Non-blocking UI-thread receiver delivering off-thread remote peer sync events without blocking on TCP.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RemoteEventsPollReceiver = Rc<RefCell<Option<Receiver<Vec<PeerSyncEvent>>>>>;

/// Result pair `(pc_id, is_online)` emitted by a non-blocking remote peer health probe worker.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RemoteHealthProbeOutcome = (String, bool);

/// Non-blocking UI-thread queue of in-flight remote peer health probe receivers tagged with their `pc_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RemoteHealthProbeReceivers =
    Rc<RefCell<Vec<(String, Receiver<RemoteHealthProbeOutcome>)>>>;

/// Non-blocking UI-thread queue of in-flight off-thread remote peer RPC and handshake receivers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RemoteAsyncRpcReceivers = Rc<RefCell<Vec<Receiver<RemoteAsyncRpcOutcome>>>>;

/// Pending off-thread computer-use command result `(emit_to_chat, command_result)` executed without holding the registry write lock.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type PendingComputerUseOutcome = (bool, Option<PluginCommandResult>);

/// Non-blocking UI-thread receiver delivering completed off-thread computer-use command executions.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type PendingComputerUseReceiver =
    Rc<RefCell<Option<Receiver<PendingComputerUseOutcome>>>>;

/// Concurrent per-thread map of suspended LLM tool conversations awaiting interactive user permission approvals, keyed by thread ID.
pub type PendingToolResumeMap = Rc<RefCell<BTreeMap<String, PendingToolResumeState>>>;

/// Per-thread map of reusable mid-turn progress checkpoints captured before a transient failure so retry continues instead of restarting from scratch.
pub type FailedTurnResumeMap = Rc<RefCell<BTreeMap<String, FailedTurnResumeCheckpoint>>>;

/// Per-session isolation registry mapping each conversation thread ID to its owned [`ThreadSessionIsolation`] state.
pub type ThreadSessionIsolationMap = Rc<RefCell<BTreeMap<String, ThreadSessionIsolation>>>;

/// Ownership map associating every dispatched asynchronous sub-agent `task_id` with its originating conversation `thread_id`.
pub type SubAgentTaskThreadMap = Rc<RefCell<BTreeMap<String, String>>>;

/// Non-blocking shared queue of active background voice operation channels.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingVoiceEventSlot = Rc<RefCell<Vec<Receiver<VoiceAsyncEvent>>>>;

/// Pending UI-thread client-control action paired with a one-shot response sender so background LLM workers never block on locks.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingClientControlRequest = (ClientControlAction, Sender<Result<Value, String>>);

/// Pending client-control action tagged with its owning conversation thread identifier for strict remote isolation.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type ScopedClientControlRequest =
    (String, ClientControlAction, Sender<Result<Value, String>>);

/// Channel pair carrying a single UI-thread client-control JSON result back to the calling background LLM worker.
#[cfg(not(target_arch = "wasm32"))]
pub type ClientControlResponseChannel = (
    Sender<Result<Value, String>>,
    Receiver<Result<Value, String>>,
);

/// Channel pair delivering recognized voice-call STT transcripts from background capture to the UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub type VoiceCallUtteranceChannel = (
    Sender<Result<String, String>>,
    Receiver<Result<String, String>>,
);

/// Thread-safe callback launching a host-provided native folder picker (such as Android `ACTION_OPEN_DOCUMENT_TREE`).
pub type AndroidFolderPickerCallback = Arc<dyn Fn() + Send + Sync>;

/// Optional registered host-native folder picker callback slot invoked by `pick_workspace_directory_native`.
pub type AndroidFolderPickerSlot = Rc<RefCell<Option<AndroidFolderPickerCallback>>>;

/// Thread-safe callback launching a host-provided native QR code scanner (such as Android camera scan intent).
pub type AndroidQrScannerCallback = Arc<dyn Fn() + Send + Sync>;

/// Optional registered host-native QR scanner callback slot invoked by `scan_qr_to_pair_pc`.
pub type AndroidQrScannerSlot = Rc<RefCell<Option<AndroidQrScannerCallback>>>;

/// Thread-safe callback launching the host persistent storage permission flow (Android All Files Access settings).
pub type AndroidGrantStorageCallback = Arc<dyn Fn() + Send + Sync>;

/// Optional registered host-native persistent storage permission launcher slot.
pub type AndroidGrantStorageSlot = Rc<RefCell<Option<AndroidGrantStorageCallback>>>;

/// Shared mutable storage path registry synchronized across all [`AgentClientState`] clones during hot relocation.
pub type SharedPersistentStoragePaths = Rc<RefCell<PersistentStoragePaths>>;

/// Thread-safe shared active model provider profile read by the PC-side [`PeerBridgeServer`] remote chat executor (`ZERO std::sync::Mutex`).
pub type SharedPcModelProfile = Arc<RwLock<Option<ModelProviderProfile>>>;

/// Thread-safe callback requesting a native mobile host (Android `Camera2` or `MediaProjection`) to capture a live vision frame.
pub type AndroidVisionCaptureCallback =
    Arc<dyn Fn(VisionCaptureSource, CameraFacing) + Send + Sync>;

/// Optional registered host-native live vision capture callback slot.
pub type AndroidVisionCaptureSlot = Rc<RefCell<Option<AndroidVisionCaptureCallback>>>;

/// Background live vision capture completion payload carrying `(source, facing_generation, result)`.
#[cfg(not(target_arch = "wasm32"))]
pub type VisionCaptureAsyncOutcome = (VisionCaptureSource, u64, Result<LiveVisionFrame, String>);

/// Non-blocking UI-thread queue of in-flight desktop live vision capture channels (`ZERO std::sync::Mutex`).
#[cfg(not(target_arch = "wasm32"))]
pub type PendingVisionCaptureSlot = Rc<RefCell<Vec<Receiver<VisionCaptureAsyncOutcome>>>>;

/// Last live-preview refresh timestamp slot used for periodic background preview ticks on native hosts.
#[cfg(not(target_arch = "wasm32"))]
pub type LastVisionRefreshSlot = Rc<Cell<Option<Instant>>>;

/// Thread-safe shared [`FullConfigTransferEnvelope`] snapshot served by `GET /api/v1/config/export` on the local bridge.
pub type SharedConfigExportSlot = Arc<RwLock<FullConfigTransferEnvelope>>;

/// Lightweight filesystem `(mtime_nanos, byte_len)` fingerprint registry used for zero-echo live config hot-reload.
pub type LiveConfigFingerprintMap = BTreeMap<PathBuf, (u128, u64)>;

/// UI-thread shared slot storing the last observed filesystem fingerprints of watched configuration files.
pub type LiveConfigFingerprintSlot = Rc<RefCell<LiveConfigFingerprintMap>>;

/// Last filesystem hot-reload check timestamp slot enforcing the polling cadence on native hosts.
#[cfg(not(target_arch = "wasm32"))]
pub type LastConfigHotReloadSlot = Rc<Cell<Option<Instant>>>;

/// Non-blocking UI-thread channel slot receiving off-thread watched configuration filesystem fingerprints.
#[cfg(not(target_arch = "wasm32"))]
pub type LiveConfigProbeSlot = Rc<RefCell<Option<Receiver<LiveConfigFingerprintMap>>>>;

/// Active thread fields extracted while hydrating persisted conversation history on boot.
pub(crate) type RestoredActiveThreadFields = (
    Vec<ChatMessageData>,
    Vec<DynamicUiBlock>,
    BTreeMap<String, Vec<DynamicUiBlock>>,
    BTreeMap<String, String>,
    BTreeMap<String, Vec<ChatTimelineSegment>>,
    Vec<AgentCallRecord>,
    TaskCharter,
    CoordinationMetrics,
    Vec<String>,
    ThreadExecutionTarget,
);

/// Full startup thread collection, sequence counters, and active thread fields restored from `threads.json`.
pub(crate) type RestoredThreadsBootState = (
    Vec<AgentConversationThread>,
    String,
    BTreeMap<String, ThreadSidebarRuntime>,
    u64,
    u64,
    Vec<ChatMessageData>,
    Vec<DynamicUiBlock>,
    BTreeMap<String, Vec<DynamicUiBlock>>,
    BTreeMap<String, String>,
    BTreeMap<String, Vec<ChatTimelineSegment>>,
    Vec<AgentCallRecord>,
    TaskCharter,
    CoordinationMetrics,
    Vec<String>,
    ThreadExecutionTarget,
);

/// UI-thread shared cache of per-thread session snapshot bundles backing instant listing and `wasm32`/headless isolation.
pub(crate) type ThreadSnapshotCache = Rc<RefCell<BTreeMap<String, SessionSnapshotBundle>>>;

/// UI-thread shared reference to the active GitHub Release update controller.
pub(crate) type ReleaseUpdaterSlot = Rc<RefCell<ReleaseUpdateController>>;

/// UI-thread shared Full-App Dynamic WASM ABI v2 hot-swap manager slot.
pub(crate) type GuestHotSwapManagerSlot = Rc<RefCell<GuestHotSwapManager>>;

/// UI-thread shared optional `WasmDynamicManager` bound to the live `App`'s `DynamicUpdateHub`.
pub(crate) type WasmDynamicManagerSlot = Rc<RefCell<Option<WasmDynamicManager>>>;

/// UI-thread shared optional [`WorkflowEngine`] for `/plan`, `/run workflow`, `/cancel`, and snapshot checkpoints.
pub(crate) type WorkflowEngineSlot = Rc<RefCell<Option<WorkflowEngine>>>;

/// UI-thread map holding staged background LLM compaction summaries keyed by `thread_id` awaiting turn-boundary swap.
pub(crate) type StagedAsyncCompactionMap = Rc<RefCell<BTreeMap<String, StagedAsyncCompaction>>>;

/// Thread-safe queue staging exact child-run [`PendingSubAgentBilling`] records until `poll_async_subagents` drains completions.
pub(crate) type PendingSubAgentBillingQueue = Arc<RwLock<Vec<PendingSubAgentBilling>>>;

/// UI-thread map holding in-flight background LLM compaction worker handles keyed by `thread_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type InFlightAsyncCompactionMap = Rc<RefCell<BTreeMap<String, InFlightAsyncCompaction>>>;

/// Completed background LLM compaction payload drained from a worker channel `(thread_id, generation, archived_count, last_msg_id, result)`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type CompletedAsyncCompaction = (String, u64, usize, String, Result<String, String>);

/// One-shot channel pair delivering a background LLM compaction summary or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type AsyncCompactionChannel = (
    Sender<Result<String, String>>,
    Receiver<Result<String, String>>,
);

/// Thread-safe shared slot mirroring the active thread's committed [`FrozenPromptSnapshot`] for sub-agent prefix sharing.
pub(crate) type SharedPromptSnapshotSlot = Arc<RwLock<Option<FrozenPromptSnapshot>>>;

/// Borrowed handles passed into `process_voice_call_pcm_frame` for VAD, speculative STT, and transcript delivery.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type VoiceCallPcmHandles<'a> = (
    &'a VoiceCallController,
    &'a VoiceEngineHandle,
    &'a Sender<Result<String, String>>,
);

/// Per-`app_id` dynamic `LiveEuvApp` key-value state map.
pub(crate) type DynamicUiStateMap = BTreeMap<String, Value>;

/// Shared UI-thread map of per-`app_id` reactive state signals for dynamic `LiveEuvApp` blocks.
pub(crate) type DynamicUiStateSignals = Rc<RefCell<BTreeMap<String, Signal<DynamicUiStateMap>>>>;

/// UI-thread shared slot holding the active distributed multi-agent signaling WebSocket session.
pub(crate) type SignalMeshSessionSlot = Rc<RefCell<Option<SignalMeshSession>>>;

/// UI-thread shared slot holding the bound `DynamicUpdateHub` for CLI hot-update SSE push polling.
pub(crate) type BoundDynamicHubSlot = Rc<RefCell<Option<DynamicUpdateHub>>>;

/// UI-thread map tracking active host-bridged guest WASM LLM streams keyed by host `request_id`.
pub(crate) type GuestActiveLlmStreamMap = Rc<RefCell<BTreeMap<u64, GuestActiveLlmStream>>>;

/// UI-thread map tracking pending host-bridged guest WASM model probes keyed by host `request_id`.
pub(crate) type GuestPendingHttpProbeMap = Rc<RefCell<BTreeMap<u64, GuestPendingHttpProbe>>>;
