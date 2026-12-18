use super::*;

/// Process-wide lazily initialized Tokio runtime shared across [`AsyncSubAgentScheduler`] instances on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SHARED_SUBAGENT_RUNTIME: OnceLock<Option<Arc<Runtime>>> = OnceLock::new();
