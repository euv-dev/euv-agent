/// Persistent JSON filename under `~/.euv-agent/` storing voice engine configuration.
pub const VOICE_CONFIG_FILE_NAME: &str = "voice.json";

/// Relative parent directory under `~/.euv-agent/` storing local downloaded models.
pub const VOICE_MODELS_PARENT_DIR: &str = "models";

/// Relative subdirectory under `~/.euv-agent/models/` storing downloaded voice model weights.
pub const VOICE_MODELS_SUBDIR_NAME: &str = "voice";

/// Minimum supported TTS speech rate multiplier.
pub const VOICE_TTS_RATE_MIN: f32 = 0.5;

/// Maximum supported TTS speech rate multiplier.
pub const VOICE_TTS_RATE_MAX: f32 = 2.0;

/// Default TTS speech rate multiplier (`1.0x`).
pub const VOICE_TTS_RATE_DEFAULT: f32 = 1.0;

/// Built-in macOS Chinese offline TTS model identifier.
pub const VOICE_MODEL_ID_OS_TTS_ZH: &str = "builtin-os-tts-zh";

/// Built-in macOS English offline TTS model identifier.
pub const VOICE_MODEL_ID_OS_TTS_EN: &str = "builtin-os-tts-en";

/// Local neural Kokoro-82M TTS model identifier.
pub const VOICE_MODEL_ID_KOKORO_82M: &str = "local-kokoro-82m";

/// OpenAI-compatible `/v1/audio/speech` TTS model identifier.
pub const VOICE_MODEL_ID_API_TTS: &str = "api-openai-tts";

/// Built-in macOS on-device Apple Speech STT model identifier.
pub const VOICE_MODEL_ID_APPLE_STT: &str = "builtin-apple-stt";

/// Local Whisper Tiny GGML STT model identifier.
pub const VOICE_MODEL_ID_WHISPER_TINY: &str = "local-whisper-tiny";

/// Local Whisper Base GGML STT model identifier.
pub const VOICE_MODEL_ID_WHISPER_BASE: &str = "local-whisper-base";

/// Local Whisper Small GGML STT model identifier.
pub const VOICE_MODEL_ID_WHISPER_SMALL: &str = "local-whisper-small";

/// OpenAI-compatible `/v1/audio/transcriptions` STT model identifier.
pub const VOICE_MODEL_ID_API_STT: &str = "api-openai-whisper";

/// Default STT BCP-47 language tag.
pub const VOICE_DEFAULT_STT_LANGUAGE: &str = "zh-CN";

/// Default OpenAI-compatible TTS API model identifier.
pub const VOICE_DEFAULT_API_TTS_MODEL: &str = "tts-1";

/// Default OpenAI-compatible STT API model identifier.
pub const VOICE_DEFAULT_API_STT_MODEL: &str = "whisper-1";

/// Default OpenAI-compatible audio API base URL.
pub const VOICE_DEFAULT_API_BASE_URL: &str = "https://api.openai.com/v1";

/// Default macOS Chinese speech voice name.
pub const VOICE_DEFAULT_ZH_VOICE: &str = "Tingting";

/// Default macOS English speech voice name.
pub const VOICE_DEFAULT_EN_VOICE: &str = "Samantha";

pub(crate) const VOICE_KIND_LABEL_TTS: &str = "tts";

pub(crate) const VOICE_KIND_LABEL_STT: &str = "stt";

pub(crate) const VOICE_BACKEND_LABEL_BUILTIN_OS: &str = "builtin-os";

pub(crate) const VOICE_BACKEND_LABEL_LOCAL_NEURAL: &str = "local-neural";

pub(crate) const VOICE_BACKEND_LABEL_APPLE_SPEECH: &str = "builtin-apple-speech";

pub(crate) const VOICE_BACKEND_LABEL_LOCAL_WHISPER: &str = "local-whisper";

pub(crate) const VOICE_BACKEND_LABEL_OPENAI_COMPAT: &str = "openai-compatible";
