use super::*;

/// Active hardware audio output route used during voice calls and spoken responses.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum AudioOutputRoute {
    /// Built-in loudspeaker output.
    #[default]
    Speaker,
    /// Phone earpiece / handset receiver output.
    Earpiece,
    /// Wired or USB headphones / headset output.
    Headphones,
    /// Bluetooth A2DP, SCO, or BLE Audio output (e.g. AirPods, wireless headphones).
    Bluetooth,
}

/// Commands sent over the lock-free unbounded channel to the dedicated resident warm `libsherpa-onnx-c-api` TTS worker thread.
#[cfg(not(target_arch = "wasm32"))]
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
