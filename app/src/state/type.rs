use super::*;

/// Result type returned by a background custom-model agent turn execution.
pub type LlmTurnOutcome = Result<LlmAgentTurnResult, String>;

/// Non-blocking shared slot holding an active background streaming LLM receiver tagged with its monotonic generation counter.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingLlmTurnSlot = Rc<RefCell<Option<(u64, Receiver<LlmStreamEvent>)>>>;

/// Shared cooperative cancellation flag slot for an active background LLM stream.
#[cfg(not(target_arch = "wasm32"))]
pub type LlmCancelFlagSlot = Rc<RefCell<Option<Arc<AtomicBool>>>>;

/// Shared wall-clock start timestamp slot for the active background LLM stream.
#[cfg(not(target_arch = "wasm32"))]
pub type LlmTurnStartSlot = Rc<RefCell<Option<Instant>>>;

/// Thread-safe shared handle to the microkernel [`PluginRegistry`] used across UI and background LLM turns.
pub type SharedPluginRegistry = Arc<RwLock<PluginRegistry>>;

/// Shared slot holding a suspended LLM tool conversation awaiting interactive user permission approvals.
pub type PendingToolResumeSlot = Rc<RefCell<Option<PendingToolResumeState>>>;

/// Non-blocking shared queue of active background voice operation channels.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingVoiceEventSlot = Rc<RefCell<Vec<Receiver<VoiceAsyncEvent>>>>;

/// Pending UI-thread client-control action paired with a one-shot response sender so background LLM workers never block on locks.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingClientControlRequest = (ClientControlAction, Sender<Result<Value, String>>);

/// Channel pair carrying a single UI-thread client-control JSON result back to the calling background LLM worker.
#[cfg(not(target_arch = "wasm32"))]
pub type ClientControlResponseChannel = (
    Sender<Result<Value, String>>,
    Receiver<Result<Value, String>>,
);

/// Non-blocking UI-thread receiver draining live [`ClientControlAction`] requests emitted by background LLM turns.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingClientControlRxSlot = Rc<RefCell<Option<Receiver<PendingClientControlRequest>>>>;

/// Channel pair delivering recognized voice-call STT transcripts from background capture to the UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub type VoiceCallUtteranceChannel = (
    Sender<Result<String, String>>,
    Receiver<Result<String, String>>,
);

/// Non-blocking UI-thread receiver delivering completed real-time voice-call STT transcripts from background capture.
#[cfg(not(target_arch = "wasm32"))]
pub type VoiceCallUtteranceRxSlot = Rc<RefCell<Option<Receiver<Result<String, String>>>>>;
