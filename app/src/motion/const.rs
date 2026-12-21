use super::*;

/// Canonical entrance easing curve aligned 1-to-1 with `euv-ui` (`EaseOutQuint`).
pub const MOTION_EASE_DEFAULT: Easing = MOTION_EASE_ENTER;

/// Micro-interaction transition duration in seconds (`220ms`, aligned with `euv-ui` `MOTION_MICRO_SECS`).
pub const APP_MOTION_MICRO_SECS: f32 = MOTION_MICRO_SECS;

/// Center view switch entrance duration in seconds (`220ms`).
pub const MOTION_VIEW_SECS: f32 = MOTION_MICRO_SECS;

/// Expand/reveal section entrance duration in seconds (`220ms`).
pub const MOTION_REVEAL_SECS: f32 = MOTION_MICRO_SECS;

/// Modal and Command Palette entrance duration in seconds (`300ms`, aligned with `euv-ui` `MOTION_STANDARD_SECS`).
pub const MOTION_MODAL_SECS: f32 = MOTION_STANDARD_SECS;

/// Modal and Command Palette dismiss duration in seconds (`300ms`, symmetric with `euv-ui` `EuvModal`).
pub const MOTION_MODAL_EXIT_SECS: f32 = MOTION_STANDARD_SECS;

/// Slide-over drawer and bottom-sheet entrance duration in seconds (`300ms`, aligned with `euv-ui` `MOTION_STANDARD_SECS`).
pub const MOTION_DRAWER_SECS: f32 = MOTION_STANDARD_SECS;

/// Slide-over drawer and bottom-sheet exit duration in seconds (`300ms`, symmetric with entrance).
pub const MOTION_DRAWER_EXIT_SECS: f32 = MOTION_STANDARD_SECS;

/// Floating popover open/close transition duration in seconds (`300ms`, aligned with `ui-standards.md` §1.2 `MOTION_STANDARD_SECS`).
pub const MOTION_POPOVER_SECS: f32 = MOTION_STANDARD_SECS;

/// Slide-over drawer partial-drag snap-back duration in seconds (`360ms`, aligned with `euv-ui` `MOTION_EMPHASIZED_SECS`).
pub const MOTION_DRAWER_SNAP_SECS: f32 = MOTION_EMPHASIZED_SECS;

/// Full-screen edge-to-edge overlay entrance duration in seconds (`360ms`, aligned with `euv-ui` `MOTION_EMPHASIZED_SECS`).
pub const MOTION_FULLSCREEN_SECS: f32 = MOTION_EMPHASIZED_SECS;

/// Full-screen edge-to-edge overlay dismiss duration in seconds (`300ms`, aligned with `euv-ui` `MOTION_STANDARD_SECS`).
pub const MOTION_FULLSCREEN_EXIT_SECS: f32 = MOTION_STANDARD_SECS;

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

/// Scroll-driven chrome auto-hide exit duration in seconds (`220ms`, aligned with `euv-ui` `MOTION_MICRO_SECS`).
pub const MOTION_CHROME_HIDE_SECS: f32 = MOTION_MICRO_SECS;

/// Scroll-driven chrome auto-reveal entrance duration in seconds (`300ms`, aligned with `euv-ui` `MOTION_STANDARD_SECS`).
pub const MOTION_CHROME_SHOW_SECS: f32 = MOTION_STANDARD_SECS;

/// Fallback upward slide distance in logical pixels when top chrome layout height is unavailable (`64px`).
pub const MOTION_CHROME_TOP_FALLBACK_Y_PX: f32 = 64.0;

/// Fallback downward slide distance in logical pixels when bottom composer chrome layout height is unavailable (`128px`).
pub const MOTION_CHROME_BOTTOM_FALLBACK_Y_PX: f32 = 128.0;

/// Vertical lift offset in logical pixels for top-anchored floating popover entrances and exits (`-8px`).
pub const MOTION_POPOVER_OFFSET_Y_PX: f32 = -8.0;

/// Vertical lift offset in logical pixels for bottom-anchored floating popover entrances and exits (`+8px`).
pub const MOTION_POPOVER_BOTTOM_OFFSET_Y_PX: f32 = 8.0;

/// Subtle scale factor for floating popover entrances and exits (`0.96 -> 1.0`).
pub const MOTION_POPOVER_FROM_SCALE: f32 = 0.96;
