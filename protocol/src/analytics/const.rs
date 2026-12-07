/// Built-in optional plugin identifier for local session analytics and multi-chart reporting.
pub const PLUGIN_ID_BUILTIN_ANALYTICS: &str = "builtin.analytics";

/// Canonical sidebar view identifier for the local session analytics dashboard.
pub const VIEW_ID_ANALYTICS: &str = "view.analytics";

/// Default local persistence filename storing session usage events (`~/.euv-agent/analytics.json`).
pub const ANALYTICS_FILE_NAME: &str = "analytics.json";

/// Maximum retained local usage events in `analytics.json` (ring-capped oldest-first).
pub const ANALYTICS_MAX_EVENTS: usize = 20_000;

/// Number of weekday rows (`Mon..Sun`) in the 7x24 activity heatmap matrix.
pub const ANALYTICS_HEATMAP_DAYS: usize = 7;

/// Number of hour columns (`00..23`) in the 7x24 activity heatmap matrix.
pub const ANALYTICS_HEATMAP_HOURS: usize = 24;

/// Bucket count for `AnalyticsGranularity::Minute` (last 60 minutes).
pub const ANALYTICS_BUCKETS_MINUTE: usize = 60;

/// Bucket count for `AnalyticsGranularity::Hour` (last 24 hours).
pub const ANALYTICS_BUCKETS_HOUR: usize = 24;

/// Bucket count for `AnalyticsGranularity::Day` (last 30 days).
pub const ANALYTICS_BUCKETS_DAY: usize = 30;

/// Bucket count for `AnalyticsGranularity::Month` (last 12 months).
pub const ANALYTICS_BUCKETS_MONTH: usize = 12;

/// Bucket count for `AnalyticsGranularity::Year` (last 5 years).
pub const ANALYTICS_BUCKETS_YEAR: usize = 5;

/// Short display label for minute-level aggregation.
pub const ANALYTICS_GRAN_MINUTE_LABEL: &str = "Min";

/// Short display label for hour-level aggregation.
pub const ANALYTICS_GRAN_HOUR_LABEL: &str = "Hour";

/// Short display label for day-level aggregation.
pub const ANALYTICS_GRAN_DAY_LABEL: &str = "Day";

/// Short display label for month-level aggregation.
pub const ANALYTICS_GRAN_MONTH_LABEL: &str = "Month";

/// Short display label for year-level aggregation.
pub const ANALYTICS_GRAN_YEAR_LABEL: &str = "Year";

/// Display label for interactive chat turn usage events.
pub const ANALYTICS_SOURCE_CHAT_LABEL: &str = "Chat";

/// Display label for scheduled background task usage events.
pub const ANALYTICS_SOURCE_SCHEDULED_LABEL: &str = "Scheduled";

/// Display label for sub-agent collaboration usage events.
pub const ANALYTICS_SOURCE_SUBAGENT_LABEL: &str = "SubAgent";
