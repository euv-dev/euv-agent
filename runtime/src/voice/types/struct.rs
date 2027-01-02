use super::*;

/// Persistent byte-range download checkpoint saved beside `.part` files so interrupted transfers resume without re-fetching completed chunks.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub(crate) struct VoiceDownloadResumeManifest {
    /// Canonical source URL bound to this partial download file.
    pub(crate) url: String,
    /// Authoritative remote content length in bytes.
    #[get(type(copy))]
    pub(crate) total_bytes: u64,
    /// Fixed chunk stride in bytes used to index `completed_chunks`.
    #[get(type(copy))]
    pub(crate) chunk_size: u64,
    /// Sorted list of zero-based chunk indices already flushed into `.part`.
    pub(crate) completed_chunks: Vec<usize>,
}

/// Pluggable platform audio output route hooks registered by mobile or desktop host bridges.
#[derive(Default)]
pub(crate) struct AudioOutputRouteHooks {
    pub(crate) query_hook: Option<AudioRouteQueryHook>,
    pub(crate) set_hook: Option<AudioRouteSetHook>,
}

/// Pluggable mobile/host native audio playback, speech synthesis, playback-status, and speech recognition hooks for Android and iOS bridges.
#[derive(Default)]
pub(crate) struct NativeVoiceBridgeHooks {
    pub(crate) playback_hook: Option<NativeAudioPlaybackHook>,
    pub(crate) speak_hook: Option<NativeTtsSpeakHook>,
    pub(crate) stop_hook: Option<NativeTtsStopHook>,
    pub(crate) is_speaking_hook: Option<NativeTtsIsSpeakingHook>,
    pub(crate) stt_transcribe_hook: Option<NativeSttTranscribeHook>,
    pub(crate) mic_pcm_start_hook: Option<NativeMicPcmStartHook>,
    pub(crate) mic_pcm_read_hook: Option<NativeMicPcmReadHook>,
    pub(crate) mic_pcm_stop_hook: Option<NativeMicPcmStopHook>,
}

/// Lock-free atomic real-time audio meter shared across microphone capture, TTS playback, and 60fps UI polling.
pub(crate) struct VoiceAudioMeterAtomic {
    pub(crate) rms_q: AtomicU8,
    pub(crate) bands_q: [AtomicU8; VOICE_AUDIO_METER_BANDS],
    pub(crate) source_tag: AtomicU8,
}

/// Cached raw 16-bit little-endian PCM synthesis output retained in RAM for 0ms instant replay.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct CachedPcmAudio {
    /// PCM sample rate in Hz (e.g. `22_050` or `24_000`).
    #[get(type(copy))]
    pub(crate) sample_rate_hz: u32,
    /// Shared immutable little-endian signed 16-bit mono PCM byte buffer.
    pub(crate) pcm_bytes: Arc<Vec<u8>>,
}

/// Composite lookup key for the in-memory LRU phrase synthesis cache.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct VoicePhraseCacheKey {
    pub(crate) model_id: String,
    pub(crate) speed_bucket: u16,
    pub(crate) normalized_text: String,
}

/// Internal `tokio::sync::RwLock`-guarded LRU phrase cache storage.
pub(crate) struct VoicePhraseCacheInner {
    pub(crate) capacity: usize,
    pub(crate) entries: HashMap<VoicePhraseCacheKey, (CachedPcmAudio, AtomicU64)>,
}

/// Thread-safe in-memory LRU phrase synthesis cache (`Arc<tokio::sync::RwLock<...>>`, zero `Mutex`) providing 0ms read-locked hits for repeated short phrases (`<= 24` chars).
#[derive(Clone)]
pub struct VoicePhraseAudioCache {
    pub(crate) inner: Arc<RwLock<VoicePhraseCacheInner>>,
    pub(crate) hits_atomic: Arc<AtomicU64>,
    pub(crate) misses_atomic: Arc<AtomicU64>,
    pub(crate) access_clock: Arc<AtomicU64>,
}

/// Internal state for the persistent gapless `ffplay` raw-PCM audio sink.
pub(crate) struct PersistentRawPcmSinkInner {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) child: Option<Child>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) stdin: Option<ChildStdin>,
    pub(crate) sample_rate_hz: u32,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) generation: u64,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) playing_until: Option<Instant>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) bound_output_route: u8,
}

/// Persistent gapless raw-PCM audio player streaming s16le audio straight to `ffplay` stdin with 0ms inter-chunk silence and `<15ms` kill-and-respawn barge-in.
#[derive(Clone)]
pub struct PersistentRawPcmPlayer {
    pub(crate) inner: Arc<RwLock<PersistentRawPcmSinkInner>>,
}

/// Internal state for a persistent long-lived `piper --output-raw` streaming TTS daemon.
pub(crate) struct PersistentPiperDaemonInner {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) child: Option<Child>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) stdin: Option<ChildStdin>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) model_path: Option<PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) rate_bucket: u16,
    pub(crate) sample_rate_hz: u32,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) generation: u64,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) pump_stop: Option<Arc<AtomicBool>>,
}

/// Long-lived streaming Piper TTS child process keeping neural model weights hot in RAM across the entire voice call (`0ms` model reload).
#[derive(Clone)]
pub struct PersistentPiperDaemon {
    pub(crate) inner: Arc<RwLock<PersistentPiperDaemonInner>>,
}

/// Queued TTS synthesis task tagged with sequence order and barge-in generation counter.
#[derive(Clone, Debug)]
pub(crate) struct TtsQueuedChunk {
    pub(crate) seq: u64,
    pub(crate) generation_id: u64,
    pub(crate) text: String,
    pub(crate) is_first_of_turn: bool,
}

/// Completed in-memory synthesized PCM chunk ready for strictly ordered gapless playback.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct SynthesizedPcmChunk {
    /// Strictly increasing per-turn sequence number (`0, 1, 2, ...`).
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Barge-in generation counter preventing stale pre-interrupt audio from playing.
    #[get(type(copy))]
    pub(crate) generation_id: u64,
    /// Synthesized mono PCM sample rate in Hz.
    #[get(type(copy))]
    pub(crate) sample_rate_hz: u32,
    /// Raw little-endian signed 16-bit PCM byte payload in RAM.
    pub(crate) pcm_bytes: Arc<Vec<u8>>,
    /// Synthesis latency in milliseconds (`0` on RAM LRU phrase cache hit).
    #[get(type(copy))]
    pub(crate) synth_ms: u64,
    /// Whether this chunk was served directly from the 0ms RAM LRU phrase cache.
    #[get(type(copy))]
    pub(crate) from_cache: bool,
    /// Whether this chunk is the very first audible clause of the current assistant turn.
    #[get(type(copy))]
    pub(crate) is_first_of_turn: bool,
}

/// Strictly ordered playback buffer accepting out-of-order parallel prefetch completions (`seq: u64`) and yielding chunks in exact order (`0, 1, 2, ...`) with instant generation-based cancellation.
#[derive(Clone, Debug, Default)]
pub struct OrderedPcmPlaybackQueue {
    pub(crate) generation_id: u64,
    pub(crate) next_play_seq: u64,
    pub(crate) ready: BTreeMap<u64, SynthesizedPcmChunk>,
}

/// Internal `tokio::sync::RwLock`-guarded state for `VoiceEngineHandle`.
pub(crate) struct VoiceEngineInner {
    pub(crate) config: VoiceConfig,
    pub(crate) models_dir: PathBuf,
    pub(crate) fallback_api_base_url: String,
    pub(crate) fallback_api_key: String,
    pub(crate) last_error: Option<String>,
    pub(crate) cached_runners: Vec<String>,
    pub(crate) cached_installed_models: Vec<String>,
    pub(crate) installed_models_loaded: bool,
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
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) record_kind: u8,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) speaking_async_active: Arc<AtomicBool>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) meter_cancel: Arc<AtomicBool>,
    pub(crate) phrase_cache: VoicePhraseAudioCache,
    pub(crate) pcm_player: PersistentRawPcmPlayer,
    pub(crate) piper_daemon: PersistentPiperDaemon,
}

/// Detached playback handles drained outside the [`VoiceEngineInner`] lock so `kill`/`wait`/JNI/unlink never stall readers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct VoicePlaybackCleanup {
    pub(crate) child: Option<Child>,
    pub(crate) temp_file: Option<PathBuf>,
    pub(crate) pcm_player: PersistentRawPcmPlayer,
    pub(crate) piper_daemon: PersistentPiperDaemon,
}

/// Thread-safe handle to the cross-platform open-source local TTS and STT voice runtime engine.
#[derive(Clone)]
pub struct VoiceEngineHandle {
    pub(crate) inner: Arc<RwLock<VoiceEngineInner>>,
    pub(crate) audio_meter: Arc<VoiceAudioMeterAtomic>,
    pub(crate) playback_generation: Arc<AtomicU64>,
    pub(crate) cached_active_models_ready: Arc<AtomicBool>,
    pub(crate) phrase_cache_hits: Arc<AtomicU64>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) active_downloads: Arc<RwLock<BTreeSet<String>>>,
}

/// Pure-Rust adaptive noise-floor Voice Activity Detector with hysteresis release, ZCR click rejection, 200ms pre-roll ring buffer, configurable endpointing profiles, and automatic barge-in detection.
#[derive(Clone, Debug)]
pub struct VoiceActivityDetector {
    pub(crate) sample_rate_hz: u32,
    pub(crate) energy_threshold: f32,
    pub(crate) noise_floor_ema: f32,
    pub(crate) silence_timeout_ms: u64,
    pub(crate) endpointing_mode: VoiceEndpointingMode,
    pub(crate) in_speech: bool,
    pub(crate) speech_ms: u64,
    pub(crate) silence_ms: u64,
    pub(crate) pre_roll_ring: VecDeque<Vec<i16>>,
    pub(crate) barge_in_frames: u8,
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
    /// Whether this exact frame transitioned from non-speech into active speech (pre-roll ready).
    #[get(type(copy))]
    pub(crate) speech_onset: bool,
    /// Current continuously tracked EMA ambient noise floor (`0.0..=1.0`).
    #[get(type(copy))]
    pub(crate) noise_floor: f32,
    /// Accumulated active speech duration in milliseconds for the current utterance.
    #[get(type(copy))]
    pub(crate) speech_duration_ms: u64,
    /// Whether sustained user speech triggered automatic full-duplex voice barge-in.
    #[get(type(copy))]
    pub(crate) barge_in_triggered: bool,
}

/// Adaptive dual-tier streaming sentence/clause chunker converting LLM Markdown deltas into fast-start first clauses and fluid continuation sentences for pipelined local TTS playback.
#[derive(Clone, Debug, Default)]
pub struct SentenceStreamSplitter {
    pub(crate) raw_buffer: String,
    pub(crate) in_think_block: bool,
    pub(crate) in_code_fence: bool,
    pub(crate) first_chunk_emitted: bool,
}

/// Internal `tokio::sync::RwLock`-guarded state for [`VoiceCallController`].
pub(crate) struct VoiceCallInner {
    pub(crate) state: VoiceCallState,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) started_at: Option<Instant>,
    pub(crate) muted: bool,
    pub(crate) speaker_enabled: bool,
    pub(crate) audio_output_route: AudioOutputRoute,
    pub(crate) user_transcript: String,
    pub(crate) interim_transcript: String,
    pub(crate) ai_transcript: String,
    pub(crate) waveform_bars: Vec<f32>,
    pub(crate) energy_level: f32,
    pub(crate) status_hint: String,
    pub(crate) vad: VoiceActivityDetector,
    pub(crate) splitter: SentenceStreamSplitter,
    pub(crate) tts_queue: VecDeque<TtsQueuedChunk>,
    pub(crate) next_tts_seq: u64,
    pub(crate) playback_queue: OrderedPcmPlaybackQueue,
    pub(crate) generation_id: u64,
    pub(crate) endpointing_mode: VoiceEndpointingMode,
    pub(crate) auto_barge_in: bool,
    pub(crate) earcon_enabled: bool,
    pub(crate) barge_in_pending: bool,
    pub(crate) pipeline_mode_label: String,
    pub(crate) last_stt_ms: u64,
    pub(crate) last_llm_ttft_ms: u64,
    pub(crate) last_tts_first_audio_ms: u64,
    pub(crate) last_turn_ttfa_ms: u64,
    pub(crate) turn_first_chunk_queued: bool,
    pub(crate) llm_stream_open: bool,
    pub(crate) llm_first_delta_recorded: bool,
    pub(crate) tts_first_audio_recorded: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) turn_speech_ended_at: Option<Instant>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) llm_request_sent_at: Option<Instant>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) first_tts_enqueued_at: Option<Instant>,
}

/// Real-time Ultra-Low-Latency Voice Call orchestrator backed by `tokio::sync::RwLock` and `tokio::sync::Notify` (zero `std::sync::Mutex`), featuring call-start pre-warming, persistent streaming Piper + gapless `ffplay` raw-PCM sink, 2-worker parallel look-ahead prefetch, RAM LRU phrase cache, adaptive VAD + 200ms pre-roll, automatic full-duplex barge-in, pure-Rust earcons, and live latency telemetry.
#[derive(Clone)]
pub struct VoiceCallController {
    pub(crate) engine: VoiceEngineHandle,
    pub(crate) inner: Arc<RwLock<VoiceCallInner>>,
    pub(crate) tts_notify: Arc<Notify>,
    pub(crate) playback_notify: Arc<Notify>,
    pub(crate) barge_in_pending: Arc<AtomicBool>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) worker_running: Arc<AtomicUsize>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) playback_worker_running: Arc<AtomicBool>,
}
