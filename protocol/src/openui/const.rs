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
