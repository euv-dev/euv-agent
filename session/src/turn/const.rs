/// Default main agent coordination role name passed into coordinated streaming turns.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TURN_DEFAULT_MAIN_ROLE: &str = "coordinator";

/// Continuation prompt appended when retrying a failed turn from partial assistant output.
pub(crate) const RETRY_CONTINUE_PROMPT: &str =
    "Continue from where the previous response stopped without repeating completed work.";

/// Maximum dynamic blocks retained per conversation thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TURN_MAX_DYNAMIC_BLOCKS: usize = 64;

/// Default operation label shown on approval gate UI blocks when tool name is empty.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DEFAULT_APPROVAL_OPERATION: &str = "tool_call";

/// Fallback provider name recorded on analytics events when profile name is empty.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TURN_FALLBACK_PROVIDER_NAME: &str = "local";

/// Prefix for turn error messages appended onto conversation threads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TURN_ERROR_MSG_PREFIX: &str = "Turn error: ";

/// Diagnostic returned when spawning a local or remote turn on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_WASM_TURN_UNSUPPORTED: &str =
    "Background streaming LLM worker threads are unavailable on WebAssembly targets";

/// Diagnostic returned when a remote turn dispatch lacks a paired peer profile.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_REMOTE_TURN_MISSING_PEER: &str =
    "Cannot spawn remote turn without a paired remote PC profile";

/// Diagnostic returned when a turn stream channel closes before delivering a terminal completion event.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_TURN_STREAM_DISCONNECTED: &str =
    "Turn worker stream disconnected unexpectedly before completion";
