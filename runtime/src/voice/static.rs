use super::*;

pub(crate) static VOICE_TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

pub(crate) static WARM_SHERPA_TTS_TX: OnceLock<UnboundedSender<WarmSherpaTtsCommand>> =
    OnceLock::new();
