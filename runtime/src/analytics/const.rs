#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ANALYTICS_TMP_EXT: &str = "tmp";

pub(crate) const ANALYTICS_SECS_PER_MINUTE: i64 = 60;

pub(crate) const ANALYTICS_SECS_PER_HOUR: i64 = 3_600;

pub(crate) const ANALYTICS_SECS_PER_DAY: i64 = 86_400;

pub(crate) const ANALYTICS_UNKNOWN_MODEL: &str = "unknown";

pub(crate) const ANALYTICS_UNKNOWN_PROVIDER: &str = "custom";

pub(crate) const ANALYTICS_UNTITLED_THREAD: &str = "Untitled Thread";

pub(crate) const ANALYTICS_FILTER_ALL: &str = "all";

/// Canonical weekday short labels ordered Monday (`0`) through Sunday (`6`).
pub const ANALYTICS_WEEKDAY_LABELS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
