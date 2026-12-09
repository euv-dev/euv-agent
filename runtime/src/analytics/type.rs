use super::*;

/// Aggregator accumulator mapping model ID to `(provider_name, prompt_tokens, completion_tokens, total_tokens, turns, latency_sum_ms, success_count, cache_read_tokens, cache_creation_tokens)`.
pub(crate) type ModelAccumulatorMap =
    BTreeMap<String, (String, u64, u64, u64, u64, u64, u64, u64, u64)>;

/// Aggregator accumulator mapping thread ID to `(title, total_tokens, turns, last_epoch_secs, per_model_tokens)`.
pub(crate) type ThreadAccumulatorMap =
    BTreeMap<String, (String, u64, u64, u64, BTreeMap<String, u64>)>;
