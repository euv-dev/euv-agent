use super::*;

/// Discoverable slash command descriptor powering `EuvCommand` autocomplete palettes.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct CommandCatalogItem {
    /// Primary slash trigger (for example `"/yolo"`).
    pub(crate) trigger: String,
    /// Alternative command triggers or mainstream aliases.
    pub(crate) aliases: Vec<String>,
    /// Concise argument syntax string.
    pub(crate) usage: String,
    /// Short human-readable summary.
    pub(crate) summary: String,
    /// Functional UI category name.
    pub(crate) category: String,
    /// Mainstream agent CLI equivalents supporting this workflow.
    pub(crate) mainstream_equivalents: Vec<String>,
}
