use super::*;

/// Process-wide cached `rustls::ClientConfig` pinned to HTTP/1.1 ALPN for zero-overhead live SSE streaming.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static SHARED_LLM_TLS_CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();
