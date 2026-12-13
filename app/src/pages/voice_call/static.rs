use super::*;

pub(crate) static VOICE_MODEL_DOWNLOAD_STATE: OnceLock<AtomicU64> = OnceLock::new();
