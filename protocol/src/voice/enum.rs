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
    /// Cross-platform open-source local neural ONNX model weights under `~/.euv-agent/models/voice/`.
    #[default]
    LocalNeuralModel,
    /// OpenAI-compatible `/v1/audio/speech` endpoint (cloud or local server).
    OpenAiCompatible,
    /// Legacy OS speech synthesis variant retained only for config deserialization compatibility.
    BuiltInOs,
}

/// Execution backend for Speech-to-Text transcription.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SttBackendKind {
    /// Built-in cross-platform pure-Rust Cohere Transcribe 2.0 Nano GGUF inference (runs in-process on macOS, iOS, Android, Windows, Linux, and WebAssembly).
    #[default]
    LocalCohereTranscribe,
    /// Legacy cross-platform open-source ONNX ASR model weights (e.g. SenseVoice-Small via `sherpa-onnx`).
    LocalOnnxModel,
    /// Cross-platform open-source Whisper GGML model weights via `whisper.cpp`.
    LocalWhisperModel,
    /// OpenAI-compatible `/v1/audio/transcriptions` endpoint (cloud or local server).
    OpenAiCompatible,
    /// Legacy OS speech variant retained only for config deserialization compatibility.
    BuiltInAppleSpeech,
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

/// Real-time lifecycle state of an interactive AI Voice Call session.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceCallState {
    /// No active voice call.
    #[default]
    Inactive,
    /// Initializing local open-source STT/TTS pipeline and microphone capture.
    Connecting,
    /// Actively capturing microphone audio and detecting speech via VAD.
    Listening,
    /// Running local open-source STT inference on the captured utterance.
    Transcribing,
    /// Waiting for the LLM to stream its first response tokens.
    Thinking,
    /// Streaming sentence-chunked open-source TTS audio playback aloud.
    Speaking,
    /// Microphone muted while call remains live.
    Muted,
    /// Recoverable local model or microphone error surfaced in the call UI.
    Error,
}

/// Configurable VAD silence endpointing responsiveness profile for Voice Call turns.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceEndpointingMode {
    /// Ultra-low-latency `280ms` endpointing for rapid back-and-forth voice calls.
    #[default]
    Turbo,
    /// Balanced `420ms` endpointing tolerating brief mid-thought pauses.
    Balanced,
    /// Relaxed `700ms` endpointing for slow or reflective dictation.
    Relaxed,
}

/// Pure-Rust acoustic feedback earcon cue kinds generated without external sound assets.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceEarconKind {
    /// Gentle ascending two-tone chime played when a voice call connects.
    CallConnected,
    /// Crisp soft single-tone pulse played when VAD finalizes user speech.
    SpeechEnded,
    /// Subtle warm descending tap played on instant barge-in interruption.
    BargeIn,
}

/// Active audio source driving live Voice Call orb telemetry (`Silent`, `Mic`, or `Tts`).
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceAudioMeterSource {
    /// No active microphone or TTS audio signal.
    #[default]
    Silent,
    /// Live user speech captured from the microphone.
    Mic,
    /// Live assistant speech played from Text-to-Speech output.
    Tts,
}
