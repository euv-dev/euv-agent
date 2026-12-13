use super::*;

/// Descriptor for a cross-platform open-source local or OpenAI-compatible voice model.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct BuiltInVoiceModelSpec {
    /// Unique stable model identifier (e.g. `kokoro-v1.0-multi`, `sensevoice-small-onnx`).
    pub(crate) id: String,
    /// Human-readable display title shown in Voice Studio.
    pub(crate) name: String,
    /// Model direction (`Tts` or `Stt`).
    #[get(type(copy))]
    pub(crate) kind: VoiceModelKind,
    /// Execution backend strategy for this catalog entry.
    #[get(type(copy))]
    pub(crate) backend: VoiceBackendKind,
    /// Supported BCP-47 language codes or tags (e.g. `["zh-CN", "en-US"]`).
    pub(crate) languages: Vec<String>,
    /// Human-readable footprint badge (e.g. `"326 MB"`, `"228 MB"`, `"Cloud API"`).
    pub(crate) size_label: String,
    /// Concise summary explaining model quality, license, offline behavior, and runner.
    pub(crate) description: String,
    /// Optional HTTPS weight download URL for open-source local neural models.
    #[new(skip)]
    pub(crate) download_url: String,
    /// Expected local weight filename inside `~/.euv-agent/models/voice/<model_id>/` when applicable.
    #[new(skip)]
    pub(crate) filename: String,
    /// Legacy OS built-in marker (`false` for all cross-platform open-source local models).
    #[get(type(copy))]
    #[new(skip)]
    pub(crate) is_os_builtin: bool,
}

/// User-persisted voice engine settings stored inside `~/.euv-agent/config.json`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct VoiceConfig {
    /// Selected active Text-to-Speech model identifier from the open-source catalog.
    pub(crate) active_tts_model_id: String,
    /// Selected active Speech-to-Text model identifier from the open-source catalog.
    pub(crate) active_stt_model_id: String,
    /// Preferred speaker/voice identifier (empty string uses model default voice).
    pub(crate) tts_voice_name: String,
    /// Speech playback rate multiplier clamped to `0.5..=2.0`.
    #[get(type(copy))]
    pub(crate) tts_rate: f32,
    /// Recognition BCP-47 language tag (`zh-CN`, `en-US`, or `auto`).
    pub(crate) stt_language: String,
    /// Automatically speak completed assistant replies aloud when enabled.
    #[get(type(copy))]
    pub(crate) auto_speak_replies: bool,
    /// Automatically submit dictated speech transcripts to chat when enabled.
    #[get(type(copy))]
    pub(crate) auto_submit_dictation: bool,
    /// OpenAI-compatible audio API base URL (e.g. `https://api.openai.com/v1`).
    pub(crate) api_base_url: String,
    /// API key or `{secret:...}` / `{env:VAR_NAME}` reference used by OpenAI-compatible backends.
    pub(crate) api_key: String,
    /// Remote model identifier for `/v1/audio/speech` (default `tts-1`).
    pub(crate) api_tts_model: String,
    /// Remote model identifier for `/v1/audio/transcriptions` (default `whisper-1`).
    pub(crate) api_stt_model: String,
}

/// Outcome returned by a Text-to-Speech playback or file synthesis operation.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct VoiceSynthesisResult {
    /// Model identifier that executed synthesis.
    pub(crate) model_id: String,
    /// Resolved voice or speaker name used during synthesis.
    pub(crate) voice_name: String,
    /// Optional local audio output file path (empty for direct streaming playback).
    pub(crate) audio_path: String,
    /// Elapsed synthesis or launch duration in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Human-readable backend execution label.
    pub(crate) backend_label: String,
    /// Whether live audio playback is currently running asynchronously.
    #[get(type(copy))]
    pub(crate) playing: bool,
}

/// Outcome returned by a Speech-to-Text transcription operation.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct VoiceTranscriptionResult {
    /// Model identifier that executed transcription.
    pub(crate) model_id: String,
    /// Effective BCP-47 language tag used for recognition.
    pub(crate) language: String,
    /// Transcribed UTF-8 text produced by the speech recognizer.
    pub(crate) text: String,
    /// Elapsed transcription duration in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Human-readable backend execution label.
    pub(crate) backend_label: String,
}

/// Live snapshot of the local voice runtime state exposed to UI surfaces and status commands.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct VoiceEngineStatus {
    /// Whether TTS audio playback is currently active.
    #[get(type(copy))]
    pub(crate) is_speaking: bool,
    /// Whether microphone audio capture is currently active.
    #[get(type(copy))]
    pub(crate) is_recording: bool,
    /// Active TTS model identifier.
    pub(crate) active_tts_model: String,
    /// Active STT model identifier.
    pub(crate) active_stt_model: String,
    /// Discovered local open-source voice runner binaries or speaker labels.
    pub(crate) available_os_voices: Vec<String>,
    /// Catalog model identifiers currently installed locally for offline inference.
    pub(crate) installed_model_ids: Vec<String>,
    /// Most recent runtime error message, if any.
    #[get(skip)]
    pub(crate) last_error: Option<String>,
}

/// Live reactive UI snapshot driving the custom-drawn GPU Voice Call interface.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct VoiceCallSnapshot {
    /// Current lifecycle state of the real-time voice call.
    #[get(type(copy))]
    pub(crate) state: VoiceCallState,
    /// Elapsed call duration in whole seconds.
    #[get(type(copy))]
    pub(crate) elapsed_secs: u64,
    /// Whether the local microphone is muted.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Active open-source STT model identifier or display label.
    pub(crate) active_stt_model: String,
    /// Active open-source TTS model identifier or display label.
    pub(crate) active_tts_model: String,
    /// Latest real-time user speech transcript produced by local STT.
    pub(crate) user_transcript: String,
    /// Live streaming AI response text currently being spoken aloud.
    pub(crate) ai_transcript: String,
    /// Normalized 24-bar audio energy spectrum (`0.0..=1.0`) for GPU waveform rendering.
    pub(crate) waveform_bars: Vec<f32>,
    /// Current scalar audio RMS energy (`0.0..=1.0`) driving the animated GPU voice orb.
    #[get(type(copy))]
    pub(crate) energy_level: f32,
    /// Number of synthesized/pending TTS sentences queued in the streaming playback pipeline.
    #[get(type(copy))]
    pub(crate) queued_tts_sentences: usize,
    /// Whether both active open-source local STT and TTS weights/runners are ready offline.
    #[get(type(copy))]
    pub(crate) models_ready: bool,
    /// Concise status or actionable model-download guidance message.
    pub(crate) status_hint: String,
    /// Elapsed milliseconds for the most recent local open-source STT transcription (`0` before first turn).
    #[get(type(copy))]
    pub(crate) last_stt_ms: u64,
    /// Elapsed milliseconds from LLM request dispatch to first streamed response delta (`0` before first turn).
    #[get(type(copy))]
    pub(crate) last_llm_ttft_ms: u64,
    /// Elapsed milliseconds from first TTS chunk enqueue to first synthesized audio output (`0` before first turn).
    #[get(type(copy))]
    pub(crate) last_tts_first_audio_ms: u64,
    /// Total end-to-end Time-To-First-Audio (speech end to first audible AI sample) in milliseconds.
    #[get(type(copy))]
    pub(crate) last_turn_ttfa_ms: u64,
    /// Cumulative number of 0ms RAM LRU phrase synthesis cache hits during this call.
    #[get(type(copy))]
    pub(crate) cache_hits: u64,
    /// Active TTS execution pipeline label (`"Persistent Stream"`, `"Parallel Prefetch"`, or `"Cloud API Stream"`).
    pub(crate) pipeline_mode_label: String,
    /// Active VAD silence endpointing profile (`Turbo`, `Balanced`, or `Relaxed`).
    #[get(type(copy))]
    pub(crate) endpointing_mode: VoiceEndpointingMode,
    /// Whether full-duplex automatic voice barge-in is enabled while AI is thinking or speaking.
    #[get(type(copy))]
    pub(crate) auto_barge_in: bool,
    /// Whether pure-Rust instant acoustic feedback earcon chimes are enabled.
    #[get(type(copy))]
    pub(crate) earcon_enabled: bool,
    /// Live speculative partial STT preview captured while the user is still speaking an utterance.
    pub(crate) interim_transcript: String,
}

/// Real-time audio envelope snapshot (`rms`, 8 frequency bands, and active audio source) driving 60fps Voice Call orb animation.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct VoiceAudioMeterSample {
    /// Normalized scalar audio RMS energy in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) rms: f32,
    /// Normalized 8-band frequency envelope in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) bands: [f32; VOICE_AUDIO_METER_BANDS],
    /// Active signal source (`Silent`, `Mic`, or `Tts`).
    #[get(type(copy))]
    pub(crate) source: VoiceAudioMeterSource,
}
