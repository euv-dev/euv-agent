use super::*;

/// Single persisted LLM turn usage record captured locally for analytics and chart reporting.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct SessionUsageEvent {
    /// Unix UTC timestamp in seconds when the turn finished.
    #[get(type(copy))]
    pub(crate) timestamp_epoch_secs: u64,
    /// Conversation thread identifier owning this turn.
    pub(crate) thread_id: String,
    /// Human-readable conversation thread title at recording time.
    pub(crate) thread_title: String,
    /// Configured model provider display name (e.g. `"OpenAI"`, `"Anthropic"`).
    pub(crate) provider_name: String,
    /// Active model identifier (e.g. `"gpt-4o"`, `"claude-3-7-sonnet"`).
    pub(crate) model_id: String,
    /// Prompt / input token count for this turn.
    #[get(type(copy))]
    pub(crate) prompt_tokens: u64,
    /// Completion / output token count for this turn.
    #[get(type(copy))]
    pub(crate) completion_tokens: u64,
    /// Total tokens consumed (`prompt_tokens + completion_tokens` when omitted).
    #[get(type(copy))]
    pub(crate) total_tokens: u64,
    /// Prompt input tokens served from provider prompt/KV cache on this turn.
    #[get(type(copy))]
    pub(crate) cache_read_tokens: u64,
    /// Prompt input tokens written into provider prompt/KV cache on this turn.
    #[get(type(copy))]
    pub(crate) cache_creation_tokens: u64,
    /// Remote paired PC identifier when executed on a controlled remote host (`None` for local turns).
    #[get(skip)]
    pub(crate) remote_pc_id: Option<String>,
    /// Turn wall-clock duration in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Number of tool calls executed during this turn.
    #[get(type(copy))]
    pub(crate) tool_calls: usize,
    /// `true` when the turn completed cleanly without transport or provider failure.
    #[get(type(copy))]
    pub(crate) success: bool,
    /// Origin category (`Chat`, `Scheduled`, `SubAgent`).
    #[get(type(copy))]
    pub(crate) source: UsageEventSource,
    /// Number of upstream model requests issued for this turn (`N`).
    #[get(type(copy))]
    pub(crate) model_request_count: u32,
    /// Number of transient or overflow retries executed during this turn.
    #[get(type(copy))]
    pub(crate) retry_count: u32,
    /// Active frozen prompt epoch when this turn ran (`0` when unset).
    #[get(type(copy))]
    pub(crate) prompt_epoch: u64,
    /// Estimated monetary cost (`C_cost`) computed from configured per-million-token pricing.
    #[get(type(copy))]
    pub(crate) estimated_cost: f64,
    /// Prompt tokens not served from provider KV cache (`prompt_tokens - cache_read_tokens`).
    #[get(type(copy))]
    pub(crate) uncached_prompt_tokens: u64,
    /// Estimated visible assistant output tokens rendered to the user (`O_vis`).
    #[get(type(copy))]
    pub(crate) visible_output_tokens: u64,
    /// Estimated follow-up user steering tokens entered on this turn (`mu_i`).
    #[get(type(copy))]
    pub(crate) followup_user_tokens: u64,
    /// Number of manual thread switches observed since the prior recorded turn (`n_sw`).
    #[get(type(copy))]
    pub(crate) thread_switch_count: u64,
    /// Optional parent conversation thread identifier when emitted by a delegated sub-agent.
    #[get(skip)]
    pub(crate) parent_thread_id: Option<String>,
}

/// Aggregated token, turn, and latency metrics for a single time-series bucket.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct AnalyticsTimeBucket {
    /// Formatted X-axis bucket label (`HH:MM`, `HH:00`, `MM-DD`, `YYYY-MM`, `YYYY`).
    pub(crate) label: String,
    /// Bucket start Unix UTC timestamp in seconds.
    #[get(type(copy))]
    pub(crate) bucket_epoch_secs: u64,
    /// Summed prompt tokens within this bucket.
    #[get(type(copy))]
    pub(crate) prompt_tokens: u64,
    /// Summed completion tokens within this bucket.
    #[get(type(copy))]
    pub(crate) completion_tokens: u64,
    /// Summed total tokens within this bucket.
    #[get(type(copy))]
    pub(crate) total_tokens: u64,
    /// Summed prompt cache read tokens within this bucket.
    #[get(type(copy))]
    pub(crate) cache_read_tokens: u64,
    /// Summed prompt cache creation tokens within this bucket.
    #[get(type(copy))]
    pub(crate) cache_creation_tokens: u64,
    /// Number of recorded turns within this bucket.
    #[get(type(copy))]
    pub(crate) turn_count: u64,
    /// Summed tool call invocations within this bucket.
    #[get(type(copy))]
    pub(crate) tool_calls: u64,
    /// Mean turn latency in milliseconds across turns in this bucket.
    #[get(type(copy))]
    pub(crate) avg_latency_ms: u64,
}

/// Per-model token consumption, traffic share, latency, and reliability summary.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct AnalyticsModelBreakdown {
    /// Model identifier.
    pub(crate) model_id: String,
    /// Provider display name associated with this model.
    pub(crate) provider_name: String,
    /// Summed prompt tokens consumed by this model.
    #[get(type(copy))]
    pub(crate) prompt_tokens: u64,
    /// Summed completion tokens consumed by this model.
    #[get(type(copy))]
    pub(crate) completion_tokens: u64,
    /// Summed total tokens consumed by this model.
    #[get(type(copy))]
    pub(crate) total_tokens: u64,
    /// Summed prompt cache read tokens served by this model.
    #[get(type(copy))]
    pub(crate) cache_read_tokens: u64,
    /// Summed prompt cache creation tokens written by this model.
    #[get(type(copy))]
    pub(crate) cache_creation_tokens: u64,
    /// Prompt cache hit rate percentage (`0.0..=100.0`) for this model.
    #[get(type(copy))]
    pub(crate) cache_hit_rate_pct: f32,
    /// Percentage share (`0.0..=100.0`) of total dashboard tokens.
    #[get(type(copy))]
    pub(crate) share_pct: f32,
    /// Number of recorded turns handled by this model.
    #[get(type(copy))]
    pub(crate) turn_count: u64,
    /// Average response latency in milliseconds.
    #[get(type(copy))]
    pub(crate) avg_latency_ms: u64,
    /// Percentage of successful turns (`0.0..=100.0`).
    #[get(type(copy))]
    pub(crate) success_rate_pct: f32,
}

/// Single `(weekday, hour)` cell inside the 7x24 token activity heatmap matrix.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct AnalyticsHeatmapCell {
    /// Weekday row index (`0 = Mon .. 6 = Sun`).
    #[get(type(copy))]
    pub(crate) row: usize,
    /// Hour-of-day column index (`0..24`).
    #[get(type(copy))]
    pub(crate) col: usize,
    /// Human-readable cell coordinate caption (e.g. `"Mon 14:00"`).
    pub(crate) label: String,
    /// Raw total token volume accumulated in this `(weekday, hour)` slot.
    #[get(type(copy))]
    pub(crate) value: u64,
    /// Normalized intensity ratio clamped to `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) intensity: f32,
}

/// Per-thread local session token and turn consumption summary.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct AnalyticsThreadBreakdown {
    /// Local thread identifier.
    pub(crate) thread_id: String,
    /// Display title of the conversation thread.
    pub(crate) thread_title: String,
    /// Primary model most heavily used by this thread.
    pub(crate) primary_model: String,
    /// Total tokens consumed across all turns in this thread.
    #[get(type(copy))]
    pub(crate) total_tokens: u64,
    /// Number of recorded turns in this thread.
    #[get(type(copy))]
    pub(crate) turn_count: u64,
    /// Formatted timestamp string of the most recent recorded turn.
    pub(crate) last_active_at: String,
}

/// Complete aggregated analytics snapshot rendered by the multi-chart dashboard and `/analytics` command.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct AnalyticsDashboardSnapshot {
    /// Active time-series bucket granularity (`Minute`, `Hour`, `Day`, `Month`, `Year`).
    #[get(type(copy))]
    pub(crate) granularity: AnalyticsGranularity,
    /// Summed prompt tokens across all matching events.
    #[get(type(copy))]
    pub(crate) total_prompt_tokens: u64,
    /// Summed completion tokens across all matching events.
    #[get(type(copy))]
    pub(crate) total_completion_tokens: u64,
    /// Summed total tokens across all matching events.
    #[get(type(copy))]
    pub(crate) total_tokens: u64,
    /// Summed prompt cache read tokens across all matching local events.
    #[get(type(copy))]
    pub(crate) total_cache_read_tokens: u64,
    /// Summed prompt cache creation tokens across all matching local events.
    #[get(type(copy))]
    pub(crate) total_cache_creation_tokens: u64,
    /// Overall prompt cache hit rate percentage (`0.0..=100.0`) across matching local events.
    #[get(type(copy))]
    pub(crate) cache_hit_rate_pct: f32,
    /// Total number of matching recorded turns.
    #[get(type(copy))]
    pub(crate) total_turns: u64,
    /// Summed tool calls across matching events.
    #[get(type(copy))]
    pub(crate) total_tool_calls: u64,
    /// Distinct local conversation threads represented in matching events.
    #[get(type(copy))]
    pub(crate) active_threads: usize,
    /// Mean response latency in milliseconds across matching turns.
    #[get(type(copy))]
    pub(crate) avg_latency_ms: u64,
    /// Overall turn success percentage (`0.0..=100.0`).
    #[get(type(copy))]
    pub(crate) success_rate_pct: f32,
    /// Highest-token model identifier (empty when no events exist).
    pub(crate) top_model: String,
    /// Chronological time-series buckets for line and bar charts.
    pub(crate) series: Vec<AnalyticsTimeBucket>,
    /// Model breakdown entries sorted descending by `total_tokens`.
    pub(crate) models: Vec<AnalyticsModelBreakdown>,
    /// Complete 7x24 (`168`-cell) weekday-by-hour activity heatmap matrix.
    pub(crate) heatmap_7x24: Vec<AnalyticsHeatmapCell>,
    /// Local session thread summaries sorted descending by `total_tokens`.
    pub(crate) threads: Vec<AnalyticsThreadBreakdown>,
    /// Total count of matching turns where `success == true`.
    #[get(type(copy))]
    pub(crate) succeeded_tasks: u64,
    /// Summed upstream model request count (`N`) across matching events.
    #[get(type(copy))]
    pub(crate) total_model_requests: u64,
    /// Summed retry count across matching events.
    #[get(type(copy))]
    pub(crate) total_retries: u64,
    /// Summed estimated monetary cost (`C_cost`) across matching events.
    #[get(type(copy))]
    pub(crate) total_estimated_cost: f64,
    /// Weighted effective token cost `tau = 1.0 * uncached + 0.2 * cache_read + 4.0 * completion`.
    #[get(type(copy))]
    pub(crate) weighted_tau: f64,
    /// Ratio-of-totals total tokens per succeeded task (`TPS`, `0.0` when `succeeded_tasks == 0`).
    #[get(type(copy))]
    pub(crate) tokens_per_success: f64,
    /// Ratio-of-totals model requests per succeeded task (`RPS`, `0.0` when `succeeded_tasks == 0`).
    #[get(type(copy))]
    pub(crate) requests_per_success: f64,
    /// Ratio-of-totals retries per succeeded task (`RtPS`, `0.0` when `succeeded_tasks == 0`).
    #[get(type(copy))]
    pub(crate) retries_per_success: f64,
    /// Summed uncached prompt tokens across matching events.
    #[get(type(copy))]
    pub(crate) total_uncached_prompt_tokens: u64,
    /// Summed visible assistant output tokens (`O_vis`) across matching events.
    #[get(type(copy))]
    pub(crate) total_visible_output_tokens: u64,
    /// Summed follow-up user tokens (`mu_i`) across matching events.
    #[get(type(copy))]
    pub(crate) total_followup_user_tokens: u64,
    /// Summed thread switch events (`n_sw`) across matching events.
    #[get(type(copy))]
    pub(crate) total_thread_switches: u64,
}
