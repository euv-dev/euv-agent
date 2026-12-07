/// Canonical slash command trigger opening Voice Studio and inspecting active TTS/STT models.
pub const CMD_VOICE: &str = "/voice";

/// Canonical slash command trigger speaking text aloud via the active TTS model.
pub const CMD_SPEAK: &str = "/speak";

/// Alias slash command trigger for `/speak`.
pub const CMD_TTS_ALIAS: &str = "/tts";

/// Canonical slash command trigger transcribing an audio file via the active STT model.
pub const CMD_STT: &str = "/stt";

/// Canonical slash command trigger inspecting or toggling live microphone dictation.
pub const CMD_LISTEN: &str = "/listen";

/// Agent tool name synthesizing and speaking text via the active TTS engine.
pub const TOOL_TEXT_TO_SPEECH: &str = "text_to_speech";

/// Agent tool name transcribing a local audio file via the active STT engine.
pub const TOOL_SPEECH_TO_TEXT: &str = "speech_to_text";

pub(crate) const VOICE_PLUGIN_NAME: &str = "Voice & Speech";

pub(crate) const VOICE_PLUGIN_DESC: &str = "Cross-platform open-source local neural TTS (Kokoro/Piper/Matcha) & STT (SenseVoice/Whisper) via sherpa-onnx plus OpenAI-compatible audio endpoints.";

pub(crate) const VOICE_PLUGIN_ICON: &str = "voice";

pub(crate) const VOICE_VIEW_TITLE: &str = "Voice";

pub(crate) const CMD_VOICE_USAGE: &str = "/voice";

pub(crate) const CMD_VOICE_DESC: &str =
    "Open Voice Studio and inspect active open-source TTS/STT models and local weights.";

pub(crate) const CMD_SPEAK_USAGE: &str = "/speak <text>";

pub(crate) const CMD_SPEAK_DESC: &str =
    "Speak text aloud using the active open-source local or configured TTS model.";

pub(crate) const CMD_STT_USAGE: &str = "/stt <audio_path>";

pub(crate) const CMD_STT_DESC: &str =
    "Transcribe a local audio file (.wav, .mp3, .m4a) using the active open-source STT model.";

pub(crate) const CMD_LISTEN_USAGE: &str = "/listen [start|stop|cancel|status]";

pub(crate) const CMD_LISTEN_DESC: &str =
    "Start, stop, cancel, or inspect live microphone speech-to-text dictation.";

pub(crate) const TOOL_TTS_DESC: &str = "Speak text aloud using the cross-platform open-source local TTS engine or configured audio endpoint.";

pub(crate) const SCHEMA_TEXT_TO_SPEECH: &str = r#"{"type":"object","properties":{"text":{"type":"string"},"voice":{"type":"string"}},"required":["text"]}"#;

pub(crate) const TOOL_STT_DESC: &str = "Transcribe a local audio file into UTF-8 text using open-source SenseVoice ONNX, Whisper GGML, or an OpenAI-compatible STT endpoint.";

pub(crate) const SCHEMA_SPEECH_TO_TEXT: &str = r#"{"type":"object","properties":{"audio_path":{"type":"string"},"language":{"type":"string"}},"required":["audio_path"]}"#;

pub(crate) const VOICE_CALLOUT_TITLE: &str = "Voice Engine";

pub(crate) const VOICE_METRIC_TITLE: &str = "Open-Source Voice Status";

pub(crate) const VOICE_TABLE_TITLE: &str = "Open-Source TTS & STT Model Catalog";

pub(crate) const VOICE_METRIC_ACTIVE_TTS: &str = "Active TTS";

pub(crate) const VOICE_METRIC_ACTIVE_STT: &str = "Active STT";

pub(crate) const VOICE_METRIC_INSTALLED: &str = "Ready Models";

pub(crate) const VOICE_METRIC_OS_VOICES: &str = "Runners";

pub(crate) const VOICE_DELTA_SPEAKING: &str = "Speaking";

pub(crate) const VOICE_DELTA_IDLE: &str = "Ready";

pub(crate) const VOICE_DELTA_RECORDING: &str = "Recording";

pub(crate) const VOICE_DELTA_OFFLINE: &str = "Offline";

pub(crate) const VOICE_DELTA_SYSTEM: &str = "Installed";

pub(crate) const VOICE_COL_ID: &str = "Model ID";

pub(crate) const VOICE_COL_KIND: &str = "Kind";

pub(crate) const VOICE_COL_NAME: &str = "Name";

pub(crate) const VOICE_COL_SIZE: &str = "Size";

pub(crate) const VOICE_COL_STATUS: &str = "Status";

pub(crate) const VOICE_STATE_BUILTIN: &str = "Built-in Ready";

pub(crate) const VOICE_STATE_INSTALLED: &str = "Installed";

pub(crate) const VOICE_STATE_CLOUD: &str = "Cloud API";

pub(crate) const VOICE_STATE_DOWNLOADABLE: &str = "Downloadable";

pub(crate) const VOICE_SUB_START: &str = "start";

pub(crate) const VOICE_SUB_STOP: &str = "stop";

pub(crate) const VOICE_SUB_CANCEL: &str = "cancel";

pub(crate) const VOICE_SUB_STATUS: &str = "status";

pub(crate) const VOICE_JSON_KEY_TEXT: &str = "text";

pub(crate) const VOICE_JSON_KEY_VOICE: &str = "voice";

pub(crate) const VOICE_JSON_KEY_AUDIO_PATH: &str = "audio_path";

pub(crate) const VOICE_JSON_KEY_LANGUAGE: &str = "language";

pub(crate) const VOICE_MSG_CANCELLED: &str = "Active microphone recording cancelled.";
