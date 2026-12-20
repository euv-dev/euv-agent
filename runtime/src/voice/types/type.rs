use super::*;

/// Pluggable platform callback querying the currently active OS audio output route.
pub type AudioRouteQueryHook = Arc<dyn Fn() -> Option<AudioOutputRoute> + Send + Sync>;

/// Pluggable platform callback requesting a hardware audio output route change and returning the resulting route.
pub type AudioRouteSetHook =
    Arc<dyn Fn(AudioOutputRoute) -> Option<AudioOutputRoute> + Send + Sync>;

/// Pluggable string-based platform callback querying the active OS audio output route wire tag (`"bluetooth"`, `"headphones"`, `"earpiece"`, `"speaker"`).
pub type AudioRouteStrQueryHook = Arc<dyn Fn() -> Option<String> + Send + Sync>;

/// Pluggable string-based platform callback switching the active OS audio output route wire tag and returning the resulting tag.
pub type AudioRouteStrSetHook = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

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

/// Pluggable mobile/host callback starting live 16 kHz mono signed-16-bit PCM microphone capture.
pub type NativeMicPcmStartHook = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

/// Pluggable mobile/host callback reading up to `max_samples` live 16 kHz mono signed-16-bit PCM samples.
pub type NativeMicPcmReadHook = Arc<dyn Fn(usize) -> Result<Vec<i16>, String> + Send + Sync>;

/// Pluggable mobile/host callback stopping live native microphone PCM capture and releasing OS audio resources.
pub type NativeMicPcmStopHook = Arc<dyn Fn() + Send + Sync>;

/// Result payload emitted by a parallel voice model chunk worker (`(chunk_index, byte_offset, payload)`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type VoiceDownloadChunkResult = Result<(usize, u64, Vec<u8>), String>;

/// Buffered, cancellation-aware direct HTTP/1.1 stream reader for voice asset downloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type VoiceHttpStreamReader<'a> = BufReader<CancelAwareStreamReader<'a, LiveHttpStream>>;

/// Opened direct HTTP/1.1 response head tuple `(status_code, lowercase_headers, body_reader)`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type VoiceHttpStreamHead<'a> = (u16, HashMap<String, String>, VoiceHttpStreamReader<'a>);
