use super::*;

/// Thread-safe MCP JSON-RPC 2.0 client manager supporting real `stdio` and HTTP/SSE transports with `tokio::sync::RwLock`-backed tool caching.
#[derive(Clone, Debug, Default)]
pub struct McpClientManager {
    /// Discovered tools cached per MCP server name.
    pub(crate) discovered_tools: Arc<RwLock<BTreeMap<String, Vec<McpDiscoveredTool>>>>,
}
