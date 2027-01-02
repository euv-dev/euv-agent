use super::*;

/// Monotonic process-wide sequence counter disambiguating spilled oversized tool output filenames.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static TOOL_OUTPUT_SPILL_SEQ: AtomicU64 = AtomicU64::new(1);

/// Process-wide set of normalized `(base_url, wire_api)` keys whose endpoint rejected `prompt_cache_key` as an unsupported request field.
pub(crate) static UNSUPPORTED_PROMPT_CACHE_KEY_ENDPOINTS: OnceLock<RwLock<HashSet<String>>> =
    OnceLock::new();

/// Process-wide map of normalized `(base_url, wire_api, model_id)` keys whose endpoint rejected `max_tokens` in favor of a replacement parameter (`max_completion_tokens` or `max_output_tokens`).
pub(crate) static MAX_TOKENS_REWRITE_ENDPOINTS: OnceLock<RwLock<HashMap<String, &'static str>>> =
    OnceLock::new();
