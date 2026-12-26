/// Wire identifier for loudspeaker audio output routing.
pub const AUDIO_ROUTE_WIRE_SPEAKER: &str = "speaker";

/// Wire identifier for handset earpiece audio output routing.
pub const AUDIO_ROUTE_WIRE_EARPIECE: &str = "earpiece";

/// Wire identifier for wired or USB headphones audio output routing.
pub const AUDIO_ROUTE_WIRE_HEADPHONES: &str = "headphones";

/// Wire identifier for Bluetooth audio output routing.
pub const AUDIO_ROUTE_WIRE_BLUETOOTH: &str = "bluetooth";

/// Non-blocking desktop audio route probe cache TTL in milliseconds (`3000ms`).
pub const AUDIO_ROUTE_PROBE_CACHE_TTL_MS: u64 = 3_000;

/// Default RFC 7578 multipart boundary prefix for `/v1/audio/transcriptions` requests.
pub const VOICE_MULTIPART_BOUNDARY_PREFIX: &str = "euv-agent-voice-boundary-";

/// Duration in milliseconds of the pure-Rust instant acoustic feedback earcon chime (`55ms`).
pub const VOICE_EARCON_DURATION_MS: u32 = 55;

/// Default PCM sample rate in Hz used for pure-Rust acoustic earcon chimes and raw PCM sinks (`22_050 Hz`).
pub const VOICE_DEFAULT_RAW_PCM_RATE: u32 = 22_050;

/// Center frequencies (Hz) for the 8 log-spaced voice formant bands driving real-time orb telemetry.
pub const VOICE_METER_BAND_CENTERS_HZ: [f32; 8] = [
    140.0, 260.0, 440.0, 740.0, 1_200.0, 2_000.0, 3_400.0, 5_600.0,
];

/// Number of parallel look-ahead TTS synthesis workers (`N+1` / `N+2` prefetch concurrency).
pub const VOICE_PARALLEL_SYNTH_WORKERS: usize = 2;

/// Minimum auto-tuned CPU worker threads passed to local ONNX and Whisper runners.
pub const VOICE_MIN_CPU_THREADS: usize = 2;

/// Maximum auto-tuned CPU worker threads passed to local ONNX and Whisper runners.
pub const VOICE_MAX_CPU_THREADS: usize = 8;

/// Maximum bytes sequentially prefetched into OS page cache per model file during call-start pre-warming (`8 MB`).
pub const VOICE_PREWARM_MAX_BYTES: usize = 8 * 1024 * 1024;

/// Recorder backend tag for cross-platform `ffmpeg` microphone capture.
pub const VOICE_RECORDER_KIND_FFMPEG: u8 = 0;

/// Recorder backend tag for `rec`/`sox`/`arecord` microphone capture requiring `SIGINT` shutdown.
pub const VOICE_RECORDER_KIND_SIGINT_WAV: u8 = 1;

/// Recorder backend tag for `sherpa-onnx-microphone-offline` direct microphone transcription.
pub const VOICE_RECORDER_KIND_SHERPA_MIC: u8 = 2;

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) const VOICE_TMP_EXT: &str = "tmp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_EXT: &str = "wav";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MP3_EXT: &str = "mp3";

pub(crate) const VOICE_LANG_AUTO: &str = "auto";

pub(crate) const VOICE_TAG_THINK_OPEN: &str = "<think>";

pub(crate) const VOICE_TAG_THINK_CLOSE: &str = "</think>";

pub(crate) const VOICE_FENCE_BACKTICK: &str = "```";

pub(crate) const VOICE_FENCE_TILDE: &str = "~~~";

pub(crate) const VOICE_HIDDEN_FENCE_LANGS: [&str; 4] =
    ["euv-ui", "euv_ui", "subagent", "agent-spawn"];

pub(crate) const VOICE_CODE_ONLY_FALLBACK_ZH: &str = "代码内容已展示在屏幕上。";

pub(crate) const VOICE_CODE_ONLY_FALLBACK_EN: &str = "Code snippet displayed on screen.";

pub(crate) const VOICE_URL_BREEZE2_MODEL: &str =
    "https://huggingface.co/MediaTek-Research/Breeze2-VITS-onnx/resolve/main/breeze2-vits.onnx";

pub(crate) const VOICE_FILE_BREEZE2_MODEL: &str = "breeze2-vits.onnx";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FILE_MATCHA_VOCODER: &str = "vocos-22khz-univ.onnx";
/// Hugging Face HTTPS download URL for Cohere Transcribe 2.0 Nano Q4_K_M GGUF weights.
pub(crate) const VOICE_URL_COHERE_NANO_Q4: &str = "https://huggingface.co/handy-computer/cohere-transcribe-2.0-nano-gguf/resolve/main/cohere-transcribe-2.0-nano-Q4_K_M.gguf";
/// Local GGUF weight filename for Cohere Transcribe 2.0 Nano Q4_K_M.
pub(crate) const VOICE_FILE_COHERE_NANO_Q4: &str = "cohere-transcribe-2.0-nano-Q4_K_M.gguf";
/// Hugging Face HTTPS download URL for Cohere Transcribe 2.0 Nano Q8_0 GGUF weights.
pub(crate) const VOICE_URL_COHERE_NANO_Q8: &str = "https://huggingface.co/handy-computer/cohere-transcribe-2.0-nano-gguf/resolve/main/cohere-transcribe-2.0-nano-Q8_0.gguf";
/// Local GGUF weight filename for Cohere Transcribe 2.0 Nano Q8_0.
pub(crate) const VOICE_FILE_COHERE_NANO_Q8: &str = "cohere-transcribe-2.0-nano-Q8_0.gguf";
pub(crate) const VOICE_URL_SENSEVOICE_SMALL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-sense-voice-zh-en-ja-ko-yue-2024-07-17.tar.bz2";

pub(crate) const VOICE_FILE_SENSEVOICE_SMALL: &str = "sensevoice-small.int8.onnx";

pub(crate) const VOICE_URL_WHISPER_TINY: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin";

pub(crate) const VOICE_FILE_WHISPER_TINY: &str = "ggml-tiny.bin";

pub(crate) const VOICE_OPENAI_DEFAULT_VOICE: &str = "alloy";

pub(crate) const VOICE_OPENAI_FORMAT_MP3: &str = "mp3";

pub(crate) const VOICE_OPENAI_FORMAT_WAV: &str = "wav";

pub(crate) const VOICE_JSON_FIELD_MODEL: &str = "model";

pub(crate) const VOICE_JSON_FIELD_INPUT: &str = "input";

pub(crate) const VOICE_JSON_FIELD_VOICE: &str = "voice";

pub(crate) const VOICE_JSON_FIELD_SPEED: &str = "speed";

pub(crate) const VOICE_JSON_FIELD_RESPONSE_FORMAT: &str = "response_format";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_JSON_FIELD_TEXT: &str = "text";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_OPENAI_SPEECH_PATH: &str = "/audio/speech";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_OPENAI_TRANSCRIPTIONS_PATH: &str = "/audio/transcriptions";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HEADER_CONTENT_TYPE: &str = "Content-Type";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HEADER_AUTHORIZATION: &str = "Authorization";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CONTENT_TYPE_JSON: &str = "application/json";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_LOCAL_NEURAL_TTS: &str = "Open-Source Local ONNX TTS";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_LOCAL_COHERE_STT: &str = "Built-in Cohere Transcribe 2.0 Nano";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_LOCAL_ONNX_STT: &str = "Open-Source Local ONNX STT";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_LOCAL_WHISPER: &str = "Open-Source Local Whisper GGML";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_OPENAI_TTS: &str = "OpenAI-Compatible /v1/audio/speech";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_OPENAI_STT: &str = "OpenAI-Compatible /v1/audio/transcriptions";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_OS_NATIVE_TTS: &str = "OS Native Speech";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_OS_NATIVE_FALLBACK: &str = "OS Native Speech (Fallback)";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_MOBILE_BRIDGE_TTS: &str = "Mobile Native Speech Bridge";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_MOBILE_BRIDGE_STT: &str = "Mobile Native Speech Recognition";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DOWNLOAD_WAIT_SLICE_MS: u64 = 50;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DOWNLOAD_WAIT_MAX_ITERS: u32 = 2_400;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_ASYNC_DISPATCH: &str = "Async Voice Synthesis";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MACOS_BASE_WPM: f32 = 180.0;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MACOS_MIN_WPM: u32 = 90;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MACOS_MAX_WPM: u32 = 360;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HTTP_TIMEOUT_SECS: u64 = 120;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_SHERPA_TTS: &str = "sherpa-onnx-offline-tts";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_SHERPA_STT: &str = "sherpa-onnx-offline";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_WHISPER_CLI: &str = "whisper-cli";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_WHISPER_CPP: &str = "whisper-cpp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_KOKORO_TTS: &str = "kokoro-tts";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_PIPER: &str = "piper";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_FFMPEG: &str = "ffmpeg";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_FFPLAY: &str = "ffplay";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_CMD_AFPLAY: &str = "afplay";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_CMD_SAY: &str = "say";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SAY_ARG_FILE_FORMAT: &str = "--file-format=WAVE";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SAY_ARG_DATA_FORMAT: &str = "--data-format=LEI16@22050";

/// Default macOS `say` voice for Japanese speech synthesis.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_DEFAULT_JA_VOICE: &str = "Kyoko";

/// Default macOS `say` voice for Korean speech synthesis.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_DEFAULT_KO_VOICE: &str = "Yuna";

/// Default macOS `say` voice for Russian speech synthesis.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_DEFAULT_RU_VOICE: &str = "Milena";

/// Default macOS `say` voice for Arabic speech synthesis.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_DEFAULT_AR_VOICE: &str = "Majed";

/// Normalized ISO-639-1 language tag for Mandarin Chinese speech detection.
pub(crate) const VOICE_LANG_TAG_ZH: &str = "zh";

/// Normalized ISO-639-1 language tag for English/Latin speech detection.
pub(crate) const VOICE_LANG_TAG_EN: &str = "en";

/// Normalized ISO-639-1 language tag for Japanese speech detection.
pub(crate) const VOICE_LANG_TAG_JA: &str = "ja";

/// Normalized ISO-639-1 language tag for Korean speech detection.
pub(crate) const VOICE_LANG_TAG_KO: &str = "ko";

/// Normalized ISO-639-1 language tag for Russian/Cyrillic speech detection.
pub(crate) const VOICE_LANG_TAG_RU: &str = "ru";

/// Normalized ISO-639-1 language tag for Arabic speech detection.
pub(crate) const VOICE_LANG_TAG_AR: &str = "ar";

/// Preferred physical microphone name keywords when selecting a macOS AVFoundation audio input.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_MIC_PREFERRED_KEYWORDS: [&str; 7] = [
    "macbook",
    "built-in",
    "microphone",
    "airpods",
    "headset",
    "usb",
    "external",
];

/// Virtual or loopback audio device name keywords deprioritized when selecting a macOS AVFoundation microphone.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_MIC_VIRTUAL_KEYWORDS: [&str; 9] = [
    "blackhole",
    "zoom",
    "teams",
    "loopback",
    "soundflower",
    "virtual",
    "background music",
    "iphone",
    "continuity",
];

/// Lowercase header identifying the macOS AVFoundation audio input section in `ffmpeg -list_devices` stderr.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_AVFOUNDATION_AUDIO_HDR: &str = "avfoundation audio devices";

/// Lowercase header identifying the macOS AVFoundation video input section in `ffmpeg -list_devices` stderr.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_AVFOUNDATION_VIDEO_HDR: &str = "avfoundation video devices";

/// Lowercase prefix identifying any macOS AVFoundation device section marker in `ffmpeg -list_devices` stderr.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_AVFOUNDATION_SECTION_PREFIX: &str = "avfoundation ";

/// Lowercase section suffix identifying a macOS AVFoundation device listing header.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_AVFOUNDATION_DEVICES_WORD: &str = "devices";

/// Lowercase `ffmpeg` error marker terminating the active AVFoundation audio device listing section.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_AVFOUNDATION_ERR_OPEN: &str = "error opening";

/// Lowercase `ffmpeg` stderr patterns indicating a macOS AVFoundation audio input selector should advance to the next candidate.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_AVFOUNDATION_RETRYABLE_PATTERNS: [&str; 6] = [
    "invalid audio device index",
    "error opening input",
    "input/output error",
    "device not found",
    "cannot open",
    "exited immediately",
];

/// Default macOS AVFoundation audio input selector used after probing confirms at least one audio device exists.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const VOICE_FFMPEG_INPUT_MACOS_DEFAULT: &str = ":default";

/// Maximum wait duration in milliseconds when probing capture devices with `ffmpeg -list_devices`.
#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "macos", target_os = "windows")
))]
pub(crate) const VOICE_FFMPEG_LIST_TIMEOUT_MS: u64 = 3_000;

/// Polling interval in milliseconds while awaiting `ffmpeg -list_devices` exit.
#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "macos", target_os = "windows")
))]
pub(crate) const VOICE_FFMPEG_LIST_POLL_MS: u64 = 15;

/// CLI flag passed to `ffmpeg` to suppress the startup version banner during device discovery.
#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "macos", target_os = "windows")
))]
pub(crate) const VOICE_FFMPEG_ARG_HIDE_BANNER: &str = "-hide_banner";

/// CLI flag passed to `ffmpeg` to enumerate OS capture devices.
#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "macos", target_os = "windows")
))]
pub(crate) const VOICE_FFMPEG_ARG_LIST_DEVICES: &str = "-list_devices";

/// Boolean value enabling `ffmpeg -list_devices`.
#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "macos", target_os = "windows")
))]
pub(crate) const VOICE_FFMPEG_VAL_TRUE: &str = "true";

/// Diagnostic returned when `ffmpeg -list_devices` hangs past [`VOICE_FFMPEG_LIST_TIMEOUT_MS`] on macOS.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const ERR_VOICE_MACOS_PROBE_TIMEOUT: &str = "ffmpeg avfoundation device probe timed out";

/// Actionable diagnostic returned when macOS exposes zero usable AVFoundation microphones or permission is denied.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const ERR_VOICE_MACOS_NO_MIC: &str = "No macOS microphone input detected. Connect a microphone and allow access in System Settings -> Privacy & Security -> Microphone.";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_CMD_ESPEAK_NG: &str = "espeak-ng";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_CMD_ESPEAK: &str = "espeak";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_CMD_SPD_SAY: &str = "spd-say";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_PS_ARG_NO_PROFILE: &str = "-NoProfile";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_PS_ARG_COMMAND: &str = "-Command";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_CMD_PAPLAY: &str = "paplay";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_CMD_APLAY: &str = "aplay";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_CMD_POWERSHELL: &str = "powershell";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DEFAULT_AUDIO_FILENAME: &str = "audio.wav";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TEMP_FILE_PREFIX: &str = "euv-agent-voice";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEM_NEURAL_TTS: &str = "neural-tts";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEM_API_TTS: &str = "api-tts";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEM_MIC: &str = "mic";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARG_MODEL: &str = "--model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARG_OUTPUT: &str = "--output";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARG_OUTPUT_FILE: &str = "--output_file";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_OUTPUT_FILENAME: &str = "--output-filename";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_KOKORO_MODEL: &str = "--kokoro-model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_MATCHA_MODEL: &str = "--matcha-acoustic-model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_SENSEVOICE_MODEL: &str = "--sense-voice-model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_TOKENS: &str = "--tokens";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_TOKENS_FILE: &str = "tokens.txt";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_NODISP: &str = "-nodisp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_AUTOEXIT: &str = "-autoexit";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_LOGLEVEL: &str = "-loglevel";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_OVERWRITE: &str = "-y";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_QUIET: &str = "quiet";

/// FFmpeg error-only loglevel value preserving actionable microphone failure diagnostics without noisy banners.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_ERROR: &str = "error";

/// Startup verification window in milliseconds after spawning a microphone recorder to catch immediate device/permission failures.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_RECORDER_STARTUP_VERIFY_MS: u64 = 120;

/// Maximum graceful exit wait in milliseconds after signaling a microphone recorder to finalize its WAV header.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_RECORDER_STOP_TIMEOUT_MS: u64 = 2500;

/// Maximum background CPU threads assigned to voice inference so physical cores remain free for smooth UI rendering.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_UI_SAFE_MAX_CPU_THREADS: usize = 4;

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_FFMPEG_FMT_MACOS: &str = "avfoundation";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_FFMPEG_FMT_LINUX: &str = "pulse";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_FFMPEG_INPUT_LINUX: &str = "default";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_FFMPEG_FMT_WIN: &str = "dshow";

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "macos", target_os = "linux", target_os = "windows"))
))]
pub(crate) const VOICE_FFMPEG_FMT_FALLBACK: &str = "pulse";

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "macos", target_os = "linux", target_os = "windows"))
))]
pub(crate) const VOICE_FFMPEG_INPUT_FALLBACK: &str = "default";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_RATE_16K: &str = "16000";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_CODEC_PCM16: &str = "pcm_s16le";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_SHERPA_MIC_OFFLINE: &str = "sherpa-onnx-microphone-offline";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_SHERPA_VAD_MIC_ASR: &str = "sherpa-onnx-vad-microphone-offline-asr";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_SOX: &str = "sox";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_REC: &str = "rec";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_CMD_ARECORD: &str = "arecord";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_CMD_PARECORD: &str = "parecord";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_CMD_KILL: &str = "kill";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_ARG_SIGINT: &str = "-INT";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SOX_ARG_ENCODING: &str = "signed-integer";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_LINUX_RAW_FORMAT: &str = "S16_LE";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_PARECORD_ARG_RAW: &str = "--raw";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_PARECORD_ARG_RATE: &str = "--rate=16000";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_PARECORD_ARG_CHANNELS: &str = "--channels=1";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_PARECORD_ARG_FORMAT: &str = "--format=s16le";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ALL_OPEN_RUNNERS: [&str; 10] = [
    VOICE_CMD_SHERPA_TTS,
    VOICE_CMD_SHERPA_STT,
    VOICE_CMD_SHERPA_MIC_OFFLINE,
    VOICE_CMD_SHERPA_VAD_MIC_ASR,
    VOICE_CMD_WHISPER_CLI,
    VOICE_CMD_WHISPER_CPP,
    VOICE_CMD_PIPER,
    VOICE_CMD_KOKORO_TTS,
    VOICE_CMD_FFMPEG,
    VOICE_CMD_SOX,
];

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_EMPTY_TEXT: &str = "text to synthesize must not be empty";

#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_VOICE_WASM_UNSUPPORTED: &str =
    "local native voice synthesis and recording are unavailable on wasm32";

pub(crate) const ERR_VOICE_MODEL_NOT_FOUND: &str = "voice model id not found in built-in catalog";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_AUDIO_MISSING: &str = "audio file for transcription does not exist";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_ALREADY_RECORDING: &str = "microphone recording is already active";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_NOT_RECORDING: &str = "no active microphone recording to stop";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_API_KEY_MISSING: &str =
    "OpenAI-compatible voice backend requires a non-empty api_key";

pub(crate) const ERR_VOICE_FFMPEG_MISSING: &str = "microphone capture requires `ffmpeg`, `sox`/`rec`, or `sherpa-onnx-microphone-offline` in ~/.euv-agent/bin/voice/, ~/.hermes/tools/, /opt/homebrew/bin, or PATH";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_NO_PLAYER: &str = "no audio player found (checked native WAV player `afplay`/`paplay`/`aplay`/PowerShell and `ffplay`)";

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
pub(crate) const ERR_VOICE_ANDROID_SELINUX_WX: &str = "local CLI voice runners are blocked by Android SELinux W^X policy; configure an OpenAI-compatible STT/TTS API key in Voice Studio or Settings for seamless Android voice";

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
pub(crate) const ERR_VOICE_ANDROID_MIC_UNAVAILABLE: &str = "Android microphone capture requires RECORD_AUDIO permission and native JNI audio bridge or an OpenAI-compatible transcription endpoint";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_INVALID_WAV_HEADER: &str =
    "synthesized wav payload has invalid RIFF/WAVE header";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_PIPER_UNAVAILABLE: &str =
    "persistent piper streaming daemon unavailable for active TTS model";

pub(crate) const VOICE_CALL_HINT_READY: &str =
    "Open-source local STT & TTS ready — speak naturally.";

pub(crate) const VOICE_CALL_HINT_MISSING_MODELS: &str = "Download local open-source STT/TTS weights (~/.euv-agent/models/voice/) to enable offline voice call.";

pub(crate) const VOICE_CALL_HINT_MUTED: &str = "Microphone muted.";

pub(crate) const VOICE_CALL_HINT_TRANSCRIBING: &str = "Transcribing locally...";

pub(crate) const VOICE_CALL_HINT_THINKING: &str = "Waiting for model response...";

pub(crate) const VOICE_CALL_HINT_SPEAKING: &str = "Streaming open-source TTS aloud...";

pub(crate) const VOICE_CALL_HINT_INTERRUPTED: &str = "Interrupted AI speech — listening.";

pub(crate) const VOICE_CALL_HINT_BARGE_IN: &str = "Auto barge-in detected — listening.";

pub(crate) const VOICE_VAD_DEFAULT_SAMPLE_RATE: u32 = 16_000;

pub(crate) const VOICE_VAD_MIN_CJK_SENTENCE_CHARS: usize = 6;

pub(crate) const VOICE_VAD_NOISE_FLOOR_INIT: f32 = 0.005;

pub(crate) const VOICE_VAD_NOISE_FLOOR_ALPHA: f32 = 0.06;

pub(crate) const VOICE_VAD_NOISE_FLOOR_MIN: f32 = 0.001;

pub(crate) const VOICE_VAD_NOISE_FLOOR_MAX: f32 = 0.08;

pub(crate) const VOICE_VAD_ONSET_FLOOR_MULT: f32 = 2.8;

pub(crate) const VOICE_VAD_RELEASE_FLOOR_MULT: f32 = 1.8;

pub(crate) const VOICE_VAD_BARGE_IN_FLOOR_MULT: f32 = 1.45;

pub(crate) const VOICE_VAD_BARGE_IN_MIN_RMS: f32 = 0.065;

pub(crate) const VOICE_VAD_CLICK_CREST_MIN: f32 = 7.5;

pub(crate) const VOICE_VAD_CLICK_ZCR_MIN: f32 = 0.55;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_EARCON_AMPLITUDE: f32 = 0.18;

pub(crate) const VOICE_URL_PREFIX_HTTPS: &str = "https://";

pub(crate) const VOICE_URL_PREFIX_HTTP: &str = "http://";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_RIFF_MAGIC: &[u8; 4] = b"RIFF";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_WAVE_MAGIC: &[u8; 4] = b"WAVE";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_FMT_MAGIC: &[u8; 4] = b"fmt ";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_DATA_MAGIC: &[u8; 4] = b"data";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CALL_WORKER_POLL_MS: u64 = 12;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_FFLAGS: &str = "-fflags";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_VAL_NOBUFFER: &str = "nobuffer";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_FLAGS: &str = "-flags";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_VAL_LOW_DELAY: &str = "low_delay";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_PROBESIZE: &str = "-probesize";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_VAL_PROBESIZE: &str = "32";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_ARG_ANALYZEDURATION: &str = "-analyzeduration";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_VAL_ZERO: &str = "0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_VAL_S16LE: &str = "s16le";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FFMPEG_VAL_PIPE1: &str = "pipe:1";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_NUM_THREADS: &str = "--num-threads";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WHISPER_ARG_BEAM_SIZE: &str = "--beam-size";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WHISPER_ARG_BEST_OF: &str = "--best-of";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WHISPER_ARG_NO_TIMESTAMPS: &str = "--no-timestamps";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PIPER_ARG_OUTPUT_RAW: &str = "--output-raw";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PIPER_ARG_LENGTH_SCALE: &str = "--length_scale";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ENV_OMP_NUM_THREADS: &str = "OMP_NUM_THREADS";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ENV_ORT_NUM_THREADS: &str = "ONNXRUNTIME_NUM_THREADS";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PIPER_PUMP_BUF_BYTES: usize = 4_096;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_KOKORO_VOICES: &str = "--kokoro-voices";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_KOKORO_TOKENS: &str = "--kokoro-tokens";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_KOKORO_DATA_DIR: &str = "--kokoro-data-dir";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_KOKORO_LEXICON: &str = "--kokoro-lexicon";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_KOKORO_DICT_DIR: &str = "--kokoro-dict-dir";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_KOKORO_LENGTH_SCALE: &str = "--kokoro-length-scale";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_VITS_MODEL: &str = "--vits-model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_VITS_TOKENS: &str = "--vits-tokens";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_VITS_DATA_DIR: &str = "--vits-data-dir";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_VITS_LEXICON: &str = "--vits-lexicon";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_VITS_DICT_DIR: &str = "--vits-dict-dir";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_VITS_LENGTH_SCALE: &str = "--vits-length-scale";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_MATCHA_VOCODER: &str = "--matcha-vocoder";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_MATCHA_TOKENS: &str = "--matcha-tokens";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_MATCHA_LEXICON: &str = "--matcha-lexicon";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_MATCHA_DATA_DIR: &str = "--matcha-data-dir";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_MATCHA_DICT_DIR: &str = "--matcha-dict-dir";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_MATCHA_LENGTH_SCALE: &str = "--matcha-length-scale";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_SENSEVOICE_ITN: &str = "--sense-voice-use-itn=1";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_SENSEVOICE_LANG: &str = "--sense-voice-language";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_VOICES_BIN: &str = "voices.bin";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_ESPEAK_DATA: &str = "espeak-ng-data";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_LEXICON_TXT: &str = "lexicon.txt";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_LEXICON_US_EN: &str = "lexicon-us-en.txt";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_LEXICON_ZH: &str = "lexicon-zh.txt";

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
pub(crate) const ERR_VOICE_ANDROID_AUDIO_PLAYBACK: &str =
    "synthesized audio WAV ready; native Android audio playback requires JNI AudioTrack hook";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SUBDIR_LIB: &str = "lib";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_ARG_SID: &str = "--sid";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_VOICE_XIAOBEI: &str = "zf_xiaobei";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_VOICE_XIAONI: &str = "zf_xiaoni";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_VOICE_XIAOXIAO: &str = "zf_xiaoxiao";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_VOICE_XIAOYI: &str = "zf_xiaoyi";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_SID_XIAOBEI: i32 = 45;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_SID_XIAONI: i32 = 46;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_SID_XIAOXIAO: i32 = 47;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_KOKORO_SID_XIAOYI: i32 = 48;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_WARM_SHERPA_CAPI: &str = "Warm In-Process Sherpa-ONNX C-API";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_SHERPA_CAPI_LIB_NAMES: [&str; 1] = ["libsherpa-onnx-c-api.dylib"];

#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "linux", target_os = "android")
))]
pub(crate) const VOICE_SHERPA_CAPI_LIB_NAMES: [&str; 1] = ["libsherpa-onnx-c-api.so"];

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_SHERPA_CAPI_LIB_NAMES: [&str; 2] =
    ["sherpa-onnx-c-api.dll", "libsherpa-onnx-c-api.dll"];

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(
        target_os = "macos",
        target_os = "linux",
        target_os = "android",
        target_os = "windows"
    ))
))]
pub(crate) const VOICE_SHERPA_CAPI_LIB_NAMES: [&str; 1] = ["libsherpa-onnx-c-api.so"];

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TTS_EDGE_FADE_SAMPLES: usize = 144;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TTS_TRAILING_PAD_SAMPLES: usize = 2_400;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PCM_NORM_MIN_PEAK: f32 = 0.002;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PCM_NORM_TRIGGER_PEAK: f32 = 0.45;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PCM_NORM_TARGET_PEAK: f32 = 0.78;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PCM_NORM_MAX_GAIN: f32 = 12.0;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TW_DIGITS: [char; 10] =
    ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TW_DECIMAL_CHAR: char = '點';

pub(crate) const AUDIO_ROUTE_BLUETOOTH_KEYWORDS: [&str; 10] = [
    "bluetooth",
    "airpods",
    "a2dp",
    "sco",
    "ble",
    "galaxy buds",
    "pixel buds",
    "freebuds",
    "beats",
    "sony wh",
];

pub(crate) const AUDIO_ROUTE_HEADPHONES_KEYWORDS: [&str; 9] = [
    "headphone",
    "headset",
    "earpods",
    "external headphones",
    "wired",
    "usb audio",
    "usb_audio",
    "usb-c",
    "line out",
];

pub(crate) const AUDIO_ROUTE_EARPIECE_KEYWORDS: [&str; 3] = ["earpiece", "receiver", "handset"];

#[cfg(target_os = "macos")]
pub(crate) const VOICE_CMD_SYSTEM_PROFILER: &str = "system_profiler";

#[cfg(target_os = "macos")]
pub(crate) const VOICE_ARG_SPAUDIO_DATA_TYPE: &str = "SPAudioDataType";

#[cfg(target_os = "macos")]
pub(crate) const VOICE_MACOS_DEFAULT_OUTPUT_MARKER: &str = "default output device: yes";

#[cfg(target_os = "macos")]
pub(crate) const VOICE_MACOS_TRANSPORT_BLUETOOTH: &str = "transport: bluetooth";

#[cfg(target_os = "linux")]
pub(crate) const VOICE_CMD_PACTL: &str = "pactl";

#[cfg(target_os = "linux")]
pub(crate) const VOICE_ARG_GET_DEFAULT_SINK: &str = "get-default-sink";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_EMPTY_AUDIO_FILE: &str =
    "audio playback skipped because target audio file is missing or empty";

#[cfg(all(not(target_arch = "wasm32"), target_os = "ios"))]
pub(crate) const ERR_VOICE_IOS_AUDIO_PLAYBACK: &str = "iOS audio playback requires AVAudioPlayer/AVSpeechSynthesizer native bridge hook; register via register_native_voice_bridge_hooks or use OpenAI-compatible API";

#[cfg(all(not(target_arch = "wasm32"), target_os = "ios"))]
pub(crate) const ERR_VOICE_IOS_MIC_UNAVAILABLE: &str = "iOS microphone capture requires AVAudioEngine native bridge hook and NSMicrophoneUsageDescription permission";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_OS_TTS_UNAVAILABLE: &str = "OS native speech synthesis is unavailable on this platform; configure an OpenAI-compatible TTS API key or install local ONNX TTS weights";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_METER_SLICE_MS: u64 = 20;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEM_OS_TTS: &str = "os-tts";

pub(crate) const VOICE_METER_SOURCE_SILENT: u8 = 0;

pub(crate) const VOICE_METER_SOURCE_MIC: u8 = 1;

pub(crate) const VOICE_METER_SOURCE_TTS: u8 = 2;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_AUTO_TAG_LOWER: &str = "auto";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ENV_NATIVE_LIB_DIR: &str = "EUV_AGENT_NATIVE_LIB_DIR";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BACKEND_LOCAL_SHERPA_CAPI_STT: &str =
    "sherpa-onnx-c-api (In-Process SenseVoice ONNX)";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_CREATE_OFFLINE_RECOGNIZER: &[u8] =
    b"SherpaOnnxCreateOfflineRecognizer\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_DESTROY_OFFLINE_RECOGNIZER: &[u8] =
    b"SherpaOnnxDestroyOfflineRecognizer\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_CREATE_OFFLINE_STREAM: &[u8] = b"SherpaOnnxCreateOfflineStream\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_DESTROY_OFFLINE_STREAM: &[u8] = b"SherpaOnnxDestroyOfflineStream\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_ACCEPT_WAVEFORM_OFFLINE: &[u8] = b"SherpaOnnxAcceptWaveformOffline\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_DECODE_OFFLINE_STREAM: &[u8] = b"SherpaOnnxDecodeOfflineStream\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_GET_OFFLINE_STREAM_RESULT: &[u8] = b"SherpaOnnxGetOfflineStreamResult\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_DESTROY_OFFLINE_RESULT: &[u8] =
    b"SherpaOnnxDestroyOfflineRecognizerResult\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEPFUN_HOST: &str = "api.stepfun.com";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STEPFUN_ASR_MODEL: &str = "step-asr";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CANONICAL_V1_SUFFIX: &str = "/v1";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HTTP_404_MARKER: &str = "HTTP 404";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HTTP_400_MARKER: &str = "HTTP 400";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_FMT_CHUNK: &[u8; 4] = b"fmt ";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_DATA_CHUNK: &[u8; 4] = b"data";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_WAV_INVALID: &str =
    "audio file is not a valid PCM16 RIFF/WAVE stream for in-process STT";

/// Lowercase header identifying the Windows DirectShow audio device section in `ffmpeg -list_devices` output.
#[cfg(any(test, target_os = "windows"))]
pub(crate) const VOICE_DSHOW_AUDIO_HDR: &str = "directshow audio devices";

/// Lowercase header identifying the Windows DirectShow video device section in `ffmpeg -list_devices` output.
#[cfg(any(test, target_os = "windows"))]
pub(crate) const VOICE_DSHOW_VIDEO_HDR: &str = "directshow video devices";

/// Lowercase inline tag identifying audio capture endpoints in newer `ffmpeg -f dshow -list_devices` listings.
#[cfg(any(test, target_os = "windows"))]
pub(crate) const VOICE_DSHOW_AUDIO_TAG: &str = "(audio)";

/// DirectShow input prefix prepended to enumerated Windows microphone device names.
#[cfg(any(test, target_os = "windows"))]
pub(crate) const VOICE_DSHOW_INPUT_PREFIX: &str = "audio=";

/// Dummy input argument passed to `ffmpeg -f dshow -list_devices true -i dummy` on Windows.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_DSHOW_DUMMY_INPUT: &str = "dummy";

/// Actionable diagnostic returned when Windows DirectShow enumerates zero live microphones.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const ERR_VOICE_WINDOWS_NO_MIC: &str = "no Windows DirectShow microphone input found (check Windows microphone privacy settings and connected audio input)";

/// Poll interval in milliseconds while monitoring native mobile TTS playback during Voice Call.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_NATIVE_TTS_POLL_MS: u64 = 40;

/// PowerShell query listing active Windows audio endpoints to classify Bluetooth or wired headset output routing.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_PS_DEFAULT_AUDIO_PROBE: &str = "Get-PnpDevice -Class AudioEndpoint -Status OK -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FriendlyName";

/// Diagnostic returned when live native PCM microphone capture is requested without a registered host hook.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_NATIVE_PCM_HOOK_MISSING: &str =
    "native live microphone PCM capture hook is not registered on this host";

/// Android SpeechRecognizer speech-timeout diagnostic marker suppressed as transient during live calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ERR_ANDROID_SPEECH_TIMEOUT: &str = "error code 6";

/// Android SpeechRecognizer no-match diagnostic marker suppressed as transient during live calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ERR_ANDROID_NO_MATCH: &str = "error code 7";

/// Android SpeechRecognizer recognizer-busy diagnostic marker suppressed as transient during live calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ERR_ANDROID_BUSY: &str = "error code 8";

/// Generic live STT timeout diagnostic marker suppressed as transient during live calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ERR_TIMED_OUT: &str = "timed out";
