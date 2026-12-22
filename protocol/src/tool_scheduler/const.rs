/// Default global worker concurrency cap for parallel tool and MCP execution.
pub const TOOL_SCHED_DEFAULT_MAX_CONCURRENCY: usize = 8;

/// Default maximum concurrent in-flight requests allowed against a single MCP server.
pub const TOOL_SCHED_DEFAULT_MAX_PER_MCP_SERVER: usize = 4;

/// Maximum configurable global worker concurrency for tool batch scheduling.
pub const TOOL_SCHED_HARD_MAX_CONCURRENCY: usize = 32;

/// Maximum configurable per-MCP-server in-flight concurrency.
pub const TOOL_SCHED_HARD_MAX_PER_MCP_SERVER: usize = 16;

/// Read-only MCP tool name prefixes eligible for concurrent read execution against the same server.
pub const TOOL_SCHED_MCP_READ_PREFIXES: [&str; 17] = [
    "get_",
    "list_",
    "read_",
    "search_",
    "query_",
    "fetch_",
    "find_",
    "describe_",
    "inspect_",
    "status",
    "outline",
    "diff",
    "show_",
    "check_",
    "count_",
    "lookup_",
    "resolve_",
];

/// Mutating MCP tool name prefixes requiring exclusive per-server serialization.
pub const TOOL_SCHED_MCP_WRITE_PREFIXES: [&str; 22] = [
    "create_", "write_", "edit_", "update_", "delete_", "remove_", "put_", "post_", "patch_",
    "apply_", "run_", "exec_", "kill_", "send_", "merge_", "push_", "deploy_", "set_", "reset_",
    "cancel_", "close_", "open_",
];

/// Destructive MCP verb substrings that escalate a tool call to a global exclusive barrier.
pub const TOOL_SCHED_MCP_BARRIER_KEYWORDS: [&str; 5] =
    ["drop_", "truncate_", "purge_", "destroy_", "wipe_"];

/// Error returned when explicit `depends_on` references form a cycle.
pub const TOOL_SCHED_ERR_CYCLE: &str = "tool execution plan contains a dependency cycle";

/// Error returned when an explicit `depends_on` target references an unknown call ID or out-of-range index.
pub const TOOL_SCHED_ERR_INVALID_DEP: &str =
    "tool execution plan contains an invalid dependency reference";
