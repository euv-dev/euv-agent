use super::*;

/// Single recorded execution audit span captured by [`ReplayPlugin`] via microkernel lifecycle hooks.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct ReplaySpanRecord {
    /// Monotonic span identifier (e.g. `"span-1"`).
    pub(crate) id: String,
    /// Span classification (`"session"`, `"command"`, `"tool_start"`, `"tool_end"`).
    pub(crate) kind: String,
    /// Dispatched command trigger or tool name.
    pub(crate) subject: String,
    /// Bounded payload summary text.
    pub(crate) detail: String,
    /// Elapsed span duration in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: f32,
    /// Whether the audited span completed without error.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Recording timestamp in Unix epoch milliseconds.
    #[get(type(copy))]
    pub(crate) recorded_ms: u64,
}

/// Single agent evaluation score record tracked by [`ReplayPlugin`].
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct EvalScoreRecord {
    /// Monotonic evaluation identifier (e.g. `"eval-1"`).
    pub(crate) id: String,
    /// Evaluation suite or benchmark name.
    pub(crate) suite: String,
    /// Clamped score in `0.0..=100.0`.
    #[get(type(copy))]
    pub(crate) score: f32,
    /// Whether `score >= EVAL_PASS_THRESHOLD`.
    #[get(type(copy))]
    pub(crate) passed: bool,
    /// Optional human-readable evaluation summary note.
    pub(crate) note: String,
    /// Recording timestamp in Unix epoch milliseconds.
    #[get(type(copy))]
    pub(crate) recorded_ms: u64,
}

/// Optional first-party plugin owning the execution audit ledger, session replay, and agent evals.
#[derive(Clone, Data, Debug)]
pub struct ReplayPlugin {
    /// Immutable validated manifest for `builtin.replay`.
    pub(crate) manifest: PluginManifest,
    /// Ordered ring-bounded execution audit spans.
    pub(crate) spans: Vec<ReplaySpanRecord>,
    /// Recorded agent evaluation scorecard runs.
    pub(crate) evals: Vec<EvalScoreRecord>,
    /// Next monotonic span sequence number.
    #[get(type(copy))]
    pub(crate) next_span_seq: u64,
    /// Next monotonic eval sequence number.
    #[get(type(copy))]
    pub(crate) next_eval_seq: u64,
    /// Associative memory index capturing verified passing evaluations and successful tool spans.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) engram_index: EngramMemoryIndex,
}
