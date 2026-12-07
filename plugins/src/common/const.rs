/// Canonical version stamped onto all compiled first-party plugins.
pub const FIRST_PARTY_PLUGIN_VERSION: &str = "1.0.0";

/// Canonical publisher name stamped onto all compiled first-party plugins.
pub const FIRST_PARTY_PLUGIN_AUTHOR: &str = "euv-agent";

/// Optional first-party plugin identifier for Long-Term Memory and Context Compression.
pub const PLUGIN_ID_BUILTIN_MEMORY: &str = "builtin.memory";

/// Optional first-party plugin identifier for Multi-Source DeepSearch and Evidence Synthesis.
pub const PLUGIN_ID_BUILTIN_DEEPSEARCH: &str = "builtin.deepsearch";

/// Optional first-party plugin identifier for Execution Audit Ledger, Session Replay, and Agent Evals.
pub const PLUGIN_ID_BUILTIN_REPLAY: &str = "builtin.replay";

/// Canonical sidebar view identifier for Agent Chat (`core.chat`).
pub const VIEW_ID_CORE_CHAT: &str = "core.chat";

/// Canonical sidebar view identifier for Scheduled Tasks (`builtin.schedules`).
pub const VIEW_ID_BUILTIN_SCHEDULES: &str = "builtin.schedules";

/// Canonical sidebar view identifier for Long-Term Memory (`builtin.memory`).
pub const VIEW_ID_MEMORY: &str = "view.memory";

/// Canonical sidebar view identifier for Multi-Source DeepSearch (`builtin.deepsearch`).
pub const VIEW_ID_DEEPSEARCH: &str = "view.deepsearch";

/// Canonical sidebar view identifier for Execution Replay and Evals (`builtin.replay`).
pub const VIEW_ID_REPLAY: &str = "view.replay";

/// Canonical sidebar view identifier for Built-in Voice Studio (`builtin.voice`).
pub const VIEW_ID_VOICE: &str = "view.voice";

/// Canonical sidebar view identifier for Skills, Rules, and MCP (`builtin.skills`).
pub const VIEW_ID_BUILTIN_SKILLS: &str = "builtin.skills";

/// Canonical sidebar view identifier for Terminal and Logs (`builtin.terminal`).
pub const VIEW_ID_BUILTIN_TERMINAL: &str = "builtin.terminal";

/// Canonical sidebar view identifier for Antigravity Swarm (`builtin.swarm`).
pub const VIEW_ID_BUILTIN_SWARM: &str = "builtin.swarm";

/// Canonical sidebar view identifier for Plugins Manager (`core.plugins`).
pub const VIEW_ID_CORE_PLUGINS: &str = "core.plugins";

/// Canonical sidebar order for Agent Chat (`core.chat`).
pub const SIDEBAR_ORDER_CHAT: u16 = 10;

/// Canonical sidebar order for Scheduled Tasks (`builtin.schedules`).
pub const SIDEBAR_ORDER_SCHEDULES: u16 = 20;

/// Canonical sidebar order for Long-Term Memory (`builtin.memory`).
pub const SIDEBAR_ORDER_MEMORY: u16 = 30;

/// Canonical sidebar order for Multi-Source DeepSearch (`builtin.deepsearch`).
pub const SIDEBAR_ORDER_DEEPSEARCH: u16 = 40;

/// Canonical sidebar order for Execution Replay and Evals (`builtin.replay`).
pub const SIDEBAR_ORDER_REPLAY: u16 = 50;

/// Canonical sidebar order for Built-in Voice Studio (`builtin.voice`).
pub const SIDEBAR_ORDER_VOICE: u16 = 55;

/// Canonical sidebar order for Skills and MCP (`builtin.skills`).
pub const SIDEBAR_ORDER_SKILLS: u16 = 60;

/// Canonical sidebar order for Terminal (`builtin.terminal`).
pub const SIDEBAR_ORDER_TERMINAL: u16 = 70;

/// Canonical sidebar order for Swarm (`builtin.swarm`).
pub const SIDEBAR_ORDER_SWARM: u16 = 80;

/// Canonical sidebar order for Plugins Manager (`core.plugins`).
pub const SIDEBAR_ORDER_PLUGINS: u16 = 90;

/// Empty JSON object schema fallback for parameterless tools.
pub const EMPTY_JSON_OBJECT_SCHEMA: &str = r#"{"type":"object","properties":{}}"#;

pub(crate) const EUV_AGENT_HOME_DIR_NAME: &str = ".euv-agent";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_HOME: &str = "HOME";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_USERPROFILE: &str = "USERPROFILE";

pub(crate) const KEY_WORKSPACE: &str = "Workspace";

pub(crate) const KEY_PERMISSION_MODE: &str = "Permission Mode";

pub(crate) const KEY_ACTIVE_FILE: &str = "Active File";

pub(crate) const VALUE_NONE: &str = "None";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TMP_FILE_SUFFIX: &str = ".tmp";

pub(crate) const PERM_LABEL_ASK_ALWAYS: &str = "ask_always";

pub(crate) const PERM_LABEL_PLAN_READ_ONLY: &str = "plan_read_only";

pub(crate) const PERM_LABEL_ACCEPT_EDITS: &str = "accept_edits";

pub(crate) const PERM_LABEL_AUTO_SAFE: &str = "auto_safe";

pub(crate) const PERM_LABEL_YOLO: &str = "yolo";
