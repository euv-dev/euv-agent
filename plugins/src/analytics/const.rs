pub(crate) const ANALYTICS_PLUGIN_NAME: &str = "Session Analytics";

pub(crate) const ANALYTICS_PLUGIN_DESC: &str = "Local multi-chart token, model, latency, and 7x24 activity heatmap dashboard across Minute, Hour, Day, Month, and Year granularities.";

pub(crate) const ANALYTICS_PLUGIN_ICON: &str = "analytics";

pub(crate) const ANALYTICS_VIEW_TITLE: &str = "Analytics";

/// Canonical sidebar ordering index for the optional Analytics view.
pub const SIDEBAR_ORDER_ANALYTICS: u16 = 52;

/// Primary slash command opening the local Session Analytics dashboard.
pub const CMD_ANALYTICS: &str = "/analytics";

/// Alias slash command displaying quick token and model usage statistics.
pub const CMD_STATS: &str = "/stats";

pub(crate) const CMD_ANALYTICS_USAGE: &str = "/analytics [min|hour|day|month|year] [model]";

pub(crate) const CMD_ANALYTICS_DESC: &str =
    "Open local Session Analytics and summarize token, model, and activity metrics.";

pub(crate) const CMD_STATS_USAGE: &str = "/stats [min|hour|day|month|year]";

pub(crate) const CMD_STATS_DESC: &str =
    "Display local token usage, top models, and session statistics.";

/// Agent tool name returning aggregated local token, model, and session analytics JSON.
pub const TOOL_ANALYTICS_SUMMARY: &str = "analytics_summary";

pub(crate) const TOOL_ANALYTICS_SUMMARY_DESC: &str = "Aggregate local session token consumption, model share, latency, and thread statistics for Minute, Hour, Day, Month, or Year granularity.";

pub(crate) const SCHEMA_ANALYTICS_SUMMARY: &str = r#"{"type":"object","properties":{"granularity":{"type":"string","enum":["minute","hour","day","month","year"]},"model_id":{"type":"string"}},"additionalProperties":false}"#;

pub(crate) const ANALYTICS_METRIC_TITLE: &str = "Local Session Analytics";

pub(crate) const ANALYTICS_METRIC_TOKENS: &str = "Total Tokens";

pub(crate) const ANALYTICS_METRIC_TURNS: &str = "Turns & Sessions";

pub(crate) const ANALYTICS_METRIC_LATENCY: &str = "Avg Latency";

pub(crate) const ANALYTICS_METRIC_TOP_MODEL: &str = "Top Model";

pub(crate) const ANALYTICS_TABLE_MODELS_TITLE: &str = "Model Token Distribution";

pub(crate) const ANALYTICS_COL_MODEL: &str = "Model";

pub(crate) const ANALYTICS_COL_TOKENS: &str = "Tokens";

pub(crate) const ANALYTICS_COL_SHARE: &str = "Share";

pub(crate) const ANALYTICS_COL_TURNS: &str = "Turns";

pub(crate) const ANALYTICS_COL_LATENCY: &str = "Latency";

pub(crate) const ANALYTICS_JSON_KEY_GRANULARITY: &str = "granularity";

pub(crate) const ANALYTICS_JSON_KEY_MODEL_ID: &str = "model_id";

pub(crate) const ANALYTICS_NO_DATA_LABEL: &str = "None yet";

pub(crate) const ANALYTICS_ARG_MIN: &str = "min";

pub(crate) const ANALYTICS_ARG_MINUTE: &str = "minute";

pub(crate) const ANALYTICS_ARG_HOUR: &str = "hour";

pub(crate) const ANALYTICS_ARG_DAY: &str = "day";

pub(crate) const ANALYTICS_ARG_MONTH: &str = "month";

pub(crate) const ANALYTICS_ARG_YEAR: &str = "year";
