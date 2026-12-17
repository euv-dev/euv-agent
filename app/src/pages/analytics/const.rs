/// Header title displayed at the top of the Local Session Analytics dashboard.
pub const ANALYTICS_PAGE_TITLE: &str = "Analytics";

/// Accessibility label for the analytics refresh icon button.
pub const ANALYTICS_A11Y_REFRESH: &str = "Refresh Analytics";

/// Accessibility label for the 7x24 token activity heatmap canvas.
pub const ANALYTICS_A11Y_HEATMAP: &str = "Weekly 24-hour token activity heatmap";

/// Filter chip label showing usage across all configured models.
pub const ANALYTICS_FILTER_ALL_LABEL: &str = "All Models";

/// KPI card 1 label displaying total token consumption.
pub const ANALYTICS_KPI_TOKENS_LABEL: &str = "Total Tokens";

/// KPI card 2 label displaying local turns and active threads.
pub const ANALYTICS_KPI_TURNS_LABEL: &str = "Sessions & Turns";

/// KPI card 3 label displaying tool call count and average latency.
pub const ANALYTICS_KPI_TOOLS_LABEL: &str = "Tools & Latency";

/// KPI card 4 label displaying top model and turn success rate.
pub const ANALYTICS_KPI_MODEL_LABEL: &str = "Top Model";

/// KPI card 5 label displaying prompt input cache hit rate and cached tokens.
pub const ANALYTICS_KPI_CACHE_LABEL: &str = "Cache Hit Rate";

/// Fallback value displayed when no usage events have been recorded yet.
pub const ANALYTICS_NONE_YET: &str = "None yet";

/// Section title for the multi-series token and turn time-series line chart.
pub const ANALYTICS_SEC_TREND_TITLE: &str = "Token Consumption Trend";

/// Series name for total tokens in the line chart.
pub const ANALYTICS_SERIES_TOTAL: &str = "Total";

/// Series name for prompt/input tokens in the line chart.
pub const ANALYTICS_SERIES_PROMPT: &str = "Prompt";

/// Series name for completion/output tokens in the line chart.
pub const ANALYTICS_SERIES_COMPLETION: &str = "Completion";

/// Series name for cached prompt read tokens in the line chart.
pub const ANALYTICS_SERIES_CACHED: &str = "Cached";

/// Section title for the 7x24 weekday-by-hour activity heatmap.
pub const ANALYTICS_SEC_HEATMAP_TITLE: &str = "24h x 7d Activity Heatmap";

/// Legend low-activity label beside the heatmap intensity swatches.
pub const ANALYTICS_HEATMAP_LESS: &str = "Less";

/// Legend high-activity label beside the heatmap intensity swatches.
pub const ANALYTICS_HEATMAP_MORE: &str = "More";

/// Hour axis tick captions painted along the top of the 7x24 heatmap.
pub const ANALYTICS_HEATMAP_HOUR_TICKS: [(usize, &str); 5] =
    [(0, "00"), (6, "06"), (12, "12"), (18, "18"), (23, "23")];

/// Normalized blend levels for the 5 heatmap intensity legend steps.
pub const ANALYTICS_HEATMAP_LEGEND_STEPS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// Section title for the per-model token distribution bar chart and table.
pub const ANALYTICS_SEC_MODELS_TITLE: &str = "Model Distribution";

/// Empty notice displayed inside the model distribution card before any turns are recorded.
pub const ANALYTICS_MODELS_EMPTY: &str =
    "Run a chat turn, sub-agent, or scheduled task to populate model distribution.";

/// Section title for the local sessions breakdown card.
pub const ANALYTICS_SEC_SESSIONS_TITLE: &str = "Local Sessions";

/// Empty notice displayed inside the local sessions card before any turns are recorded.
pub const ANALYTICS_SESSIONS_EMPTY: &str = "No recorded session activity yet.";

/// Table header caption for model column.
pub const ANALYTICS_HDR_MODEL: &str = "Model";

/// Table header caption for token share column.
pub const ANALYTICS_HDR_SHARE: &str = "Share";

/// Table header caption for turns and latency column.
pub const ANALYTICS_HDR_METRICS: &str = "Turns · Latency · Ok";

/// Placeholder shown for unavailable KPI averages when zero turns have been recorded.
pub const ANALYTICS_DASH_EMPTY: &str = "--";

/// Compact viewport width threshold switching Analytics cards and rows to tight mobile spacing.
pub(crate) const ANALYTICS_COMPACT_BP_PX: f32 = 600.0;

/// Desktop viewport width threshold expanding the Analytics KPI grid from 2x2 to 4 columns.
pub(crate) const ANALYTICS_WIDE_KPI_BP_PX: f32 = 960.0;

/// Tablet viewport width threshold expanding the 5-card Analytics KPI grid to 3 columns.
pub(crate) const ANALYTICS_MID_KPI_BP_PX: f32 = 640.0;

/// Unified height in logical pixels for Analytics model filter pills matching the 28px toolbar rhythm.
pub(crate) const ANALYTICS_FILTER_PILL_HEIGHT_PX: f32 = 28.0;

/// Overlay stack registration name of the unified fullscreen chart viewer.
pub(crate) const ANALYTICS_CHART_FULLSCREEN_OVERLAY_NAME: &str = "ChartFullscreenModal";

/// Accessibility label of the unified fullscreen chart viewer dialog.
pub(crate) const ANALYTICS_CHART_FULLSCREEN_DIALOG_A11Y: &str = "Fullscreen Data Chart Viewer";
