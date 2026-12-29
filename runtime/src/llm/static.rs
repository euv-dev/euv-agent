use super::*;

/// Process-wide cached `rustls::ClientConfig` pinned to HTTP/1.1 ALPN for zero-overhead live SSE streaming.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SHARED_LLM_TLS_CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();

/// Monotonic process-wide sequence counter disambiguating spilled oversized tool output filenames.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static TOOL_OUTPUT_SPILL_SEQ: AtomicU64 = AtomicU64::new(1);

/// Process-wide set of normalized `(base_url, wire_api)` keys whose endpoint rejected `prompt_cache_key` as an unsupported request field.
pub(crate) static UNSUPPORTED_PROMPT_CACHE_KEY_ENDPOINTS: OnceLock<RwLock<HashSet<String>>> =
    OnceLock::new();

/// Process-wide cache of learned `(base_url, wire_api, model_id)` parameter-compatibility overrides for OpenAI-compatible gateways.
pub(crate) static PROVIDER_PARAM_COMPAT_CACHE: OnceLock<
    RwLock<HashMap<String, ProviderParamCompatFlags>>,
> = OnceLock::new();
