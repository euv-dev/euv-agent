use super::*;

/// C-ABI function pointer signature for `SherpaOnnxCreateOfflineTts`.
pub(crate) type SherpaCreateOfflineTtsFn =
    unsafe extern "C" fn(*const SherpaOnnxOfflineTtsConfig) -> *const c_void;

/// C-ABI function pointer signature for `SherpaOnnxDestroyOfflineTts`.
pub(crate) type SherpaDestroyOfflineTtsFn = unsafe extern "C" fn(*const c_void);

/// C-ABI function pointer signature for `SherpaOnnxOfflineTtsGenerate`.
pub(crate) type SherpaGenerateOfflineTtsFn =
    unsafe extern "C" fn(
        *const c_void,
        *const c_char,
        i32,
        c_float,
    ) -> *const SherpaOnnxGeneratedAudio;

/// C-ABI function pointer signature for `SherpaOnnxDestroyOfflineTtsGeneratedAudio`.
pub(crate) type SherpaDestroyGeneratedAudioFn =
    unsafe extern "C" fn(*const SherpaOnnxGeneratedAudio);

/// One-shot synchronous reply channel pair used for `WarmSherpaTtsWorker` warmup requests.
pub(crate) type WarmSherpaWarmupChannel =
    (Sender<Result<(), String>>, Receiver<Result<(), String>>);

/// One-shot synchronous reply channel pair used for `WarmSherpaTtsWorker` synthesis requests.
pub(crate) type WarmSherpaSynthChannel = (
    Sender<Result<WarmSherpaPcmOutput, String>>,
    Receiver<Result<WarmSherpaPcmOutput, String>>,
);
