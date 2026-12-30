use super::*;

/// Thread-safe work executor invoked by [`AsyncSubAgentScheduler::spawn_configured_async`] to run real LLM and tool-calling sub-agent turns instead of synthetic echo stubs.
pub type SubAgentWorkExecutor =
    Arc<dyn Fn(SubAgentDispatchRequest, Arc<AtomicBool>) -> Result<String, String> + Send + Sync>;

/// Thread-safe live event listener receiving `(agent_or_task_id, LlmStreamEvent)` from running child sub-agents.
pub type SubAgentLiveEventListener = Arc<dyn Fn(&str, LlmStreamEvent) + Send + Sync>;

/// Inherited parent permission posture paired with an optional parent [`SandboxEngine`].
pub type SubAgentSandboxContext<'a> = (PermissionMode, Option<&'a SandboxEngine>);

/// Optional shared parent prompt snapshot paired with a cooperative cancellation flag.
pub type SubAgentExecutionControl<'a> = (Option<&'a FrozenPromptSnapshot>, &'a AtomicBool);
