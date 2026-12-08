use super::*;

/// Output serialization format supported by the guaranteed-privacy transcript exporter.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    /// Human-readable full Markdown transcript with collapsible reasoning, tool calls, and dynamic blocks.
    #[default]
    Markdown,
    /// Structured machine-readable JSON transcript preserving chronological timelines, charter, and redaction telemetry.
    Json,
}
