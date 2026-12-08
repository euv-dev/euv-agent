use super::*;

/// Canonical easing curve shared across every micro-interaction, view switch, modal, drawer, and reveal transition.
pub const MOTION_EASE_DEFAULT: Easing = Easing::EaseOutCubic;

/// Micro-interaction transition duration in seconds (`120ms`).
pub const APP_MOTION_MICRO_SECS: f32 = 0.12;

/// Center view switch entrance duration in seconds (`180ms`).
pub const MOTION_VIEW_SECS: f32 = 0.18;

/// Expand/reveal section entrance duration in seconds (`180ms`).
pub const MOTION_REVEAL_SECS: f32 = 0.18;

/// Modal and Command Palette entrance duration in seconds (`220ms`).
pub const MOTION_MODAL_SECS: f32 = 0.22;

/// Modal and Command Palette dismiss duration in seconds (`180ms`).
pub const MOTION_MODAL_EXIT_SECS: f32 = 0.18;

/// Slide-over drawer entrance duration in seconds (`220ms`).
pub const MOTION_DRAWER_SECS: f32 = 0.22;

/// Slide-over drawer exit duration in seconds (`180ms`).
pub const MOTION_DRAWER_EXIT_SECS: f32 = 0.18;

/// Slide-over drawer partial-drag snap-back duration in seconds (`160ms`).
pub const MOTION_DRAWER_SNAP_SECS: f32 = 0.16;

/// Full-screen edge-to-edge overlay entrance duration in seconds (`260ms`).
pub const MOTION_FULLSCREEN_SECS: f32 = 0.26;

/// Full-screen edge-to-edge overlay dismiss duration in seconds (`220ms`).
pub const MOTION_FULLSCREEN_EXIT_SECS: f32 = 0.22;

/// Upward settle offset in logical pixels for center view switches (`14px`).
pub const MOTION_VIEW_ENTER_Y_PX: f32 = 14.0;

/// Upward settle offset in logical pixels for modal dialog entrances (`18px`).
pub const MOTION_MODAL_ENTER_Y_PX: f32 = 18.0;

/// Fallback vertical slide offset in logical pixels for full-screen edge-to-edge overlays when viewport layout height is not yet computed (`220px`).
pub const MOTION_FULLSCREEN_ENTER_Y_PX: f32 = 220.0;

/// Viewport height ratio used to compute dynamic vertical slide distance for full-screen overlays (`28%`).
pub const MOTION_FULLSCREEN_SLIDE_RATIO: f32 = 0.28;

/// Minimum vertical slide distance in logical pixels for full-screen edge-to-edge overlays (`140px`).
pub const MOTION_FULLSCREEN_SLIDE_MIN_PX: f32 = 140.0;

/// Maximum vertical slide distance in logical pixels for full-screen edge-to-edge overlays (`320px`).
pub const MOTION_FULLSCREEN_SLIDE_MAX_PX: f32 = 320.0;

/// Subtle entrance and exit scale factor for full-screen edge-to-edge overlays (`0.97 -> 1.0`).
pub const MOTION_FULLSCREEN_FROM_SCALE: f32 = 0.97;

/// Initial opacity for full-screen overlay backdrop scrim and sliding sheet entrances (`0.0 -> 1.0`).
pub const MOTION_FULLSCREEN_FROM_OPACITY: f32 = 0.0;

/// Upward settle offset in logical pixels for expandable section reveals (`10px`).
pub const MOTION_REVEAL_Y_PX: f32 = 10.0;

/// Initial horizontal slide offset in logical pixels for left-edge slide-over drawers (`-280px`).
pub const MOTION_DRAWER_LEFT_OFFSET_PX: f32 = -280.0;

/// Initial horizontal slide offset in logical pixels for right-edge slide-over drawers (`280px`).
pub const MOTION_DRAWER_RIGHT_OFFSET_PX: f32 = 280.0;

/// Initial subtle opacity for micro-interaction feedback pulses (`0.92`).
pub const MOTION_MICRO_FROM_OPACITY: f32 = 0.92;

/// Initial high-legibility opacity preserved for micro surface tints (`0.96 -> 1.0`).
pub const MOTION_SURFACE_FROM_OPACITY: f32 = 0.96;

/// Initial transparent opacity for view switches, modals, drawers, and reveal entrances (`0.0 -> 1.0`).
pub const MOTION_OVERLAY_FROM_OPACITY: f32 = 0.0;

/// Entrance and exit scale factor for modal dialog cards (`0.94 -> 1.0`).
pub const MOTION_MODAL_FROM_SCALE: f32 = 0.94;
