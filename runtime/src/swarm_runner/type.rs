use super::*;

/// Thread-safe work executor invoked by [`AsyncSubAgentScheduler::spawn_configured_async`] to run real LLM and tool-calling sub-agent turns instead of synthetic echo stubs.
pub type SubAgentWorkExecutor =
    Arc<dyn Fn(SubAgentDispatchRequest, Arc<AtomicBool>) -> Result<String, String> + Send + Sync>;
