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

/// Aggregated search telemetry and ranked citations returned by [`run_workspace_deepsearch`].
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

/// Optional first-party plugin owning Multi-Source DeepSearch and Evidence Synthesis.
#[derive(Clone, Data, Debug)]
pub struct DeepSearchPlugin {
    /// Immutable validated manifest for `builtin.deepsearch`.
    pub(crate) manifest: PluginManifest,
    /// Most recent synthesized report retained for sidebar inspection.
    #[get(skip)]
    pub(crate) last_report: Option<DeepSearchReport>,
}
