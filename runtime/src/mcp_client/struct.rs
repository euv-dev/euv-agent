use super::*;

/// Live initialized `stdio` MCP child process session whose `Drop` terminates and reaps the child.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct PooledStdioSession {
    /// Running MCP server child process handle.
    pub(crate) child: Child,
    /// Writable standard input pipe framing newline-delimited JSON-RPC messages.
    pub(crate) stdin: ChildStdin,
    /// Channel delivering parsed JSON-RPC messages or framing errors from the background stdout reader.
    pub(crate) responses: UnboundedReceiver<Result<Value, String>>,
    /// Bounded trailing stderr buffer retained for error diagnostics (strictly `tokio::sync::RwLock`).
    pub(crate) stderr_tail: Arc<RwLock<Vec<u8>>>,
    /// Next monotonic JSON-RPC request identifier issued over this session.
    pub(crate) next_req_id: u64,
    /// Operating-system process identifier captured at spawn time.
    pub(crate) pid: u32,
}

/// Pool table entry tracking a single server's persistent `stdio` session, configuration hash, and recency timestamp.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct StdioPoolSlot {
    /// Per-server synchronized persistent session allowing distinct MCP servers to run concurrently.
    pub(crate) session: Arc<RwLock<PooledStdioSession>>,
    /// FNV-1a 64-bit hash over server command, arguments, and environment detecting configuration changes.
    pub(crate) spec_hash: u64,
    /// Operating-system process identifier of the pooled child process.
    pub(crate) pid: u32,
    /// Monotonic instant when this slot was last used for an RPC call.
    pub(crate) last_used: Instant,
}

/// Synchronized state owned by [`McpStdioPool`] behind a `tokio::sync::RwLock`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct McpStdioPoolState {
    /// Active pooled sessions indexed by canonical server key.
    pub(crate) slots: BTreeMap<String, StdioPoolSlot>,
    /// Maximum pooled sessions retained concurrently before LRU eviction of idle entries.
    pub(crate) max_conns: usize,
    /// Maximum idle duration before an unused session is evicted and reaped.
    pub(crate) idle_ttl: Duration,
    /// `true` after [`McpStdioPool::shutdown`] was invoked to reject subsequent spawns.
    pub(crate) is_shutdown: bool,
}

/// Bounded persistent `stdio` MCP connection pool with idle TTL eviction, dead-child reconnect, and deterministic `Drop` reaping.
#[derive(Clone, Debug)]
pub struct McpStdioPool {
    /// Shared pool state on native targets (strictly `tokio::sync::RwLock`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) state: Arc<RwLock<McpStdioPoolState>>,
    /// Zero-initialized placeholder on WebAssembly where native child processes are unavailable.
    #[cfg(target_arch = "wasm32")]
    pub(crate) marker: u8,
}

/// Thread-safe MCP JSON-RPC 2.0 client manager supporting persistent `stdio` pooling and HTTP/SSE transports with `tokio::sync::RwLock`-backed tool caching.
#[derive(Clone, Debug, Default)]
pub struct McpClientManager {
    /// Discovered tools cached per MCP server name.
    pub(crate) discovered_tools: Arc<RwLock<BTreeMap<String, Vec<McpDiscoveredTool>>>>,
    /// Bounded persistent `stdio` MCP connection pool reused across discovery and tool invocations.
    pub(crate) stdio_pool: McpStdioPool,
}
