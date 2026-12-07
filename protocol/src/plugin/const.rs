/// Default UI view sort order for plugins without an explicit ordering value.
pub const DEFAULT_VIEW_ORDER: u16 = 50;

/// Minimum length of a valid reverse-dot plugin identifier.
pub const PLUGIN_ID_MIN_LEN: usize = 3;

/// Maximum length of a valid reverse-dot plugin identifier.
pub const PLUGIN_ID_MAX_LEN: usize = 64;

/// Relative subdirectory under `~/.euv-agent/` storing external dynamic plugins.
pub const PLUGINS_DIR_NAME: &str = "plugins";

/// Core mandatory plugin identifier for Agent Chat and GenUI.
pub const PLUGIN_ID_CORE_CHAT: &str = "core.chat";

/// Core mandatory plugin identifier for Theme and Preferences.
pub const PLUGIN_ID_CORE_THEME: &str = "core.theme";

/// Core mandatory plugin identifier for Models and Providers.
pub const PLUGIN_ID_CORE_MODELS: &str = "core.models";

/// Optional first-party plugin identifier for Antigravity Swarm.
pub const PLUGIN_ID_BUILTIN_SWARM: &str = "builtin.swarm";

/// Core mandatory plugin identifier for the Plugins Manager.
pub const PLUGIN_ID_CORE_PLUGINS: &str = "core.plugins";

/// Optional first-party plugin identifier for Skills, Rules, and MCP.
pub const PLUGIN_ID_BUILTIN_SKILLS: &str = "builtin.skills";

/// Persisted plugin state and imported records file under `~/.euv-agent/`.
pub const PLUGINS_CONFIG_FILE_NAME: &str = "plugins.json";

/// Canonical manifest filename inside an external dynamic plugin folder.
pub const PLUGIN_MANIFEST_FILE_NAME: &str = "plugin.json";

/// Optional first-party plugin identifier for Code Explorer and Diff viewer.
pub const PLUGIN_ID_BUILTIN_EXPLORER: &str = "builtin.explorer";

/// Optional first-party plugin identifier for Terminal and Logs.
pub const PLUGIN_ID_BUILTIN_TERMINAL: &str = "builtin.terminal";

/// Optional first-party plugin identifier for Scheduled Agent Tasks.
pub const PLUGIN_ID_BUILTIN_SCHEDULES: &str = "builtin.schedules";

/// Core mandatory plugin identifier for Permissions and HITL approval gates.
pub const PLUGIN_ID_CORE_PERMISSIONS: &str = "core.permissions";

/// Optional first-party plugin identifier for PC-Mobile Peer Interop Bridge.
pub const PLUGIN_ID_BUILTIN_PEER_BRIDGE: &str = "builtin.peer_bridge";

/// Current schema version for `plugin.json` and `plugins.json`.
pub const PLUGIN_MANIFEST_SCHEMA_VERSION: u32 = 1;

/// Default execution timeout in milliseconds for external plugin tool bridges.
pub const DEFAULT_PLUGIN_TOOL_TIMEOUT_MS: u64 = 15_000;

/// Optional first-party plugin identifier for Unified `Cmd+K` Command Palette.
pub const PLUGIN_ID_BUILTIN_COMMAND_PALETTE: &str = "builtin.command_palette";

/// Optional first-party plugin identifier for Built-in Voice (TTS & STT).
pub const PLUGIN_ID_BUILTIN_VOICE: &str = "builtin.voice";

pub(crate) const SLASH_PREFIX: &str = "/";

pub(crate) const PARENT_DIR_SEGMENT: &str = "..";

pub(crate) const WINDOWS_DRIVE_MARKER: &str = ":";

pub(crate) const ERR_MSG_PLUGIN_ID_LEN: &str =
    "plugin id length must be between 3 and 64 characters";

pub(crate) const ERR_MSG_PLUGIN_ID_CHARS: &str = "plugin id must start with ASCII lowercase alphanumeric and contain only a-z, 0-9, '.', '-', '_'";

pub(crate) const ERR_MSG_PLUGIN_NAME_EMPTY: &str = "plugin manifest name must not be empty";

pub(crate) const ERR_MSG_PLUGIN_VERSION_EMPTY: &str = "plugin manifest version must not be empty";

pub(crate) const ERR_MSG_PLUGIN_TRIGGER_EMPTY: &str = "plugin command trigger must not be empty";

pub(crate) const ERR_MSG_PLUGIN_VIEW_ID_EMPTY: &str = "plugin view id must not be empty";

pub(crate) const ERR_MSG_PLUGIN_TOOL_NAME_EMPTY: &str = "plugin tool name must not be empty";

pub(crate) const ERR_MSG_PLUGIN_REL_PATH_INVALID: &str =
    "plugin relative path must be non-empty and must not traverse parent or absolute directories";
