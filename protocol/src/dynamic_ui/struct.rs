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

/// Real-time scroll viewport metrics captured from a dynamic `Scroll` container or list.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct DynamicScrollMetrics {
    /// Horizontal scroll offset in logical pixels.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) scroll_x: f32,
    /// Vertical scroll offset in logical pixels.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) scroll_y: f32,
    /// Horizontal scroll wheel/pan delta in logical pixels.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) delta_x: f32,
    /// Vertical scroll wheel/pan delta in logical pixels.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) delta_y: f32,
    /// Visible scroll viewport height in logical pixels.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) viewport_height: f32,
    /// Total scrollable content height in logical pixels.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) content_height: f32,
    /// Normalized vertical scroll progress in `0.0..=1.0`.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) progress: f32,
}

/// Structured user interaction or runtime telemetry event captured from a dynamic `LiveEuvApp`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct DynamicUiEventRecord {
    /// Monotonic runtime event sequence identifier.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) seq: u64,
    /// Owning dynamic app identifier.
    #[serde(default)]
    pub(crate) app_id: String,
    /// Event category (`click`, `scroll`, `input`, `toggle`, `slider`, `select`, `tab`, `custom`, `logic_run`).
    #[serde(default)]
    pub(crate) event_type: String,
    /// Target dynamic node identifier or bound `state_key`.
    #[serde(default)]
    pub(crate) target_id: String,
    /// Human-readable label or text content of the interacted element.
    #[serde(default)]
    pub(crate) target_label: String,
    /// Structured JSON payload (coordinates, scroll metrics, clicked item/index, or control value).
    #[serde(default)]
    pub(crate) payload: serde_json::Value,
    /// Epoch timestamp in milliseconds when the event was recorded.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) timestamp_ms: u64,
}

/// Live runtime state and telemetry snapshot for one mounted `LiveEuvApp`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct DynamicAppRuntimeSnapshot {
    /// Stable dynamic app identifier.
    #[serde(default)]
    pub(crate) app_id: String,
    /// Display title of the dynamic app.
    #[serde(default)]
    pub(crate) title: String,
    /// Current live reactive key-value state map.
    #[serde(default)]
    pub(crate) state: BTreeMap<String, serde_json::Value>,
    /// Latest scroll metrics indexed by scroll container `id` or `scroll_state_key`.
    #[serde(default)]
    pub(crate) scroll_positions: BTreeMap<String, DynamicScrollMetrics>,
    /// Most recent user interaction or emitted event for this app.
    #[serde(default)]
    pub(crate) last_event: Option<DynamicUiEventRecord>,
    /// Bounded history of recent events for this app.
    #[serde(default)]
    pub(crate) recent_events: Vec<DynamicUiEventRecord>,
    /// Epoch timestamp in milliseconds of the latest state or event update.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) updated_at_ms: u64,
}

/// Outcome returned by executing a sandboxed [`DynamicLogicOp`] pipeline headlessly or via `run_dynamic_logic`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct DynamicLogicExecutionReport {
    /// Resulting reactive state map after executing the pipeline.
    #[serde(default)]
    pub(crate) state: BTreeMap<String, serde_json::Value>,
    /// Structured events emitted by `DynamicLogicOp::EmitEvent` during execution.
    #[serde(default)]
    pub(crate) emitted_events: Vec<DynamicUiEventRecord>,
    /// Toast messages triggered by `DynamicLogicOp::Toast` during execution.
    #[serde(default)]
    pub(crate) toasts: Vec<String>,
    /// Total logic operation steps executed (bounded by [`MAX_DYNAMIC_LOGIC_STEPS`]).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) steps_executed: usize,
    /// Optional explicit return value emitted by `DynamicLogicOp::Return`.
    #[serde(default)]
    pub(crate) result: serde_json::Value,
    /// Optional runtime error message (for example expression syntax or step-budget exhaustion).
    #[serde(default)]
    pub(crate) error: Option<String>,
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
