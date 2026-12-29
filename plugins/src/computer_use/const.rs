/// Human-readable display name for the Accessibility Computer Use plugin.
pub const COMPUTER_USE_NAME: &str = "Computer Use (A11y)";

/// Short description of the Accessibility Computer Use plugin.
pub const COMPUTER_USE_DESC: &str = "Cross-platform OS Accessibility tree inspection and native UI automation (macOS AXUIElement, Windows UIA, Linux AT-SPI2) without screenshots.";

/// Sidebar view title for Accessibility Computer Use.
pub const COMPUTER_USE_VIEW_TITLE: &str = "Computer Use";

/// Icon key for Accessibility Computer Use.
pub const COMPUTER_USE_ICON: &str = "terminal";

/// Primary slash command trigger for Accessibility Computer Use.
pub const CMD_COMPUTER_USE: &str = "/computer";

/// Short slash command alias for Accessibility Computer Use.
pub const CMD_A11Y_ALIAS: &str = "/a11y";

/// Compact slash command alias for Accessibility Computer Use.
pub const CMD_CU_ALIAS: &str = "/cu";

/// Usage synopsis for `/computer`.
pub const CMD_COMPUTER_USE_USAGE: &str = "/computer <apps|tree [app] [depth]|find <app> | <selector>|act <app> | <selector> | <action> [| <value>]>";

/// Concise description for `/computer`.
pub const CMD_COMPUTER_USE_DESC: &str = "Inspect desktop accessibility trees and execute native OS accessibility actions without screenshots.";

/// LLM tool name listing running accessible desktop applications.
pub const TOOL_COMPUTER_USE_LIST_APPS: &str = "computer_use_list_apps";

/// LLM tool description for `computer_use_list_apps`.
pub const TOOL_COMPUTER_USE_LIST_APPS_DESC: &str = "List running desktop applications and active OS accessibility backend (AXUIElement/UIA/AT-SPI2) without taking screenshots.";

/// LLM tool name inspecting a bounded accessibility tree snapshot.
pub const TOOL_COMPUTER_USE_INSPECT_TREE: &str = "computer_use_inspect_tree";

/// LLM tool description for `computer_use_inspect_tree`.
pub const TOOL_COMPUTER_USE_INSPECT_TREE_DESC: &str = "Capture a structured, depth- and node-bounded OS accessibility tree for the foreground or specified desktop application (zero screenshots).";

/// LLM tool name finding elements by CSS-like accessibility selector.
pub const TOOL_COMPUTER_USE_FIND_ELEMENTS: &str = "computer_use_find_elements";

/// LLM tool description for `computer_use_find_elements`.
pub const TOOL_COMPUTER_USE_FIND_ELEMENTS_DESC: &str = "Find UI elements inside a desktop application using Playwright-style accessibility selectors (e.g. button[name='Save'], text_field).";

/// LLM tool name performing a native OS accessibility action on an element.
pub const TOOL_COMPUTER_USE_ACT: &str = "computer_use_act";

/// LLM tool description for `computer_use_act`.
pub const TOOL_COMPUTER_USE_ACT_DESC: &str = "Execute a native OS accessibility action (press, focus, blur, toggle, select, expand, collapse, show_menu, increment, decrement, scroll_into_view, activate, set_value, type_text) on an element matched by selector.";

/// LLM tool name executing a sequential batch of accessibility actions with stop-on-first-failure.
pub const TOOL_COMPUTER_USE_BATCH: &str = "computer_use_batch";

/// LLM tool description for `computer_use_batch`.
pub const TOOL_COMPUTER_USE_BATCH_DESC: &str = "Execute a sequential list of native OS accessibility actions with stop-on-first-failure, 3-boundary safety escalation (auth, payment, irreversible), and a trailing semantic accessibility diff.";

/// LLM tool name computing a bounds-clamped magnified crop rectangle with reverse coordinate mapping.
pub const TOOL_COMPUTER_USE_ZOOM: &str = "computer_use_zoom";

/// LLM tool description for `computer_use_zoom`.
pub const TOOL_COMPUTER_USE_ZOOM_DESC: &str = "Compute a bounds-clamped magnified crop rectangle (1x-4x) and source-coordinate mapping for inspecting fine-grained UI controls.";

/// Short tool-name alias accepted for `computer_use_batch`.
pub const TOOL_COMPUTER_BATCH_ALIAS: &str = "computer_batch";

/// Short tool-name alias accepted for `computer_use_zoom`.
pub const TOOL_COMPUTER_ZOOM_ALIAS: &str = "computer_zoom";

/// JSON Schema for `computer_use_inspect_tree`.
pub const SCHEMA_COMPUTER_USE_INSPECT_TREE: &str = r#"{"type":"object","properties":{"app_name":{"type":"string","description":"Exact desktop application name; omit to inspect foreground app."},"pid":{"type":"integer","description":"Optional process ID of the target application."},"max_depth":{"type":"integer","description":"Maximum tree depth (1-16, default 6)."},"max_nodes":{"type":"integer","description":"Maximum captured nodes (1-300, default 120)."}}}"#;

/// JSON Schema for `computer_use_find_elements`.
pub const SCHEMA_COMPUTER_USE_FIND_ELEMENTS: &str = r#"{"type":"object","properties":{"app_name":{"type":"string","description":"Exact desktop application name; omit to search foreground app."},"pid":{"type":"integer","description":"Optional process ID of the target application."},"selector":{"type":"string","description":"CSS-like accessibility selector (e.g. button[name='OK'], text_field[name*='Search'])."},"limit":{"type":"integer","description":"Maximum returned elements (1-100, default 30)."}},"required":["selector"]}"#;

/// JSON Schema for `computer_use_act`.
pub const SCHEMA_COMPUTER_USE_ACT: &str = r#"{"type":"object","properties":{"app_name":{"type":"string","description":"Exact desktop application name; omit to act on foreground app."},"pid":{"type":"integer","description":"Optional process ID of the target application."},"selector":{"type":"string","description":"CSS-like accessibility selector matching the target control."},"ref":{"type":"string","description":"Optional compact snapshot ref (e.g. e3) resolved when selector is omitted."},"action":{"type":"string","enum":["press","focus","blur","toggle","select","expand","collapse","show_menu","increment","decrement","scroll_into_view","activate","set_value","type_text"],"description":"Native OS accessibility action to execute."},"value":{"type":"string","description":"Text payload required for set_value and type_text actions."},"confirmed":{"type":"boolean","description":"Set true only after explicit user confirmation of a safety boundary escalation."}},"required":["action"]}"#;

/// JSON Schema for `computer_use_batch`.
pub const SCHEMA_COMPUTER_USE_BATCH: &str = r#"{"type":"object","properties":{"app_name":{"type":"string","description":"Exact desktop application name; omit to target foreground app."},"pid":{"type":"integer","description":"Optional process ID of the target application."},"steps":{"type":"array","description":"Ordered accessibility steps executed sequentially with stop-on-first-failure.","items":{"type":"object","properties":{"selector":{"type":"string"},"ref":{"type":"string"},"action":{"type":"string"},"value":{"type":"string"},"wait_ms":{"type":"integer"},"confirmed":{"type":"boolean"}},"required":["action"]}},"max_depth":{"type":"integer","description":"Optional post-batch capture depth (1-16)."},"max_nodes":{"type":"integer","description":"Optional post-batch capture node budget (1-300)."}},"required":["steps"]}"#;

/// JSON Schema for `computer_use_zoom`.
pub const SCHEMA_COMPUTER_USE_ZOOM: &str = r#"{"type":"object","properties":{"x":{"type":"integer","description":"Crop left offset in source pixels."},"y":{"type":"integer","description":"Crop top offset in source pixels."},"width":{"type":"integer","description":"Crop width in source pixels (0 selects remaining width)."},"height":{"type":"integer","description":"Crop height in source pixels (0 selects remaining height)."},"frame_width":{"type":"integer","description":"Total source frame width in pixels (> 0)."},"frame_height":{"type":"integer","description":"Total source frame height in pixels (> 0)."},"scale":{"type":"integer","description":"Integer magnification factor (1-4)."}},"required":["frame_width","frame_height"]}"#;

/// Default maximum accessibility tree capture depth.
pub const DEFAULT_CU_MAX_DEPTH: usize = 6;

/// Hard ceiling on accessibility tree capture depth.
pub const MAX_CU_DEPTH: usize = 16;

/// Default maximum accessibility nodes per capture.
pub const DEFAULT_CU_MAX_NODES: usize = 120;

/// Hard ceiling on accessibility nodes per capture.
pub const MAX_CU_NODES: usize = 300;

/// Default maximum element matches returned by `computer_use_find_elements`.
pub const DEFAULT_CU_FIND_LIMIT: usize = 30;

/// Hard ceiling on element matches returned by `computer_use_find_elements`.
pub const MAX_CU_FIND_LIMIT: usize = 100;

/// Maximum UTF-8 characters preserved per element text field in snapshots.
pub const MAX_CU_FIELD_CHARS: usize = 160;

/// Default maximum `(pid, window_key)` accessibility snapshots retained in memory for semantic diffing.
pub const DEFAULT_CU_SNAPSHOT_CACHE_CAP: usize = 8;

/// Default maximum lines emitted by a single semantic accessibility diff before truncation.
pub const DEFAULT_CU_DIFF_MAX_LINES: usize = 120;

/// Maximum UTF-8 characters preserved for inline values in compact 1-line accessibility trees.
pub const MAX_CU_COMPACT_VALUE_CHARS: usize = 80;

/// Minimum integer magnification factor accepted by `computer_use_zoom`.
pub const CU_ZOOM_MIN_SCALE: u32 = 1;

/// Maximum integer magnification factor accepted by `computer_use_zoom`.
pub const CU_ZOOM_MAX_SCALE: u32 = 4;

/// Maximum output edge in pixels permitted by `computer_use_zoom`.
pub const CU_ZOOM_MAX_EDGE_PX: u32 = 2048;

/// Machine-readable status string emitted when a 3-boundary safety escalation pauses an action.
pub const CU_STATUS_REQUIRES_CONFIRMATION: &str = "requires_confirmation";

/// macOS System Settings deep link opening Accessibility / Device Control permissions.
pub const CU_MACOS_URL_ACCESSIBILITY: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

/// macOS System Settings deep link opening Screen & System Audio Recording permissions.
pub const CU_MACOS_URL_SCREEN_CAPTURE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

/// Minimum macOS major version requiring Screen Recording permission for `xa11y` window content reads.
pub const CU_MACOS_MIN_SCREEN_REC_MAJOR: u32 = 26;

pub(crate) const CU_SUBCMD_APPS: &str = "apps";
pub(crate) const CU_SUBCMD_STATUS: &str = "status";
pub(crate) const CU_SUBCMD_TREE: &str = "tree";
pub(crate) const CU_SUBCMD_FIND: &str = "find";
pub(crate) const CU_SUBCMD_ACT: &str = "act";
pub(crate) const CU_SUBCMD_GRANT: &str = "grant";
pub(crate) const CU_SUBCMD_PERMISSIONS: &str = "permissions";
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) const CU_MAX_SUGGESTED_APPS: usize = 12;
pub(crate) const CU_JSON_KEY_APP_NAME: &str = "app_name";
pub(crate) const CU_JSON_KEY_PID: &str = "pid";
pub(crate) const CU_JSON_KEY_SELECTOR: &str = "selector";
pub(crate) const CU_JSON_KEY_ACTION: &str = "action";
pub(crate) const CU_JSON_KEY_VALUE: &str = "value";
pub(crate) const CU_JSON_KEY_MAX_DEPTH: &str = "max_depth";
pub(crate) const CU_JSON_KEY_MAX_NODES: &str = "max_nodes";
pub(crate) const CU_JSON_KEY_LIMIT: &str = "limit";
pub(crate) const CU_JSON_KEY_STEPS: &str = "steps";
pub(crate) const CU_JSON_KEY_REF: &str = "ref";
pub(crate) const CU_JSON_KEY_REF_ID: &str = "ref_id";
pub(crate) const CU_JSON_KEY_WAIT_MS: &str = "wait_ms";
pub(crate) const CU_JSON_KEY_X: &str = "x";
pub(crate) const CU_JSON_KEY_Y: &str = "y";
pub(crate) const CU_JSON_KEY_WIDTH: &str = "width";
pub(crate) const CU_JSON_KEY_HEIGHT: &str = "height";
pub(crate) const CU_JSON_KEY_FRAME_WIDTH: &str = "frame_width";
pub(crate) const CU_JSON_KEY_FRAME_HEIGHT: &str = "frame_height";
pub(crate) const CU_JSON_KEY_SCALE: &str = "scale";
pub(crate) const CU_JSON_KEY_CONFIRMED: &str = "confirmed";
pub(crate) const CU_ACT_PRESS: &str = "press";
pub(crate) const CU_ACT_CLICK: &str = "click";
pub(crate) const CU_ACT_FOCUS: &str = "focus";
pub(crate) const CU_ACT_BLUR: &str = "blur";
pub(crate) const CU_ACT_TOGGLE: &str = "toggle";
pub(crate) const CU_ACT_SELECT: &str = "select";
pub(crate) const CU_ACT_EXPAND: &str = "expand";
pub(crate) const CU_ACT_COLLAPSE: &str = "collapse";
pub(crate) const CU_ACT_SHOW_MENU: &str = "show_menu";
pub(crate) const CU_ACT_INCREMENT: &str = "increment";
pub(crate) const CU_ACT_DECREMENT: &str = "decrement";
pub(crate) const CU_ACT_SCROLL_INTO_VIEW: &str = "scroll_into_view";
pub(crate) const CU_ACT_ACTIVATE: &str = "activate";
pub(crate) const CU_ACT_SET_VALUE: &str = "set_value";
pub(crate) const CU_ACT_TYPE_TEXT: &str = "type_text";

#[cfg(target_os = "macos")]
pub(crate) const CU_BACKEND_MACOS: &str = "macOS AXUIElement (xa11y)";
#[cfg(target_os = "windows")]
pub(crate) const CU_BACKEND_WINDOWS: &str = "Windows UI Automation (xa11y)";
#[cfg(target_os = "linux")]
pub(crate) const CU_BACKEND_LINUX: &str = "Linux AT-SPI2 (xa11y)";
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub(crate) const CU_BACKEND_UNSUPPORTED: &str =
    "Desktop Accessibility Required (non-desktop target)";
pub(crate) const CU_METRIC_TITLE: &str = "Accessibility Computer Use";
pub(crate) const CU_LABEL_BACKEND: &str = "A11y Backend";
pub(crate) const CU_LABEL_APPS: &str = "Accessible Apps";
pub(crate) const CU_LABEL_NODES: &str = "Captured Nodes";
pub(crate) const CU_LABEL_MODE: &str = "Input Mode";
pub(crate) const CU_DELTA_NATIVE_TREE: &str = "Zero Screenshots";
pub(crate) const CU_DELTA_LIVE: &str = "OS Tree";
pub(crate) const CU_DELTA_BOUNDED: &str = "Bounded";
pub(crate) const CU_VALUE_NO_SCREENSHOT: &str = "A11y Tree Only";
pub(crate) const CU_TABLE_APPS_TITLE: &str = "Running Accessible Applications";
pub(crate) const CU_TABLE_NODES_TITLE: &str = "Accessibility Elements";
pub(crate) const CU_COL_APP: &str = "Application";
pub(crate) const CU_COL_PID: &str = "PID";
pub(crate) const CU_COL_WINDOWS: &str = "Windows";
pub(crate) const CU_COL_DEPTH: &str = "Depth";
pub(crate) const CU_COL_ROLE: &str = "Role";
pub(crate) const CU_COL_NAME: &str = "Name";
pub(crate) const CU_COL_VALUE: &str = "Value / Actions";
pub(crate) const CU_CALLOUT_TITLE: &str = "Computer Use Status";
pub(crate) const CU_ERR_READ_ONLY_MODE: &str = "Permission denied: Computer Use mutations are blocked in PlanReadOnly mode. Switch to AcceptEdits, AutoSafe, or Yolo mode.";
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub(crate) const CU_ERR_UNSUPPORTED_PLATFORM: &str = "OS Accessibility Computer Use runs natively on macOS (AXUIElement), Windows (UI Automation), and Linux (AT-SPI2). Connect a desktop peer on mobile or WebAssembly.";
pub(crate) const CU_DELIMITER_PIPE: &str = "|";
pub(crate) const CU_DASH: &str = "-";
pub(crate) const CU_ERR_EMPTY_SELECTOR: &str = "Selector must not be empty.";
pub(crate) const CU_ACTION_JOIN_SEP: &str = ", ";
pub(crate) const CU_ELLIPSIS: &str = "...";
pub(crate) const CU_REF_PREFIX: &str = "e";
pub(crate) const CU_COMPACT_DECISION_STATES: &[&str] = &[
    "disabled", "checked", "expanded", "selected", "focused", "required", "readonly", "password",
];
pub(crate) const CU_BOUNDARY_AUTH_KEYWORDS: &[&str] = &[
    "password",
    "passcode",
    "secure_text_field",
    "otp",
    "2fa",
    "mfa",
    "sign in",
    "signin",
    "log in",
    "login",
    "authenticate",
    "oauth",
    "verify identity",
];
pub(crate) const CU_BOUNDARY_PAYMENT_KEYWORDS: &[&str] = &[
    "pay now",
    "payment",
    "checkout",
    "check out",
    "purchase",
    "buy now",
    "place order",
    "credit card",
    "card number",
    "cvv",
    "cvc",
    "billing",
    "subscribe",
    "wire transfer",
    "send money",
    "transfer funds",
];
pub(crate) const CU_BOUNDARY_IRREVERSIBLE_KEYWORDS: &[&str] = &[
    "delete",
    "remove permanently",
    "erase",
    "wipe",
    "destroy",
    "terminate",
    "drop table",
    "submit",
    "publish",
    "send email",
    "send message",
    "confirm order",
    "revoke",
    "uninstall",
    "reset factory",
    "overwrite",
];
pub(crate) const CU_ERR_EMPTY_BATCH: &str = "Batch steps must not be empty.";
pub(crate) const CU_ERR_INVALID_ZOOM_FRAME: &str =
    "Zoom frame_width and frame_height must both be greater than zero.";
pub(crate) const CU_ERR_UNKNOWN_REF: &str = "Unknown accessibility ref in cached snapshot.";
pub(crate) const CU_ERR_INVALID_ARGS_JSON: &str = "Invalid JSON arguments object.";
pub(crate) const CU_ERR_MISSING_STEPS: &str = "Missing `steps` array argument.";
pub(crate) const CU_BOUNDARY_REASON_AUTH: &str =
    "Target crosses authentication boundary; explicit user confirmation required.";
pub(crate) const CU_BOUNDARY_REASON_PAYMENT: &str =
    "Target crosses payment boundary; explicit user confirmation required.";
pub(crate) const CU_BOUNDARY_REASON_IRREVERSIBLE: &str =
    "Target crosses irreversible submit or delete boundary; explicit user confirmation required.";
pub(crate) const CU_STEP_OK_MSG: &str = "Executed.";
#[cfg(any(test, target_os = "macos"))]
pub(crate) const CU_MACOS_STALE_GRANT_TIP: &str = "If Euv Agent is already toggled ON after an update or reinstall, remove the stale entry with '-' and re-add Euv Agent with '+', then retry.";
#[cfg(any(test, target_os = "macos"))]
pub(crate) const CU_MACOS_SCREEN_REC_RESTART_TIP: &str = "After enabling Euv Agent in Screen & System Audio Recording, quit and reopen Euv Agent so macOS refreshes the grant.";
#[cfg(target_os = "macos")]
pub(crate) const CU_MACOS_SYSCTL_OS_VERSION: &[u8] = b"kern.osproductversion\0";
#[cfg(any(test, target_os = "macos"))]
pub(crate) const CU_ERR_MARKER_SCREEN_REC: &str = "screen recording";
#[cfg(any(test, target_os = "macos"))]
pub(crate) const CU_ERR_MARKER_SCREEN_AUDIO: &str = "screen & system audio recording";
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) const CU_ERR_CTX_LIST_APPS: &str = "Could not list accessible apps";
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) const CU_ERR_CTX_CAPTURE_TREE: &str = "Could not capture accessibility tree";
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) const CU_ERR_CTX_FIND_ELEMENTS: &str = "Could not query accessibility elements";
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) const CU_ERR_CTX_ACTION: &str = "Could not execute accessibility action";
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) const CU_ERR_CTX_FOREGROUND: &str = "Could not resolve foreground app";
pub(crate) const CU_ROLE_PREFIX_AX: &str = "ax";
pub(crate) const CU_MISSING_A11Y_MACOS27: &str =
    "Accessibility (Privacy & Security -> Device Control and Data Access)";
pub(crate) const CU_MISSING_A11Y_LEGACY: &str =
    "Accessibility (Privacy & Security -> Accessibility)";
pub(crate) const CU_MISSING_SCREEN_REC: &str = "Screen Recording (Privacy & Security -> Screen & System Audio Recording, then restart Euv Agent)";
pub(crate) const CU_MISSING_JOIN_SEP: &str = "; ";
