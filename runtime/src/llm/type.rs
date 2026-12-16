use super::*;

/// Plugin tool specifications, optional user persona, and optional client control handler for coordinated turns.
pub type CoordinatedControlContext<'a> = (
    &'a [PluginToolSpec],
    Option<&'a str>,
    Option<&'a ClientControlHandler>,
);

/// Mutable task charter, shared blackboard, agent role, occupancy percentage, and compaction threshold for coordinated turns.
pub type CoordinatedRuntimeContext<'a> = (
    &'a mut TaskCharter,
    &'a CoordinationBlackboard,
    AgentCoordinationRole,
    u8,
    u8,
);
