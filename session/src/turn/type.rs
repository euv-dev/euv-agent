use super::*;

/// Mutable subsystem bundle passed into [`TurnOrchestrator::poll_runs`] to commit live and terminal turn updates cleanly.
pub type TurnPollTargets<'a> = (
    &'a mut Vec<ConversationThread>,
    &'a mut SubagentTreeCoordinator,
    &'a mut ApprovalCoordinator,
    &'a mut RemotePeerCoordinator,
    &'a AnalyticsStore,
    &'a AsyncSubAgentScheduler,
);

/// Fallback thread creation defaults `(workspace_path, permission_mode, output_level)` used when spawning nested sub-agent child threads during polling.
pub type TurnPollDefaults<'a> = (&'a str, PermissionMode, ChatOutputLevel);
