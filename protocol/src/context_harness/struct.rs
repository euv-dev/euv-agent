use super::*;

/// Single flat checklist entry for the restrained `todo_write` tool.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct HarnessTodoItem {
    /// Short imperative description of the task item.
    pub(crate) content: String,
    /// Current status (`pending`, `in_progress`, or `completed`).
    #[get(type(copy))]
    pub(crate) status: HarnessTodoStatus,
}

/// Explicit configuration governing `todo_write` concurrency semantics.
#[derive(Clone, Copy, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct TodoWriteConfig {
    /// Mandatory explicit toggle controlling whether multiple todo items may be `in_progress` simultaneously.
    #[get(type(copy))]
    pub(crate) allow_parallel_in_progress: bool,
}

/// Single sequenced event stored inside an append-only [`SessionEventLog`].
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SessionEvent {
    /// Strictly monotonic 1-based sequence number.
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Unix epoch timestamp in milliseconds when the event was recorded.
    #[get(type(copy))]
    pub(crate) timestamp_ms: u64,
    /// Typed event payload.
    pub(crate) kind: SessionEventKind,
}

/// Append-only lossless session event log with non-destructive model-surface projection.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SessionEventLog {
    /// Stable thread or session identifier.
    pub(crate) session_id: String,
    /// Monotonically increasing sequence counter for the next appended event.
    #[get(type(copy))]
    pub(crate) next_seq: u64,
    /// Complete lossless append-only stream of raw session events and surface projections.
    pub(crate) events: Vec<SessionEvent>,
}

/// Single projected model-facing message tied back to its originating raw event sequence range.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ProjectedSurfaceMessage {
    /// First raw event sequence represented by this surface message.
    #[get(type(copy))]
    pub(crate) start_seq: u64,
    /// Last raw event sequence represented by this surface message.
    #[get(type(copy))]
    pub(crate) end_seq: u64,
    /// Whether this surface message is already a pruned/compacted projection overlay.
    #[get(type(copy))]
    pub(crate) is_projected: bool,
    /// Ready-to-send protocol message for upstream LLM providers.
    pub(crate) message: LlmChatMessage,
}

/// Loaded hierarchical agent instruction file with trimmed-content digest for deduplication.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct LoadedInstructionFile {
    /// Canonical filesystem path of the instruction file.
    pub(crate) path: String,
    /// Normalized trimmed instruction text.
    pub(crate) content: String,
    /// Deterministic hex digest of trimmed content used to skip duplicate `AGENTS.md`/`CLAUDE.md` pairs.
    pub(crate) trimmed_digest: String,
    /// Byte length of `content`.
    #[get(type(copy))]
    pub(crate) byte_len: usize,
    /// Hierarchy specificity rank (`0` = global home, higher = closer to active task directory).
    #[get(type(copy))]
    pub(crate) depth_rank: usize,
}

/// Incremental instruction change discovered during structured file tool execution.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct InstructionDelta {
    /// Whether the rule file was added, updated, or removed.
    #[get(type(copy))]
    pub(crate) kind: InstructionDeltaKind,
    /// Path of the affected instruction file.
    pub(crate) path: String,
    /// Trimmed instruction body (empty on `Removed`).
    pub(crate) content: String,
    /// Updated content digest (empty on `Removed`).
    pub(crate) trimmed_digest: String,
}

/// Configuration for the zero-LLM deterministic tool result middle pruner.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolResultPrunerConfig {
    /// Unicode codepoint length above which a tool result becomes eligible for middle pruning.
    #[get(type(copy))]
    pub(crate) threshold_chars: usize,
    /// Leading Unicode codepoints preserved verbatim.
    #[get(type(copy))]
    pub(crate) head_chars: usize,
    /// Trailing Unicode codepoints preserved verbatim.
    #[get(type(copy))]
    pub(crate) tail_chars: usize,
    /// Deterministic placeholder spliced between preserved head and tail slices.
    pub(crate) placeholder: String,
}

/// Result summary returned after running pressure-gated tool result pruning over a session log.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ToolResultPruneOutcome {
    /// Number of oversized tool results pruned via non-destructive surface projections.
    #[get(type(copy))]
    pub(crate) pruned_count: usize,
    /// Estimated tokens saved on the projected model surface.
    #[get(type(copy))]
    pub(crate) saved_tokens: u64,
    /// Projected token count after pruning.
    #[get(type(copy))]
    pub(crate) post_prune_tokens: u64,
    /// `true` when token occupancy dropped safely below threshold so LLM compaction can be skipped.
    #[get(type(copy))]
    pub(crate) recovered_without_llm: bool,
}

/// Per-model override tuning compaction trigger and verbatim retention ratios.
#[derive(Clone, Copy, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct ModelCompactionPolicy {
    /// Context occupancy trigger ratio in `(0.0, 1.0)` (default `0.80`).
    #[get(type(copy))]
    pub(crate) threshold_ratio: f32,
    /// Recent verbatim conversation retention ratio in `(0.0, 0.5)` (default `0.16`).
    #[get(type(copy))]
    pub(crate) retain_ratio: f32,
}

/// Global compaction policy supporting ratio-based scaling and per-model overrides.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct CompactionPolicy {
    /// Default occupancy trigger ratio (`0.80`).
    #[get(type(copy))]
    pub(crate) threshold_ratio: f32,
    /// Default recent verbatim retention ratio (`0.16`).
    #[get(type(copy))]
    pub(crate) retain_ratio: f32,
    /// Maximum retry attempts if the generated `<compacted-summary>` fails shrinkage or schema validation.
    #[get(type(copy))]
    pub(crate) max_retries: usize,
    /// Optional per-model policy overrides keyed by lowercase model ID substring.
    pub(crate) model_overrides: BTreeMap<String, ModelCompactionPolicy>,
}

/// Structured report payload submitted by an isolated subagent to its parent via `subagent_report`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SubagentReportPayload {
    /// Terminal execution status (`completed`, `blocked`, or `failed`).
    #[get(type(copy))]
    pub(crate) status: SubagentReportStatus,
    /// Concise distilled findings returned to parent context.
    pub(crate) summary: String,
    /// Optional paths or identifiers produced or inspected by the subagent.
    #[serde(default)]
    pub(crate) artifacts: Vec<String>,
}

/// Verbatim archive hit paired with surrounding turn context recovered from raw append-only session events.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct VerbatimArchiveHit {
    /// Exact sequence number of the matched raw session event.
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Speaker role tag (`user`, `assistant`, or `subagent`).
    pub(crate) role: String,
    /// Distinct query terms matched in this raw event.
    #[serde(default)]
    pub(crate) matched_terms: Vec<String>,
    /// Ordered `(seq, role, verbatim_text)` snippets spanning `[seq - radius, seq + radius]`.
    #[serde(default)]
    pub(crate) window_snippets: Vec<(u64, String, String)>,
}

/// Durable off-window constraint or pending question isolated by optional `matter_id`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct WorkingStateEntry {
    /// Stable monotonic entry identifier.
    #[get(type(copy))]
    pub(crate) id: u64,
    /// Matter scope identifier (`""` applies globally across matters).
    #[serde(default)]
    pub(crate) matter_id: String,
    /// Entry classification (`HardConstraint` or `PendingQuestion`).
    #[get(type(copy))]
    pub(crate) kind: WorkingStateLedgerEntryKind,
    /// Exact constraint or open question text.
    pub(crate) content: String,
    /// Whether this entry has been resolved or superseded.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) resolved: bool,
    /// Unix epoch timestamp in milliseconds when recorded.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) timestamp_ms: u64,
}

/// Off-window durable ledger separating hard rules (`70%`) from pending questions (`30%`) with per-matter isolation.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkingStateLedger {
    /// Next 1-based entry identifier.
    #[get(type(copy))]
    pub(crate) next_id: u64,
    /// Ordered ledger entries across global and per-matter scopes.
    #[serde(default)]
    pub(crate) entries: Vec<WorkingStateEntry>,
}

/// Result of Step-1 zero-token mechanical delivery verification before coordinator acceptance.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DeliveryPreCheckOutcome {
    /// `true` when all mechanical checks passed and the deliverable may proceed to Step-2 acceptance.
    #[get(type(copy))]
    pub(crate) passed: bool,
    /// `true` when truncated output was detected and should continue on hot KV cache in the same turn.
    #[get(type(copy))]
    pub(crate) needs_hot_cache_continuation: bool,
    /// Human-readable machine-check failure reasons (empty when `passed` is `true`).
    #[serde(default)]
    pub(crate) issues: Vec<String>,
    /// Recommended Outbox delivery tier (`L0Silent` on rework bounce, `L2Interrupt` on verified pass).
    #[get(type(copy))]
    pub(crate) recommended_level: OutboxDeliveryLevel,
}
