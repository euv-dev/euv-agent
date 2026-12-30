/// Maximum descendant depth traversed by [`SubagentTreeCoordinator::collect_subtree_ids`].
pub const SUBAGENT_SUBTREE_MAX_DEPTH: usize = 16;

/// Prefix used for auto-generated subagent child thread identifiers.
pub(crate) const SUBAGENT_THREAD_ID_PREFIX: &str = "thread-sub-";

/// Prefix used for auto-generated subagent message identifiers.
pub(crate) const SUBAGENT_MSG_ID_PREFIX: &str = "msg-sub-";

/// Provider label recorded on analytics usage events emitted by sub-agents.
pub(crate) const SUBAGENT_ANALYTICS_PROVIDER: &str = "subagent";

/// Maximum dynamic blocks retained per child sub-agent thread.
pub(crate) const SUBAGENT_MAX_DYNAMIC_BLOCKS: usize = 64;
