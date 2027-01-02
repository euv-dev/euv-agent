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

/// Snapshot of live prompt-affecting fingerprints, callable tool names, discovered skill IDs, and combined digest.
pub type LivePromptStateTuple = (
    PromptRefreshFingerprints,
    BTreeSet<String>,
    BTreeSet<String>,
    u64,
);

/// Optional prompt window metadata `(prompt_epoch, prefix_fingerprint)` mixed into `prompt_cache_key`.
pub type PromptEpochCacheKeyMeta = (u64, u64);

/// Window options tuple `(context_window_tokens, prompt_epoch, is_pending_freeze, now_epoch_ms)` for snapshot creation.
pub type PromptSnapshotWindowOpts = (u64, u64, bool, u64);

/// Optional frozen prompt snapshot paired with optional sub-agent execution limits.
pub type SnapshotAndLimits<'a> = (
    Option<&'a FrozenPromptSnapshot>,
    Option<&'a SubAgentTurnLimits>,
);

/// Per-request dispatch control tuple `(request_stream, cancel_flag, epoch_meta, thread_id)`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type ProviderDispatchControl<'a> = (
    bool,
    &'a AtomicBool,
    Option<PromptEpochCacheKeyMeta>,
    Option<&'a str>,
);

/// Mutable parent event and plugin tool callback pair forwarded into nested sub-agent turns.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SubAgentCallbackPair<'a> = (
    &'a mut dyn FnMut(LlmStreamEvent),
    &'a mut dyn FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
);
