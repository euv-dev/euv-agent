use super::*;

/// Runtime-backed [`ExternalToolExecutor`] executing plugin tool transports via [`AgentRuntimeEngine`] and native HTTP/MCP bridges.
#[derive(Clone, Debug, New)]
pub struct RuntimeExternalToolExecutor {
    /// Backing runtime engine enforcing workspace bounds and Permission/YOLO policy.
    pub(crate) engine: AgentRuntimeEngine,
}
