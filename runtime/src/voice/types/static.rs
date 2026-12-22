use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static VOICE_TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static WARM_SHERPA_TTS_TX: OnceLock<UnboundedSender<WarmSherpaTtsCommand>> =
    OnceLock::new();

pub(crate) static AUDIO_ROUTE_CACHED: AtomicU8 = AtomicU8::new(0);

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static AUDIO_ROUTE_LAST_PROBE_MS: AtomicU64 = AtomicU64::new(0);

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static AUDIO_ROUTE_PROBE_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

pub(crate) static AUDIO_ROUTE_HOOKS: OnceLock<RwLock<AudioOutputRouteHooks>> = OnceLock::new();

pub(crate) static NATIVE_VOICE_BRIDGE_HOOKS: OnceLock<RwLock<NativeVoiceBridgeHooks>> =
    OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static NATIVE_LIVE_STT_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
