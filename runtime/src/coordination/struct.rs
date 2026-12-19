use super::*;

/// Internal state guarded by `tokio::sync::RwLock` inside [`CoordinationBlackboard`].
#[derive(Clone, Debug, Default)]
pub(crate) struct CoordinationBlackboardInner {
    /// Active territory leases protecting workspace paths from concurrent edit collisions.
    pub(crate) leases: Vec<TerritoryLease>,
    /// Deduplicated verified workspace facts keyed by normalized lowercase key.
    pub(crate) facts: BTreeMap<String, BlackboardFact>,
    /// Monotonic blackboard revision counter.
    pub(crate) revision: u64,
    /// Shared associative memory index supporting grounded fact pre-checks and conflict detection.
    pub(crate) engram: EngramMemoryIndex,
    /// Shared sparse SDR index over `(key, value)` pairs supporting semantic and CJK fact recall.
    pub(crate) sparse_router: SparseIndexRouter,
    /// Shared sparse SDR index over clean fact values supporting key-independent finding deduplication.
    pub(crate) finding_router: SparseIndexRouter,
}

/// Thread-safe shared property-rights and verified-fact blackboard backed strictly by `tokio::sync::RwLock` (zero `std::sync::Mutex`).
#[derive(Clone, Debug, Default)]
pub struct CoordinationBlackboard {
    /// Shared read-write blackboard inner state.
    pub(crate) inner: Arc<RwLock<CoordinationBlackboardInner>>,
}

/// Output of role- and intent-scoped dynamic tool schema filtering for an LLM round.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct ToolFilterOutcome {
    /// Deterministically sorted tool schemas emitted to the LLM provider.
    pub(crate) tools: Vec<Value>,
    /// Domains actively included in `tools`.
    pub(crate) active_domains: Vec<ToolDomain>,
    /// Authorized domains deferred until requested via `expand_toolset`.
    pub(crate) deferred_domains: Vec<ToolDomain>,
    /// Total tool definitions in the unfiltered catalog.
    #[get(type(copy))]
    pub(crate) total_tool_count: usize,
    /// Number of tool definitions retained in `tools`.
    #[get(type(copy))]
    pub(crate) emitted_tool_count: usize,
    /// Estimated prompt tokens saved by omitting deferred or unauthorized schemas.
    #[get(type(copy))]
    pub(crate) saved_schema_tokens: u64,
}

/// Output of progressive observation folding over an LLM conversation history.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct ObservationFoldOutcome {
    /// Conversation message view with stale tool results folded into compact receipts.
    pub(crate) messages: Vec<LlmChatMessage>,
    /// Number of stale `Tool` result messages folded on this pass.
    #[get(type(copy))]
    pub(crate) folded_count: usize,
    /// Estimated prompt tokens saved by folding stale observations.
    #[get(type(copy))]
    pub(crate) saved_tokens: u64,
}

/// Output of pre-flight JSON repair, path normalization, and contract validation before executing a tool call.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct PreFlightValidationResult {
    /// Repaired and path-normalized JSON argument object.
    pub(crate) repaired_args: Value,
    /// Compact canonical JSON string for execution and trace recording.
    pub(crate) normalized_json: String,
    /// `true` when syntax repair, alias promotion, or path normalization corrected raw arguments.
    #[get(type(copy))]
    pub(crate) was_repaired: bool,
    /// Actionable contract violation error when pre-flight validation rejected the call.
    #[new(skip)]
    #[get(skip)]
    pub(crate) validation_error: Option<String>,
    /// Canonical target identifier (`path`, `command`, `query`, or normalized args) used for loop tracking.
    pub(crate) target_key: String,
}

/// Escalating tool-failure advisor emitting targeted recovery coaching on the 1st error and circuit-breaking pivot guidance on the 2nd repeated failure.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct ToolFailureAdvisor {
    /// Consecutive failure counts indexed by `(tool_name, target_key)`.
    pub(crate) target_errors: BTreeMap<(String, String), usize>,
    /// Cumulative consecutive failure counts indexed by `tool_name`.
    pub(crate) tool_errors: BTreeMap<String, usize>,
}

/// Validated, authorized, and losslessly coerced invocation produced by `mcp_invoke` preparation.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct PreparedMcpInvoke {
    /// Exact target tool name resolved from the catalog.
    pub(crate) tool_name: String,
    /// Server or domain group owning the target tool.
    pub(crate) server_name: String,
    /// Coerced JSON arguments object ready for downstream tool dispatch.
    pub(crate) arguments: Value,
    /// Compact serialized JSON representation of `arguments`.
    pub(crate) arguments_json: String,
    /// `true` when lossless schema-guided coercion transformed at least one argument value.
    #[get(type(copy))]
    pub(crate) was_coerced: bool,
}
