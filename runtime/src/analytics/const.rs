/// Canonical weekday short labels ordered Monday (`0`) through Sunday (`6`).
pub const ANALYTICS_WEEKDAY_LABELS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Token divisor (`1,000,000`) converting per-million-token pricing into per-token unit cost.
pub const ANALYTICS_TOKENS_PER_MILLION: f64 = 1_000_000.0;

/// Weighted `tau` coefficient applied to uncached prompt tokens (`alpha_u`).
pub const ANALYTICS_TAU_WEIGHT_UNCACHED: f64 = 1.0;

/// Weighted `tau` coefficient applied to cached prompt-read tokens (`alpha_c`).
pub const ANALYTICS_TAU_WEIGHT_CACHED: f64 = 0.2;

/// Weighted `tau` coefficient applied to output/completion tokens (`alpha_o`).
pub const ANALYTICS_TAU_WEIGHT_OUTPUT: f64 = 4.0;

pub(crate) const ANALYTICS_SECS_PER_MINUTE: i64 = 60;
pub(crate) const ANALYTICS_SECS_PER_HOUR: i64 = 3_600;
pub(crate) const ANALYTICS_SECS_PER_DAY: i64 = 86_400;
pub(crate) const ANALYTICS_UNKNOWN_MODEL: &str = "unknown";
pub(crate) const ANALYTICS_UNKNOWN_PROVIDER: &str = "custom";
pub(crate) const ANALYTICS_UNTITLED_THREAD: &str = "Untitled Thread";
pub(crate) const ANALYTICS_FILTER_ALL: &str = "all";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ANALYTICS_VIRTUAL_MEMORY_PREFIX: &str = ":memory:";
