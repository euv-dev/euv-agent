/// Primary OpenUI-Lang fenced code block tag (` ```openui `).
pub const FENCE_TAG_OPENUI: &str = "openui";

/// Alternate OpenUI-Lang fenced code block tag (` ```openui-lang `).
pub const FENCE_TAG_OPENUI_LANG: &str = "openui-lang";

/// Alternate underscore OpenUI-Lang fenced code block tag (` ```openui_lang `).
pub const FENCE_TAG_OPENUI_UNDERSCORE: &str = "openui_lang";

/// Canonical root binding identifier in an OpenUI-Lang program.
pub const OPENUI_ROOT_IDENT: &str = "root";

/// Optional initial state binding identifier in an OpenUI-Lang program.
pub const OPENUI_STATE_IDENT: &str = "state";

/// Optional title binding identifier in an OpenUI-Lang program.
pub const OPENUI_TITLE_IDENT: &str = "title";

/// Optional application identifier binding in an OpenUI-Lang program.
pub const OPENUI_APP_ID_IDENT: &str = "app_id";

/// Maximum permitted recursive AST expansion depth when resolving hoisted OpenUI-Lang references.
pub const MAX_OPENUI_EVAL_DEPTH: usize = 24;

/// Default generated `LiveEuvApp` identifier for OpenUI-Lang compiled blocks.
pub const DEFAULT_OPENUI_APP_ID: &str = "openui-app";

/// Default generated `LiveEuvApp` display title for OpenUI-Lang compiled blocks.
pub const DEFAULT_OPENUI_TITLE: &str = "OpenUI";

/// OpenUI-Lang keyword for toggle actions and switch aliases.
pub(crate) const OPENUI_KW_TOGGLE: &str = "toggle";

/// Default state key for boolean toggles and switches.
pub(crate) const OPENUI_KW_ENABLED: &str = "enabled";

/// OpenUI-Lang row option key controlling horizontal wrapping.
pub(crate) const OPENUI_KW_WRAP: &str = "wrap";

/// OpenUI-Lang text hint and option key for muted styling.
pub(crate) const OPENUI_KW_MUTED: &str = "muted";

/// OpenUI-Lang text hint and component keyword for code blocks.
pub(crate) const OPENUI_KW_CODE: &str = "code";

/// OpenUI-Lang component keyword and default state key for text inputs.
pub(crate) const OPENUI_KW_INPUT: &str = "input";

/// OpenUI-Lang tone and button variant keyword `primary`.
pub(crate) const OPENUI_KW_PRIMARY: &str = "primary";

/// OpenUI-Lang constructor keyword for sandboxed script handlers (`Script("""...""")`).
pub(crate) const OPENUI_KW_SCRIPT: &str = "script";

/// OpenUI-Lang component alias for interactive 2D game canvases (`GameCanvas(...)`).
pub(crate) const OPENUI_KW_GAME_CANVAS: &str = "gamecanvas";

/// OpenUI-Lang component alias for 2D canvases (`Canvas2d(...)`).
pub(crate) const OPENUI_KW_CANVAS2D: &str = "canvas2d";

/// OpenUI-Lang component alias for generic 2D canvases (`Canvas(...)`).
pub(crate) const OPENUI_KW_CANVAS: &str = "canvas";

/// OpenUI-Lang option key for canvas background color.
pub(crate) const OPENUI_OPT_BG: &str = "bg";

/// OpenUI-Lang alternate option key for canvas background color.
pub(crate) const OPENUI_OPT_BACKGROUND: &str = "background";

/// OpenUI-Lang option key for interactive canvas target FPS.
pub(crate) const OPENUI_OPT_FPS: &str = "fps";

/// OpenUI-Lang option key for interactive canvas tick interval in milliseconds.
pub(crate) const OPENUI_OPT_TICK_MS: &str = "tick_ms";

/// OpenUI-Lang option key for interactive canvas tick handler.
pub(crate) const OPENUI_OPT_ON_TICK: &str = "on_tick";

/// OpenUI-Lang option key for interactive canvas key handler.
pub(crate) const OPENUI_OPT_ON_KEY: &str = "on_key";

/// OpenUI-Lang option key for interactive canvas pointer down handler.
pub(crate) const OPENUI_OPT_ON_POINTER_DOWN: &str = "on_pointer_down";

/// OpenUI-Lang alternate option key for interactive canvas pointer handler.
pub(crate) const OPENUI_OPT_ON_POINTER: &str = "on_pointer";

/// OpenUI-Lang option key for interactive canvas pointer move handler.
pub(crate) const OPENUI_OPT_ON_POINTER_MOVE: &str = "on_pointer_move";

/// OpenUI-Lang option key for interactive canvas sandboxed draw script.
pub(crate) const OPENUI_OPT_DRAW: &str = "draw";

/// OpenUI-Lang option key enabling play/pause/reset/d-pad game controls.
pub(crate) const OPENUI_OPT_CONTROLS: &str = "controls";

/// Default tick interval in milliseconds when `on_tick` is attached without explicit `fps`/`tick_ms`.
pub(crate) const OPENUI_DEFAULT_GAME_TICK_MS: u32 = 33;

/// Byte prefix for triple-quoted OpenUI-Lang multiline script literals (`"""`).
pub(crate) const OPENUI_TRIPLE_QUOTE_BYTES: &[u8; 3] = b"\"\"\"";
