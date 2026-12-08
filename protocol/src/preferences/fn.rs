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
