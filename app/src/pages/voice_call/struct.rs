use super::*;

/// Owns one native model-download slot until completion or worker teardown.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, New)]
pub(crate) struct VoiceDownloadWorker {
    /// Operation generation shared by the workers in a download batch.
    pub(crate) generation: u64,
}

/// Continuous 60fps damped spring physics and state-morphing telemetry for the ChatGPT-style Voice Call orb.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct VoiceOrbPhysicsState {
    /// Continuous unwrapped fluid animation phase in radians (`0.0..TAU`).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) phase_rad: f32,
    /// Secondary counter-rotating orbital shimmer phase in radians (`0.0..TAU`).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) orbit_rad: f32,
    /// Smoothed RMS audio energy envelope (`0.0..=1.0`) with fast attack and smooth release.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) smoothed_energy: f32,
    /// Smoothed 8-band logarithmic spectrum envelopes (`0.0..=1.0` each).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) band_envelopes: [f32; VCALL_ORB_BAND_COUNT],
    /// Smoothly blended state transition progress (`0.0..=1.0`) from `previous_state` to `target_state`.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) state_blend: f32,
    /// Previous lifecycle state blended out during smooth color and motion transitions.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) previous_state: VoiceCallState,
    /// Active target lifecycle state blended toward.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) target_state: VoiceCallState,
    /// Active audio source (`Silent`, `Mic`, or `Tts`) driving harmonic personality.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) audio_source: OrbAudioSource,
    /// Smoothly damped Speaking/TTS radiance factor (`0.0..=1.0`) boosting core luminance and fluid waves.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) speaking_radiance: f32,
    /// Smoothly damped Thinking orbital wave factor (`0.0..=1.0`) driving the traveling orbital crest.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) thinking_orbit: f32,
    /// Smoothly damped Muted stillness factor (`0.0..=1.0`) settling waves into a calm slate ring.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) muted_calm: f32,
}

/// Resolved high-contrast luminous color palette for the ChatGPT-style Voice Call orb.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct VoiceOrbPalette {
    /// Deep spherical shadow tone anchoring the lower hemisphere.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) core_deep: Color,
    /// Vibrant mid-sphere body hue.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) core_mid: Color,
    /// Luminous upper-hemisphere highlight hue.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) core_bright: Color,
    /// Primary swirling cloud ribbon and outer harmonic wave tint.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) ribbon_primary: Color,
    /// Secondary counter-flowing luminous cloud and inner harmonic wave tint.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) ribbon_secondary: Color,
    /// Ambient Gaussian bloom tint around the sphere.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) halo_glow: Color,
    /// Crisp rim highlight and radiant center luminance boost tint.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) specular_core: Color,
    /// Whether the active surface background is dark.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) is_dark: bool,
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
    /// Optional shared reactive agent client state supplying 60Hz dual-source orb audio telemetry.
    #[debug(skip)]
    #[prop(custom)]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) state: Option<AgentClientState>,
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
