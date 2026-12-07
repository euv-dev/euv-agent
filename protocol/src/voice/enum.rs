use super::*;

/// Direction of a built-in or external voice model (`Tts` or `Stt`).
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceModelKind {
    /// Text-to-Speech synthesis model.
    #[default]
    Tts,
    /// Speech-to-Text recognition model.
    Stt,
}

/// Execution backend for Text-to-Speech synthesis.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TtsBackendKind {
    /// Native offline operating-system speech synthesis (zero download, zero API key).
    #[default]
    BuiltInOs,
    /// Local neural model weights stored under `~/.euv-agent/models/voice/`.
    LocalNeuralModel,
    /// Remote OpenAI-compatible `/v1/audio/speech` endpoint.
    OpenAiCompatible,
}

/// Execution backend for Speech-to-Text transcription.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SttBackendKind {
    /// Native macOS on-device `SFSpeechRecognizer` (zero download, zero API key).
    #[default]
    BuiltInAppleSpeech,
    /// Local Whisper GGML/ONNX model weights stored under `~/.euv-agent/models/voice/`.
    LocalWhisperModel,
    /// Remote OpenAI-compatible `/v1/audio/transcriptions` endpoint.
    OpenAiCompatible,
}

/// Unified backend tag attached to a `BuiltInVoiceModelSpec` catalog entry.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "direction", content = "backend", rename_all = "snake_case")]
pub enum VoiceBackendKind {
    /// Text-to-Speech backend kind.
    Tts(TtsBackendKind),
    /// Speech-to-Text backend kind.
    Stt(SttBackendKind),
}
