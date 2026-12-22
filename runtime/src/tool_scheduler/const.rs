/// JSON key optionally specifying explicit prerequisite call IDs or 0-based indices (`depends_on`).
pub const TOOL_SCHED_JKEY_DEPENDS_ON: &str = "depends_on";

/// JSON key carrying an HTTP method on `http_request_call` for read-vs-write classification.
pub const TOOL_SCHED_JKEY_METHOD: &str = "method";

/// Trace span label summarizing parallel DAG speedup when a multi-tool step ran concurrently.
pub const TOOL_SCHED_TRACE_PREFIX: &str = "tools.dag";

/// Read-only HTTP methods eligible for concurrent parallel execution.
pub const TOOL_SCHED_HTTP_READ_METHODS: [&str; 3] = ["GET", "HEAD", "OPTIONS"];
