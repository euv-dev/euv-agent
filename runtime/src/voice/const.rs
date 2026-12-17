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

/// Portable open-source sherpa-onnx runtime archive URL for Apple Silicon macOS (`arm64`).
pub const VOICE_RUNTIME_URL_MACOS_ARM64: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.11.3/sherpa-onnx-v1.11.3-osx-universal2-shared.tar.bz2";

/// Portable open-source sherpa-onnx runtime archive URL for Intel macOS (`x86_64`).
pub const VOICE_RUNTIME_URL_MACOS_X64: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.11.3/sherpa-onnx-v1.11.3-osx-universal2-shared.tar.bz2";

/// Portable open-source sherpa-onnx runtime archive URL for Linux `x86_64`.
pub const VOICE_RUNTIME_URL_LINUX_X64: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.11.3/sherpa-onnx-v1.11.3-linux-x64-shared.tar.bz2";

/// Portable open-source sherpa-onnx runtime archive URL for Linux `aarch64`.
pub const VOICE_RUNTIME_URL_LINUX_ARM64: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.11.3/sherpa-onnx-v1.11.3-linux-aarch64-shared-cpu.tar.bz2";

/// Portable open-source sherpa-onnx runtime archive URL for Windows `x86_64`.
pub const VOICE_RUNTIME_URL_WINDOWS_X64: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/v1.11.3/sherpa-onnx-v1.11.3-win-x64-shared.tar.bz2";

/// Maximum HTTP redirects followed while downloading open-source voice models and portable runners.
pub const VOICE_MAX_REDIRECTS: usize = 10;

/// Chunk size in bytes for HTTP `Range` streaming downloads (`8 MiB`), staying well under `http-request`'s 64 MiB single-response cap.
pub const VOICE_RANGE_CHUNK_BYTES: u64 = 8 * 1024 * 1024;

/// Number of concurrent HTTP `Range` worker threads used for parallel resumable downloads.
pub const VOICE_DOWNLOAD_PARALLEL_WORKERS: usize = 4;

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

/// Maximum recursion depth when discovering portable voice runner binaries inside `~/.euv-agent/bin/voice/` and `~/.hermes/tools/`.
pub const VOICE_RUNNER_SEARCH_MAX_DEPTH: usize = 3;

/// Recorder backend tag for cross-platform `ffmpeg` microphone capture.
pub const VOICE_RECORDER_KIND_FFMPEG: u8 = 0;

/// Recorder backend tag for `rec`/`sox`/`arecord` microphone capture requiring `SIGINT` shutdown.
pub const VOICE_RECORDER_KIND_SIGINT_WAV: u8 = 1;

/// Recorder backend tag for `sherpa-onnx-microphone-offline` direct microphone transcription.
pub const VOICE_RECORDER_KIND_SHERPA_MIC: u8 = 2;

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) const VOICE_TMP_EXT: &str = "tmp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PART_EXT: &str = "part";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PART_MANIFEST_EXT: &str = "part.json";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WAV_EXT: &str = "wav";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MP3_EXT: &str = "mp3";
pub(crate) const VOICE_LANG_ZH_CN: &str = "zh-CN";
pub(crate) const VOICE_LANG_ZH_TW: &str = "zh-TW";
pub(crate) const VOICE_LANG_EN_US: &str = "en-US";
pub(crate) const VOICE_LANG_JA_JP: &str = "ja-JP";
pub(crate) const VOICE_LANG_YUE: &str = "yue";
pub(crate) const VOICE_LANG_AUTO: &str = "auto";
pub(crate) const VOICE_TAG_THINK_OPEN: &str = "<think>";
pub(crate) const VOICE_TAG_THINK_CLOSE: &str = "</think>";
pub(crate) const VOICE_FENCE_BACKTICK: &str = "```";
pub(crate) const VOICE_FENCE_TILDE: &str = "~~~";
pub(crate) const VOICE_HIDDEN_FENCE_LANGS: [&str; 4] =
    ["euv-ui", "euv_ui", "subagent", "agent-spawn"];
pub(crate) const VOICE_CODE_ONLY_FALLBACK_ZH: &str = "代码内容已展示在屏幕上。";
pub(crate) const VOICE_CODE_ONLY_FALLBACK_EN: &str = "Code snippet displayed on screen.";
pub(crate) const VOICE_SIZE_CLOUD_API: &str = "Cloud API";
pub(crate) const VOICE_SIZE_SYSTEM_NATIVE: &str = "Built-in";
pub(crate) const VOICE_SIZE_BREEZE2_TW: &str = "118 MB";
pub(crate) const VOICE_SIZE_KOKORO_V1: &str = "326 MB";
pub(crate) const VOICE_SIZE_PIPER_ZH: &str = "63 MB";
pub(crate) const VOICE_SIZE_PIPER_EN: &str = "63 MB";
pub(crate) const VOICE_SIZE_MATCHA_ZH_EN: &str = "88 MB";
pub(crate) const VOICE_SIZE_SENSEVOICE_SMALL: &str = "228 MB";
pub(crate) const VOICE_SIZE_WHISPER_TINY: &str = "75 MB";
pub(crate) const VOICE_SIZE_WHISPER_BASE: &str = "142 MB";
pub(crate) const VOICE_SIZE_WHISPER_SMALL: &str = "466 MB";
pub(crate) const VOICE_NAME_BREEZE2_TW: &str = "Breeze2 Taiwan Female ONNX (zh-TW)";
pub(crate) const VOICE_DESC_BREEZE2_TW: &str = "Default authentic Taiwanese female Mandarin (zh-TW) neural VITS TTS distilled from BreezyVoice with Bopomofo phonemes, supporting both Traditional and Simplified Chinese via persistent warm sherpa-onnx.";
pub(crate) const VOICE_URL_BREEZE2_MODEL: &str =
    "https://huggingface.co/MediaTek-Research/Breeze2-VITS-onnx/resolve/main/breeze2-vits.onnx";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_URL_BREEZE2_LEXICON: &str =
    "https://huggingface.co/MediaTek-Research/Breeze2-VITS-onnx/resolve/main/lexicon.txt";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_URL_BREEZE2_TOKENS: &str =
    "https://huggingface.co/MediaTek-Research/Breeze2-VITS-onnx/resolve/main/tokens.txt";
pub(crate) const VOICE_FILE_BREEZE2_MODEL: &str = "breeze2-vits.onnx";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_URL_CPPJIEBA_BASE: &str =
    "https://raw.githubusercontent.com/yanyiwu/cppjieba/master/dict/";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CPPJIEBA_DICT_FILES: [&str; 5] = [
    "jieba.dict.utf8",
    "hmm_model.utf8",
    "user.dict.utf8",
    "idf.utf8",
    "stop_words.utf8",
];
pub(crate) const VOICE_NAME_KOKORO_V1: &str = "Kokoro-82M Multi-Lang ONNX";
pub(crate) const VOICE_DESC_KOKORO_V1: &str = "Open-source Apache-2.0 bilingual Chinese + English studio neural TTS executed locally via warm sherpa-onnx across macOS, Linux, and Windows.";
pub(crate) const VOICE_URL_KOKORO_V1: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_0.tar.bz2";
pub(crate) const VOICE_FILE_KOKORO_V1: &str = "kokoro-v1.0-multi.onnx";
pub(crate) const VOICE_NAME_PIPER_ZH: &str = "Piper Chinese Huayan ONNX";
pub(crate) const VOICE_DESC_PIPER_ZH: &str = "Ultra-fast MIT-licensed lightweight CPU Chinese neural TTS (zh_CN-huayan-medium) executed locally via sherpa-onnx-offline-tts or piper.";
pub(crate) const VOICE_URL_PIPER_ZH: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-zh_CN-huayan-medium.tar.bz2";
pub(crate) const VOICE_FILE_PIPER_ZH: &str = "zh_CN-huayan-medium.onnx";
pub(crate) const VOICE_NAME_PIPER_EN: &str = "Piper English Lessac ONNX";
pub(crate) const VOICE_DESC_PIPER_EN: &str = "Ultra-fast MIT-licensed lightweight CPU English neural TTS (en_US-lessac-medium) executed locally via sherpa-onnx-offline-tts or piper.";
pub(crate) const VOICE_URL_PIPER_EN: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-en_US-lessac-medium.tar.bz2";
pub(crate) const VOICE_FILE_PIPER_EN: &str = "en_US-lessac-medium.onnx";
pub(crate) const VOICE_NAME_MATCHA_ZH_EN: &str = "Matcha-Icefall ZH+EN ONNX";
pub(crate) const VOICE_DESC_MATCHA_ZH_EN: &str = "Compact Apache-2.0 Chinese+English neural flow-matching TTS executed locally via sherpa-onnx-offline-tts.";
pub(crate) const VOICE_URL_MATCHA_ZH_EN: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/matcha-icefall-zh-en.tar.bz2";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_URL_MATCHA_VOCODER: &str =
    "https://github.com/k2-fsa/sherpa-onnx/releases/download/vocoder-models/vocos-22khz-univ.onnx";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_FILE_MATCHA_VOCODER: &str = "vocos-22khz-univ.onnx";
pub(crate) const VOICE_FILE_MATCHA_ZH_EN: &str = "matcha-zh-en.onnx";
pub(crate) const VOICE_NAME_API_TTS: &str = "OpenAI-Compatible Audio Speech";
pub(crate) const VOICE_DESC_API_TTS: &str = "Optional OpenAI-compatible /v1/audio/speech endpoint (supports self-hosted Kokoro/OpenAI-Edge servers or cloud APIs).";
pub(crate) const VOICE_NAME_SYSTEM_NATIVE: &str = "Browser / OS Native Speech (Instant)";
pub(crate) const VOICE_DESC_SYSTEM_NATIVE: &str = "Zero-download instant speech synthesis using browser Web Speech API on Web, macOS say, Windows SAPI, Linux espeak-ng/spd-say, or mobile native bridge.";
pub(crate) const VOICE_NAME_SENSEVOICE_SMALL: &str = "SenseVoice-Small int8 ONNX";
pub(crate) const VOICE_DESC_SENSEVOICE_SMALL: &str = "Default open-source Apache-2.0 FunASR SenseVoice-Small int8 ONNX real-time bilingual ZH/EN/JA/YUE CPU STT via sherpa-onnx-offline.";
pub(crate) const VOICE_URL_SENSEVOICE_SMALL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-sense-voice-zh-en-ja-ko-yue-2024-07-17.tar.bz2";
pub(crate) const VOICE_FILE_SENSEVOICE_SMALL: &str = "sensevoice-small.int8.onnx";
pub(crate) const VOICE_NAME_WHISPER_TINY: &str = "Whisper Tiny (Local GGML)";
pub(crate) const VOICE_DESC_WHISPER_TINY: &str = "Ultra-fast 75 MB MIT-licensed multilingual Whisper Tiny GGML weights executed locally via whisper-cli / whisper.cpp.";
pub(crate) const VOICE_URL_WHISPER_TINY: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin";
pub(crate) const VOICE_FILE_WHISPER_TINY: &str = "ggml-tiny.bin";
pub(crate) const VOICE_NAME_WHISPER_BASE: &str = "Whisper Base (Local GGML)";
pub(crate) const VOICE_DESC_WHISPER_BASE: &str = "Balanced 142 MB MIT-licensed multilingual Whisper Base GGML weights executed locally via whisper-cli / whisper.cpp.";
pub(crate) const VOICE_URL_WHISPER_BASE: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin";
pub(crate) const VOICE_FILE_WHISPER_BASE: &str = "ggml-base.bin";
pub(crate) const VOICE_NAME_WHISPER_SMALL: &str = "Whisper Small (Local GGML)";
pub(crate) const VOICE_DESC_WHISPER_SMALL: &str = "High-accuracy 466 MB MIT-licensed multilingual Whisper Small GGML weights for technical Chinese and English dictation.";
pub(crate) const VOICE_URL_WHISPER_SMALL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin";
pub(crate) const VOICE_FILE_WHISPER_SMALL: &str = "ggml-small.bin";
pub(crate) const VOICE_NAME_API_STT: &str = "OpenAI-Compatible Transcriptions";
pub(crate) const VOICE_DESC_API_STT: &str = "Optional OpenAI-compatible /v1/audio/transcriptions endpoint (supports self-hosted Whisper/SenseVoice servers or cloud APIs).";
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
pub(crate) const VOICE_DOWNLOAD_TIMEOUT_SECS: u64 = 600;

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
pub(crate) const VOICE_MIC_VIRTUAL_KEYWORDS: [&str; 7] = [
    "blackhole",
    "zoom",
    "teams",
    "loopback",
    "soundflower",
    "virtual",
    "background music",
];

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
pub(crate) const VOICE_HERMES_DIR: &str = ".hermes";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HERMES_TOOLS_DIR: &str = "tools";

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
pub(crate) const VOICE_ENV_PATH: &str = "PATH";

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

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_FFMPEG_INPUT_MACOS: &str = ":0";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_FFMPEG_FMT_LINUX: &str = "pulse";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const VOICE_FFMPEG_INPUT_LINUX: &str = "default";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_FFMPEG_FMT_WIN: &str = "dshow";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_FFMPEG_INPUT_WIN: &str = "audio=default";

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

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_CMD_XATTR: &str = "xattr";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_MACOS_QUARANTINE_ATTR: &str = "com.apple.quarantine";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_CMD_KILL: &str = "kill";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_ARG_SIGINT: &str = "-INT";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_UNIX_STANDARD_BIN_DIRS: [&str; 4] =
    ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"];

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_MACOS_SYSTEM_BIN_PREFIXES: [&str; 3] = ["/usr/bin/", "/bin/", "/System/"];

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_EXT_DYLIB: &str = ".dylib";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_EXT_SO: &str = ".so";

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_MARKER_SO_VER: &str = ".so.";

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

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_NO_DOWNLOAD_URL: &str =
    "selected voice model does not have a downloadable local weight file";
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
pub(crate) const VOICE_PREWARM_CHUNK_BYTES: usize = 256 * 1024;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PIPER_PUMP_BUF_BYTES: usize = 4_096;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CONNECT_TIMEOUT_SECS: u64 = 30;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DOWNLOAD_PROBE_BYTES: u64 = 65_536;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HEADER_RANGE: &str = "Range";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HEADER_CONTENT_RANGE: &str = "content-range";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HEADER_USER_AGENT: &str = "User-Agent";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_USER_AGENT: &str = "euv-agent/0.1 (open-source-voice-downloader)";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARCHIVE_EXT_TAR_BZ2: &str = ".tar.bz2";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARCHIVE_EXT_TAR_GZ: &str = ".tar.gz";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARCHIVE_EXT_TGZ: &str = ".tgz";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARCHIVE_EXT_ZIP: &str = ".zip";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_TAR: &str = "tar";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_UNZIP: &str = "unzip";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_CMD_CURL: &str = "curl";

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
pub(crate) const VOICE_ASSET_DICT_DIR: &str = "dict";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_LEXICON_TXT: &str = "lexicon.txt";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_LEXICON_US_EN: &str = "lexicon-us-en.txt";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ASSET_LEXICON_ZH: &str = "lexicon-zh.txt";
pub(crate) const VOICE_ASSET_MODEL_ONNX: &str = "model.onnx";
pub(crate) const VOICE_ASSET_MODEL_INT8_ONNX: &str = "model.int8.onnx";
pub(crate) const VOICE_ASSET_EXT_ONNX: &str = "onnx";
pub(crate) const VOICE_ASSET_EXT_BIN: &str = "bin";
pub(crate) const VOICE_ASSET_VOCODER_PREFIX: &str = "vocos";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_ENV_DYLD_LIBRARY_PATH: &str = "DYLD_LIBRARY_PATH";

#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "linux", target_os = "android")
))]
pub(crate) const VOICE_ENV_LD_LIBRARY_PATH: &str = "LD_LIBRARY_PATH";

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
pub(crate) const ERR_VOICE_ANDROID_AUDIO_PLAYBACK: &str =
    "synthesized audio WAV ready; native Android audio playback requires JNI AudioTrack hook";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SUBDIR_BIN: &str = "bin";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SUBDIR_LIB: &str = "lib";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_EXEC_FALLBACK_PKG: &str = "standalone";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHARED_LIB_EXT_SO: &str = ".so";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHARED_LIB_MARKER_SO: &str = ".so.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHARED_LIB_EXT_DYLIB: &str = ".dylib";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHARED_LIB_EXT_DLL: &str = ".dll";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_EXEC_MIRROR_SYSTEM_PREFIXES: [&str; 6] =
    ["/system/", "/vendor/", "/usr/", "/bin/", "/sbin/", "/opt/"];

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_EXEC_UNIX_MODE: u32 = 0o755;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ARCHIVE_DEFAULT_NAME: &str = "voice-asset.tar.bz2";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STAGE_EXTRACTING: &str = "Extracting archive…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STAGE_VOCODER: &str = "Downloading vocoder…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STAGE_INSTALLING_RUNNER: &str = "Installing sherpa-onnx runtime…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STAGE_BREEZE2_LEXICON: &str = "Downloading Taiwan lexicon…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STAGE_BREEZE2_TOKENS: &str = "Downloading Bopomofo tokens…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STAGE_BREEZE2_DICT: &str = "Downloading Chinese segmentation dict…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STAGE_REUSED_LOCAL: &str = "Reusing local voice model";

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

#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_ORT_LIB_PREFIX: &str = "libonnxruntime";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_ORT_LIB_PREFIX: &str = "onnxruntime";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_UNIX_RTLD_NOW_GLOBAL: i32 = 0x0002 | 0x0008;

#[cfg(all(not(target_arch = "wasm32"), unix, not(target_os = "macos")))]
pub(crate) const VOICE_UNIX_RTLD_NOW_GLOBAL: i32 = 0x0002 | 0x0100;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_CREATE_OFFLINE_TTS: &[u8] = b"SherpaOnnxCreateOfflineTts\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_DESTROY_OFFLINE_TTS: &[u8] = b"SherpaOnnxDestroyOfflineTts\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_GENERATE_OFFLINE_TTS: &[u8] = b"SherpaOnnxOfflineTtsGenerate\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SYM_DESTROY_GENERATED_AUDIO: &[u8] =
    b"SherpaOnnxDestroyOfflineTtsGeneratedAudio\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_PROVIDER_CPU: &[u8] = b"cpu\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_VITS_NOISE_SCALE: f32 = 0.667;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_VITS_NOISE_SCALE_W: f32 = 0.8;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_SILENCE_SCALE: f32 = 0.85;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TTS_EDGE_FADE_SAMPLES: usize = 144;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_TTS_TRAILING_PAD_SAMPLES: usize = 2_400;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MIN_REAL_ONNX_BYTES: u64 = 4_096;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WARM_SHERPA_MAX_CACHED_MODELS: usize = 2;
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

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_WARM_SHERPA_CHANNEL_CLOSED: &str =
    "warm sherpa-onnx worker channel closed unexpectedly";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_WARM_SHERPA_UNAVAILABLE: &str =
    "libsherpa-onnx-c-api shared library not found in ~/.euv-agent/bin/voice/";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO: &str =
    "warm sherpa-onnx C-API returned empty audio buffer";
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
pub(crate) const AUDIO_ROUTE_HEADPHONES_KEYWORDS: [&str; 8] = [
    "headphone",
    "headset",
    "earpods",
    "external headphones",
    "wired",
    "usb audio",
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
pub(crate) const ERR_VOICE_SHERPA_TIMEOUT: &str = "warm sherpa-onnx TTS worker timed out";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_SHERPA_PANIC: &str = "warm sherpa-onnx TTS worker panicked";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_MAX_SAMPLES: i32 = 48_000 * 60 * 5;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_WORKER_TIMEOUT_SECS: u64 = 45;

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
pub(crate) const VOICE_DECODING_GREEDY_SEARCH: &[u8] = b"greedy_search\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_EMPTY_CSTR: &[u8] = b"\0";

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

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_SHERPA_STT_NULL_HANDLE: &str =
    "SherpaOnnxCreateOfflineRecognizer returned null for SenseVoice model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_SHERPA_STT_EMPTY: &str =
    "in-process sherpa-onnx SenseVoice recognizer produced empty transcript";
