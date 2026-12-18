use super::*;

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
