use super::*;

/// Owns one native model-download slot until completion or worker teardown.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, New)]
pub(crate) struct VoiceDownloadWorker {
    /// Operation generation shared by the workers in a download batch.
    pub(crate) generation: u64,
}

/// Declarative `euv` component rendering the full-screen immersive Voice Call overlay.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct VoiceCallOverlay {
    /// Reactive voice call state snapshot signal.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) snapshot_sig: Option<Signal<VoiceCallSnapshot>>,
    /// Reactive speaker output toggle signal.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) speaker_sig: Option<Signal<bool>>,
    /// Reactive hardware audio output route signal (`Speaker`, `Earpiece`, `Headphones`, `Bluetooth`).
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) audio_route_sig: Option<Signal<AudioOutputRoute>>,
    /// Reactive elapsed call duration signal in seconds.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) elapsed_sig: Option<Signal<u64>>,
    /// Display caller title for the active agent profile.
    pub(crate) caller_title: String,
    /// Callback invoked when minimizing the call overlay.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_minimize: Option<VoiceCallActionHandler>,
    /// Callback invoked when toggling speaker playback.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_speaker: Option<VoiceCallActionHandler>,
    /// Callback invoked when ending the voice call.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_end_call: Option<VoiceCallActionHandler>,
    /// Callback invoked when toggling microphone mute.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_toggle_mute: Option<VoiceCallActionHandler>,
    /// Callback invoked when downloading missing local voice models.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) on_download_models: Option<VoiceCallActionHandler>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Whether reduced-motion mode is enabled.
    #[get(type(copy))]
    pub(crate) reduced_motion: bool,
}

/// Declarative `euv` component rendering the floating minimized Voice Call mini-pill.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct VoiceCallMiniPill {
    /// Shared reactive agent client state backing minimized voice call telemetry.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
