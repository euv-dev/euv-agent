use super::*;

/// Descriptor for a built-in, downloadable local neural, or OpenAI-compatible voice model.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct BuiltInVoiceModelSpec {
    /// Unique stable model identifier (e.g. `builtin-os-tts-zh`, `local-whisper-tiny`).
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
    /// Human-readable footprint badge (e.g. `"Built-in"`, `"75 MB"`, `"Cloud API"`).
    pub(crate) size_label: String,
    /// Concise summary explaining model quality, offline behavior, and usage.
    pub(crate) description: String,
    /// Optional HTTPS weight download URL for downloadable local neural models.
    #[new(skip)]
    pub(crate) download_url: String,
    /// Expected local weight filename inside `~/.euv-agent/models/voice/` when applicable.
    #[new(skip)]
    pub(crate) filename: String,
    /// Whether this model executes natively via OS frameworks with zero download required.
    #[get(type(copy))]
    #[new(skip)]
    pub(crate) is_os_builtin: bool,
}

/// User-persisted voice engine settings stored at `~/.euv-agent/voice.json`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct VoiceConfig {
    /// Selected active Text-to-Speech model identifier from the catalog.
    pub(crate) active_tts_model_id: String,
    /// Selected active Speech-to-Text model identifier from the catalog.
    pub(crate) active_stt_model_id: String,
    /// Preferred OS/API voice name (empty string enables automatic language detection).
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
    /// API key or `{env:VAR_NAME}` reference used by OpenAI-compatible voice backends.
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
    /// Resolved voice name used during synthesis.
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
    /// Discovered native operating-system voice names.
    pub(crate) available_os_voices: Vec<String>,
    /// Catalog model identifiers currently ready for offline local use.
    pub(crate) installed_model_ids: Vec<String>,
    /// Most recent runtime error message, if any.
    #[get(skip)]
    pub(crate) last_error: Option<String>,
}
