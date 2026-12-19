use super::*;

/// Unbounded channel pair delivering parsed JSON-RPC responses or framing errors from a stdio MCP reader thread.
pub(crate) type McpStdioResponseChannel = (
    UnboundedSender<Result<Value, String>>,
    UnboundedReceiver<Result<Value, String>>,
);
