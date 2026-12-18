use super::*;

/// Returns the default `auto_hide_chrome_on_scroll` preference (`true`) for serde deserialization.
///
/// # Returns
///
/// - `bool` - Default scroll-to-hide chrome flag (`true`).
#[must_use]
pub(crate) fn default_auto_hide_chrome() -> bool {
    DEFAULT_AUTO_HIDE_CHROME_ON_SCROLL
}

/// Returns the default right Code Explorer panel width in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default right explorer panel width (`300.0`).
#[must_use]
pub(crate) fn default_right_explorer_width_px() -> f32 {
    DEFAULT_RIGHT_EXPLORER_WIDTH_PX
}

/// Returns the default docked Code Viewer panel width in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default docked code viewer width (`520.0`).
#[must_use]
pub(crate) fn default_code_viewer_width_px() -> f32 {
    DEFAULT_CODE_VIEWER_WIDTH_PX
}

/// Returns the default maximum concurrent sub-agent count for serde deserialization.
///
/// # Returns
///
/// - `usize` - Default maximum concurrent sub-agent count (`6`).
#[must_use]
pub(crate) fn default_max_subagents() -> usize {
    DEFAULT_MAX_SUBAGENTS
}

/// Returns the default compaction keep-ratio percentage (`35%`) for serde deserialization.
///
/// # Returns
///
/// - `u8` - Default percentage of context preserved verbatim during compaction.
#[must_use]
pub(crate) fn default_auto_compact_keep_ratio_pct() -> u8 {
    DEFAULT_AUTO_COMPACT_KEEP_RATIO_PCT
}
