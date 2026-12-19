use super::*;

/// Single ranked, deduplicated evidence citation discovered by [`DeepSearchPlugin`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DeepSearchHit {
    /// Workspace-relative POSIX path to the matched source file.
    pub(crate) relative_path: String,
    /// One-based line number of the evidence snippet.
    #[get(type(copy))]
    pub(crate) line_number: usize,
    /// Computed relevance score combining exact-phrase, term-coverage, symbol, and path signals.
    #[get(type(copy))]
    pub(crate) score: u32,
    /// Trimmed, bounded source line evidence snippet.
    pub(crate) snippet: String,
}

/// Aggregated search telemetry and ranked citations returned by [`DeepSearchPlugin`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DeepSearchReport {
    /// Original query text evaluated.
    pub(crate) query: String,
    /// Deduplicated lowercase query terms extracted from `query`.
    pub(crate) terms: Vec<String>,
    /// Total readable text files scanned in the workspace.
    #[get(type(copy))]
    pub(crate) files_scanned: usize,
    /// Total raw matches observed prior to deduplication.
    #[get(type(copy))]
    pub(crate) raw_match_count: usize,
    /// Ranked, deduplicated evidence citations ordered descending by score.
    pub(crate) hits: Vec<DeepSearchHit>,
}

/// Cached workspace text file entry tracked by `(mtime_ms, byte_len)` for incremental DeepSearch.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub(crate) struct DeepSearchCachedFile {
    /// Last observed file modification timestamp in Unix epoch milliseconds.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) mtime_ms: u64,
    /// Last observed file length in bytes.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) byte_len: u64,
    /// Cached UTF-8 file contents used for line-level scoring without re-reading unchanged files.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) content: String,
}

/// Incremental workspace file cache and sparse SDR router maintained by [`DeepSearchPlugin`].
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct DeepSearchWorkspaceCache {
    /// Workspace root path currently indexed in this cache.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) workspace_root: Option<PathBuf>,
    /// Map from workspace-relative POSIX path to cached `(mtime_ms, byte_len, content)`.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) files: HashMap<String, DeepSearchCachedFile>,
    /// Ordered list of tracked workspace-relative POSIX paths matching deterministic traversal order.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) ordered_paths: Vec<String>,
    /// File-level sparse SDR index accelerating coarse file candidate recall.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) router: SparseIndexRouter,
}

/// Optional first-party plugin owning Multi-Source DeepSearch and Evidence Synthesis.
#[derive(Clone, Data, Debug)]
pub struct DeepSearchPlugin {
    /// Immutable validated manifest for `builtin.deepsearch`.
    pub(crate) manifest: PluginManifest,
    /// Most recent synthesized report retained for sidebar inspection.
    #[get(skip)]
    pub(crate) last_report: Option<DeepSearchReport>,
    /// Incremental `(mtime_ms, byte_len)`-cached workspace index and sparse SDR file router.
    #[cfg(not(target_arch = "wasm32"))]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) cache: DeepSearchWorkspaceCache,
}
