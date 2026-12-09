use super::*;

/// Pluggable platform callback querying the currently active OS audio output route.
pub type AudioRouteQueryHook = Arc<dyn Fn() -> Option<AudioOutputRoute> + Send + Sync>;

/// Pluggable platform callback requesting a hardware audio output route change and returning the resulting route.
pub type AudioRouteSetHook =
    Arc<dyn Fn(AudioOutputRoute) -> Option<AudioOutputRoute> + Send + Sync>;

/// C-ABI function pointer signature for `SherpaOnnxCreateOfflineTts`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type SherpaCreateOfflineTtsFn =
    unsafe extern "C" fn(*const SherpaOnnxOfflineTtsConfig) -> *const c_void;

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
