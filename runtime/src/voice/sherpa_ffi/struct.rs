use super::*;

/// C-ABI mirror of `SherpaOnnxOfflineTtsVitsModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineTtsVitsModelConfig {
    pub(crate) model: *const c_char,
    pub(crate) lexicon: *const c_char,
    pub(crate) tokens: *const c_char,
    pub(crate) data_dir: *const c_char,
    pub(crate) noise_scale: c_float,
    pub(crate) noise_scale_w: c_float,
    pub(crate) length_scale: c_float,
    pub(crate) dict_dir: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineTtsMatchaModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineTtsMatchaModelConfig {
    pub(crate) acoustic_model: *const c_char,
    pub(crate) vocoder: *const c_char,
    pub(crate) lexicon: *const c_char,
    pub(crate) tokens: *const c_char,
    pub(crate) data_dir: *const c_char,
    pub(crate) noise_scale: c_float,
    pub(crate) length_scale: c_float,
    pub(crate) dict_dir: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineTtsKokoroModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineTtsKokoroModelConfig {
    pub(crate) model: *const c_char,
    pub(crate) voices: *const c_char,
    pub(crate) tokens: *const c_char,
    pub(crate) data_dir: *const c_char,
    pub(crate) length_scale: c_float,
    pub(crate) dict_dir: *const c_char,
    pub(crate) lexicon: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineTtsModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineTtsModelConfig {
    pub(crate) vits: SherpaOnnxOfflineTtsVitsModelConfig,
    pub(crate) num_threads: i32,
    pub(crate) debug: i32,
    pub(crate) provider: *const c_char,
    pub(crate) matcha: SherpaOnnxOfflineTtsMatchaModelConfig,
    pub(crate) kokoro: SherpaOnnxOfflineTtsKokoroModelConfig,
}

/// C-ABI mirror of `SherpaOnnxOfflineTtsConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineTtsConfig {
    pub(crate) model: SherpaOnnxOfflineTtsModelConfig,
    pub(crate) rule_fsts: *const c_char,
    pub(crate) max_num_sentences: i32,
    pub(crate) rule_fars: *const c_char,
    pub(crate) silence_scale: c_float,
}

/// C-ABI mirror of `SherpaOnnxGeneratedAudio` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxGeneratedAudio {
    pub(crate) samples: *const c_float,
    pub(crate) n: i32,
    pub(crate) sample_rate: i32,
}

/// C-ABI mirror of `SherpaOnnxFeatureConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxFeatureConfig {
    pub(crate) sample_rate: i32,
    pub(crate) feature_dim: i32,
}

/// C-ABI mirror of `SherpaOnnxOfflineTransducerModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineTransducerModelConfig {
    pub(crate) encoder: *const c_char,
    pub(crate) decoder: *const c_char,
    pub(crate) joiner: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineParaformerModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineParaformerModelConfig {
    pub(crate) model: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineNemoEncDecCtcModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineNemoEncDecCtcModelConfig {
    pub(crate) model: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineWhisperModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineWhisperModelConfig {
    pub(crate) encoder: *const c_char,
    pub(crate) decoder: *const c_char,
    pub(crate) language: *const c_char,
    pub(crate) task: *const c_char,
    pub(crate) tail_paddings: i32,
}

/// C-ABI mirror of `SherpaOnnxOfflineTdnnModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineTdnnModelConfig {
    pub(crate) model: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineSenseVoiceModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineSenseVoiceModelConfig {
    pub(crate) model: *const c_char,
    pub(crate) language: *const c_char,
    pub(crate) use_itn: i32,
}

/// C-ABI mirror of `SherpaOnnxOfflineMoonshineModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineMoonshineModelConfig {
    pub(crate) preprocessor: *const c_char,
    pub(crate) encoder: *const c_char,
    pub(crate) uncached_decoder: *const c_char,
    pub(crate) cached_decoder: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineFireRedAsrModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineFireRedAsrModelConfig {
    pub(crate) encoder: *const c_char,
    pub(crate) decoder: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineDolphinModelConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineDolphinModelConfig {
    pub(crate) model: *const c_char,
}

/// C-ABI mirror of `SherpaOnnxOfflineModelConfig` from `sherpa-onnx/c-api/c-api.h` (`v1.11.3`).
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineModelConfig {
    pub(crate) transducer: SherpaOnnxOfflineTransducerModelConfig,
    pub(crate) paraformer: SherpaOnnxOfflineParaformerModelConfig,
    pub(crate) nemo_ctc: SherpaOnnxOfflineNemoEncDecCtcModelConfig,
    pub(crate) whisper: SherpaOnnxOfflineWhisperModelConfig,
    pub(crate) tdnn: SherpaOnnxOfflineTdnnModelConfig,
    pub(crate) tokens: *const c_char,
    pub(crate) num_threads: i32,
    pub(crate) debug: i32,
    pub(crate) provider: *const c_char,
    pub(crate) model_type: *const c_char,
    pub(crate) modeling_unit: *const c_char,
    pub(crate) bpe_vocab: *const c_char,
    pub(crate) telespeech_ctc: *const c_char,
    pub(crate) sense_voice: SherpaOnnxOfflineSenseVoiceModelConfig,
    pub(crate) moonshine: SherpaOnnxOfflineMoonshineModelConfig,
    pub(crate) fire_red_asr: SherpaOnnxOfflineFireRedAsrModelConfig,
    pub(crate) dolphin: SherpaOnnxOfflineDolphinModelConfig,
}

/// C-ABI mirror of `SherpaOnnxOfflineLMConfig` from `sherpa-onnx/c-api/c-api.h`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineLMConfig {
    pub(crate) model: *const c_char,
    pub(crate) scale: c_float,
}

/// C-ABI mirror of `SherpaOnnxOfflineRecognizerConfig` from `sherpa-onnx/c-api/c-api.h` (`v1.11.3`).
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineRecognizerConfig {
    pub(crate) feat_config: SherpaOnnxFeatureConfig,
    pub(crate) model_config: SherpaOnnxOfflineModelConfig,
    pub(crate) lm_config: SherpaOnnxOfflineLMConfig,
    pub(crate) decoding_method: *const c_char,
    pub(crate) max_active_paths: i32,
    pub(crate) hotwords_file: *const c_char,
    pub(crate) hotwords_score: c_float,
    pub(crate) rule_fsts: *const c_char,
    pub(crate) rule_fars: *const c_char,
    pub(crate) blank_penalty: c_float,
}

/// C-ABI mirror of `SherpaOnnxOfflineRecognizerResult` from `sherpa-onnx/c-api/c-api.h` (`v1.11.3`).
#[cfg(not(target_arch = "wasm32"))]
#[repr(C)]
pub(crate) struct SherpaOnnxOfflineRecognizerResult {
    pub(crate) text: *const c_char,
    pub(crate) timestamps: *const c_float,
    pub(crate) count: i32,
    pub(crate) tokens: *const c_char,
    pub(crate) tokens_arr: *const *const c_char,
    pub(crate) json: *const c_char,
    pub(crate) lang: *const c_char,
    pub(crate) emotion: *const c_char,
    pub(crate) event: *const c_char,
}

/// Resolved dynamic function table for in-process `SherpaOnnxOfflineRecognizer` C-API calls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct SherpaCapiSttLibrary {
    pub(crate) _handles: Vec<*mut c_void>,
    pub(crate) create_recognizer: SherpaCreateOfflineRecognizerFn,
    pub(crate) destroy_recognizer: SherpaDestroyOfflineRecognizerFn,
    pub(crate) create_stream: SherpaCreateOfflineStreamFn,
    pub(crate) destroy_stream: SherpaDestroyOfflineStreamFn,
    pub(crate) accept_waveform: SherpaAcceptWaveformOfflineFn,
    pub(crate) decode_stream: SherpaDecodeOfflineStreamFn,
    pub(crate) get_result: SherpaGetOfflineStreamResultFn,
    pub(crate) destroy_result: SherpaDestroyOfflineResultFn,
}

/// Resolved dynamic function table loaded from `libsherpa-onnx-c-api` inside the dedicated resident worker thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct SherpaCapiLibrary {
    pub(crate) _handles: Vec<*mut c_void>,
    pub(crate) create_tts: SherpaCreateOfflineTtsFn,
    pub(crate) destroy_tts: SherpaDestroyOfflineTtsFn,
    pub(crate) generate_tts: SherpaGenerateOfflineTtsFn,
    pub(crate) destroy_audio: SherpaDestroyGeneratedAudioFn,
}

/// Cache key identifying a resident in-process `SherpaOnnxOfflineTts` instance inside `WarmSherpaTtsWorker`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WarmSherpaCacheKey {
    pub(crate) model_id: String,
    pub(crate) weight_file: PathBuf,
    pub(crate) num_threads: usize,
}

/// Model-loading specification sent to the resident `WarmSherpaTtsWorker` thread.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) struct WarmSherpaModelSpec {
    pub(crate) model_id: String,
    pub(crate) weight_file: PathBuf,
    pub(crate) outer_model_dir: PathBuf,
    pub(crate) models_dir: PathBuf,
    pub(crate) num_threads: usize,
}

/// Synthesis request sent to the resident `WarmSherpaTtsWorker` thread.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) struct WarmSherpaSynthRequest {
    pub(crate) model: WarmSherpaModelSpec,
    pub(crate) text: String,
    pub(crate) sid: i32,
    pub(crate) speed: f32,
}

/// In-memory raw PCM output returned by the resident `WarmSherpaTtsWorker` thread.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct WarmSherpaPcmOutput {
    /// Synthesized mono PCM sample rate in Hz (e.g. `22_050` or `24_000`).
    #[get(type(copy))]
    pub(crate) sample_rate_hz: u32,
    /// Raw little-endian signed 16-bit mono PCM bytes.
    pub(crate) pcm_le_bytes: Vec<u8>,
    /// Elapsed wall-clock synthesis latency in milliseconds.
    #[get(type(copy))]
    pub(crate) synth_ms: u64,
    /// Whether this request reused an already-warm in-process ONNX engine (`true`) or paid one-time model load (`false`).
    #[get(type(copy))]
    pub(crate) cache_hit: bool,
}

/// Thread-confined resident state owned exclusively by the `WarmSherpaTtsWorker` OS thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct WarmSherpaWorkerState {
    pub(crate) library: Option<SherpaCapiLibrary>,
    pub(crate) cached_models: Vec<(WarmSherpaCacheKey, *const c_void)>,
}
