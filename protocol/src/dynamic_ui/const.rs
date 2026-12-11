/// Fenced code block tag identifying a native `euv-ui` dynamic AI UI block.
pub const FENCE_TAG_EUV_UI: &str = "euv-ui";

/// Alternate fenced code block tag recognized for dynamic AI UI blocks.
pub const FENCE_TAG_UI_COMPONENT: &str = "ui-component";

/// Alternate JSON-typed fenced tag recognized for dynamic AI UI blocks.
pub const FENCE_TAG_JSON_UI: &str = "json:ui";

/// Standard triple-backtick Markdown fence prefix.
pub const MARKDOWN_FENCE_PREFIX: &str = "```";

/// Default logical height in pixels for a dynamic `WebViewSurface` or `EuvDynamicNode::WebView`.
pub const DEFAULT_DYNAMIC_WEBVIEW_HEIGHT_PX: f32 = 420.0;

/// Minimum allowed logical height in pixels for a dynamic WebView surface.
pub const MIN_DYNAMIC_WEBVIEW_HEIGHT_PX: f32 = 160.0;

/// Maximum allowed logical height in pixels for a dynamic WebView surface.
pub const MAX_DYNAMIC_WEBVIEW_HEIGHT_PX: f32 = 1200.0;

/// Default logical gap in pixels between sibling dynamic layout children.
pub const DEFAULT_DYNAMIC_NODE_GAP_PX: f32 = 8.0;

/// Default grid column count for `EuvDynamicNode::Grid`.
pub const DEFAULT_DYNAMIC_GRID_COLUMNS: usize = 2;

/// Default maximum scroll container height in logical pixels for `EuvDynamicNode::Scroll`.
pub const DEFAULT_DYNAMIC_SCROLL_MAX_HEIGHT_PX: f32 = 320.0;

/// Default heading level for `EuvDynamicNode::Heading`.
pub const DEFAULT_DYNAMIC_HEADING_LEVEL: u8 = 2;

/// Default logical canvas width in pixels for `EuvDynamicNode::Canvas`.
pub const DEFAULT_DYNAMIC_CANVAS_WIDTH_PX: f32 = 360.0;

/// Default logical canvas height in pixels for `EuvDynamicNode::Canvas`.
pub const DEFAULT_DYNAMIC_CANVAS_HEIGHT_PX: f32 = 180.0;

/// Default slider maximum bound for `EuvDynamicNode::Slider`.
pub const DEFAULT_DYNAMIC_SLIDER_MAX: f32 = 100.0;

/// Default slider step increment for `EuvDynamicNode::Slider`.
pub const DEFAULT_DYNAMIC_SLIDER_STEP: f32 = 1.0;

/// Default canvas stroke width in logical pixels for `DynamicCanvasOp::Line`.
pub const DEFAULT_DYNAMIC_CANVAS_STROKE_PX: f32 = 2.0;

/// Default canvas text font size in logical pixels for `DynamicCanvasOp::Text`.
pub const DEFAULT_DYNAMIC_CANVAS_FONT_PX: f32 = 13.0;

/// Default numeric increment delta for `DynamicLogicOp::Increment`.
pub const DEFAULT_DYNAMIC_INCREMENT_DELTA: f64 = 1.0;

/// Default loop item binding variable name for `EuvDynamicNode::Repeat`.
pub const DEFAULT_REPEAT_ITEM_VAR: &str = "item";

/// Default loop index binding variable name for `EuvDynamicNode::Repeat`.
pub const DEFAULT_REPEAT_INDEX_VAR: &str = "index";

/// Default 3D viewport accent hex color when omitted.
pub const DEFAULT_VIEWPORT3D_ACCENT_HEX: &str = "#3b82f6";

/// Maximum permitted nesting depth for declarative `EuvDynamicNode` trees.
pub const MAX_DYNAMIC_NODE_DEPTH: usize = 16;

/// Maximum permitted total node count inside a single `LiveEuvApp`.
pub const MAX_DYNAMIC_NODE_COUNT: usize = 256;

/// Maximum permitted total logic operations across a single `LiveEuvApp`.
pub const MAX_DYNAMIC_LOGIC_OPS: usize = 256;

/// Maximum permitted recursive expression evaluation depth.
pub const MAX_DYNAMIC_EXPR_DEPTH: usize = 32;

/// Fallback display title for a dynamic WebView surface when omitted.
pub const DEFAULT_DYNAMIC_WEBVIEW_TITLE: &str = "WebView";

/// Fallback display title for a `LiveEuvApp` when omitted.
pub const DEFAULT_LIVE_APP_TITLE: &str = "Live EUV App";

/// Fallback application identifier for a `LiveEuvApp` when omitted.
pub const DEFAULT_LIVE_APP_ID: &str = "live-app";

/// Error returned when an `ActionPanel` declares more than one primary button (violating euv-ui-standards).
pub const ERR_MULTI_PRIMARY_ACTION: &str =
    "action panel may contain at most one primary button per euv-ui standards";

/// Error returned when a `Questionnaire` has an empty prompt or fewer than two selectable options.
pub const ERR_INVALID_QUESTIONNAIRE: &str =
    "questionnaire requires a non-empty prompt and at least two options";

/// Error returned when a `ProgressCard` specifies a non-finite or out-of-range progress value.
pub const ERR_INVALID_PROGRESS_RANGE: &str = "progress value must be finite and within 0.0..=1.0";

/// Error returned when an `ExecutionTrace` span carries out-of-range normalized fractions.
pub const ERR_INVALID_TRACE_SPAN: &str =
    "trace span offset_frac and width_frac must be within 0.0..=1.0";

/// Error returned when a `WebViewSurface` or `WebView` node has an invalid or non-HTTP(S) URL.
pub const ERR_INVALID_WEBVIEW_URL: &str =
    "webview url must be a non-empty http:// or https:// address";

/// Error returned when a `WebViewSurface` or `WebView` specifies an invalid height.
pub const ERR_INVALID_WEBVIEW_HEIGHT: &str = "webview height_px must be a finite positive number";

/// Error returned when a `LiveEuvApp` node tree exceeds depth or node-count safety bounds.
pub const ERR_DYNAMIC_TREE_LIMIT: &str =
    "live_euv_app node tree exceeds maximum depth or node count safety limit";

/// Error returned when a `LiveEuvApp` logic handler exceeds maximum operation count safety bounds.
pub const ERR_DYNAMIC_LOGIC_LIMIT: &str =
    "live_euv_app logic handlers exceed maximum operation count safety limit";

/// Error returned when a `render_euv_ui` payload is not a JSON object or recognized dynamic UI schema.
pub const ERR_INVALID_DYNAMIC_UI_PAYLOAD: &str =
    "dynamic UI payload must be a JSON object with a valid component or type schema";

/// Error returned when a dynamic expression exceeds maximum parser recursion depth.
pub const ERR_DYNAMIC_EXPR_DEPTH: &str = "dynamic expression exceeded maximum recursion depth";

/// Error returned when a dynamic expression has invalid syntax or unexpected tokens.
pub const ERR_DYNAMIC_EXPR_SYNTAX: &str = "invalid dynamic expression syntax";

/// Error returned when a dynamic expression attempts division or modulo by zero.
pub const ERR_DYNAMIC_EXPR_DIV_ZERO: &str = "division by zero in dynamic expression";

/// Error returned when a dynamic expression calls an unsupported built-in function.
pub const ERR_DYNAMIC_EXPR_UNKNOWN_FN: &str = "unsupported function in dynamic expression";

pub(crate) const COMP_KIND_METRIC_GRID: &str = "metric_grid";
pub(crate) const COMP_KIND_CALLOUT: &str = "callout";
pub(crate) const COMP_KIND_DATA_TABLE: &str = "data_table";
pub(crate) const COMP_KIND_CHART: &str = "chart";
pub(crate) const COMP_KIND_DIAGRAM: &str = "diagram";
pub(crate) const COMP_KIND_CODE_PREVIEW: &str = "code_preview";
pub(crate) const COMP_KIND_DIFF_PREVIEW: &str = "diff_preview";
pub(crate) const COMP_KIND_JSON_INSPECTOR: &str = "json_inspector";
pub(crate) const COMP_KIND_QUESTIONNAIRE: &str = "questionnaire";
pub(crate) const COMP_KIND_ACTION_PANEL: &str = "action_panel";
pub(crate) const COMP_KIND_WORKFLOW_STEPS: &str = "workflow_steps";
pub(crate) const COMP_KIND_EXECUTION_TRACE: &str = "execution_trace";
pub(crate) const COMP_KIND_PROGRESS_CARD: &str = "progress_card";
pub(crate) const COMP_KIND_KEY_VALUES: &str = "key_values";
pub(crate) const COMP_KIND_APPROVAL_GATE: &str = "approval_gate";
pub(crate) const COMP_KIND_SWARM_SUMMARY: &str = "swarm_summary";
pub(crate) const COMP_KIND_WEBVIEW_SURFACE: &str = "webview_surface";
pub(crate) const COMP_KIND_LIVE_EUV_APP: &str = "live_euv_app";

pub(crate) const PAYLOAD_KEY_COMPONENT: &str = "component";
pub(crate) const PAYLOAD_KEY_TYPE: &str = "type";
pub(crate) const PAYLOAD_KEY_KIND: &str = "kind";
pub(crate) const PAYLOAD_KEY_SPEC: &str = "spec";
pub(crate) const PAYLOAD_KEY_BLOCK: &str = "block";
pub(crate) const PAYLOAD_KEY_UI: &str = "ui";
pub(crate) const PAYLOAD_KEY_URL: &str = "url";
pub(crate) const PAYLOAD_KEY_TITLE: &str = "title";
pub(crate) const PAYLOAD_KEY_HEIGHT_PX: &str = "height_px";
pub(crate) const PAYLOAD_KEY_HEIGHT: &str = "height";
pub(crate) const PAYLOAD_KEY_AUTO_OPEN_SHEET: &str = "auto_open_sheet";
pub(crate) const PAYLOAD_KEY_AUTO_OPEN: &str = "auto_open";
pub(crate) const PAYLOAD_KEY_INITIAL_STATE: &str = "initial_state";
pub(crate) const PAYLOAD_KEY_STATE: &str = "state";
pub(crate) const PAYLOAD_KEY_ROOT: &str = "root";
pub(crate) const PAYLOAD_KEY_HANDLERS: &str = "handlers";
pub(crate) const PAYLOAD_KEY_LOGIC: &str = "logic";
pub(crate) const PAYLOAD_KEY_CHILDREN: &str = "children";
pub(crate) const PAYLOAD_KEY_TABS: &str = "tabs";
pub(crate) const PAYLOAD_KEY_OP: &str = "op";
pub(crate) const PAYLOAD_KEY_ACTION: &str = "action";
pub(crate) const PAYLOAD_KEY_THEN_OPS: &str = "then_ops";
pub(crate) const PAYLOAD_KEY_ELSE_OPS: &str = "else_ops";
pub(crate) const PAYLOAD_KEY_THEN_NODES: &str = "then_nodes";
pub(crate) const PAYLOAD_KEY_ELSE_NODES: &str = "else_nodes";
pub(crate) const PAYLOAD_KEY_THEN: &str = "then";
pub(crate) const PAYLOAD_KEY_ELSE: &str = "else";
pub(crate) const PAYLOAD_KEY_WHEN_EXPR: &str = "when_expr";
pub(crate) const PAYLOAD_KEY_WHEN: &str = "when";
pub(crate) const PAYLOAD_KEY_CONDITION: &str = "condition";
pub(crate) const PAYLOAD_KEY_CONDITION_EXPR: &str = "condition_expr";
pub(crate) const PAYLOAD_KEY_TEMPLATE: &str = "template";
pub(crate) const PAYLOAD_KEY_COMMANDS: &str = "commands";
pub(crate) const PAYLOAD_KEY_CMD: &str = "cmd";

pub(crate) const ALIAS_WEBVIEW: &str = "webview";
pub(crate) const ALIAS_WEB_VIEW: &str = "web_view";
pub(crate) const ALIAS_LIVE_APP: &str = "live_app";
pub(crate) const ALIAS_APP: &str = "app";
pub(crate) const ALIAS_VSTACK: &str = "vstack";
pub(crate) const ALIAS_VBOX: &str = "vbox";
pub(crate) const ALIAS_HSTACK: &str = "hstack";
pub(crate) const ALIAS_HBOX: &str = "hbox";
pub(crate) const ALIAS_BTN: &str = "btn";
pub(crate) const ALIAS_IF: &str = "if";
pub(crate) const ALIAS_COND: &str = "cond";
pub(crate) const ALIAS_LIST: &str = "list";
pub(crate) const ALIAS_EACH: &str = "each";
pub(crate) const ALIAS_FOR_EACH: &str = "for_each";
pub(crate) const ALIAS_CANVAS_2D: &str = "canvas_2d";
pub(crate) const ALIAS_VIEWPORT_3D: &str = "viewport_3d";
pub(crate) const ALIAS_MESH_3D: &str = "mesh3d";
pub(crate) const ALIAS_KPI: &str = "kpi";
pub(crate) const ALIAS_METRIC: &str = "metric";
pub(crate) const ALIAS_ACCORDION: &str = "accordion";
pub(crate) const ALIAS_DETAILS: &str = "details";
pub(crate) const ALIAS_STEPPER: &str = "stepper";
pub(crate) const CANON_NODE_COLUMN: &str = "column";
pub(crate) const CANON_NODE_ROW: &str = "row";
pub(crate) const CANON_NODE_BUTTON: &str = "button";
pub(crate) const CANON_NODE_CONDITIONAL: &str = "conditional";
pub(crate) const CANON_NODE_REPEAT: &str = "repeat";
pub(crate) const CANON_NODE_CANVAS2D: &str = "canvas2d";
pub(crate) const CANON_NODE_VIEWPORT3D: &str = "viewport3d";
pub(crate) const CANON_NODE_KEY_VALUE: &str = "key_value";
pub(crate) const CANON_NODE_STAT: &str = "stat";
pub(crate) const CANON_NODE_COLLAPSIBLE: &str = "collapsible";
pub(crate) const CANON_NODE_STEPS: &str = "steps";
pub(crate) const ALIAS_OP_APPEND: &str = "append";
pub(crate) const ALIAS_OP_REMOVE: &str = "remove";
pub(crate) const ALIAS_OP_RESET: &str = "reset";
pub(crate) const CANON_OP_APPEND_ITEM: &str = "append_item";
pub(crate) const CANON_OP_REMOVE_ITEM: &str = "remove_item";
pub(crate) const CANON_OP_RESET_STATE: &str = "reset_state";

pub(crate) const URL_SCHEME_HTTP: &str = "http://";
pub(crate) const URL_SCHEME_HTTPS: &str = "https://";
pub(crate) const TEMPLATE_OPEN: &str = "{{";
pub(crate) const TEMPLATE_CLOSE: &str = "}}";
pub(crate) const STATE_PREFIX: &str = "state.";

pub(crate) const EXPR_KW_TRUE: &str = "true";
pub(crate) const EXPR_KW_FALSE: &str = "false";
pub(crate) const EXPR_KW_NULL: &str = "null";
pub(crate) const EXPR_FN_LEN: &str = "len";
pub(crate) const EXPR_FN_ROUND: &str = "round";
pub(crate) const EXPR_FN_FLOOR: &str = "floor";
pub(crate) const EXPR_FN_CEIL: &str = "ceil";
pub(crate) const EXPR_FN_ABS: &str = "abs";
pub(crate) const EXPR_FN_MIN: &str = "min";
pub(crate) const EXPR_FN_MAX: &str = "max";
pub(crate) const EXPR_FN_UPPER: &str = "upper";
pub(crate) const EXPR_FN_LOWER: &str = "lower";
pub(crate) const EXPR_FN_TRIM: &str = "trim";
pub(crate) const EXPR_FN_STR: &str = "str";
pub(crate) const EXPR_FN_NUM: &str = "num";
pub(crate) const EXPR_FN_POW: &str = "pow";
pub(crate) const EXPR_FN_SQRT: &str = "sqrt";
pub(crate) const EXPR_FN_CLAMP: &str = "clamp";
pub(crate) const EXPR_FN_SIN: &str = "sin";
pub(crate) const EXPR_FN_COS: &str = "cos";
pub(crate) const EXPR_FN_SUM: &str = "sum";
pub(crate) const EXPR_FN_AVG: &str = "avg";
pub(crate) const EXPR_FN_CONTAINS: &str = "contains";
pub(crate) const EXPR_FN_STARTS_WITH: &str = "starts_with";
pub(crate) const EXPR_FN_ENDS_WITH: &str = "ends_with";
pub(crate) const EXPR_FN_REPLACE: &str = "replace";
pub(crate) const EXPR_FN_SPLIT: &str = "split";
pub(crate) const EXPR_FN_JOIN: &str = "join";
pub(crate) const EXPR_FN_SLICE: &str = "slice";
pub(crate) const EXPR_FN_INDEX_OF: &str = "index_of";
pub(crate) const EXPR_FN_GET: &str = "get";
pub(crate) const EXPR_FN_KEYS: &str = "keys";
pub(crate) const EXPR_FN_VALUES: &str = "values";
pub(crate) const EXPR_FN_CONCAT: &str = "concat";
pub(crate) const EXPR_FN_REVERSE: &str = "reverse";
pub(crate) const EXPR_FN_COALESCE: &str = "coalesce";
pub(crate) const EXPR_FN_TYPEOF: &str = "typeof";
pub(crate) const EXPR_FN_JSON_STRINGIFY: &str = "json_stringify";
pub(crate) const EXPR_FN_JSON_PARSE: &str = "json_parse";
pub(crate) const EXPR_FN_PLUCK: &str = "pluck";
pub(crate) const EXPR_FN_COUNT_WHERE: &str = "count_where";
pub(crate) const EXPR_FN_FILTER_EQ: &str = "filter_eq";

/// Maximum sandboxed dynamic logic execution steps allowed in a single handler invocation.
pub const MAX_DYNAMIC_LOGIC_STEPS: usize = 2000;

/// Maximum per-iteration cap for a single `DynamicLogicOp::While` loop.
pub const DEFAULT_DYNAMIC_WHILE_MAX_ITERATIONS: usize = 256;

/// Maximum recent UI events retained per mounted `LiveEuvApp`.
pub const MAX_DYNAMIC_EVENTS_PER_APP: usize = 64;

/// Maximum global UI events retained in the runtime telemetry ring buffer.
pub const MAX_DYNAMIC_GLOBAL_EVENTS: usize = 128;

/// Scoped local variable exposing the active interaction event payload (`{{event.text}}`, `{{event.scroll_y}}`).
pub const DYNAMIC_EVENT_VAR: &str = "event";

/// Alternate scoped local variable exposing the active interaction event payload (`{{$event.text}}`).
pub const DYNAMIC_EVENT_DOLLAR_VAR: &str = "$event";

/// Event type recorded when a user clicks a dynamic button, card, row, or text element.
pub const DYNAMIC_EVENT_CLICK: &str = "click";

/// Event type recorded when a user scrolls a dynamic `Scroll` container or list.
pub const DYNAMIC_EVENT_SCROLL: &str = "scroll";

/// Event type recorded when a user edits a dynamic `Input` control.
pub const DYNAMIC_EVENT_INPUT: &str = "input";

/// Event type recorded when a user toggles a dynamic `Switch` control.
pub const DYNAMIC_EVENT_TOGGLE: &str = "toggle";

/// Event type recorded when a user adjusts a dynamic `Slider` control.
pub const DYNAMIC_EVENT_SLIDER: &str = "slider";

/// Event type recorded when a user picks an option in a dynamic `Select` control.
pub const DYNAMIC_EVENT_SELECT: &str = "select";

/// Event type recorded when a user switches tabs inside a dynamic `Tabs` control.
pub const DYNAMIC_EVENT_TAB: &str = "tab";

/// Event type recorded when a dynamic logic handler emits a custom telemetry event.
pub const DYNAMIC_EVENT_CUSTOM: &str = "custom";

/// Event type recorded when the Agent executes a dynamic logic pipeline via `run_dynamic_logic`.
pub const DYNAMIC_EVENT_LOGIC_RUN: &str = "logic_run";

/// Error returned when a dynamic logic pipeline exceeds [`MAX_DYNAMIC_LOGIC_STEPS`].
pub const ERR_DYNAMIC_LOGIC_STEP_LIMIT: &str =
    "dynamic logic execution exceeded maximum step budget";

pub(crate) const PAYLOAD_KEY_OPS: &str = "ops";
