/// Error category returned by a pooled `stdio` MCP JSON-RPC request separating retryable transport failures from JSON-RPC application errors.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) enum StdioRpcError {
    /// Pipe write, read, EOF, or dead child failure eligible for a single transparent reconnect and retry.
    Transport(String),
    /// Well-formed JSON-RPC error payload or missing `result` returned by a healthy server (must not respawn).
    Protocol(String),
}
