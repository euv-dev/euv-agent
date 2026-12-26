use super::*;

/// Process-wide cached Cohere Transcribe 2.0 Nano model keyed by path, byte size, and mtime so voice turns run without reloading weights.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static COHERE_MODEL_CACHE: OnceLock<RwLock<Option<CachedCohereModelEntry>>> =
    OnceLock::new();

/// Process-wide cached Cohere Transcribe 2.0 Nano model loaded from in-memory bytes on WebAssembly alongside its catalog identifier.
#[cfg(target_arch = "wasm32")]
pub(crate) static COHERE_WASM_MODEL_CACHE: OnceLock<RwLock<Option<CachedWasmCohereModelEntry>>> =
    OnceLock::new();
