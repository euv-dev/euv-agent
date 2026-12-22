use super::*;

/// Thread-safe lock-free plugin and MCP tool dispatcher invoked concurrently by parallel DAG worker threads.
pub type SharedPluginDispatcher =
    Arc<dyn Fn(&PluginToolCallRequest) -> Option<PluginToolCallResult> + Send + Sync>;
