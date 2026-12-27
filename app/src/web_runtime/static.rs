use super::*;

/// Monotonic sequence counter tagging overlapping browser dynamic UI `http_fetch` GET requests.
pub(crate) static WEB_DYNAMIC_FETCH_SEQ: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Active browser camera `MediaStream` and offscreen `<video>` capture handle.
    pub(crate) static WEB_CAMERA_HANDLE: RefCell<Option<WebLiveMediaHandle>> = const { RefCell::new(None) };
    /// Active browser screen-share `MediaStream` and offscreen `<video>` capture handle.
    pub(crate) static WEB_SCREEN_HANDLE: RefCell<Option<WebLiveMediaHandle>> = const { RefCell::new(None) };
    /// Deferred stop flag ensuring camera streams are always released even across borrow contention or async start races.
    pub(crate) static WEB_CAMERA_STOP_PENDING: Cell<bool> = const { Cell::new(false) };
    /// Deferred stop flag ensuring screen-share streams are always released even across borrow contention or async start races.
    pub(crate) static WEB_SCREEN_STOP_PENDING: Cell<bool> = const { Cell::new(false) };
    /// Shared browser Web Audio `AudioContext` unlocked on user gesture for cloud TTS playback and mic metering.
    pub(crate) static WEB_AUDIO_CONTEXT: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
    /// Active browser TTS playback and Web Speech synthesis callback state.
    pub(crate) static WEB_TTS_STATE: RefCell<WebTtsRuntimeState> = RefCell::new(WebTtsRuntimeState::default());
    /// Active browser microphone live audio metering stream and `AnalyserNode` state.
    pub(crate) static WEB_MIC_METER_STATE: RefCell<WebMicMeterState> = RefCell::new(WebMicMeterState::default());
    /// Active browser Web Speech `SpeechRecognition` handle for live Voice Call STT.
    pub(crate) static WEB_STT_STATE: RefCell<WebSttRuntimeState> = RefCell::new(WebSttRuntimeState::default());
    /// Retained browser user-gesture unlock listeners and prime flags for Web Audio and Web Speech.
    pub(crate) static WEB_AUDIO_UNLOCK_STATE: RefCell<WebAudioGestureUnlockState> = RefCell::new(WebAudioGestureUnlockState::default());
    /// Active browser `MediaRecorder` state for in-browser Cohere Transcribe 2.0 Nano dictation.
    pub(crate) static WEB_COHERE_MIC_STATE: RefCell<WebCohereMicState> = RefCell::new(WebCohereMicState::default());
    /// Active browser `WebSocket` state for distributed `euv-signal/v2` multi-agent signaling.
    pub(crate) static WEB_SIGNAL_WS_STATE: RefCell<WebSignalWsState> = RefCell::new(WebSignalWsState::default());
    /// Active browser dynamic UI `http_fetch` registry aborting superseded requests and dropping stale responses.
    pub(crate) static WEB_DYNAMIC_FETCH_STATE: RefCell<WebDynamicFetchState> = RefCell::new(WebDynamicFetchState::default());
}
