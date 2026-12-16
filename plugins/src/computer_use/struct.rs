use super::*;

/// Structured metadata for one running desktop application exposed by the OS accessibility tree.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseAppInfo {
    /// Human-readable application name.
    pub(crate) name: String,
    /// Operating system process identifier when available.
    #[get(type(copy))]
    pub(crate) pid: Option<u32>,
    /// Number of accessible top-level windows currently exposed.
    #[get(type(copy))]
    pub(crate) window_count: usize,
}

/// Structured accessibility tree node captured from a desktop application without screenshots.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseNodeInfo {
    /// Depth relative to the inspected application root (`0` = root).
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Normalized accessibility role (e.g. `button`, `text_field`, `window`).
    pub(crate) role: String,
    /// Human-readable accessible name / label.
    pub(crate) name: String,
    /// Optional current text value or placeholder summary.
    pub(crate) value: String,
    /// Advertised native OS accessibility actions on this element.
    pub(crate) actions: Vec<String>,
    /// Active accessibility state flags (e.g. `focused`, `enabled`, `editable`).
    pub(crate) states: Vec<String>,
}

/// Unified structured report returned by `ComputerUsePlugin` commands and LLM tools.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseReport {
    /// Whether the accessibility operation succeeded.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Active OS accessibility backend label.
    pub(crate) backend: String,
    /// Target application name when scoped to a single application.
    pub(crate) target_app: String,
    /// Human-readable summary or error message.
    pub(crate) summary: String,
    /// Listed running accessible applications (populated by `list_apps` / `status`).
    pub(crate) apps: Vec<ComputerUseAppInfo>,
    /// Captured or matched accessibility elements (populated by `inspect_tree` / `find_elements`).
    pub(crate) nodes: Vec<ComputerUseNodeInfo>,
    /// Whether capture output was truncated by depth or node budgets.
    #[get(type(copy))]
    pub(crate) truncated: bool,
}

/// Optional first-party plugin providing cross-platform OS Accessibility Computer Use via `xa11y`.
#[derive(Clone, Data, Debug)]
pub struct ComputerUsePlugin {
    /// Immutable plugin manifest describing views, commands, and LLM tools.
    pub(crate) manifest: PluginManifest,
    /// Most recent accessibility operation report for workbench inspection.
    #[get(skip)]
    pub(crate) last_report: Option<ComputerUseReport>,
}
