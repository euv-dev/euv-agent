use super::*;

#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
#[link(wasm_import_module = "euv_host")]
unsafe extern "C" {
    /// Returns host Unix epoch milliseconds from the Guest ABI v2 `"euv_host"` bridge.
    ///
    /// # Returns
    ///
    /// - `u64` - Wall-clock Unix epoch milliseconds.
    #[link_name = "now_unix_ms"]
    fn runtime_guest_host_now_unix_ms() -> u64;
}

/// Formats the current wall-clock timestamp with `fmt` using `chrono::Local` on native/browser targets and the Guest ABI v2 `"euv_host::now_unix_ms"` clock under `guest-wasm`.
///
/// # Arguments
///
/// - `&str` - `chrono` strftime format specification.
///
/// # Returns
///
/// - `String` - Formatted timestamp string.
#[must_use]
pub(crate) fn format_runtime_local_timestamp(fmt: &str) -> String {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let ms: i64 = i64::try_from(current_runtime_epoch_ms()).unwrap_or(0);
        let dt: DateTime<Utc> = DateTime::from_timestamp_millis(ms).unwrap_or_default();
        dt.format(fmt).to_string()
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        Local::now().format(fmt).to_string()
    }
}

/// Formats the current wall-clock time as `HH:MM:SS` for deterministic audit and event logs.
///
/// # Returns
///
/// - `String` - Formatted timestamp string.
#[must_use]
pub(crate) fn current_runtime_timestamp() -> String {
    format_runtime_local_timestamp(RUNTIME_TS_FORMAT)
}

/// Returns the current wall-clock Unix epoch timestamp in milliseconds.
///
/// # Returns
///
/// - `u64` - Epoch milliseconds (`0` if clock precedes Unix epoch).
#[must_use]
pub(crate) fn current_runtime_epoch_ms() -> u64 {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        unsafe { runtime_guest_host_now_unix_ms() }
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        Local::now().timestamp_millis().max(0) as u64
    }
}

/// Returns the current wall-clock Unix epoch timestamp in seconds.
///
/// # Returns
///
/// - `u64` - Epoch seconds (`0` if clock precedes Unix epoch).
#[must_use]
pub(crate) fn current_runtime_epoch_secs() -> u64 {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        current_runtime_epoch_ms() / 1_000
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        Local::now().timestamp().max(0) as u64
    }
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
