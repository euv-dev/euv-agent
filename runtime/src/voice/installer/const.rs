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

/// Maximum recursion depth when discovering portable voice runner binaries inside `~/.euv-agent/bin/voice/` and `~/.hermes/tools/`.
pub const VOICE_RUNNER_SEARCH_MAX_DEPTH: usize = 3;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PART_EXT: &str = "part";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PART_MANIFEST_EXT: &str = "part.json";

pub(crate) const VOICE_LANG_ZH_CN: &str = "zh-CN";

pub(crate) const VOICE_LANG_ZH_TW: &str = "zh-TW";

pub(crate) const VOICE_LANG_EN_US: &str = "en-US";

pub(crate) const VOICE_LANG_JA_JP: &str = "ja-JP";
/// BCP-47 language tag for Korean.
pub(crate) const VOICE_LANG_KO_KR: &str = "ko-KR";
/// BCP-47 language tag for French.
pub(crate) const VOICE_LANG_FR_FR: &str = "fr-FR";
/// BCP-47 language tag for German.
pub(crate) const VOICE_LANG_DE_DE: &str = "de-DE";
/// BCP-47 language tag for Spanish.
pub(crate) const VOICE_LANG_ES_ES: &str = "es-ES";
pub(crate) const VOICE_LANG_YUE: &str = "yue";

pub(crate) const VOICE_SIZE_CLOUD_API: &str = "Cloud API";

pub(crate) const VOICE_SIZE_SYSTEM_NATIVE: &str = "Built-in";

pub(crate) const VOICE_SIZE_BREEZE2_TW: &str = "118 MB";

pub(crate) const VOICE_SIZE_KOKORO_V1: &str = "326 MB";

pub(crate) const VOICE_SIZE_PIPER_ZH: &str = "63 MB";

pub(crate) const VOICE_SIZE_PIPER_EN: &str = "63 MB";

pub(crate) const VOICE_SIZE_MATCHA_ZH_EN: &str = "88 MB";
/// Footprint badge for Cohere Transcribe 2.0 Nano Q4_K_M GGUF weights.
pub(crate) const VOICE_SIZE_COHERE_NANO_Q4: &str = "319 MB";
/// Footprint badge for Cohere Transcribe 2.0 Nano Q8_0 GGUF weights.
pub(crate) const VOICE_SIZE_COHERE_NANO_Q8: &str = "503 MB";
pub(crate) const VOICE_SIZE_SENSEVOICE_SMALL: &str = "228 MB";

pub(crate) const VOICE_SIZE_WHISPER_TINY: &str = "75 MB";

pub(crate) const VOICE_SIZE_WHISPER_BASE: &str = "142 MB";

pub(crate) const VOICE_SIZE_WHISPER_SMALL: &str = "466 MB";

pub(crate) const VOICE_NAME_BREEZE2_TW: &str = "Breeze2 Taiwan Female ONNX (zh-TW)";

pub(crate) const VOICE_DESC_BREEZE2_TW: &str = "Default authentic Taiwanese female Mandarin (zh-TW) neural VITS TTS distilled from BreezyVoice with Bopomofo phonemes, supporting both Traditional and Simplified Chinese via persistent warm sherpa-onnx.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_URL_BREEZE2_LEXICON: &str =
    "https://huggingface.co/MediaTek-Research/Breeze2-VITS-onnx/resolve/main/lexicon.txt";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_URL_BREEZE2_TOKENS: &str =
    "https://huggingface.co/MediaTek-Research/Breeze2-VITS-onnx/resolve/main/tokens.txt";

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

pub(crate) const VOICE_FILE_MATCHA_ZH_EN: &str = "matcha-zh-en.onnx";

pub(crate) const VOICE_NAME_API_TTS: &str = "OpenAI-Compatible Audio Speech";

pub(crate) const VOICE_DESC_API_TTS: &str = "Optional OpenAI-compatible /v1/audio/speech endpoint (supports self-hosted Kokoro/OpenAI-Edge servers or cloud APIs).";

pub(crate) const VOICE_NAME_SYSTEM_NATIVE: &str = "Browser / OS Native Speech (Instant)";

pub(crate) const VOICE_DESC_SYSTEM_NATIVE: &str = "Zero-download instant speech synthesis using browser Web Speech API on Web, macOS say, Windows SAPI, Linux espeak-ng/spd-say, or mobile native bridge.";
/// Display title for built-in Cohere Transcribe 2.0 Nano Q4_K_M STT.
pub(crate) const VOICE_NAME_COHERE_NANO_Q4: &str = "Cohere Transcribe 2.0 Nano (Built-in Q4_K_M)";
/// Description for built-in Cohere Transcribe 2.0 Nano Q4_K_M STT.
pub(crate) const VOICE_DESC_COHERE_NANO_Q4: &str = "Default built-in Apache-2.0 Cohere Transcribe 2.0 Nano Q4_K_M pure-Rust in-process STT (1.59% WER, 14 languages incl. ZH/EN/JA/KO) running offline across macOS, iOS, Android, Windows, Linux, and Web with zero external runners.";
/// Display title for built-in Cohere Transcribe 2.0 Nano Q8_0 STT.
pub(crate) const VOICE_NAME_COHERE_NANO_Q8: &str = "Cohere Transcribe 2.0 Nano (Built-in Q8_0)";
/// Description for built-in Cohere Transcribe 2.0 Nano Q8_0 STT.
pub(crate) const VOICE_DESC_COHERE_NANO_Q8: &str = "Studio-precision Apache-2.0 Cohere Transcribe 2.0 Nano Q8_0 pure-Rust in-process STT (14 languages, single self-contained GGUF checkpoint) with zero external runner dependencies.";
pub(crate) const VOICE_NAME_SENSEVOICE_SMALL: &str = "SenseVoice-Small int8 ONNX";

pub(crate) const VOICE_DESC_SENSEVOICE_SMALL: &str = "Default open-source Apache-2.0 FunASR SenseVoice-Small int8 ONNX real-time bilingual ZH/EN/JA/YUE CPU STT via sherpa-onnx-offline.";

pub(crate) const VOICE_NAME_WHISPER_TINY: &str = "Whisper Tiny (Local GGML)";

pub(crate) const VOICE_DESC_WHISPER_TINY: &str = "Ultra-fast 75 MB MIT-licensed multilingual Whisper Tiny GGML weights executed locally via whisper-cli / whisper.cpp.";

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

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DOWNLOAD_TIMEOUT_SECS: u64 = 600;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HERMES_DIR: &str = ".hermes";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_HERMES_TOOLS_DIR: &str = "tools";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ENV_PATH: &str = "PATH";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_CMD_XATTR: &str = "xattr";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_MACOS_QUARANTINE_ATTR: &str = "com.apple.quarantine";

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
pub(crate) const ERR_VOICE_NO_DOWNLOAD_URL: &str =
    "selected voice model does not have a downloadable local weight file";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_PREWARM_CHUNK_BYTES: usize = 256 * 1024;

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
pub(crate) const VOICE_ASSET_DICT_DIR: &str = "dict";

pub(crate) const VOICE_ASSET_MODEL_ONNX: &str = "model.onnx";

pub(crate) const VOICE_ASSET_MODEL_INT8_ONNX: &str = "model.int8.onnx";

pub(crate) const VOICE_ASSET_EXT_ONNX: &str = "onnx";
/// File extension for self-contained GGUF voice model checkpoints.
pub(crate) const VOICE_ASSET_EXT_GGUF: &str = "gguf";
pub(crate) const VOICE_ASSET_EXT_BIN: &str = "bin";

/// Optional environment variable overriding the local Cohere Transcribe 2.0 GGUF checkpoint path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_ENV_COHERE_MODEL_PATH: &str = "EUV_AGENT_STT_MODEL_PATH";

/// Relative bundle subdirectory inspected inside macOS/iOS `.app` bundles (`../Resources/models/voice`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BUNDLE_DIR_RESOURCES: &str = "Resources";

/// Relative Linux/Unix package share subdirectory (`../share/euv-agent/models/voice`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BUNDLE_DIR_SHARE: &str = "share";

/// Package directory name inside Unix `share/` trees.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_BUNDLE_APP_NAME: &str = "euv-agent";
pub(crate) const VOICE_ASSET_VOCODER_PREFIX: &str = "vocos";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_ENV_DYLD_LIBRARY_PATH: &str = "DYLD_LIBRARY_PATH";

#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "linux", target_os = "android")
))]
pub(crate) const VOICE_ENV_LD_LIBRARY_PATH: &str = "LD_LIBRARY_PATH";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SUBDIR_BIN: &str = "bin";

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

/// Maximum HTTP redirects followed by the direct streaming `Range` probe before aborting.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STREAM_MAX_REDIRECTS: usize = 8;

/// Bounded chunk buffer size in bytes (`16 KiB`) when streaming HTTP 200 voice downloads to disk.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STREAM_CHUNK_BYTES: usize = 16_384;

/// Number of leading payload bytes sampled for magic-byte and HTML-error validation during streaming downloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_MAGIC_PROBE_BYTES: usize = 512;

/// Maximum error response snippet bytes read when formatting a non-2xx streaming download status.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_STREAM_ERR_SNIPPET_BYTES: usize = 1_024;

/// Unix `nice` executable name used to lower CPU priority during background archive extraction.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_CMD_NICE: &str = "nice";

/// Flag introducing the niceness increment passed to `nice`.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_NICE_ARG_N: &str = "-n";

/// Niceness increment (`10`) applied to `tar` and `unzip` extraction subprocesses on Unix.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_NICE_LEVEL: &str = "10";
