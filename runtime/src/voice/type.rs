use super::*;

/// Pluggable platform callback querying the currently active OS audio output route.
pub type AudioRouteQueryHook = Arc<dyn Fn() -> Option<AudioOutputRoute> + Send + Sync>;

/// Pluggable platform callback requesting a hardware audio output route change and returning the resulting route.
pub type AudioRouteSetHook =
    Arc<dyn Fn(AudioOutputRoute) -> Option<AudioOutputRoute> + Send + Sync>;

/// Pluggable mobile/host callback playing a synthesized audio file on platforms without CLI players (Android/iOS).
pub type NativeAudioPlaybackHook = Arc<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;

/// Pluggable mobile/host callback speaking UTF-8 text natively (`(text, voice_name, rate)` on Android/iOS).
pub type NativeTtsSpeakHook = Arc<dyn Fn(&str, &str, f32) -> Result<(), String> + Send + Sync>;

/// Pluggable mobile/host callback immediately stopping native mobile TTS or audio playback.
pub type NativeTtsStopHook = Arc<dyn Fn() + Send + Sync>;

/// Pluggable mobile/host callback querying whether native mobile TTS or audio playback is actively playing.
pub type NativeTtsIsSpeakingHook = Arc<dyn Fn() -> bool + Send + Sync>;

/// Pluggable mobile/host callback transcribing a local WAV/audio file using OS speech recognition (`SFSpeechRecognizer` / `SpeechRecognizer`).
pub type NativeSttTranscribeHook = Arc<dyn Fn(&Path, &str) -> Result<String, String> + Send + Sync>;

/// C-ABI function pointer signature for `SherpaOnnxCreateOfflineTts`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaCreateOfflineTtsFn =
    unsafe extern "C" fn(*const SherpaOnnxOfflineTtsConfig) -> *const c_void;

/// Result payload emitted by a parallel voice model chunk worker (`(chunk_index, byte_offset, payload)`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type VoiceDownloadChunkResult = Result<(usize, u64, Vec<u8>), String>;

/// C-ABI function pointer signature for `SherpaOnnxDestroyOfflineTts`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaDestroyOfflineTtsFn = unsafe extern "C" fn(*const c_void);

/// C-ABI function pointer signature for `SherpaOnnxOfflineTtsGenerate`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaGenerateOfflineTtsFn =
    unsafe extern "C" fn(
        *const c_void,
        *const c_char,
        i32,
        c_float,
    ) -> *const SherpaOnnxGeneratedAudio;

/// C-ABI function pointer signature for `SherpaOnnxDestroyOfflineTtsGeneratedAudio`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaDestroyGeneratedAudioFn =
    unsafe extern "C" fn(*const SherpaOnnxGeneratedAudio);

/// C-ABI function pointer signature for `SherpaOnnxCreateOfflineRecognizer`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaCreateOfflineRecognizerFn =
    unsafe extern "C" fn(*const SherpaOnnxOfflineRecognizerConfig) -> *const c_void;

/// C-ABI function pointer signature for `SherpaOnnxDestroyOfflineRecognizer`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaDestroyOfflineRecognizerFn = unsafe extern "C" fn(*const c_void);

/// C-ABI function pointer signature for `SherpaOnnxCreateOfflineStream`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaCreateOfflineStreamFn = unsafe extern "C" fn(*const c_void) -> *const c_void;

/// C-ABI function pointer signature for `SherpaOnnxDestroyOfflineStream`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaDestroyOfflineStreamFn = unsafe extern "C" fn(*const c_void);

/// C-ABI function pointer signature for `SherpaOnnxAcceptWaveformOffline`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaAcceptWaveformOfflineFn =
    unsafe extern "C" fn(*const c_void, i32, *const c_float, i32);

/// C-ABI function pointer signature for `SherpaOnnxDecodeOfflineStream`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaDecodeOfflineStreamFn = unsafe extern "C" fn(*const c_void, *const c_void);

/// C-ABI function pointer signature for `SherpaOnnxGetOfflineStreamResult`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaGetOfflineStreamResultFn =
    unsafe extern "C" fn(*const c_void) -> *const SherpaOnnxOfflineRecognizerResult;

/// C-ABI function pointer signature for `SherpaOnnxDestroyOfflineRecognizerResult`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaDestroyOfflineResultFn =
    unsafe extern "C" fn(*const SherpaOnnxOfflineRecognizerResult);

/// One-shot synchronous reply channel pair used for `WarmSherpaTtsWorker` warmup requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type WarmSherpaWarmupChannel =
    (Sender<Result<(), String>>, Receiver<Result<(), String>>);

/// One-shot synchronous reply channel pair used for `WarmSherpaTtsWorker` synthesis requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type WarmSherpaSynthChannel = (
    Sender<Result<WarmSherpaPcmOutput, String>>,
    Receiver<Result<WarmSherpaPcmOutput, String>>,
);
