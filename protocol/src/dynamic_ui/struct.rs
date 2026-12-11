use super::*;

/// Single KPI stat entry inside `DynamicUiBlock::MetricGrid`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DynamicMetricItem {
    /// Metric label caption.
    pub(crate) label: String,
    /// Primary displayed metric value.
    pub(crate) value: String,
    /// Delta or trend text displayed below the value.
    pub(crate) delta: String,
    /// Semantic badge tone.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) tone: DynamicTone,
}

/// Single numeric datum plotted inside `DynamicUiBlock::Chart` and `EuvDynamicNode::Chart`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct DynamicChartDatum {
    /// Horizontal axis category label.
    pub(crate) label: String,
    /// Numeric plot value.
    #[get(type(copy))]
    pub(crate) value: f32,
}

/// Single interactive button definition inside `DynamicUiBlock::ActionPanel`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DynamicActionItem {
    /// Visible button label.
    pub(crate) label: String,
    /// Slash command or runtime action dispatched when clicked.
    pub(crate) command: String,
    /// Visual emphasis level obeying `euv-ui` single-primary-per-row discipline.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) variant: DynamicButtonVariant,
}

/// Single execution waterfall span inside `DynamicUiBlock::ExecutionTrace`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct DynamicTraceSpan {
    /// Operation span label.
    pub(crate) name: String,
    /// Elapsed span duration in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: f32,
    /// Relative normalized start offset in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) offset_frac: f32,
    /// Relative normalized width in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) width_frac: f32,
    /// Semantic status tone.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) tone: DynamicTone,
}

/// Single key-value entry inside `DynamicUiBlock::KeyValues` and `EuvDynamicNode::KeyValues`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DynamicKeyValue {
    /// Property key label.
    pub(crate) key: String,
    /// Property value text.
    pub(crate) value: String,
}

/// Single named tab pane inside `EuvDynamicNode::Tabs`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct DynamicTabPane {
    /// Visible tab button label.
    pub(crate) label: String,
    /// Ordered child dynamic nodes rendered when this tab is selected.
    #[serde(default)]
    pub(crate) children: Vec<EuvDynamicNode>,
}

/// Complete segmented output of parsing an AI response stream.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct ParsedAiResponse {
    /// Ordered prose, dynamic UI blocks, and streaming placeholders.
    pub(crate) segments: Vec<ParsedResponseSegment>,
    /// Number of valid dynamic UI blocks extracted.
    #[get(type(copy))]
    pub(crate) ui_block_count: usize,
    /// `true` when an unclosed UI block fence is currently streaming.
    #[get(type(copy))]
    pub(crate) has_pending_ui_stream: bool,
}

/// Cursor-based recursive-descent expression parser evaluating sandboxed [`DynamicLogicOp`] expressions.
#[derive(Data)]
pub(crate) struct DynamicExprParser<'a> {
    /// Tokenized input stream.
    #[get(pub(crate))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tokens: &'a [DynamicExprToken],
    /// Current token index.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) pos: usize,
    /// Active reactive app state map consulted during variable lookups.
    #[get(pub(crate))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) state: &'a BTreeMap<String, serde_json::Value>,
    /// Current recursion depth for stack safety.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) depth: usize,
}
