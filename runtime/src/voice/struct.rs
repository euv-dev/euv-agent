use super::*;

/// Internal `RwLock`-guarded state for `VoiceEngineHandle`.
pub(crate) struct VoiceEngineInner {
    pub(crate) config: VoiceConfig,
    pub(crate) models_dir: PathBuf,
    pub(crate) last_error: Option<String>,
    pub(crate) cached_os_voices: Vec<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) os_voices_loaded: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) playback_child: Option<Child>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) playback_temp_file: Option<PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) record_child: Option<Child>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) record_audio_path: Option<PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) record_started_at: Option<Instant>,
}

/// Thread-safe handle to the built-in TTS and STT voice runtime engine.
#[derive(Clone)]
pub struct VoiceEngineHandle {
    pub(crate) inner: Arc<RwLock<VoiceEngineInner>>,
}
