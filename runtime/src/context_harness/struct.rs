use super::*;

/// Stateful hierarchical agent instruction loader implementing broad-to-narrow preload, trimmed SHA-1 deduplication, outermost-first `max_bytes` trimming, and append-only progressive discovery on file tools.
#[derive(Clone, Data, Debug)]
pub struct AgentInstructionsEngine {
    /// Active workspace root directory.
    pub(crate) workspace_root: PathBuf,
    /// Mandatory explicit maximum byte budget across preloaded instruction files.
    #[get(type(copy))]
    pub(crate) max_bytes: usize,
    /// Optional user home directory overriding `$EUV_AGENT_HOME` / `~/.euv-agent`.
    pub(crate) home_dir: Option<PathBuf>,
    /// Loaded instruction files indexed by canonical path for change/deletion tracking.
    pub(crate) loaded_by_path: BTreeMap<PathBuf, LoadedInstructionFile>,
    /// Cached `(mtime_secs, mtime_subsec_nanos, byte_len)` filesystem fingerprints skipping unchanged instruction file reads.
    pub(crate) loaded_stats_by_path: BTreeMap<PathBuf, (u64, u32, u64)>,
    /// Seen trimmed-content SHA-1 digests preventing duplicate `AGENTS.md`/`CLAUDE.md` injection.
    pub(crate) seen_digests: BTreeSet<String>,
    /// Directories already scanned during preload or progressive file-tool discovery.
    pub(crate) discovered_dirs: BTreeSet<PathBuf>,
}

/// Zero-LLM deterministic pressure-gated tool result middle pruner operating on [`SessionEventLog`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolResultPruner;

/// Prefix-KV-cache-preserving 8-section structured context compaction engine operating on [`SessionEventLog`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ContextCompactor;

/// Restrained full-list replacement `todo_write` engine emitting append-only `TodoWrite` events.
#[derive(Clone, Copy, Debug, Default)]
pub struct TodoWriteEngine;

/// Isolated subagent context manager separating clean `spawn` from history-sharing `fork` and dedicated `subagent_report` delivery.
#[derive(Clone, Copy, Debug, Default)]
pub struct SubagentIsolationEngine;

/// Step-1 zero-token mechanical delivery verifier guarding coordinator and user acceptance.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeliveryPreCheck;

/// Deterministic attention and quota circuit-breaker policy governing proactive background patrols.
#[derive(Clone, Copy, Debug, Default)]
pub struct AttentionGatePolicy;
