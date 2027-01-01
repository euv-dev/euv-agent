use super::*;

/// Thread-safe lock-free plugin and MCP tool dispatcher invoked concurrently by parallel DAG worker threads.
pub type SharedPluginDispatcher =
    Arc<dyn Fn(&PluginToolCallRequest) -> Option<PluginToolCallResult> + Send + Sync>;

/// Erased one-shot worker closure queued on the persistent bounded [`DagWorkerPool`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type DagPoolJob = Box<dyn FnOnce() + Send + 'static>;
