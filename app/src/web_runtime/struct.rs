use super::*;

/// Per-thread in-flight WebAssembly streaming LLM run backed by browser `AbortController` and reactive signal updates (`ZERO std::sync::Mutex`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(CustomDebug, Data)]
pub struct WebActiveThreadRun {
    /// Monotonic generation counter discarding cancelled or superseded async callbacks.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Browser `AbortController` cancelling the active `fetch()` request immediately on Stop.
    #[debug(skip)]
    pub(crate) abort_controller: AbortController,
    /// Cooperative local cancellation flag checked between `ReadableStream` chunks and tool steps.
    #[debug(skip)]
    pub(crate) cancel_flag: Rc<Cell<bool>>,
    /// Unix epoch millisecond timestamp when this Web turn started.
    #[get(type(copy))]
    pub(crate) started_at_ms: u64,
    /// Display author label for this thread's active streaming assistant turn.
    pub(crate) streaming_author: String,
    /// Accumulated live assistant Markdown reply buffer for this thread.
    pub(crate) streaming_text: String,
    /// Accumulated live model thinking or reasoning buffer for this thread.
    pub(crate) streaming_reasoning: String,
    /// Live in-flight and completed tool call records emitted during this turn.
    pub(crate) live_call_records: Vec<AgentCallRecord>,
    /// Live dynamically mounted [`DynamicUiBlock`] instances emitted mid-turn via `render_euv_ui`.
    pub(crate) streaming_dynamic_blocks: Vec<DynamicUiBlock>,
    /// Chronological live timeline preserving exact arrival order of reasoning, text, calls, and dynamic blocks.
    pub(crate) live_timeline: Vec<ChatTimelineSegment>,
    /// FIFO queue of follow-up user prompts waiting for this thread's active turn to complete cleanly.
    pub(crate) queued_prompts: Vec<String>,
    /// Concise active stage or tool label displayed in the sidebar while running.
    pub(crate) active_tool_hint: String,
    /// Provider display name captured when this turn started.
    pub(crate) provider_name: String,
    /// Model identifier captured when this turn started.
    pub(crate) model_id: String,
    /// Whether this turn was initiated during an active Voice Call session.
    #[get(type(copy))]
    pub(crate) voice_call_bound: bool,
    /// Optional paired remote PC target used to dispatch best-effort remote cancel on stop.
    pub(crate) remote_peer: Option<PairedPcProfile>,
    /// Latest system-free conversation checkpoint captured during this Web turn for reuse on retry.
    pub(crate) last_checkpoint_convo: Vec<LlmChatMessage>,
    /// Buffered streaming events coalesced per `requestAnimationFrame` tick before applying reactive UI updates.
    pub(crate) pending_events: Vec<LlmStreamEvent>,
}

/// Active browser live media stream and offscreen `<video>` capture surface for Web Camera or Screen Share.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(CustomDebug)]
pub(crate) struct WebLiveMediaHandle {
    /// Active browser `MediaStream` whose tracks are stopped when capture ends.
    #[debug(skip)]
    pub(crate) stream: MediaStream,
    /// Hidden `<video>` element playing the live stream for zero-prompt periodic frame snapshots.
    #[debug(skip)]
    pub(crate) video: HtmlVideoElement,
    /// Active camera lens orientation (`Some(facing)` for Camera, `None` for Screen Share).
    pub(crate) facing: Option<CameraFacing>,
    /// Epoch millisecond timestamp of the most recently captured frame.
    pub(crate) last_frame_ms: u64,
}

/// Active browser TTS runtime state holding Web Speech synthesis callbacks, cloud `fetch()` abort handle, and Web Audio playback/analyser nodes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(Default)]
pub(crate) struct WebTtsRuntimeState {
    pub(crate) generation: u64,
    pub(crate) speaking: bool,
    pub(crate) synth_mode_active: bool,
    pub(crate) synth_started_ms: f64,
    pub(crate) synth_cadence_seed: u64,
    pub(crate) abort_controller: Option<AbortController>,
    pub(crate) active_source: Option<AudioBufferSourceNode>,
    pub(crate) tts_analyser: Option<AnalyserNode>,
    pub(crate) on_start_cb: Option<Closure<dyn FnMut(JsValue)>>,
    pub(crate) on_end_cb: Option<Closure<dyn FnMut(JsValue)>>,
    pub(crate) on_error_cb: Option<Closure<dyn FnMut(JsValue)>>,
    pub(crate) audio_end_cb: Option<Closure<dyn FnMut(JsValue)>>,
}

/// Active browser microphone `MediaStream` and Web Audio `AnalyserNode` state for 60fps Voice Call metering.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(Default)]
pub(crate) struct WebMicMeterState {
    pub(crate) generation: u64,
    pub(crate) stream: Option<MediaStream>,
    pub(crate) source: Option<MediaStreamAudioSourceNode>,
    pub(crate) analyser: Option<AnalyserNode>,
}

/// Active browser Web Speech `SpeechRecognition` state for continuous WebAssembly Voice Call STT.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(Default)]
pub(crate) struct WebSttRuntimeState {
    pub(crate) generation: u64,
    pub(crate) active: bool,
    pub(crate) consecutive_errors: u32,
    pub(crate) recognition: Option<JsValue>,
    pub(crate) on_result_cb: Option<Closure<dyn FnMut(JsValue)>>,
    pub(crate) on_error_cb: Option<Closure<dyn FnMut(JsValue)>>,
    pub(crate) on_end_cb: Option<Closure<dyn FnMut(JsValue)>>,
}

/// Retained browser user-gesture unlock state keeping `AudioContext` and `speechSynthesis` primed without leaks.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(Default)]
pub(crate) struct WebAudioGestureUnlockState {
    pub(crate) listeners_installed: bool,
    pub(crate) audio_primed: bool,
    pub(crate) speech_primed: bool,
    pub(crate) gesture_cb: Option<Closure<dyn FnMut(JsValue)>>,
}

/// Active browser `MediaRecorder` dictation session feeding decoded 16 kHz PCM into built-in Cohere Transcribe 2.0 Nano.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(Default)]
pub(crate) struct WebCohereMicState {
    pub(crate) generation: u64,
    pub(crate) active: bool,
    pub(crate) stream: Option<MediaStream>,
    pub(crate) recorder: Option<JsValue>,
    pub(crate) chunks: Rc<RefCell<Vec<Blob>>>,
    pub(crate) on_data_cb: Option<Closure<dyn FnMut(JsValue)>>,
    pub(crate) on_stop_cb: Option<Closure<dyn FnMut(JsValue)>>,
}

/// Captured browser `MediaRecorder` handles taken when stopping a Cohere dictation clip.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) struct WebCohereStoppedMic {
    pub(crate) recorder: JsValue,
    pub(crate) stream: Option<MediaStream>,
    pub(crate) chunks: Rc<RefCell<Vec<Blob>>>,
}

/// Active browser `web_sys::WebSocket` signaling session state for `euv-signal/v2`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(Default)]
pub(crate) struct WebSignalWsState {
    pub(crate) generation: u64,
    pub(crate) socket: Option<WebSocket>,
    pub(crate) on_open_cb: Option<Closure<dyn FnMut(JsValue)>>,
    pub(crate) on_message_cb: Option<Closure<dyn FnMut(MessageEvent)>>,
    pub(crate) on_error_cb: Option<Closure<dyn FnMut(ErrorEvent)>>,
    pub(crate) on_close_cb: Option<Closure<dyn FnMut(CloseEvent)>>,
}

/// Active browser dynamic UI `http_fetch` registry tracking per-key monotonic sequence numbers and abort handles.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[derive(Default)]
pub(crate) struct WebDynamicFetchState {
    pub(crate) active: BTreeMap<String, (u64, Option<AbortController>)>,
}
