use super::*;

/// Commands sent over the lock-free unbounded channel to the dedicated resident warm `libsherpa-onnx-c-api` TTS worker thread.
pub(crate) enum WarmSherpaTtsCommand {
    /// Pre-loads the specified local ONNX TTS model into resident RAM without synthesizing audio.
    Warmup {
        request: WarmSherpaModelSpec,
        reply: Sender<Result<(), String>>,
    },
    /// Synthesizes UTF-8 text into raw `s16le` mono PCM bytes using the cached in-process `SherpaOnnxOfflineTts` instance.
    Synthesize {
        request: WarmSherpaSynthRequest,
        reply: Sender<Result<WarmSherpaPcmOutput, String>>,
    },
}
