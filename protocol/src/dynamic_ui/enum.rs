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

/// Button emphasis level inside dynamic AI `ActionPanel` and `LiveEuvApp` blocks mapped to `euv_ui::EuvButtonVariant`.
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

/// Declarative vector draw primitive executed natively on the GPU inside `EuvDynamicNode::Canvas`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum DynamicCanvasOp {
    /// Draws a filled or stroked rounded rectangle.
    Rect {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Rectangle width in logical pixels.
        w: f32,
        /// Rectangle height in logical pixels.
        h: f32,
        /// Optional corner radius in logical pixels.
        #[serde(default)]
        radius: f32,
        /// Semantic color tone resolved live from `ThemeTokens`.
        #[serde(default)]
        tone: DynamicTone,
        /// Draws a filled shape when `true`, or an outlined stroke when `false`.
        #[serde(default = "default_canvas_filled")]
        filled: bool,
    },
    /// Draws a filled or stroked circle.
    Circle {
        /// Center X coordinate in logical pixels.
        cx: f32,
        /// Center Y coordinate in logical pixels.
        cy: f32,
        /// Circle radius in logical pixels.
        r: f32,
        /// Semantic color tone resolved live from `ThemeTokens`.
        #[serde(default)]
        tone: DynamicTone,
        /// Draws a filled disk when `true`, or an outlined ring when `false`.
        #[serde(default = "default_canvas_filled")]
        filled: bool,
    },
    /// Draws a straight vector line segment.
    Line {
        /// Start X coordinate in logical pixels.
        x1: f32,
        /// Start Y coordinate in logical pixels.
        y1: f32,
        /// End X coordinate in logical pixels.
        x2: f32,
        /// End Y coordinate in logical pixels.
        y2: f32,
        /// Stroke thickness in logical pixels.
        #[serde(default = "default_canvas_stroke_px")]
        width: f32,
        /// Semantic color tone resolved live from `ThemeTokens`.
        #[serde(default)]
        tone: DynamicTone,
    },
    /// Draws vector-positioned text supporting `{{state.key}}` live interpolation.
    Text {
        /// Horizontal anchor in logical pixels.
        x: f32,
        /// Vertical anchor in logical pixels.
        y: f32,
        /// Raw or templated display text.
        text: String,
        /// Font size in logical pixels.
        #[serde(default = "default_canvas_font_px")]
        size: f32,
        /// Semantic color tone resolved live from `ThemeTokens`.
        #[serde(default)]
        tone: DynamicTone,
    },
}

/// Interactive 3D mesh primitive geometry rendered inside `EuvDynamicNode::Viewport3d`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Dynamic3dShape {
    /// Six-faced unit cube mesh.
    #[default]
    Cube,
    /// Eight-faced diamond octahedron mesh.
    Octahedron,
    /// Latitude-longitude UV sphere mesh.
    Sphere,
    /// Parametric ring torus mesh.
    Torus,
    /// Four-sided square-base pyramid mesh.
    Pyramid,
}

/// Declarative GPU 2D vector drawing command executed natively via `euv` `DisplayList` inside `EuvDynamicNode::Canvas2d`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum DynamicCanvas2dCommand {
    /// Draws a filled or outlined rounded rectangle.
    Rect {
        /// Horizontal origin in logical pixels.
        x: f32,
        /// Vertical origin in logical pixels.
        y: f32,
        /// Rectangle width in logical pixels.
        w: f32,
        /// Rectangle height in logical pixels.
        h: f32,
        /// Optional corner radius in logical pixels.
        #[serde(default)]
        radius: f32,
        /// Optional hex color override (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        color: String,
        /// Semantic color tone fallback when `color` is empty.
        #[serde(default)]
        tone: DynamicTone,
        /// Draws a filled shape when `true`, or an outlined stroke when `false`.
        #[serde(default = "default_canvas_filled")]
        filled: bool,
        /// Stroke width in logical pixels when `filled` is `false`.
        #[serde(default = "default_canvas_stroke_px")]
        stroke_width: f32,
    },
    /// Draws a filled or outlined circle.
    Circle {
        /// Center X coordinate in logical pixels.
        cx: f32,
        /// Center Y coordinate in logical pixels.
        cy: f32,
        /// Circle radius in logical pixels.
        r: f32,
        /// Optional hex color override (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        color: String,
        /// Semantic color tone fallback when `color` is empty.
        #[serde(default)]
        tone: DynamicTone,
        /// Draws a filled disk when `true`, or an outlined ring when `false`.
        #[serde(default = "default_canvas_filled")]
        filled: bool,
        /// Stroke width in logical pixels when `filled` is `false`.
        #[serde(default = "default_canvas_stroke_px")]
        stroke_width: f32,
    },
    /// Draws a straight vector line segment.
    Line {
        /// Start X coordinate in logical pixels.
        x1: f32,
        /// Start Y coordinate in logical pixels.
        y1: f32,
        /// End X coordinate in logical pixels.
        x2: f32,
        /// End Y coordinate in logical pixels.
        y2: f32,
        /// Stroke thickness in logical pixels.
        #[serde(default = "default_canvas_stroke_px")]
        width: f32,
        /// Optional hex color override (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        color: String,
        /// Semantic color tone fallback when `color` is empty.
        #[serde(default)]
        tone: DynamicTone,
    },
    /// Draws a connected multi-segment vector polyline (optionally closed).
    Polyline {
        /// Ordered `[x, y]` vertex coordinates in logical pixels.
        #[serde(default)]
        points: Vec<[f32; 2]>,
        /// Stroke thickness in logical pixels.
        #[serde(default = "default_canvas_stroke_px")]
        width: f32,
        /// Optional hex color override (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        color: String,
        /// Semantic color tone fallback when `color` is empty.
        #[serde(default)]
        tone: DynamicTone,
        /// Connects the last point back to the first point when `true`.
        #[serde(default)]
        closed: bool,
    },
    /// Draws vector-positioned text supporting `{{state.key}}` live interpolation.
    Text {
        /// Horizontal anchor in logical pixels.
        x: f32,
        /// Vertical anchor in logical pixels.
        y: f32,
        /// Raw or templated display text.
        text: String,
        /// Font size in logical pixels.
        #[serde(default = "default_canvas_font_px")]
        size: f32,
        /// Optional hex color override (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        color: String,
        /// Semantic color tone fallback when `color` is empty.
        #[serde(default)]
        tone: DynamicTone,
    },
}

/// Safe sandboxed dynamic runtime logic operation executed in response to `LiveEuvApp` interactive control events.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum DynamicLogicOp {
    /// Assigns a literal JSON value to `state[key]`.
    SetState {
        /// Target reactive state key.
        key: String,
        /// New JSON value written to `state[key]`.
        value: serde_json::Value,
    },
    /// Flips a boolean flag at `state[key]` (treating missing or falsy values as `false`).
    ToggleState {
        /// Target reactive boolean state key.
        key: String,
    },
    /// Adds `delta` to the numeric value at `state[key]` (initializing missing keys from `0.0`).
    Increment {
        /// Target reactive numeric state key.
        key: String,
        /// Numeric increment delta (positive or negative).
        #[serde(default = "default_increment_delta")]
        delta: f64,
    },
    /// Evaluates a sandboxed arithmetic, comparison, boolean, or string expression and stores the result in `state[target_key]`.
    EvalExpr {
        /// Destination state key receiving the evaluated value.
        target_key: String,
        /// Expression string supporting `+ - * / %`, comparisons, `&& || !`, `{{state.key}}`, `len(...)`, `round(...)`.
        expr: String,
    },
    /// Opens or navigates the shared native `EuvWebViewSheet` overlay with an evaluated URL and optional title.
    #[serde(rename = "open_webview", alias = "open_web_view")]
    OpenWebView {
        /// Template or expression resolving to an `http://` or `https://` URL.
        url_expr: String,
        /// Optional template or expression resolving to the WebView sheet title.
        #[serde(default)]
        title_expr: String,
    },
    /// Closes the active native `EuvWebViewSheet` overlay.
    #[serde(rename = "close_webview", alias = "close_web_view")]
    CloseWebView,
    /// Evaluates `text_expr` and copies the resulting string to the OS clipboard.
    CopyText {
        /// Template or expression resolving to clipboard text.
        text_expr: String,
    },
    /// Evaluates `prompt_expr` and submits it directly as a follow-up user prompt or slash command.
    SendPrompt {
        /// Template or expression resolving to prompt or command text.
        prompt_expr: String,
    },
    /// Executes a non-blocking background HTTP GET request via `http-request` and writes the parsed JSON or string response into `state[target_key]`.
    HttpFetch {
        /// Template or expression resolving to an `http://` or `https://` URL.
        url_expr: String,
        /// Destination state key updated once the background fetch resolves.
        target_key: String,
    },
    /// Conditionally executes `then_ops` when `condition_expr` evaluates truthy, otherwise executes `else_ops`.
    If {
        /// Sandboxed boolean condition expression.
        condition_expr: String,
        /// Operations executed when `condition_expr` is truthy.
        #[serde(default)]
        then_ops: Vec<DynamicLogicOp>,
        /// Operations executed when `condition_expr` is falsy.
        #[serde(default)]
        else_ops: Vec<DynamicLogicOp>,
    },
    /// Displays a live reactive toast notice banner inside the `LiveEuvApp` card.
    Toast {
        /// Template or expression resolving to the toast message text.
        message_expr: String,
    },
    /// Evaluates `value_expr` and appends the resulting JSON value to the array at `state[key]`.
    AppendItem {
        /// Target reactive array state key.
        key: String,
        /// JSON literal, template, or sandboxed expression producing the item to append.
        value_expr: String,
    },
    /// Evaluates `index_expr` and removes the element at that zero-based index from the array at `state[key]`.
    RemoveItem {
        /// Target reactive array state key.
        key: String,
        /// Expression or template resolving to the zero-based item index.
        index_expr: String,
    },
    /// Evaluates `index_expr` and `value_expr` and updates `state[key][index][field]`.
    UpdateItemField {
        /// Target reactive array state key.
        key: String,
        /// Expression or template resolving to the zero-based item index.
        index_expr: String,
        /// Object property name to update on the indexed item.
        field: String,
        /// JSON literal, template, or sandboxed expression producing the updated field value.
        value_expr: String,
    },
    /// Evaluates `index_expr` and flips the boolean field `state[key][index][field]`.
    ToggleItemField {
        /// Target reactive array state key.
        key: String,
        /// Expression or template resolving to the zero-based item index.
        index_expr: String,
        /// Boolean object property name to toggle on the indexed item.
        field: String,
    },
    /// Resets the entire `LiveEuvApp` reactive state map back to its original `initial_state`.
    ResetState,
    /// Sets a nested dotted/indexed state path (for example `user.profile.score` or `items.0.done`) to the evaluated expression result.
    SetPath {
        /// Dotted state path to update.
        path: String,
        /// Expression or template resolving to the new JSON value.
        value_expr: String,
    },
    /// Iterates over an array expression, binding `item_var` and `index_var` for each element and executing `ops` within the sandboxed step budget.
    #[serde(alias = "each")]
    ForEach {
        /// Expression resolving to a JSON array.
        items_expr: String,
        /// Loop variable name exposing the current element (defaults to `"item"`).
        #[serde(default = "default_repeat_item_var")]
        item_var: String,
        /// Loop variable name exposing the current zero-based index (defaults to `"index"`).
        #[serde(default = "default_repeat_index_var")]
        index_var: String,
        /// Sandboxed logic operations executed on each element.
        #[serde(default)]
        ops: Vec<DynamicLogicOp>,
    },
    /// Repeatedly executes `ops` while `condition_expr` evaluates truthy, strictly capped by `max_iterations` and `MAX_DYNAMIC_LOGIC_STEPS`.
    While {
        /// Boolean loop continuation condition.
        condition_expr: String,
        /// Maximum loop iterations (defaults to `256`).
        #[serde(default = "default_while_max_iterations")]
        max_iterations: usize,
        /// Sandboxed logic operations executed on each iteration.
        #[serde(default)]
        ops: Vec<DynamicLogicOp>,
    },
    /// Filters the array at `state[source_key]` using `predicate_expr` and writes the matching elements to `state[target_key]`.
    FilterItems {
        /// Source reactive array state key.
        source_key: String,
        /// Destination reactive array state key.
        target_key: String,
        /// Loop variable name exposing the candidate element (defaults to `"item"`).
        #[serde(default = "default_repeat_item_var")]
        item_var: String,
        /// Boolean expression returning truthy for retained items.
        predicate_expr: String,
    },
    /// Maps every element of `state[source_key]` through `value_expr` and writes the transformed array to `state[target_key]`.
    MapItems {
        /// Source reactive array state key.
        source_key: String,
        /// Destination reactive array state key.
        target_key: String,
        /// Loop variable name exposing the current element (defaults to `"item"`).
        #[serde(default = "default_repeat_item_var")]
        item_var: String,
        /// Loop variable name exposing the current zero-based index (defaults to `"index"`).
        #[serde(default = "default_repeat_index_var")]
        index_var: String,
        /// Expression producing the mapped element value.
        value_expr: String,
    },
    /// Sorts the array at `state[key]` in place by optional object field `by_field` (ascending or descending).
    SortItems {
        /// Reactive array state key to sort in place.
        key: String,
        /// Optional object property name to sort by (sorts raw values when empty).
        #[serde(default)]
        by_field: String,
        /// Sorts descending when `true`, ascending when `false`.
        #[serde(default)]
        descending: bool,
    },
    /// Invokes another named handler in `LiveEuvApp::handlers` as a reusable subroutine with optional evaluated local arguments.
    CallHandler {
        /// Target handler key inside `handlers`.
        handler_id: String,
        /// Optional map of local argument names to expressions evaluated before calling.
        #[serde(default)]
        args: BTreeMap<String, String>,
    },
    /// Emits a structured runtime event into the Agent's live dynamic UI event stream.
    EmitEvent {
        /// Event category name (defaults to `"custom"`).
        #[serde(default)]
        event_type: String,
        /// Optional target component identifier.
        #[serde(default)]
        target_id: String,
        /// Expression or template resolving to the structured JSON event payload.
        #[serde(default)]
        payload_expr: String,
    },
    /// Sets the explicit return value for the current logic execution (surfaced by `run_dynamic_logic`).
    Return {
        /// Expression resolving to the return value.
        value_expr: String,
    },
    /// Executes a fuel-bounded, zero-IO sandboxed [`DynamicScriptVm`] script mutating `state` and reacting to `event`.
    RunScript {
        /// Sandboxed script source code executed against `state` and `event`.
        code: String,
        /// Lock-free lazily compiled AST reused across repeated ticks and events.
        #[serde(skip, default)]
        compiled: CompiledScriptCache,
    },
}

/// Declarative composable native `euv-ui` node tree rendered live inside `DynamicUiBlock::LiveEuvApp`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EuvDynamicNode {
    /// Vertical flex container stacking child nodes with uniform gap.
    Column {
        /// Optional stable component identifier for click/event telemetry.
        #[serde(default)]
        id: String,
        /// Vertical gap in logical pixels.
        #[serde(default = "default_node_gap_px")]
        gap: f32,
        /// Optional handler key invoked when the column is clicked.
        #[serde(default)]
        on_click_action: String,
        /// Ordered child nodes.
        #[serde(default)]
        children: Vec<EuvDynamicNode>,
    },
    /// Horizontal flex container arranging child nodes side by side.
    Row {
        /// Optional stable component identifier for click/event telemetry.
        #[serde(default)]
        id: String,
        /// Horizontal gap in logical pixels.
        #[serde(default = "default_node_gap_px")]
        gap: f32,
        /// Enables flex wrapping when `true`.
        #[serde(default)]
        wrap: bool,
        /// Optional handler key invoked when the row is clicked.
        #[serde(default)]
        on_click_action: String,
        /// Ordered child nodes.
        #[serde(default)]
        children: Vec<EuvDynamicNode>,
    },
    /// Canonical `EuvCard` container with optional title, subtitle, and nested children.
    Card {
        /// Optional stable component identifier for click/event telemetry.
        #[serde(default)]
        id: String,
        /// Card title supporting `{{state.key}}` interpolation.
        #[serde(default)]
        title: String,
        /// Optional card subtitle supporting `{{state.key}}` interpolation.
        #[serde(default)]
        subtitle: String,
        /// Optional handler key invoked when the card is clicked.
        #[serde(default)]
        on_click_action: String,
        /// Ordered child nodes mounted inside the card body.
        #[serde(default)]
        children: Vec<EuvDynamicNode>,
    },
    /// Multi-column responsive flex grid distributing children across `columns`.
    Grid {
        /// Desired column count (`1..=6`).
        #[serde(default = "default_grid_columns")]
        columns: usize,
        /// Gap between grid cells in logical pixels.
        #[serde(default = "default_node_gap_px")]
        gap: f32,
        /// Ordered child nodes.
        #[serde(default)]
        children: Vec<EuvDynamicNode>,
    },
    /// Interactive `EuvTabs` container bound to reactive state switching visible tab content.
    Tabs {
        /// Optional reactive state key tracking the active tab index.
        #[serde(default)]
        state_key: String,
        /// Ordered tab panes.
        #[serde(default)]
        tabs: Vec<DynamicTabPane>,
    },
    /// Horizontal hairline separator rendered via `EuvDivider`.
    Divider,
    /// Bounded scrollable container holding overflowing vertical content with live scroll position telemetry.
    Scroll {
        /// Optional stable scroll container identifier for Agent telemetry.
        #[serde(default)]
        id: String,
        /// Maximum logical height in pixels.
        #[serde(default = "default_scroll_max_height_px")]
        max_height_px: f32,
        /// Optional reactive state key updated with `{x, y, delta_x, delta_y, viewport_height, content_height, progress}` on scroll.
        #[serde(default)]
        scroll_state_key: String,
        /// Optional handler key invoked on scroll with `event` populated with live scroll metrics.
        #[serde(default)]
        on_scroll_action: String,
        /// Ordered scrollable child nodes.
        #[serde(default)]
        children: Vec<EuvDynamicNode>,
    },
    /// Reactive body or monospace text supporting `{{state.key}}` live interpolation.
    Text {
        /// Optional stable component identifier for click/event telemetry.
        #[serde(default)]
        id: String,
        /// Raw or templated display text.
        text: String,
        /// Renders in muted secondary foreground color when `true`.
        #[serde(default)]
        muted: bool,
        /// Renders in monospace font family when `true`.
        #[serde(default)]
        monospace: bool,
        /// Optional handler key invoked when the text element is clicked.
        #[serde(default)]
        on_click_action: String,
    },
    /// Semantic heading (`level` `1..=4`) supporting `{{state.key}}` live interpolation.
    Heading {
        /// Heading text.
        text: String,
        /// Visual heading level (`1` largest .. `4` smallest).
        #[serde(default = "default_heading_level")]
        level: u8,
    },
    /// Semantic pill badge rendered via `EuvBadge` supporting live interpolation.
    Badge {
        /// Optional stable component identifier for click/event telemetry.
        #[serde(default)]
        id: String,
        /// Badge label text.
        label: String,
        /// Semantic color tone.
        #[serde(default)]
        tone: DynamicTone,
        /// Optional handler key invoked when the badge is clicked.
        #[serde(default)]
        on_click_action: String,
    },
    /// Semantic callout alert rendered via `EuvAlert` supporting live interpolation.
    Alert {
        /// Alert heading text.
        title: String,
        /// Alert description body.
        #[serde(default)]
        description: String,
        /// Semantic color tone.
        #[serde(default)]
        tone: DynamicTone,
    },
    /// Reactive progress bar rendered via `EuvProgress` from an expression resolving to `0.0..=1.0` (or `0..=100`).
    Progress {
        /// Numeric literal, state reference, or expression resolving to completion fraction.
        value_expr: String,
        /// Optional caption text displayed above the progress track.
        #[serde(default)]
        label: String,
    },
    /// Native GitHub-Flavored Markdown block rendered via `EuvMarkdown`.
    Markdown {
        /// Markdown source supporting `{{state.key}}` interpolation.
        source: String,
    },
    /// Syntax-highlighted code block rendered via `EuvCodeBlock`.
    CodeBlock {
        /// Optional header filename.
        #[serde(default)]
        filename: String,
        /// Programming language identifier.
        #[serde(default)]
        language: String,
        /// Source code payload supporting `{{state.key}}` interpolation.
        code: String,
    },
    /// Native vector Mermaid diagram rendered via `EuvMermaid`.
    Mermaid {
        /// Mermaid diagram source text.
        source: String,
    },
    /// Native vector chart rendered via `EuvEChart` / `EuvChart`.
    Chart {
        /// Chart heading title.
        #[serde(default)]
        title: String,
        /// Chart visual geometry (`bar`, `line`, `area`).
        #[serde(default)]
        kind: DynamicChartKind,
        /// Ordered numeric data points.
        #[serde(default)]
        points: Vec<DynamicChartDatum>,
    },
    /// Searchable native data grid rendered via `EuvDataGrid`.
    Table {
        /// Column display titles.
        #[serde(default)]
        columns: Vec<String>,
        /// Row cell matrix aligned with `columns`.
        #[serde(default)]
        rows: Vec<Vec<String>>,
    },
    /// Structured key-value summary rendered via `EuvDescriptions`.
    KeyValues {
        /// Optional summary heading.
        #[serde(default)]
        title: String,
        /// Ordered key-value pairs.
        #[serde(default)]
        items: Vec<DynamicKeyValue>,
    },
    /// Native GPU vector drawing surface executing declarative [`DynamicCanvasOp`] commands.
    Canvas {
        /// Canvas width in logical pixels.
        #[serde(default = "default_canvas_width_px")]
        width_px: f32,
        /// Canvas height in logical pixels.
        #[serde(default = "default_canvas_height_px")]
        height_px: f32,
        /// Ordered vector draw operations.
        #[serde(default)]
        ops: Vec<DynamicCanvasOp>,
    },
    /// Live native `EuvWebViewSheet` launcher and embedded web surface preview card.
    #[serde(rename = "webview", alias = "web_view", alias = "webview_surface")]
    WebView {
        /// Sheet and card heading title supporting `{{state.key}}` interpolation.
        #[serde(default)]
        title: String,
        /// Target `http://` or `https://` URL supporting `{{state.key}}` interpolation.
        url: String,
        /// Preferred logical preview height in pixels.
        #[serde(default = "default_webview_height_px")]
        height_px: f32,
        /// Automatically opens the native `EuvWebViewSheet` on fresh AI mount when `true`.
        #[serde(default = "default_auto_open_sheet")]
        auto_open_sheet: bool,
    },
    /// Interactive button triggering a named handler inside `LiveEuvApp::handlers`.
    Button {
        /// Optional stable component identifier for click/event telemetry.
        #[serde(default)]
        id: String,
        /// Visible button label supporting `{{state.key}}` interpolation.
        label: String,
        /// Button emphasis variant.
        #[serde(default)]
        variant: DynamicButtonVariant,
        /// Key into `LiveEuvApp::handlers` executed when clicked.
        #[serde(default)]
        action_id: String,
        /// Optional arbitrary JSON payload forwarded inside `event.payload` when clicked.
        #[serde(default)]
        payload: serde_json::Value,
    },
    /// Two-way bound text input rendered via `EuvInput` synchronizing with `state[state_key]`.
    Input {
        /// Reactive state key updated on every keystroke.
        state_key: String,
        /// Input placeholder text.
        #[serde(default)]
        placeholder: String,
    },
    /// Two-way bound boolean toggle rendered via `EuvSwitch` synchronizing with `state[state_key]`.
    Switch {
        /// Reactive boolean state key.
        state_key: String,
        /// Visible switch label.
        #[serde(default)]
        label: String,
    },
    /// Two-way bound numeric slider rendered via `EuvSlider` synchronizing with `state[state_key]`.
    Slider {
        /// Reactive numeric state key.
        state_key: String,
        /// Minimum slider bound.
        #[serde(default)]
        min: f32,
        /// Maximum slider bound.
        #[serde(default = "default_slider_max")]
        max: f32,
        /// Quantization step increment.
        #[serde(default = "default_slider_step")]
        step: f32,
    },
    /// Two-way bound option selector rendered via `EuvSelect` synchronizing with `state[state_key]`.
    Select {
        /// Reactive state key receiving the selected option string.
        state_key: String,
        /// Ordered selectable option labels.
        #[serde(default)]
        options: Vec<String>,
    },
    /// Dynamic conditional branch rendering `then_nodes` when `when_expr` is truthy or `else_nodes` otherwise.
    #[serde(alias = "if", alias = "cond")]
    Conditional {
        /// Sandboxed boolean condition expression.
        when_expr: String,
        /// Child nodes rendered when `when_expr` evaluates truthy.
        #[serde(default)]
        then_nodes: Vec<EuvDynamicNode>,
        /// Child nodes rendered when `when_expr` evaluates falsy.
        #[serde(default)]
        else_nodes: Vec<EuvDynamicNode>,
    },
    /// Dynamic list repeater binding `{{item.field}}` and `{{index}}` across nested nodes and logic ops.
    #[serde(alias = "list", alias = "each", alias = "for_each")]
    Repeat {
        /// Reactive state key referencing a JSON array.
        items_key: String,
        /// Loop variable identifier exposing the current element (defaults to `"item"`).
        #[serde(default = "default_repeat_item_var")]
        item_var: String,
        /// Loop variable identifier exposing the current zero-based index (defaults to `"index"`).
        #[serde(default = "default_repeat_index_var")]
        index_var: String,
        /// Declarative template node instantiated once per element.
        template: Box<EuvDynamicNode>,
        /// Optional muted fallback text shown when the array is empty.
        #[serde(default)]
        empty_text: String,
    },
    /// Native KPI metric stat card rendered via `EuvStatCard` with live interpolation and semantic tone.
    Stat {
        /// Optional stable component identifier for click/event telemetry.
        #[serde(default)]
        id: String,
        /// Metric label caption.
        label: String,
        /// Primary displayed metric value.
        value: String,
        /// Optional trend or delta caption.
        #[serde(default)]
        delta: String,
        /// Semantic accent tone.
        #[serde(default)]
        tone: DynamicTone,
        /// Optional handler key invoked when the stat card is clicked.
        #[serde(default)]
        on_click_action: String,
    },
    /// Reactive workflow progress stepper rendered via `EuvSteps` driven by `active_expr`.
    Steps {
        /// Ordered step labels.
        #[serde(default)]
        items: Vec<String>,
        /// Expression resolving to the zero-based active step index.
        #[serde(default)]
        active_expr: String,
    },
    /// Expandable disclosure section rendered natively via `EuvCollapsible`.
    Collapsible {
        /// Header title text supporting live interpolation.
        title: String,
        /// Whether the section starts expanded on initial mount.
        #[serde(default)]
        default_open: bool,
        /// Ordered child nodes inside the collapsible body.
        #[serde(default)]
        children: Vec<EuvDynamicNode>,
    },
    /// Structured metadata key-value list rendered via `EuvDescriptions`.
    #[serde(rename = "key_value", alias = "kv")]
    KeyValue {
        /// Ordered key-value metadata items supporting live interpolation.
        #[serde(default)]
        items: Vec<DynamicKeyValue>,
    },
    /// Declarative GPU 2D vector canvas executing [`DynamicCanvas2dCommand`] primitives and optional live sandboxed [`DynamicScriptVm`] game/draw scripts natively via `euv` `DisplayList`.
    #[serde(rename = "canvas2d", alias = "canvas_2d", alias = "game_canvas")]
    Canvas2d {
        /// Canvas logical width in pixels.
        #[serde(default = "default_canvas_width_px")]
        width: f32,
        /// Canvas logical height in pixels.
        #[serde(default = "default_canvas_height_px")]
        height: f32,
        /// Optional hex canvas background color (`#RRGGBB` or `#RRGGBBAA`).
        #[serde(default)]
        background: String,
        /// Ordered static vector draw commands (`rect`, `circle`, `line`, `polyline`, `text`).
        #[serde(default)]
        commands: Vec<DynamicCanvas2dCommand>,
        /// Optional sandboxed [`DynamicScriptVm`] draw script evaluated against live reactive `state` on every frame.
        #[serde(default)]
        draw_script: String,
        /// Optional named handler key in `LiveEuvApp::handlers` invoked periodically at `tick_ms` interval.
        #[serde(default)]
        on_tick_handler: String,
        /// Frame tick interval in milliseconds (`0` disables timer; positive values clamp to `16..=1000` ms).
        #[serde(default)]
        tick_ms: u32,
        /// Optional named handler key invoked on keyboard input (`event.key`).
        #[serde(default)]
        on_key_handler: String,
        /// Optional named handler key invoked on pointer/touch press (`event.x`, `event.y`).
        #[serde(default)]
        on_pointer_down_handler: String,
        /// Optional named handler key invoked on pointer/touch move (`event.x`, `event.y`).
        #[serde(default)]
        on_pointer_move_handler: String,
        /// Whether compact Play/Pause, Reset, and touch directional controls render beneath the canvas.
        #[serde(default)]
        interactive_controls: bool,
    },
    /// Interactive rotatable 3D GPU shaded/wireframe primitive viewport rendered natively via `euv` `DisplayList`.
    #[serde(rename = "viewport3d", alias = "viewport_3d")]
    Viewport3d {
        /// Viewport header title supporting live interpolation.
        #[serde(default)]
        title: String,
        /// 3D geometric mesh primitive (`cube`, `octahedron`, `sphere`, `torus`, `pyramid`).
        #[serde(default)]
        shape: Dynamic3dShape,
        /// Optional hex accent color (`#RRGGBB`) tinting shaded faces and wireframe edges.
        #[serde(default)]
        accent_hex: String,
        /// Enables automatic idle rotation indicator and drag-reset posture.
        #[serde(default = "default_viewport3d_auto_rotate")]
        auto_rotate: bool,
    },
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
    /// Live dynamically mounted native `EuvWebViewSheet` surface card rendered directly inside the Agent UI.
    #[serde(
        rename = "webview_surface",
        alias = "web_view_surface",
        alias = "webview"
    )]
    WebViewSurface {
        /// Surface and sheet heading title.
        #[serde(default)]
        title: String,
        /// Validated `http://` or `https://` target URL.
        url: String,
        /// Preferred logical preview height in pixels.
        #[serde(default = "default_webview_height_px")]
        height_px: f32,
        /// Automatically opens the native `EuvWebViewSheet` overlay immediately on fresh AI mount when `true`.
        #[serde(default = "default_auto_open_sheet")]
        auto_open_sheet: bool,
    },
    /// Live AI-composed interactive `euv-ui` application with reactive state store and sandboxed dynamic logic handlers.
    LiveEuvApp {
        /// Stable identifier for this dynamically rendered app instance.
        #[serde(default)]
        app_id: String,
        /// Display heading title shown at the top of the live app card.
        #[serde(default)]
        title: String,
        /// Initial key-value reactive state map powering `{{state.key}}` templates and interactive bindings.
        #[serde(default)]
        initial_state: BTreeMap<String, serde_json::Value>,
        /// Declarative root `EuvDynamicNode` component tree.
        root: Box<EuvDynamicNode>,
        /// Named sandboxed logic handler pipelines invoked by interactive `Button` controls.
        #[serde(default)]
        handlers: BTreeMap<String, Vec<DynamicLogicOp>>,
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

/// Lexical token emitted by the sandboxed dynamic expression tokenizer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DynamicExprToken {
    /// Numeric literal.
    Number(f64),
    /// String literal.
    String(String),
    /// Boolean literal.
    Bool(bool),
    /// Null literal.
    Null,
    /// Identifier or dotted state lookup path (for example `count` or `state.count`).
    Ident(String),
    /// Left parenthesis `(`.
    LParen,
    /// Right parenthesis `)`.
    RParen,
    /// Comma `,`.
    Comma,
    /// Plus `+`.
    Plus,
    /// Minus `-`.
    Minus,
    /// Multiply `*`.
    Star,
    /// Divide `/`.
    Slash,
    /// Modulo `%`.
    Percent,
    /// Equality `==`.
    EqEq,
    /// Inequality `!=`.
    BangEq,
    /// Less-than `<`.
    Lt,
    /// Less-or-equal `<=`.
    LtEq,
    /// Greater-than `>`.
    Gt,
    /// Greater-or-equal `>=`.
    GtEq,
    /// Logical AND `&&`.
    AndAnd,
    /// Logical OR `||`.
    OrOr,
    /// Logical NOT `!`.
    Bang,
    /// Ternary condition operator `?`.
    Question,
    /// Ternary branch separator `:`.
    Colon,
    /// Left bracket `[` for indexing or array literals.
    LBracket,
    /// Right bracket `]` for indexing or array literals.
    RBracket,
    /// Dot `.` for postfix property access on indexed expressions.
    Dot,
}

/// Host UI side effect emitted synchronously during [`DynamicUiBlock::execute_logic_pipeline_with_effects`].
#[derive(Clone, Debug, PartialEq)]
pub enum DynamicLogicSideEffect {
    /// Opens an embedded web view sheet targeting `url` with display `title`.
    OpenWebView {
        /// Resolved target URL string.
        url: String,
        /// Resolved sheet title string.
        title: String,
    },
    /// Closes any currently open embedded dynamic web view sheet.
    CloseWebView,
    /// Copies `text` to the host clipboard.
    CopyText {
        /// Resolved text payload to copy.
        text: String,
    },
    /// Submits a resolved prompt or slash command back to the active session.
    SendPrompt {
        /// Resolved prompt text.
        prompt: String,
    },
    /// Requests an asynchronous HTTP GET fetch whose parsed body is stored under `target_key`.
    HttpFetch {
        /// Resolved target URL string.
        url: String,
        /// State key updated when the fetch completes.
        target_key: String,
    },
    /// Clears the active per-app toast banner (emitted on `ResetState`).
    ClearToast,
    /// Displays a transient toast notification string.
    Toast {
        /// Resolved toast message text.
        message: String,
    },
    /// Records a structured custom UI telemetry event.
    EmitEvent {
        /// Emitted dynamic UI event record.
        record: DynamicUiEventRecord,
    },
}
