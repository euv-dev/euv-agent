use super::*;

/// Result type returned by a background custom-model agent turn execution.
pub type LlmTurnOutcome = Result<LlmAgentTurnResult, String>;

/// Non-blocking shared slot holding an active background streaming LLM receiver.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingLlmTurnSlot = Rc<RefCell<Option<Receiver<LlmStreamEvent>>>>;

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
