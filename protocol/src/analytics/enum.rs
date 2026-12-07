use super::*;

/// Supported time-series aggregation granularities for local session analytics charts.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalyticsGranularity {
    /// Per-minute buckets covering the most recent 60 minutes (`HH:MM`).
    Minute,
    /// Per-hour buckets covering the most recent 24 hours (`HH:00`).
    Hour,
    /// Per-day buckets covering the most recent 30 days (`MM-DD`).
    #[default]
    Day,
    /// Per-month buckets covering the most recent 12 months (`YYYY-MM`).
    Month,
    /// Per-year buckets covering the most recent 5 years (`YYYY`).
    Year,
}

/// Execution source category recorded alongside each [`SessionUsageEvent`].
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageEventSource {
    /// Interactive foreground chat turn initiated by the user.
    #[default]
    Chat,
    /// Background recurring task executed by the agent-internal scheduler.
    Scheduled,
    /// Autonomous worker turn executed by a sub-agent or swarm collaborator.
    SubAgent,
}
