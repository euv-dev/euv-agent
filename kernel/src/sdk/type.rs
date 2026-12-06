use super::*;

/// Heap-allocated object-safe plugin instance stored inside [`PluginRegistry`].
pub type BoxedAgentPlugin = Box<dyn AgentPlugin>;

/// Thread-safe shared executor handle for external dynamic plugin tool transports.
pub type SharedToolExecutor = Arc<dyn ExternalToolExecutor>;
