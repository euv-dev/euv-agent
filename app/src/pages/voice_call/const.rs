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

/// Accessible label for the live voice call status indicator pill.
pub const VCALL_A11Y_STATUS_BADGE: &str = "Voice call status";

/// Number of logarithmic audio spectrum bands driving directional orb modulation.
pub const VCALL_ORB_BAND_COUNT: usize = 8;

/// High-resolution angular perimeter point count per smooth anti-aliased orb contour (`>= 128`).
pub const VCALL_ORB_PERIMETER_POINTS: usize = 128;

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

/// Minimum clamped physics step delta in seconds preventing degenerate zero-step divisions.
pub(crate) const VCALL_ORB_MIN_DT_SECS: f32 = 0.000_1;

/// Maximum clamped physics step delta in seconds preventing huge jumps after tab/app resume.
pub(crate) const VCALL_ORB_MAX_DT_SECS: f32 = 0.05;

/// Reference animation cadence in frames per second for dt-normalized spring damping.
pub(crate) const VCALL_ORB_FRAME_HZ: f32 = 60.0;

/// Fast RMS energy attack smoothing factor at 60fps (`~0.35`).
pub(crate) const VCALL_ORB_ATTACK_COEFF: f32 = 0.35;

/// Smooth fluid RMS energy release smoothing factor at 60fps (`~0.09`).
pub(crate) const VCALL_ORB_RELEASE_COEFF: f32 = 0.09;

/// Fast per-band spectrum attack smoothing factor at 60fps (`~0.38`).
pub(crate) const VCALL_ORB_BAND_ATTACK_COEFF: f32 = 0.38;

/// Smooth per-band spectrum release smoothing factor at 60fps (`~0.11`).
pub(crate) const VCALL_ORB_BAND_RELEASE_COEFF: f32 = 0.11;

/// Smooth state transition crossfade speed (`~220ms` full morph between call states).
pub(crate) const VCALL_ORB_STATE_BLEND_RATE: f32 = 4.6;

/// Smooth exponential damping factor for state personality weights (`speaking`, `thinking`, `muted`).
pub(crate) const VCALL_ORB_MODE_DAMP_COEFF: f32 = 0.14;

/// Resting core sphere radius fraction of available orb stage radius (`48%`).
pub(crate) const VCALL_ORB_BASE_RADIUS_RATIO: f32 = 0.48;

/// Dynamic core radius gain during active user speech (`+28%` relative sphere growth at full RMS).
pub(crate) const VCALL_ORB_SCALE_BOOST_MIC: f32 = 0.135;

/// Dynamic core radius gain during active AI TTS speech (`+38%` relative sphere growth at full RMS).
pub(crate) const VCALL_ORB_SCALE_BOOST_TTS: f32 = 0.182;

/// Minimum clamped core sphere radius fraction of available stage radius.
pub(crate) const VCALL_ORB_MIN_CORE_RATIO: f32 = 0.44;

/// Maximum clamped core sphere radius fraction ensuring outer harmonic waves never clip bounds.
pub(crate) const VCALL_ORB_MAX_CORE_RATIO: f32 = 0.70;

/// Crisp glass core rim highlight stroke width in logical pixels.
pub(crate) const VCALL_ORB_RIM_STROKE_PX: f32 = 1.4;

/// Number of subdivided arc segments along the tapered specular rim catchlight and thinking comet.
pub(crate) const VCALL_ORB_SPEC_ARC_STEPS: usize = 32;

/// Fixed logical height of the top-bar live voice call status pill preventing layout jitter.
pub(crate) const VCALL_STATUS_PILL_HEIGHT_PX: f32 = 28.0;

/// Circular diameter of the live colored state indicator dot inside the top-bar status pill.
pub(crate) const VCALL_STATUS_DOT_PX: f32 = 7.0;

/// Deep ocean sapphire base for `Listening` mode on dark surfaces.
pub(crate) const VCALL_ORB_LISTEN_DEEP_DARK: Color = Color::rgb(3, 83, 164);

/// Vivid ocean blue base for `Listening` mode on light surfaces.
pub(crate) const VCALL_ORB_LISTEN_DEEP_LIGHT: Color = Color::rgb(2, 103, 193);

/// Vivid sky azure midtone for `Listening` mode.
pub(crate) const VCALL_ORB_LISTEN_MID: Color = Color::rgb(14, 165, 233);

/// Luminous sky-cyan highlight for `Listening` mode.
pub(crate) const VCALL_ORB_LISTEN_BRIGHT: Color = Color::rgb(125, 211, 252);

/// Primary flowing cloud ribbon tint for `Listening` mode.
pub(crate) const VCALL_ORB_LISTEN_RIBBON_A: Color = Color::rgb(56, 189, 248);

/// Secondary oceanic cloud ribbon tint for `Listening` mode.
pub(crate) const VCALL_ORB_LISTEN_RIBBON_B: Color = Color::rgb(2, 132, 199);

/// Crisp glacier-white specular highlight for `Listening` mode.
pub(crate) const VCALL_ORB_LISTEN_SPEC: Color = Color::rgb(240, 249, 255);

/// Rich cobalt-cyan base for `Speaking` mode.
pub(crate) const VCALL_ORB_SPEAK_DEEP: Color = Color::rgb(2, 132, 199);

/// Electric cyan midtone for `Speaking` mode.
pub(crate) const VCALL_ORB_SPEAK_MID: Color = Color::rgb(6, 182, 212);

/// Radiant cyan-ice highlight for `Speaking` mode.
pub(crate) const VCALL_ORB_SPEAK_BRIGHT: Color = Color::rgb(103, 232, 249);

/// Primary luminous cyan wave tint for `Speaking` mode.
pub(crate) const VCALL_ORB_SPEAK_RIBBON_A: Color = Color::rgb(34, 211, 238);

/// Secondary sky-white fluid wave tint for `Speaking` mode.
pub(crate) const VCALL_ORB_SPEAK_RIBBON_B: Color = Color::rgb(186, 230, 253);

/// Midnight indigo base for `Thinking` and `Transcribing` modes.
pub(crate) const VCALL_ORB_THINK_DEEP: Color = Color::rgb(49, 46, 129);

/// Electric indigo midtone for `Thinking` and `Transcribing` modes.
pub(crate) const VCALL_ORB_THINK_MID: Color = Color::rgb(99, 102, 241);

/// Luminous lavender-violet highlight for `Thinking` and `Transcribing` modes.
pub(crate) const VCALL_ORB_THINK_BRIGHT: Color = Color::rgb(167, 139, 250);

/// Primary orbital wave tint for `Thinking` mode.
pub(crate) const VCALL_ORB_THINK_RIBBON_A: Color = Color::rgb(129, 140, 248);

/// Secondary periwinkle shimmer tint for `Thinking` mode.
pub(crate) const VCALL_ORB_THINK_RIBBON_B: Color = Color::rgb(196, 181, 253);

/// Crisp violet-white specular core for `Thinking` mode.
pub(crate) const VCALL_ORB_THINK_SPEC: Color = Color::rgb(238, 242, 255);

/// Calm marine blue base for `Connecting` and `Inactive` idle breathing modes.
pub(crate) const VCALL_ORB_IDLE_DEEP: Color = Color::rgb(30, 64, 175);

/// Calm mist-sky midtone for `Connecting` and `Inactive` idle breathing modes.
pub(crate) const VCALL_ORB_IDLE_MID: Color = Color::rgb(56, 189, 248);

/// Soft ice-blue highlight for `Connecting` and `Inactive` modes.
pub(crate) const VCALL_ORB_IDLE_BRIGHT: Color = Color::rgb(186, 230, 253);

/// Secondary gentle sky ribbon for `Connecting` and `Inactive` modes.
pub(crate) const VCALL_ORB_IDLE_RIBBON_B: Color = Color::rgb(147, 197, 253);

/// Serene slate base for `Muted` mode.
pub(crate) const VCALL_ORB_MUTE_DEEP: Color = Color::rgb(51, 65, 85);

/// Calm slate midtone for `Muted` mode.
pub(crate) const VCALL_ORB_MUTE_MID: Color = Color::rgb(100, 116, 139);

/// Soft silver-slate highlight for `Muted` mode.
pub(crate) const VCALL_ORB_MUTE_BRIGHT: Color = Color::rgb(148, 163, 184);

/// Secondary silver mist ribbon for `Muted` mode.
pub(crate) const VCALL_ORB_MUTE_RIBBON_B: Color = Color::rgb(203, 213, 225);

/// Subtle slate specular tint for `Muted` mode.
pub(crate) const VCALL_ORB_MUTE_SPEC: Color = Color::rgb(226, 232, 240);

/// English status badge text when actively listening to microphone input.
pub(crate) const VCALL_STATUS_LISTENING: &str = "Listening";

/// English status badge text when AI TTS voice is speaking.
pub(crate) const VCALL_STATUS_SPEAKING: &str = "Speaking";

/// English status badge text when assistant is generating a response.
pub(crate) const VCALL_STATUS_THINKING: &str = "Thinking";

/// English status badge text when transcribing user speech.
pub(crate) const VCALL_STATUS_TRANSCRIBING: &str = "Transcribing";

/// English status badge text while connecting the call session.
pub(crate) const VCALL_STATUS_CONNECTING: &str = "Connecting";

/// English status badge text while the microphone is muted.
pub(crate) const VCALL_STATUS_MUTED: &str = "Muted";

/// English status badge text when a recoverable voice error occurs.
pub(crate) const VCALL_STATUS_ERROR: &str = "Attention";

/// English status badge text when the voice call is idle/ready.
pub(crate) const VCALL_STATUS_READY: &str = "Ready";

/// Simplified Chinese status badge text when listening.
pub(crate) const VCALL_STATUS_ZH_LISTENING: &str = "聆听中";

/// Simplified Chinese status badge text when speaking.
pub(crate) const VCALL_STATUS_ZH_SPEAKING: &str = "播报中";

/// Simplified Chinese status badge text when thinking.
pub(crate) const VCALL_STATUS_ZH_THINKING: &str = "思考中";

/// Simplified Chinese status badge text when transcribing.
pub(crate) const VCALL_STATUS_ZH_TRANSCRIBING: &str = "识别中";

/// Simplified Chinese status badge text when connecting.
pub(crate) const VCALL_STATUS_ZH_CONNECTING: &str = "连接中";

/// Simplified Chinese status badge text when muted.
pub(crate) const VCALL_STATUS_ZH_MUTED: &str = "已静音";

/// Simplified Chinese status badge text on recoverable error.
pub(crate) const VCALL_STATUS_ZH_ERROR: &str = "异常提示";

/// Simplified Chinese status badge text when ready.
pub(crate) const VCALL_STATUS_ZH_READY: &str = "就绪";

/// Fallback thread title label used in minimized voice call pills.
pub(crate) const VCALL_SESSION_FALLBACK: &str = "Session";
pub(crate) const VOICE_MODEL_DOWNLOAD_COUNT_BITS: u32 = 32;
pub(crate) const VOICE_MODEL_DOWNLOAD_COUNT_MASK: u64 = u32::MAX as u64;
