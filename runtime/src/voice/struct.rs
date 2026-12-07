use super::*;

/// Internal `tokio::sync::RwLock`-guarded state for `VoiceEngineHandle`.
pub(crate) struct VoiceEngineInner {
    pub(crate) config: VoiceConfig,
    pub(crate) models_dir: PathBuf,
    pub(crate) last_error: Option<String>,
    pub(crate) cached_runners: Vec<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) runners_loaded: bool,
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

/// Thread-safe handle to the cross-platform open-source local TTS and STT voice runtime engine.
#[derive(Clone)]
pub struct VoiceEngineHandle {
    pub(crate) inner: Arc<RwLock<VoiceEngineInner>>,
}

/// Pure-Rust real-time RMS energy Voice Activity Detector (`VoiceActivityDetector`) outputting a 24-bar audio spectrum and silence-based end-of-utterance detection.
#[derive(Clone, Debug)]
pub struct VoiceActivityDetector {
    pub(crate) sample_rate_hz: u32,
    pub(crate) energy_threshold: f32,
    pub(crate) silence_timeout_ms: u64,
    pub(crate) in_speech: bool,
    pub(crate) speech_ms: u64,
    pub(crate) silence_ms: u64,
}

/// Output produced by one 16 kHz PCM frame fed into [`VoiceActivityDetector::process_pcm_i16`].
#[derive(Clone, Data, Debug, PartialEq)]
pub struct VadFrameOutcome {
    /// Scalar normalized RMS energy in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) energy_level: f32,
    /// Normalized 24-bar audio spectrum (`0.0..=1.0`) for real-time GPU waveform visualization.
    pub(crate) waveform_bars: Vec<f32>,
    /// Whether speech activity is currently detected.
    #[get(type(copy))]
    pub(crate) is_speech: bool,
    /// Whether silence after speech has reached `silence_timeout_ms` to trigger STT submission.
    #[get(type(copy))]
    pub(crate) utterance_ended: bool,
}

/// Incremental sentence chunker converting streaming LLM Markdown deltas into natural spoken sentences for pipelined local TTS playback.
#[derive(Clone, Debug, Default)]
pub struct SentenceStreamSplitter {
    pub(crate) raw_buffer: String,
    pub(crate) in_think_block: bool,
    pub(crate) in_code_fence: bool,
}

/// Internal `tokio::sync::RwLock`-guarded state for [`VoiceCallController`].
pub(crate) struct VoiceCallInner {
    pub(crate) state: VoiceCallState,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) started_at: Option<Instant>,
    pub(crate) muted: bool,
    pub(crate) user_transcript: String,
    pub(crate) ai_transcript: String,
    pub(crate) waveform_bars: Vec<f32>,
    pub(crate) energy_level: f32,
    pub(crate) status_hint: String,
    pub(crate) vad: VoiceActivityDetector,
    pub(crate) splitter: SentenceStreamSplitter,
    pub(crate) tts_queue: VecDeque<String>,
    pub(crate) generation_id: u64,
}

/// Real-time Voice Call orchestrator backed by `tokio::sync::RwLock` and `tokio::sync::Notify` (zero `std::sync::Mutex`), pipelining local open-source STT, streaming LLM deltas, sentence-chunked open-source TTS playback, and instant barge-in interruption.
#[derive(Clone)]
pub struct VoiceCallController {
    pub(crate) engine: VoiceEngineHandle,
    pub(crate) inner: Arc<RwLock<VoiceCallInner>>,
    pub(crate) tts_notify: Arc<Notify>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) worker_running: Arc<AtomicBool>,
}
