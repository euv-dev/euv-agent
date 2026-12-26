/// Persistent JSON filename under `~/.euv-agent/` storing voice engine configuration.
pub const VOICE_CONFIG_FILE_NAME: &str = "voice.json";

/// Relative parent directory under `~/.euv-agent/` storing local downloaded models.
pub const VOICE_MODELS_PARENT_DIR: &str = "models";

/// Relative parent directory under `~/.euv-agent/` storing portable open-source voice runners.
pub const VOICE_BIN_PARENT_DIR: &str = "bin";

/// Relative subdirectory under `~/.euv-agent/models/` and `~/.euv-agent/bin/` for voice assets.
pub const VOICE_MODELS_SUBDIR_NAME: &str = "voice";

/// Minimum supported TTS speech rate multiplier.
pub const VOICE_TTS_RATE_MIN: f32 = 0.5;

/// Maximum supported TTS speech rate multiplier.
pub const VOICE_TTS_RATE_MAX: f32 = 2.0;

/// Default TTS speech rate multiplier (`1.0x`).
pub const VOICE_TTS_RATE_DEFAULT: f32 = 1.0;

/// Default cross-platform open-source TTS model: MediaTek Breeze2 Taiwanese female Mandarin ONNX (`zh-TW`, distilled from BreezyVoice).
pub const VOICE_MODEL_ID_BREEZE2_TW: &str = "breeze2-vits-zh-tw";

/// Open-source bilingual TTS model: Kokoro-82M v1.0 Multi-Lang ONNX (Apache-2.0).
pub const VOICE_MODEL_ID_KOKORO_V1: &str = "kokoro-v1.0-multi";

/// Open-source lightweight Chinese Piper ONNX TTS model (`zh_CN-huayan-medium`, MIT).
pub const VOICE_MODEL_ID_PIPER_ZH: &str = "piper-zh-huayan";

/// Open-source lightweight English Piper ONNX TTS model (`en_US-lessac-medium`, MIT).
pub const VOICE_MODEL_ID_PIPER_EN: &str = "piper-en-lessac";

/// Open-source Matcha-Icefall Chinese+English ONNX TTS model via `sherpa-onnx` (Apache-2.0).
pub const VOICE_MODEL_ID_MATCHA_ZH_EN: &str = "matcha-zh-en";

/// Instant zero-download Browser / OS native Text-to-Speech model identifier (`speechSynthesis` / `say` / SAPI / `espeak-ng`).
pub const VOICE_MODEL_ID_SYSTEM_NATIVE: &str = "system-native-tts";

/// OpenAI-compatible `/v1/audio/speech` TTS model identifier (cloud or self-hosted server).
pub const VOICE_MODEL_ID_API_TTS: &str = "api-openai-tts";

/// Default built-in cross-platform STT model: Cohere Transcribe 2.0 Nano Q4_K_M GGUF (Apache-2.0, 14 languages, pure-Rust in-process engine).
pub const VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO: &str = "cohere-transcribe-2.0-nano";

/// High-precision built-in cross-platform STT model: Cohere Transcribe 2.0 Nano Q8_0 GGUF (Apache-2.0, 14 languages, pure-Rust in-process engine).
pub const VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO_Q8: &str = "cohere-transcribe-2.0-nano-q8";

/// Legacy open-source STT model: FunASR SenseVoice-Small int8 ONNX (automatically migrated to built-in Cohere Transcribe 2.0 Nano).
pub const VOICE_MODEL_ID_SENSEVOICE_SMALL: &str = "sensevoice-small-onnx";

/// Open-source OpenAI Whisper Tiny 75 MB GGML STT model via `whisper.cpp` (MIT).
pub const VOICE_MODEL_ID_WHISPER_TINY: &str = "whisper-tiny-ggml";

/// Open-source OpenAI Whisper Base 142 MB GGML STT model via `whisper.cpp` (MIT).
pub const VOICE_MODEL_ID_WHISPER_BASE: &str = "whisper-base-ggml";

/// Open-source OpenAI Whisper Small 466 MB GGML STT model via `whisper.cpp` (MIT).
pub const VOICE_MODEL_ID_WHISPER_SMALL: &str = "whisper-small-ggml";

/// OpenAI-compatible `/v1/audio/transcriptions` STT model identifier (cloud or self-hosted server).
pub const VOICE_MODEL_ID_API_STT: &str = "api-openai-whisper";

/// Legacy macOS Chinese OS TTS identifier retained solely for automatic migration to open-source local models.
pub const VOICE_MODEL_ID_OS_TTS_ZH: &str = "builtin-os-tts-zh";

/// Legacy macOS English OS TTS identifier retained solely for automatic migration to open-source local models.
pub const VOICE_MODEL_ID_OS_TTS_EN: &str = "builtin-os-tts-en";

/// Legacy Kokoro-82M identifier retained solely for automatic migration to `kokoro-v1.0-multi`.
pub const VOICE_MODEL_ID_KOKORO_82M: &str = "local-kokoro-82m";

/// Legacy macOS Apple Speech STT identifier retained solely for automatic migration to `sensevoice-small-onnx`.
pub const VOICE_MODEL_ID_APPLE_STT: &str = "builtin-apple-stt";

/// Default STT BCP-47 language tag.
pub const VOICE_DEFAULT_STT_LANGUAGE: &str = "zh-CN";

/// Default OpenAI-compatible TTS API model identifier.
pub const VOICE_DEFAULT_API_TTS_MODEL: &str = "tts-1";

/// Default OpenAI-compatible STT API model identifier.
pub const VOICE_DEFAULT_API_STT_MODEL: &str = "whisper-1";

/// Default OpenAI-compatible audio API base URL.
pub const VOICE_DEFAULT_API_BASE_URL: &str = "https://api.openai.com/v1";

/// Default Taiwanese female Mandarin voice identifier for Breeze2 (`zh-TW`).
pub const VOICE_DEFAULT_TW_VOICE: &str = "breeze2-tw-female";

/// Default Chinese speech voice name for legacy/API compatibility.
pub const VOICE_DEFAULT_ZH_VOICE: &str = "Tingting";

/// Default English speech voice name for legacy/API compatibility.
pub const VOICE_DEFAULT_EN_VOICE: &str = "Samantha";

/// Number of real-time audio spectrum bars rendered in the custom GPU Voice Call overlay.
pub const VOICE_CALL_WAVEFORM_BARS: usize = 24;

/// Number of log-spaced audio meter frequency bands published for 60fps Voice Call orb animation.
pub const VOICE_AUDIO_METER_BANDS: usize = 8;

/// Default silence timeout in milliseconds before VAD concludes an utterance.
pub const VOICE_VAD_DEFAULT_SILENCE_MS: u64 = 280;

/// Ultra-fast Turbo VAD endpointing silence timeout in milliseconds (`280ms`).
pub const VOICE_ENDPOINTING_TURBO_MS: u64 = 280;

/// Balanced VAD endpointing silence timeout in milliseconds (`420ms`).
pub const VOICE_ENDPOINTING_BALANCED_MS: u64 = 420;

/// Relaxed VAD endpointing silence timeout in milliseconds (`700ms`).
pub const VOICE_ENDPOINTING_RELAXED_MS: u64 = 700;

/// Number of 20 ms audio frames preserved in the VAD pre-roll ring buffer (`200ms`).
pub const VOICE_VAD_PRE_ROLL_FRAMES: usize = 10;

/// Consecutive loud speech frames required to trigger automatic full-duplex voice barge-in.
pub const VOICE_VAD_BARGE_IN_FRAMES: u8 = 3;

/// Default normalized RMS energy threshold (`0.0..=1.0`) for VAD speech onset detection.
pub const VOICE_VAD_DEFAULT_THRESHOLD: f32 = 0.025;

/// Minimum character length before splitting a streaming LLM reply on sentence punctuation.
pub const VOICE_STREAM_MIN_SENTENCE_CHARS: usize = 8;

/// Minimum CJK characters before flushing the opening voice-call clause on a micro-pause.
pub const VOICE_CALL_FIRST_CLAUSE_MIN_CJK: usize = 6;

/// Minimum ASCII characters before flushing the opening voice-call clause on a micro-pause.
pub const VOICE_CALL_FIRST_CLAUSE_MIN_ASCII: usize = 14;

/// Minimum whitespace-separated words before flushing the opening voice-call clause on a micro-pause.
pub const VOICE_CALL_FIRST_CLAUSE_MIN_WORDS: usize = 3;

/// Maximum characters buffered before force-breaking the opening voice-call clause on a safe boundary.
pub const VOICE_CALL_FIRST_CLAUSE_MAX_CHARS: usize = 24;

/// Minimum characters before splitting continuation clauses on soft punctuation (`，`, `,`, `；`, `;`).
pub const VOICE_CALL_CONT_MIN_CHARS: usize = 18;

/// Maximum characters buffered in continuation mode before force-breaking on a safe boundary.
pub const VOICE_CALL_CONT_MAX_CHARS: usize = 96;

/// Maximum normalized character length eligible for RAM LRU phrase synthesis caching.
pub const VOICE_PHRASE_CACHE_MAX_CHARS: usize = 24;

/// Maximum entries retained in the in-memory LRU phrase synthesis audio cache.
pub const VOICE_PHRASE_CACHE_CAPACITY: usize = 64;

/// Pipeline mode telemetry badge when a persistent streaming TTS daemon + raw PCM sink is active.
pub const VOICE_PIPELINE_LABEL_PERSISTENT: &str = "Persistent Stream";

/// Pipeline mode telemetry badge when the 2-worker parallel look-ahead prefetch pool is active.
pub const VOICE_PIPELINE_LABEL_PREFETCH: &str = "Parallel Prefetch";

/// Pipeline mode telemetry badge when OpenAI-compatible streaming synthesis is active.
pub const VOICE_PIPELINE_LABEL_API: &str = "Cloud API Stream";

pub(crate) const VOICE_ENDPOINTING_LABEL_TURBO: &str = "turbo";
pub(crate) const VOICE_ENDPOINTING_LABEL_BALANCED: &str = "balanced";
pub(crate) const VOICE_ENDPOINTING_LABEL_RELAXED: &str = "relaxed";
pub(crate) const VOICE_ENDPOINTING_DISPLAY_TURBO: &str = "Turbo";
pub(crate) const VOICE_ENDPOINTING_DISPLAY_BALANCED: &str = "Balanced";
pub(crate) const VOICE_ENDPOINTING_DISPLAY_RELAXED: &str = "Relaxed";
pub(crate) const VOICE_LEGACY_WHISPER_TINY: &str = "local-whisper-tiny";
pub(crate) const VOICE_LEGACY_WHISPER_BASE: &str = "local-whisper-base";
pub(crate) const VOICE_LEGACY_WHISPER_SMALL: &str = "local-whisper-small";
pub(crate) const VOICE_KIND_LABEL_TTS: &str = "tts";
pub(crate) const VOICE_KIND_LABEL_STT: &str = "stt";
pub(crate) const VOICE_BACKEND_LABEL_BUILTIN_OS: &str = "builtin-os";
pub(crate) const VOICE_BACKEND_LABEL_LOCAL_NEURAL: &str = "local-neural";
pub(crate) const VOICE_BACKEND_LABEL_APPLE_SPEECH: &str = "builtin-apple-speech";
pub(crate) const VOICE_BACKEND_LABEL_LOCAL_COHERE: &str = "local-cohere-transcribe";
pub(crate) const VOICE_BACKEND_LABEL_LOCAL_ONNX: &str = "local-onnx";
pub(crate) const VOICE_BACKEND_LABEL_LOCAL_WHISPER: &str = "local-whisper";
pub(crate) const VOICE_BACKEND_LABEL_OPENAI_COMPAT: &str = "openai-compatible";
pub(crate) const VOICE_CALL_STATE_INACTIVE: &str = "inactive";
pub(crate) const VOICE_CALL_STATE_CONNECTING: &str = "connecting";
pub(crate) const VOICE_CALL_STATE_LISTENING: &str = "listening";
pub(crate) const VOICE_CALL_STATE_TRANSCRIBING: &str = "transcribing";
pub(crate) const VOICE_CALL_STATE_THINKING: &str = "thinking";
pub(crate) const VOICE_CALL_STATE_SPEAKING: &str = "speaking";
pub(crate) const VOICE_CALL_STATE_MUTED: &str = "muted";
pub(crate) const VOICE_CALL_STATE_ERROR: &str = "error";
pub(crate) const VOICE_CALL_DISPLAY_INACTIVE: &str = "Ended";
pub(crate) const VOICE_CALL_DISPLAY_CONNECTING: &str = "Connecting";
pub(crate) const VOICE_CALL_DISPLAY_LISTENING: &str = "Listening";
pub(crate) const VOICE_CALL_DISPLAY_TRANSCRIBING: &str = "Transcribing";
pub(crate) const VOICE_CALL_DISPLAY_THINKING: &str = "Thinking";
pub(crate) const VOICE_CALL_DISPLAY_SPEAKING: &str = "Speaking";
pub(crate) const VOICE_CALL_DISPLAY_MUTED: &str = "Muted";
pub(crate) const VOICE_CALL_DISPLAY_ERROR: &str = "Error";
