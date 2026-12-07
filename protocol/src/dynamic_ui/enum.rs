use super::*;

/// Semantic color tone mapped directly to `euv_ui::EuvTone`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum DynamicTone {
    /// Neutral muted semantic surface.
    #[default]
    Neutral,
    /// Primary accent semantic surface.
    Primary,
    /// Success semantic surface.
    Success,
    /// Warning semantic surface.
    Warning,
    /// Destructive / danger semantic surface.
    Destructive,
}

/// Visual chart geometry mapped directly to `euv_ui::EuvChartKind`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum DynamicChartKind {
    /// Vertical bar chart.
    #[default]
    Bar,
    /// Continuous line chart.
    Line,
    /// Filled area chart.
    Area,
}

/// Button emphasis level inside dynamic AI `ActionPanel` blocks mapped to `euv_ui::EuvButtonVariant`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum DynamicButtonVariant {
    /// High-emphasis primary action (at most one per `EuvActionRow`).
    Primary,
    /// Secondary neutral surface button.
    Secondary,
    /// Bordered outline button.
    #[default]
    Outline,
    /// Destructive confirmation button.
    Destructive,
    /// Minimal ghost action button.
    Ghost,
}

/// Declarative AI-emitted UI component block rendered natively via canonical `euv-ui` widgets.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "component", rename_all = "snake_case")]
pub enum DynamicUiBlock {
    /// Responsive KPI metric cards rendered via `EuvStatGrid` + `EuvStatCard`.
    MetricGrid {
        /// Section heading text.
        title: String,
        /// Ordered KPI items.
        items: Vec<DynamicMetricItem>,
    },
    /// Semantic status alert rendered via `EuvAlert`.
    Callout {
        /// Alert heading text.
        title: String,
        /// Alert description body.
        description: String,
        /// Semantic tone.
        #[serde(default)]
        tone: DynamicTone,
    },
    /// Interactive sortable/searchable table rendered via `EuvDataGrid`.
    DataTable {
        /// Table heading text.
        title: String,
        /// Column display titles.
        columns: Vec<String>,
        /// Cell matrix aligned with `columns`.
        rows: Vec<Vec<String>>,
    },
    /// Vector chart rendered via `EuvChart`.
    Chart {
        /// Chart heading title.
        title: String,
        /// Chart visual kind.
        #[serde(default)]
        kind: DynamicChartKind,
        /// Ordered series data points.
        points: Vec<DynamicChartDatum>,
    },
    /// Native vector Mermaid diagram rendered via `EuvMermaid`.
    Diagram {
        /// Diagram heading title.
        title: String,
        /// Raw Mermaid syntax payload.
        mermaid_source: String,
    },
    /// Eva Light/Dark Bold syntax-highlighted code viewer rendered via `EuvCodeBlock`.
    CodePreview {
        /// Card heading title.
        title: String,
        /// Display filename shown in code header.
        filename: String,
        /// Programming language identifier.
        language: String,
        /// Raw source code text.
        code: String,
        /// Optional 1-based highlighted line indices.
        #[serde(default)]
        highlight_lines: Vec<usize>,
    },
    /// Interactive code diff rendered via `EuvDiffViewer`.
    DiffPreview {
        /// Card heading title.
        title: String,
        /// Original revision label.
        old_title: String,
        /// Modified revision label.
        new_title: String,
        /// Original source text.
        old_text: String,
        /// Modified source text.
        new_text: String,
        /// Selects side-by-side mode when `true`, unified mode when `false`.
        #[serde(default)]
        side_by_side: bool,
    },
    /// Interactive collapsible JSON inspector rendered via `EuvJsonTree`.
    JsonInspector {
        /// Inspector heading title.
        title: String,
        /// Raw JSON document text.
        json_source: String,
    },
    /// Interactive single-choice user prompt card rendered via `EuvQuestionnaire`.
    Questionnaire {
        /// Stable question identifier for response routing.
        id: String,
        /// Question text shown to the user.
        prompt: String,
        /// Selectable answer options.
        options: Vec<String>,
    },
    /// Interactive button group rendered via `EuvCard` + `EuvActionRow` + `EuvButton`.
    ActionPanel {
        /// Panel heading text.
        title: String,
        /// Supporting description text.
        subtitle: String,
        /// Ordered action items (at most one `Primary` button permitted).
        actions: Vec<DynamicActionItem>,
    },
    /// Horizontal multi-step workflow indicator rendered via `EuvSteps`.
    WorkflowSteps {
        /// Stepper section title.
        title: String,
        /// Ordered step labels.
        labels: Vec<String>,
        /// Zero-based active step index.
        active_index: usize,
    },
    /// Waterfall execution trace rendered via `EuvTrace`.
    ExecutionTrace {
        /// Trace title.
        title: String,
        /// Ordered execution timing spans.
        spans: Vec<DynamicTraceSpan>,
    },
    /// Progress status card rendered via `EuvCard` + `EuvProgress` + `EuvBadge`.
    ProgressCard {
        /// Card heading text.
        title: String,
        /// Supporting progress caption.
        detail: String,
        /// Completion fraction in `0.0..=1.0`.
        progress: f32,
        /// Semantic tone badge.
        #[serde(default)]
        tone: DynamicTone,
    },
    /// Structured key-value summary rendered via `EuvDescriptions`.
    KeyValues {
        /// Summary heading text.
        title: String,
        /// Ordered key-value metadata items.
        items: Vec<DynamicKeyValue>,
    },
    /// Interactive permission confirmation gate with Allow, YOLO, and Deny actions.
    ApprovalGate {
        /// Pending approval identifier.
        approval_id: String,
        /// Gate heading text.
        #[serde(default)]
        title: String,
        /// Target command, path, or URL awaiting approval.
        #[serde(default)]
        command_or_path: String,
        /// Concise risk or policy summary.
        #[serde(default)]
        risk_summary: String,
        /// Whether to render the one-click YOLO promotion shortcut button.
        #[serde(default)]
        allow_yolo_shortcut: bool,
    },
    /// Live Antigravity Swarm summary widget rendered via `EuvCard` + `EuvStatGrid`.
    SwarmSummary {
        /// Swarm display title.
        title: String,
        /// Active swarm goal text.
        goal: String,
        /// Count of actively working members.
        active_workers: usize,
        /// Count of waiting members.
        waiting_workers: usize,
        /// Count of finished or killed workers.
        completed_tasks: usize,
    },
}

/// Ordered segment produced by parsing an AI response containing prose and dynamic UI blocks.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum ParsedResponseSegment {
    /// Standard Markdown prose rendered via `EuvStreamingMarkdown` or `EuvMarkdown`.
    Markdown(String),
    /// Validated native dynamic UI block rendered via `euv-ui` primitives.
    UiBlock(DynamicUiBlock),
    /// Unclosed fenced dynamic UI block received mid-stream, shown as a loading skeleton without flicker.
    StreamingUiPlaceholder {
        /// Opening fence tag (for example `"euv-ui"`).
        tag: String,
        /// Number of payload bytes streamed so far.
        bytes_received: usize,
    },
}
