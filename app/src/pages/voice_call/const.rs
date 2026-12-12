use super::*;

/// Header caller identity displayed at the top of the full-screen Voice Call screen.
pub const VCALL_TITLE: &str = "euv-agent";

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

/// Accessible label for the top-left frosted Minimize Voice Call button.
pub const VCALL_A11Y_MINIMIZE: &str = "Minimize voice call";

/// Accessible label for the top-center HD application logo card inside Voice Call.
pub const VCALL_A11Y_APP_LOGO: &str = "Euv Agent HD logo";

/// Accessible label for the live `MM:SS` call duration timer readout.
pub const VCALL_A11Y_TIMER: &str = "Call duration timer";

/// Accessible label for toggling live Speaker audio output.
pub const VCALL_A11Y_SPEAKER: &str = "Toggle call speaker";

/// Accessible label for ending the active voice call.
pub const VCALL_A11Y_END_CALL: &str = "End active voice call";

/// Accessible label for toggling microphone mute.
pub const VCALL_A11Y_MUTE: &str = "Toggle microphone mute";

/// Accessible label for the floating minimized active-call pill restoring full-screen view.
pub const VCALL_A11Y_MINI_PILL: &str = "Return to active voice call";

/// Accessible label for the floating mini-pill quick Mute toggle button.
pub const VCALL_A11Y_MINI_MUTE: &str = "Quick toggle call mute";

/// Accessible label for the floating mini-pill quick red End Call button.
pub const VCALL_A11Y_MINI_END: &str = "Quick end active voice call";

/// Accessible label for the animated GPU Voice Orb canvas.
pub(crate) const VCALL_A11Y_ORB: &str = "Live voice energy orb";

/// Case-insensitive status hint substring indicating active background model download.
pub(crate) const VCALL_HINT_DOWNLOADING_LC: &str = "downloading";

/// Edge dimension in logical pixels for the fluid GPU Voice Orb canvas on standard viewports.
pub(crate) const VCALL_ORB_STAGE_PX: f32 = 216.0;

/// Edge dimension in logical pixels for the fluid GPU Voice Orb canvas on compact mobile heights.
pub(crate) const VCALL_ORB_STAGE_COMPACT_PX: f32 = 120.0;

/// Square logical dimension for the top-center HD app logo card on compact mobile heights.
pub(crate) const VCALL_LOGO_CARD_COMPACT_PX: f32 = 56.0;

/// Corner radius in logical pixels for the compact top-center HD app logo rounded squircle.
pub(crate) const VCALL_LOGO_CARD_COMPACT_RADIUS_PX: f32 = 14.0;

/// Maximum logical width of the borderless live caption text under the Voice Orb.
pub(crate) const VCALL_CAPTION_MAX_WIDTH_PX: f32 = 420.0;

/// Circular diameter in logical pixels for the top-left frosted Minimize button (`44px`).
pub(crate) const VCALL_MINIMIZE_BTN_PX: f32 = 44.0;

/// Vector icon size inside the top-left frosted Minimize button (`18px`).
pub(crate) const VCALL_MINIMIZE_ICON_PX: f32 = 18.0;

/// Square logical dimension in pixels for the top-center HD app logo card (`70px`).
pub(crate) const VCALL_LOGO_CARD_PX: f32 = 70.0;

/// Corner radius in logical pixels for the top-center HD app logo rounded squircle (`18px`).
pub(crate) const VCALL_LOGO_CARD_RADIUS_PX: f32 = 18.0;

/// Circular diameter in logical pixels for all 3 bottom phone-call action buttons (`64px`).
pub(crate) const VCALL_ACTION_BTN_PX: f32 = 64.0;

/// Vector icon size inside the 3 bottom phone-call action circular buttons (`25px`).
pub(crate) const VCALL_ACTION_ICON_PX: f32 = 25.0;

/// Maximum horizontal width in logical pixels of the 3-column bottom call action bar.
pub(crate) const VCALL_BOTTOM_BAR_MAX_W_PX: f32 = 340.0;

/// Fixed logical column width for each of the 3 bottom call action columns preventing horizontal jitter on label change.
pub(crate) const VCALL_ACTION_COL_WIDTH_PX: f32 = 86.0;

/// Fixed single-line logical height for bottom call action labels preventing vertical jitter on text updates.
pub(crate) const VCALL_ACTION_LABEL_HEIGHT_PX: f32 = 20.0;

/// Invariant circular button border width in logical pixels (`COLOR_TRANSPARENT` when inactive) preventing paint/layout shift.
pub(crate) const VCALL_BTN_BORDER_PX: f32 = 1.5;

/// Fixed logical height for the top live `MM:SS` timer slot preventing vertical jitter during ticks.
pub(crate) const VCALL_TIMER_SLOT_HEIGHT_PX: f32 = 38.0;

/// Fixed logical height for the centered live caption slot preventing orb displacement when mute or captions change.
pub(crate) const VCALL_CAPTION_SLOT_HEIGHT_PX: f32 = 44.0;

/// Minimum pointer travel distance in logical pixels before a mini-pill gesture transitions from tap to drag.
pub(crate) const VCALL_MINI_DRAG_THRESHOLD_PX: f32 = 6.0;

/// Safe-area inset margin in logical pixels keeping the draggable mini-pill inside viewport boundaries.
pub(crate) const VCALL_MINI_EDGE_MARGIN_PX: f32 = 8.0;

/// Fallback logical width of the minimized voice call pill prior to first layout pass.
pub(crate) const VCALL_MINI_FALLBACK_W_PX: f32 = 186.0;

/// Fallback logical height of the minimized voice call pill prior to first layout pass.
pub(crate) const VCALL_MINI_FALLBACK_H_PX: f32 = 42.0;

/// Iconic vivid red idle fill for the centered End Call button (`#E53935`).
pub(crate) const VCALL_END_RED: Color = Color::rgb(229, 57, 53);

/// Vivid red hover fill for the centered End Call button (`#D32F2F`).
pub(crate) const VCALL_END_RED_HOVER: Color = Color::rgb(211, 47, 47);

/// Pure crisp white glyph color for destructive End Call handset icon.
pub(crate) const VCALL_PURE_WHITE: Color = Color::rgb(255, 255, 255);

/// Crisp deep charcoal icon color for active luminous white Speaker / Mute circular buttons.
pub(crate) const VCALL_ACTIVE_DARK_ICON: Color = Color::rgb(20, 24, 32);

/// Live green status indicator dot color inside the minimized floating call mini-pill (`#22C55E`).
pub(crate) const VCALL_LIVE_GREEN: Color = Color::rgb(34, 197, 94);

/// Mini-pill quick action circular button diameter (`30px`).
pub(crate) const VCALL_MINI_BTN_PX: f32 = 30.0;

/// Mini-pill quick action icon size (`14px`).
pub(crate) const VCALL_MINI_ICON_PX: f32 = 14.0;

/// Mini-pill HD brand logo square dimension (`26px`).
pub(crate) const VCALL_MINI_LOGO_PX: f32 = 26.0;

/// Viewport height breakpoint below which the Voice Orb switches to compact height for short phones.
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
pub(crate) const VCALL_SESSION_FALLBACK: &str = "Session";
pub(crate) const VOICE_MODEL_DOWNLOAD_COUNT_BITS: u32 = 32;
pub(crate) const VOICE_MODEL_DOWNLOAD_COUNT_MASK: u64 = u32::MAX as u64;
