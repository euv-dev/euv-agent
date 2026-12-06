use super::*;

/// Result type returned by a background custom-model agent turn execution.
pub type LlmTurnOutcome = Result<LlmAgentTurnResult, String>;

/// Non-blocking shared slot holding an active background LLM turn receiver.
#[cfg(not(target_arch = "wasm32"))]
pub type PendingLlmTurnSlot = Rc<RefCell<Option<Receiver<LlmTurnOutcome>>>>;
