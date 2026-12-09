/// Icon lookup key for Analytics and metric trend views.
pub const ICON_KEY_ANALYTICS: &str = "analytics";

/// Icon lookup key for Copy clipboard actions.
pub const ICON_KEY_COPY: &str = "copy";

/// Icon lookup key for right-pointing disclosure chevrons.
pub const ICON_KEY_CHEVRON_RIGHT: &str = "chevron_right";

/// Icon lookup key for downward disclosure chevrons.
pub const ICON_KEY_CHEVRON_DOWN: &str = "chevron_down";

/// Icon lookup key for left sidebar layout toggles.
pub const ICON_KEY_SIDEBAR: &str = "sidebar";

/// Icon lookup key for files and folder explorer views.
pub const ICON_KEY_FILES: &str = "files";

/// Icon lookup key for CPU and compute provider views.
pub const ICON_KEY_CPU: &str = "cpu";

/// Icon lookup key alias for model provider views.
pub const ICON_KEY_MODELS: &str = "models";

/// Icon lookup key for gear and configuration views.
pub const ICON_KEY_GEAR: &str = "gear";

/// Icon lookup key alias for application settings views.
pub const ICON_KEY_SETTINGS: &str = "settings";

/// Icon lookup key for creation plus actions.
pub const ICON_KEY_PLUS: &str = "plus";

/// Icon lookup key for light theme sun toggles.
pub const ICON_KEY_SUN: &str = "sun";

/// Icon lookup key for dark theme moon toggles.
pub const ICON_KEY_MOON: &str = "moon";

/// Icon lookup key for refresh and sync actions.
pub const ICON_KEY_REFRESH: &str = "refresh";

/// Icon lookup key for close and dismiss actions.
pub const ICON_KEY_CLOSE: &str = "close";

/// Icon lookup key for drawer navigation menu toggles.
pub const ICON_KEY_MENU: &str = "menu";

/// Icon lookup key for destructive delete actions.
pub const ICON_KEY_TRASH: &str = "trash";

/// Icon lookup key for confirmation checkmarks.
pub const ICON_KEY_CHECK: &str = "check";

/// Icon lookup key for send and submit actions.
pub const ICON_KEY_SEND: &str = "send";

/// Icon lookup key for Voice Call phone handset actions.
pub const ICON_KEY_PHONE: &str = "phone";

/// Icon lookup key for Voice Call hang-up phone-off actions.
pub const ICON_KEY_PHONE_OFF: &str = "phone_off";

/// Icon lookup key for muted microphone actions.
pub const ICON_KEY_MIC_OFF: &str = "mic_off";

/// Icon lookup key for muted speaker audio output actions.
pub const ICON_KEY_VOLUME_OFF: &str = "volume_off";

/// Icon lookup key for phone earpiece / handset receiver audio output routing.
pub const ICON_KEY_EARPIECE: &str = "earpiece";

/// Icon lookup key for wired or USB headphones audio output routing.
pub const ICON_KEY_HEADPHONES: &str = "headphones";

/// Icon lookup key for Bluetooth audio output routing.
pub const ICON_KEY_BLUETOOTH: &str = "bluetooth";

/// Icon lookup key for minimizing full-screen Voice Call into a floating mini-pill.
pub const ICON_KEY_MINIMIZE_CALL: &str = "minimize_call";

/// Icon lookup key for privacy-redacted conversation export actions.
pub const ICON_KEY_EXPORT: &str = "export";

/// Icon lookup key for live Camera capture toggles.
pub const ICON_KEY_CAMERA: &str = "camera";

/// Icon lookup key for Front/Back camera lens flip actions.
pub const ICON_KEY_FLIP_CAMERA: &str = "flip_camera";

/// Icon lookup key for live Screen Share toggles.
pub const ICON_KEY_SCREEN_SHARE: &str = "screen_share";

/// Icon lookup key for warning / approval alert triangles.
pub const ICON_KEY_WARNING: &str = "warning";

/// Optical vector coordinate grid extent (`24x24` standard Lucide and SF Symbols live grid).
pub(crate) const ICON_GRID_UNITS: f32 = 24.0;

/// Minimum clamped edge dimension in logical pixels when rasterizing an icon glyph.
pub(crate) const ICON_MIN_BOUNDS_PX: f32 = 8.0;

/// Canonical optical stroke ratio (`1.75 / 24.0`) shared across every icon for uniform visual weight.
pub(crate) const ICON_STROKE_RATIO: f32 = 1.75 / 24.0;

/// Lower clamp bound for primary icon stroke thickness in logical pixels (aligned 1-to-1 with `euv`).
pub(crate) const ICON_STROKE_MIN_PX: f32 = 1.2;

/// Upper clamp bound for primary icon stroke thickness in logical pixels (aligned 1-to-1 with `euv`).
pub(crate) const ICON_STROKE_MAX_PX: f32 = 2.0;

/// Subtle duotone interior fill alpha derived from the foreground color for Light and Dark parity.
pub(crate) const ICON_DUOTONE_ALPHA: f32 = 0.11;

/// Slightly elevated duotone accent fill alpha for focal sub-surfaces such as sidebar rails and cores.
pub(crate) const ICON_DUOTONE_ACCENT_ALPHA: f32 = 0.14;

/// Secondary interior detail stroke alpha for delicate lines, clock ticks, and glass glints.
pub(crate) const ICON_DETAIL_ALPHA: f32 = 0.72;

/// Slightly softened foreground alpha for underlying silhouettes beneath a crisp diagonal slash.
pub(crate) const ICON_MUTED_GLYPH_ALPHA: f32 = 0.78;

/// Relative stroke weight multiplier for fine interior accent details.
pub(crate) const ICON_DETAIL_STROKE_RATIO: f32 = 0.78;

/// Single-precision Archimedes constant `pi` for arc and radial contour sampling.
pub(crate) const ICON_PI: f32 = std::f32::consts::PI;

/// Single-precision full-turn constant `2 * pi` for closed circular contours.
pub(crate) const ICON_TAU: f32 = std::f32::consts::TAU;

/// Precision gear tooth count for the smooth scalloped Settings contour.
pub(crate) const ICON_GEAR_TEETH: f32 = 8.0;

/// Angular sample count around the closed scalloped Settings gear loop.
pub(crate) const ICON_GEAR_SAMPLES: usize = 64;

/// Inner root radius of the Settings gear valley in `24x24` optical grid units.
pub(crate) const ICON_GEAR_ROOT_RADIUS: f32 = 6.7;

/// Outer crown radius of the Settings gear tooth tip in `24x24` optical grid units.
pub(crate) const ICON_GEAR_TIP_RADIUS: f32 = 9.35;

/// Tooth steepness shaping factor producing crisp flat-crowned scalloped gear teeth.
pub(crate) const ICON_GEAR_TOOTH_SHARPNESS: f32 = 1.48;
