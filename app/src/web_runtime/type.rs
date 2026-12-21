use super::*;

/// Real-time Web/WASM audio meter snapshot (`rms`, 8 bands, and active source `Silent`/`Mic`/`Tts`).
pub type WebAudioMeterSample = VoiceAudioMeterSample;

/// Active Web/WASM audio meter signal source (`Silent`, `Mic`, or `Tts`).
pub type WebAudioMeterSource = VoiceAudioMeterSource;

/// Concurrent per-thread map of in-flight WebAssembly streaming LLM turns keyed by thread ID (`ZERO std::sync::Mutex`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub type WebActiveThreadRunMap = Rc<RefCell<BTreeMap<String, WebActiveThreadRun>>>;

/// Snapshot tuple emitted by one WebAssembly incremental stream event (`text`, `reasoning`, `calls`, `blocks`, `timeline`, `tool_hint`, `elapsed_secs`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) type WebStreamTickSnapshot = (
    String,
    String,
    Vec<AgentCallRecord>,
    Vec<DynamicUiBlock>,
    Vec<ChatTimelineSegment>,
    String,
    u64,
);

/// Control tuple `(cancel_flag, abort_ctrl, epoch_meta)` passed into one WebAssembly streaming LLM request.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) type WebStreamControl<'a> = (
    &'a Rc<Cell<bool>>,
    &'a AbortController,
    Option<PromptEpochCacheKeyMeta>,
);
