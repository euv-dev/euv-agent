use super::*;

/// Canonical easing curve shared across every micro-interaction, view switch, modal, drawer, and reveal transition.
pub const MOTION_EASE_DEFAULT: Easing = Easing::EaseOutCubic;

/// Micro-interaction transition duration in seconds (`120ms`).
pub const APP_MOTION_MICRO_SECS: f32 = 0.12;

/// Center view switch entrance duration in seconds (`150ms`).
pub const MOTION_VIEW_SECS: f32 = 0.15;

/// Expand/reveal section entrance duration in seconds (`150ms`).
pub const MOTION_REVEAL_SECS: f32 = 0.15;

/// Modal and Command Palette entrance duration in seconds (`180ms`).
pub const MOTION_MODAL_SECS: f32 = 0.18;

/// Modal and Command Palette dismiss duration in seconds (`140ms`).
pub const MOTION_MODAL_EXIT_SECS: f32 = 0.14;

/// Slide-over drawer entrance duration in seconds (`220ms`).
pub const MOTION_DRAWER_SECS: f32 = 0.22;

/// Slide-over drawer exit duration in seconds (`180ms`).
pub const MOTION_DRAWER_EXIT_SECS: f32 = 0.18;

/// Slide-over drawer partial-drag snap-back duration in seconds (`160ms`).
pub const MOTION_DRAWER_SNAP_SECS: f32 = 0.16;

/// Full-screen edge-to-edge overlay entrance duration in seconds (`220ms`).
pub const MOTION_FULLSCREEN_SECS: f32 = 0.22;

/// Full-screen edge-to-edge overlay dismiss duration in seconds (`180ms`).
pub const MOTION_FULLSCREEN_EXIT_SECS: f32 = 0.18;

/// Subtle upward settle offset in logical pixels for center view switches (`4px`).
pub const MOTION_VIEW_ENTER_Y_PX: f32 = 4.0;

/// Subtle upward settle offset in logical pixels for modal dialog entrances (`8px`).
pub const MOTION_MODAL_ENTER_Y_PX: f32 = 8.0;

/// Subtle upward settle offset in logical pixels for full-screen edge-to-edge overlays (`40px`).
pub const MOTION_FULLSCREEN_ENTER_Y_PX: f32 = 40.0;

/// Subtle upward settle offset in logical pixels for expandable section reveals (`4px`).
pub const MOTION_REVEAL_Y_PX: f32 = 4.0;

/// Initial horizontal slide offset in logical pixels for left-edge slide-over drawers (`-280px`).
pub const MOTION_DRAWER_LEFT_OFFSET_PX: f32 = -280.0;

/// Initial horizontal slide offset in logical pixels for right-edge slide-over drawers (`280px`).
pub const MOTION_DRAWER_RIGHT_OFFSET_PX: f32 = 280.0;

/// Initial subtle opacity for micro-interaction feedback pulses (`0.92`).
pub const MOTION_MICRO_FROM_OPACITY: f32 = 0.92;

/// Initial high-legibility opacity for view, modal, and reveal entrances (`0.96 -> 1.0`), preserving WCAG 2.1 AA contrast from frame 1.
pub const MOTION_SURFACE_FROM_OPACITY: f32 = 0.96;

/// Subtle entrance scale for modal dialog cards (`0.96 -> 1.0`).
pub const MOTION_MODAL_FROM_SCALE: f32 = 0.96;
