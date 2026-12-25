#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const VOICE_ORT_LIB_PREFIX: &str = "libonnxruntime";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const VOICE_ORT_LIB_PREFIX: &str = "onnxruntime";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const VOICE_UNIX_RTLD_NOW_GLOBAL: i32 = 0x0002 | 0x0008;

#[cfg(all(
    not(target_arch = "wasm32"),
    target_os = "android",
    target_pointer_width = "32"
))]
pub(crate) const VOICE_UNIX_RTLD_NOW_GLOBAL: i32 = 0x0000 | 0x0002;

#[cfg(all(
    not(target_arch = "wasm32"),
    unix,
    not(target_os = "macos"),
    not(all(target_os = "android", target_pointer_width = "32"))
))]
pub(crate) const VOICE_UNIX_RTLD_NOW_GLOBAL: i32 = 0x0002 | 0x0100;

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
pub(crate) const VOICE_ANDROID_ORT_SONAME: &str = "libonnxruntime.so";

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
pub(crate) const VOICE_ANDROID_SHERPA_CAPI_SONAME: &str = "libsherpa-onnx-c-api.so";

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
pub(crate) const VOICE_MIN_REAL_ONNX_BYTES: u64 = 4_096;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_WARM_SHERPA_MAX_CACHED_MODELS: usize = 2;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_WARM_SHERPA_CHANNEL_CLOSED: &str =
    "warm sherpa-onnx worker channel closed unexpectedly";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_WARM_SHERPA_UNAVAILABLE: &str =
    "libsherpa-onnx-c-api shared library not found in ~/.euv-agent/bin/voice/";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO: &str =
    "warm sherpa-onnx C-API returned empty audio buffer";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_SHERPA_TIMEOUT: &str = "warm sherpa-onnx TTS worker timed out";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_SHERPA_PANIC: &str = "warm sherpa-onnx TTS worker panicked";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_MAX_SAMPLES: i32 = 48_000 * 60 * 5;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_WORKER_TIMEOUT_SECS: u64 = 45;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_DECODING_GREEDY_SEARCH: &[u8] = b"greedy_search\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VOICE_SHERPA_EMPTY_CSTR: &[u8] = b"\0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_SHERPA_STT_NULL_HANDLE: &str =
    "SherpaOnnxCreateOfflineRecognizer returned null for SenseVoice model";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_VOICE_SHERPA_STT_EMPTY: &str =
    "in-process sherpa-onnx SenseVoice recognizer produced empty transcript";
