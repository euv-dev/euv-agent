/// Button label approving a single gated operation inside `ApprovalGate`.
pub const BTN_APPROVE_ONCE: &str = "Approve Once";

/// Button label promoting the active session into YOLO mode inside `ApprovalGate`.
pub const BTN_ENABLE_YOLO: &str = "Enable YOLO";

/// Button label denying a gated operation inside `ApprovalGate`.
pub const BTN_DENY_ACTION: &str = "Deny";

/// Stat card title for active swarm workers inside `SwarmSummary`.
pub const SWARM_KPI_ACTIVE: &str = "Working";

/// Stat card title for waiting swarm workers inside `SwarmSummary`.
pub const SWARM_KPI_WAITING: &str = "Waiting";

/// Stat card title for completed/killed swarm workers inside `SwarmSummary`.
pub const SWARM_KPI_DONE: &str = "Finished";

/// Caption for active swarm workers KPI card.
pub const SWARM_KPI_ACTIVE_CAP: &str = "Active turns";

/// Caption for waiting swarm workers KPI card.
pub const SWARM_KPI_WAITING_CAP: &str = "Asleep on board";

/// Caption for finished swarm workers KPI card.
pub const SWARM_KPI_DONE_CAP: &str = "Terminated / landed";

/// Card title shown while a fenced `euv-ui` block is still streaming from an AI model.
pub const STREAMING_UI_CARD_TITLE: &str = "Streaming Dynamic UI Component";

/// Subtitle shown on an `ApprovalGate` card.
pub const GATE_SUBTITLE: &str = "Interactive permission checkpoint";

/// Badge caption shown on `ProgressCard` when complete.
pub const PROGRESS_STATUS_COMPLETE: &str = "Complete";

/// Badge caption shown on `ProgressCard` while running.
pub const PROGRESS_STATUS_RUNNING: &str = "In Progress";

/// Default minimum width for dynamic table columns in logical pixels.
pub const DYN_TABLE_COL_WIDTH: f32 = 140.0;

/// Button label launching or focusing the shared native `EuvWebViewSheet`.
pub const BTN_OPEN_WEBVIEW: &str = "Open in WebView";

/// Button label reloading the target URL inside the shared native `EuvWebViewSheet`.
pub const BTN_RELOAD_WEBVIEW: &str = "Reload";

/// Badge label shown on dynamically mounted `WebViewSurface` cards.
pub const BADGE_LIVE_WEBVIEW: &str = "Live WebView";

/// Badge label shown on dynamically mounted interactive `LiveEuvApp` cards.
pub const BADGE_LIVE_EUV_APP: &str = "Live EUV App";

/// Caption shown inside `WebViewSurface` cards describing the native sheet host.
pub const WEBVIEW_CARD_CAPTION: &str = "Dynamic native EuvWebViewSheet component";

/// Toast message shown after `DynamicLogicOp::CopyText` copies text to the clipboard.
pub const TOAST_COPIED_TO_CLIPBOARD: &str = "Copied to clipboard";

/// Diagnostic message written when `DynamicLogicOp::HttpFetch` runs on WebAssembly targets.
#[cfg(target_arch = "wasm32")]
pub const ERR_HTTP_FETCH_WASM: &str = "http_fetch is unavailable on WebAssembly";

/// JSON object key identifying a dynamic click event.
pub(crate) const DYNAMIC_PAYLOAD_TYPE: &str = "type";

/// JSON object key identifying a click target.
pub(crate) const DYNAMIC_PAYLOAD_TARGET_ID: &str = "target_id";

/// JSON object key identifying a dynamic interaction label.
pub(crate) const DYNAMIC_PAYLOAD_LABEL: &str = "label";

/// JSON object key identifying visible dynamic text.
pub(crate) const DYNAMIC_PAYLOAD_TEXT: &str = "text";

/// JSON object key identifying horizontal pointer coordinates.
pub(crate) const DYNAMIC_PAYLOAD_X: &str = "x";

/// JSON object key identifying vertical pointer coordinates.
pub(crate) const DYNAMIC_PAYLOAD_Y: &str = "y";

/// JSON object key carrying custom interaction payload data.
pub(crate) const DYNAMIC_PAYLOAD_PAYLOAD: &str = "payload";

/// Fallback heading when an `ApprovalGate` omits its title text.
pub(crate) const GATE_FALLBACK_TITLE: &str = "Action Requires Approval";

/// Fallback summary when an `ApprovalGate` omits its risk explanation.
pub(crate) const GATE_DEFAULT_RISK_SUMMARY: &str =
    "Review this operation before granting execution permission.";

/// Accessibility label for the sticky pending-approval dock above the composer.
pub(crate) const GATE_DOCK_A11Y: &str = "Pending agent permission approvals";

/// Header title displayed on the sticky pending-approval dock when multiple approvals queue.
pub(crate) const GATE_DOCK_MULTI_SUFFIX: &str = "pending approvals";

/// Caption suffix when additional queued approvals are waiting beyond the visible dock cards.
pub(crate) const GATE_DOCK_MORE_SUFFIX: &str = "more pending";

/// Left warning accent bar width in logical pixels on `ApprovalGate` cards.
pub(crate) const GATE_ACCENT_RAIL_PX: f32 = 3.0;

/// Maximum simultaneous `ApprovalGate` cards materialized inside the sticky composer dock.
pub(crate) const GATE_DOCK_MAX_VISIBLE: usize = 2;

/// Click event type emitted by dynamic interactive controls.
pub(crate) const DYNAMIC_EVENT_CLICK: &str = "click";

/// Maximum nested `DynamicLogicOp::If` execution depth inside `execute_dynamic_logic_ops`.
pub(crate) const MAX_LOGIC_EXEC_DEPTH: usize = 16;

/// Fallback display label for `DynamicUiBlock::LiveEuvApp` when its title is empty.
pub(crate) const LIVE_APP_FALLBACK_TITLE: &str = "Live EUV App";

/// Fallback button label when an interactive dynamic button omits its text.
pub(crate) const LIVE_BTN_FALLBACK_LABEL: &str = "Run";

/// Accessibility label for a dynamically mounted `WebViewSurface` card.
pub(crate) const WEBVIEW_CARD_A11Y: &str = "Dynamic WebView surface";

/// Accessibility label for a dynamically mounted `LiveEuvApp` container.
pub(crate) const LIVE_APP_CARD_A11Y: &str = "Dynamic Live EUV App";

/// Placeholder toast prefix when a dynamic logic expression fails during execution.
pub(crate) const ERR_DYNAMIC_LOGIC_PREFIX: &str = "Logic error";

/// Fallback title for `EuvDynamicNode::Viewport3d` when omitted.
pub(crate) const VIEWPORT3D_FALLBACK_TITLE: &str = "Interactive 3D Viewport";

/// Button label resetting interactive 3D camera yaw and pitch angles.
pub(crate) const BTN_RESET_3D_VIEW: &str = "Reset View";

/// Hint caption describing pointer-drag 3D rotation interaction.
pub(crate) const VIEWPORT3D_DRAG_HINT: &str = "Drag to rotate";

/// Shape badge label for `Dynamic3dShape::Cube`.
pub(crate) const SHAPE_LABEL_CUBE: &str = "Cube";

/// Shape badge label for `Dynamic3dShape::Octahedron`.
pub(crate) const SHAPE_LABEL_OCTAHEDRON: &str = "Octahedron";

/// Shape badge label for `Dynamic3dShape::Sphere`.
pub(crate) const SHAPE_LABEL_SPHERE: &str = "Sphere";

/// Shape badge label for `Dynamic3dShape::Torus`.
pub(crate) const SHAPE_LABEL_TORUS: &str = "Torus";

/// Shape badge label for `Dynamic3dShape::Pyramid`.
pub(crate) const SHAPE_LABEL_PYRAMID: &str = "Pyramid";

/// Fallback label for `EuvDynamicNode::Collapsible` when title is empty.
pub(crate) const COLLAPSIBLE_FALLBACK_TITLE: &str = "Details";

/// Default logical canvas height in pixels for `EuvDynamicNode::Viewport3d`.
pub(crate) const VIEWPORT3D_CANVAS_HEIGHT_PX: f32 = 200.0;

/// Initial camera yaw angle in radians for `EuvDynamicNode::Viewport3d`.
pub(crate) const VIEWPORT3D_INIT_YAW: f32 = 0.62;

/// Initial camera pitch angle in radians for `EuvDynamicNode::Viewport3d`.
pub(crate) const VIEWPORT3D_INIT_PITCH: f32 = 0.44;

/// Compact game control button label pausing the interactive canvas tick loop.
pub(crate) const BTN_GAME_PAUSE: &str = "Pause";

/// Compact game control button label resuming the interactive canvas tick loop.
pub(crate) const BTN_GAME_PLAY: &str = "Play";

/// Compact game control button label resetting the interactive canvas state.
pub(crate) const BTN_GAME_RESET: &str = "Reset";

/// Key event payload field name for interactive `Canvas2d` keyboard handlers.
pub(crate) const GAME_EVENT_KEY_FIELD: &str = "key";

/// Frame delta time field name (seconds) for interactive `Canvas2d` tick handlers.
pub(crate) const GAME_EVENT_DT_FIELD: &str = "dt";

/// Logical width field name for interactive `Canvas2d` pointer handlers.
pub(crate) const GAME_EVENT_WIDTH_FIELD: &str = "width";

/// Logical height field name for interactive `Canvas2d` pointer handlers.
pub(crate) const GAME_EVENT_HEIGHT_FIELD: &str = "height";

/// Canonical keyboard name for Up arrow key events inside sandboxed game scripts.
pub(crate) const GAME_KEY_ARROW_UP: &str = "ArrowUp";

/// Canonical keyboard name for Down arrow key events inside sandboxed game scripts.
pub(crate) const GAME_KEY_ARROW_DOWN: &str = "ArrowDown";

/// Canonical keyboard name for Left arrow key events inside sandboxed game scripts.
pub(crate) const GAME_KEY_ARROW_LEFT: &str = "ArrowLeft";

/// Canonical keyboard name for Right arrow key events inside sandboxed game scripts.
pub(crate) const GAME_KEY_ARROW_RIGHT: &str = "ArrowRight";

/// Canonical keyboard name for Space bar events inside sandboxed game scripts.
pub(crate) const GAME_KEY_SPACE: &str = "Space";

/// Canonical keyboard name for Enter key events inside sandboxed game scripts.
pub(crate) const GAME_KEY_ENTER: &str = "Enter";

/// Canonical keyboard name for Escape key events inside sandboxed game scripts.
pub(crate) const GAME_KEY_ESCAPE: &str = "Escape";

/// Compact touch D-pad glyph for Left direction.
pub(crate) const GAME_DPAD_LEFT: &str = "◀";

/// Compact touch D-pad glyph for Up direction.
pub(crate) const GAME_DPAD_UP: &str = "▲";

/// Compact touch D-pad glyph for Down direction.
pub(crate) const GAME_DPAD_DOWN: &str = "▼";

/// Compact touch D-pad glyph for Right direction.
pub(crate) const GAME_DPAD_RIGHT: &str = "▶";

/// Error boundary identifier isolating individual [`DynamicUiBlockView`] subtrees.
pub(crate) const EB_NAME_DYNAMIC_BLOCK: &str = "dynamic-ui-block";

/// Error boundary identifier isolating sandboxed [`LiveEuvAppView`] subtrees and canvas painting.
pub(crate) const EB_NAME_LIVE_EUV_APP: &str = "live-euv-app";
