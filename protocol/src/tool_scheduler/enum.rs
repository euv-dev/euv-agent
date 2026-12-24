use super::*;

/// High-level scheduling posture of a single agent or MCP tool invocation.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolConcurrencyMode {
    /// Side-effect-free read eligible to run concurrently with other reads and disjoint writes.
    ParallelRead,
    /// Scoped mutation that runs concurrently on disjoint resources and serializes on overlapping resources.
    ResourceWrite,
    /// Global side-effect or session-state barrier serialized strictly with all prior and subsequent calls.
    #[default]
    ExclusiveBarrier,
}

/// Access mode requested by a tool call against a specific [`ToolResourceKey`].
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceAccessKind {
    /// Shared non-mutating access (compatible with other `SharedRead` locks on the same key).
    SharedRead,
    /// Exclusive mutating access (conflicts with both `SharedRead` and `ExclusiveWrite` on overlapping keys).
    ExclusiveWrite,
}

/// Canonical resource domain used for deterministic hazard detection (RAW / WAR / WAW) across built-in and MCP tools.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", content = "key", rename_all = "snake_case")]
pub enum ToolResourceKey {
    /// Canonical normalized workspace file path (e.g. `src/main.rs`).
    FilePath(String),
    /// Canonical normalized workspace directory scope (conflicts with descendant files on writes).
    DirectoryPath(String),
    /// Logical MCP server identifier (e.g. `github`, `linear`, `agy-fast`).
    McpServer(String),
    /// Mounted dynamic EUV UI app identifier.
    DynamicUiApp(String),
    /// Global exclusive barrier conflicting with every other resource key.
    GlobalBarrier,
}
