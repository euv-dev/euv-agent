use super::*;

/// Process-wide lazily initialized persistent `stdio` MCP connection pool shared by free MCP client helpers on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SHARED_MCP_STDIO_POOL: OnceLock<McpStdioPool> = OnceLock::new();
