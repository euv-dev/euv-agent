use super::*;

/// Formats the current wall-clock time as `HH:MM:SS` for deterministic audit and event logs.
///
/// # Returns
///
/// - `String` - Formatted timestamp string.
#[must_use]
pub(crate) fn current_runtime_timestamp() -> String {
    Local::now().format(RUNTIME_TS_FORMAT).to_string()
}

/// Returns the current wall-clock Unix epoch timestamp in milliseconds.
///
/// # Returns
///
/// - `u64` - Epoch milliseconds (`0` if clock precedes Unix epoch).
#[must_use]
pub(crate) fn current_runtime_epoch_ms() -> u64 {
    Local::now().timestamp_millis().max(0) as u64
}

/// Detects the current host [`DevicePlatform`] at compile time.
///
/// # Returns
///
/// - `DevicePlatform` - Active OS platform classification.
#[must_use]
pub(crate) fn detect_host_platform() -> DevicePlatform {
    if cfg!(target_arch = "wasm32") {
        DevicePlatform::Web
    } else if cfg!(target_os = "macos") {
        DevicePlatform::MacOs
    } else if cfg!(target_os = "windows") {
        DevicePlatform::Windows
    } else if cfg!(target_os = "ios") {
        DevicePlatform::Ios
    } else if cfg!(target_os = "android") {
        DevicePlatform::Android
    } else {
        DevicePlatform::Linux
    }
}
