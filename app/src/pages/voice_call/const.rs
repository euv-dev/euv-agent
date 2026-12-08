/// Header caller identity displayed at the top of the full-screen Voice Call screen.
pub const VCALL_TITLE: &str = "Euv Agent";

/// Accessible label for the root full-screen Voice Call overlay container.
pub const VCALL_OVERLAY_A11Y: &str = "Real-time open-source AI voice call";

/// Quiet pill button label downloading missing open-source local voice models.
pub const VCALL_BTN_DOWNLOAD_MODELS: &str = "Download Voice Models";

/// Instant feedback pill button label shown while local voice models are downloading.
pub const VCALL_BTN_DOWNLOADING_MODELS: &str = "Downloading…";

/// Calm borderless placeholder caption shown while waiting for the user to speak.
pub const VCALL_EMPTY_CAPTION: &str = "Speak naturally…";

/// Calm borderless caption shown when the microphone is muted.
pub const VCALL_MUTED_CAPTION: &str = "Microphone muted";

/// Accessible label for toggling microphone mute.
pub(crate) const VCALL_A11Y_MUTE: &str = "Toggle microphone mute";

/// Accessible label for manually flushing captured speech to local STT.
pub(crate) const VCALL_A11Y_FLUSH: &str = "Send captured speech to model";

/// Accessible label for interrupting active AI speech playback.
pub(crate) const VCALL_A11Y_INTERRUPT: &str = "Interrupt AI speech playback";

/// Accessible label for ending the active voice call.
pub(crate) const VCALL_A11Y_END_CALL: &str = "End active voice call";

/// Accessible label for the animated GPU Voice Orb canvas.
pub(crate) const VCALL_A11Y_ORB: &str = "Live voice energy orb";

/// Case-insensitive status hint substring indicating active background model download.
pub(crate) const VCALL_HINT_DOWNLOADING_LC: &str = "downloading";

/// Edge dimension in logical pixels for the fluid GPU Voice Orb canvas on standard viewports.
pub(crate) const VCALL_ORB_STAGE_PX: f32 = 240.0;

/// Edge dimension in logical pixels for the fluid GPU Voice Orb canvas on compact mobile heights.
pub(crate) const VCALL_ORB_STAGE_COMPACT_PX: f32 = 180.0;

/// Maximum logical width of the borderless live caption text under the Voice Orb.
pub(crate) const VCALL_CAPTION_MAX_WIDTH_PX: f32 = 420.0;

/// Circular diameter in logical pixels for the secondary side controls (`Mute` and `Interrupt`/`Send`).
pub(crate) const VCALL_SIDE_BTN_PX: f32 = 56.0;

/// Circular diameter in logical pixels for the centered destructive `Hang Up` button.
pub(crate) const VCALL_HANGUP_BTN_PX: f32 = 64.0;

/// Vector icon size inside circular secondary phone-call buttons.
pub(crate) const VCALL_SIDE_ICON_PX: f32 = 22.0;

/// Vector icon size inside the centered destructive `Hang Up` circular button.
pub(crate) const VCALL_HANGUP_ICON_PX: f32 = 26.0;

/// Viewport height breakpoint below which the Voice Orb switches to compact height for `360x640` phones.
pub(crate) const VCALL_COMPACT_HEIGHT_BP_PX: f32 = 680.0;

/// Maximum displayed character count for the calm borderless 2-3 line live caption.
pub(crate) const VCALL_CAPTION_MAX_CHARS: usize = 160;

/// Full circle angle in radians (`2 * PI`) for organic harmonic orb wave geometry.
pub(crate) const VCALL_TAU: f32 = 6.283_185_5;

/// Number of smoothly stepped concentric atmospheric glow layers preventing radial banding.
pub(crate) const VCALL_ORB_GLOW_LAYERS: usize = 14;

/// Number of angular perimeter samples per closed organic harmonic fluid contour.
pub(crate) const VCALL_ORB_WAVE_SEGMENTS: usize = 64;

/// Crisp glass core rim highlight stroke width in logical pixels.
pub(crate) const VCALL_ORB_RIM_STROKE_PX: f32 = 1.2;

/// Number of subdivided arc segments along the upper-left glass specular rim catchlight.
pub(crate) const VCALL_ORB_SPEC_ARC_STEPS: usize = 12;

/// Minimum RGB channel spread identifying a chromatic theme primary versus an achromatic neutral primary.
pub(crate) const VCALL_ORB_CHROMA_THRESHOLD: u8 = 28;
