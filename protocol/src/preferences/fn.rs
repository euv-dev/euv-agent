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

/// Returns the default maximum concurrent sub-agent count (`8`) for serde deserialization.
///
/// # Returns
///
/// - `usize` - Default maximum concurrent sub-agent count (`8`).
#[must_use]
pub(crate) fn default_max_subagents() -> usize {
    DEFAULT_MAX_SUBAGENTS
}

/// Returns the default maximum iterative tool call count (`1_024_000`) for serde deserialization.
///
/// # Returns
///
/// - `usize` - Default maximum tool calls per turn.
#[must_use]
pub(crate) fn default_max_tool_calls() -> usize {
    DEFAULT_MAX_TOOL_CALLS
}

/// Returns the default compaction keep-ratio percentage (`10%`) for serde deserialization.
///
/// # Returns
///
/// - `u8` - Default percentage of context preserved verbatim during compaction.
#[must_use]
pub(crate) fn default_auto_compact_keep_ratio_pct() -> u8 {
    DEFAULT_AUTO_COMPACT_KEEP_RATIO_PCT
}

/// Returns the default persisted sandbox mode (`"workspace_write"`) for serde deserialization.
///
/// # Returns
///
/// - `String` - Default sandbox mode label.
#[must_use]
pub(crate) fn default_sandbox_mode() -> String {
    DEFAULT_SANDBOX_MODE.to_string()
}

/// Returns the default persisted sandbox network egress policy (`"deny_all"`) for serde deserialization.
///
/// # Returns
///
/// - `String` - Default sandbox network policy label.
#[must_use]
pub(crate) fn default_sandbox_network() -> String {
    DEFAULT_SANDBOX_NETWORK.to_string()
}

/// Returns the default `sandbox_require_os_isolation` flag (`true`) for serde deserialization.
///
/// # Returns
///
/// - `bool` - Default fail-closed OS-isolation requirement (`true`).
#[must_use]
pub(crate) fn default_sandbox_require_os_isolation() -> bool {
    DEFAULT_SANDBOX_REQUIRE_OS_ISOLATION
}

/// Returns the default distributed signaling server base URL (`https://devhub.vip`) for serde deserialization.
///
/// # Returns
///
/// - `String` - Default signaling server URL.
#[must_use]
pub(crate) fn default_signaling_server_url() -> String {
    DEFAULT_SIGNALING_SERVER_URL.to_string()
}

/// Returns the default hot-update project identifier for serde deserialization.
///
/// # Returns
///
/// - `String` - Default hot-update project name.
#[must_use]
pub(crate) fn default_hot_update_project() -> String {
    DEFAULT_HOT_UPDATE_PROJECT.to_string()
}

/// Returns the default hot-update channel name for serde deserialization.
///
/// # Returns
///
/// - `String` - Default hot-update channel name.
#[must_use]
pub(crate) fn default_hot_update_channel() -> String {
    DEFAULT_HOT_UPDATE_CHANNEL.to_string()
}

/// Trims, rejects empty or NUL-containing entries, and deduplicates a persisted path list while preserving order.
///
/// # Arguments
///
/// - `&[String]` - Raw persisted path entries.
///
/// # Returns
///
/// - `Vec<String>` - Cleaned deduplicated path entries.
#[must_use]
pub(crate) fn sanitize_preference_path_list(items: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(items.len());
    for raw in items {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            continue;
        }
        if !out.iter().any(|existing: &String| existing == trimmed) {
            out.push(trimmed.to_string());
        }
    }
    out
}
