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

/// Optional first-party plugin identifier for Cross-Platform OS Accessibility Computer Use (`xa11y`).
pub const PLUGIN_ID_BUILTIN_COMPUTER_USE: &str = "builtin.computer_use";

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

/// Canonical sidebar view identifier for OS Accessibility Computer Use (`builtin.computer_use`).
pub const VIEW_ID_COMPUTER_USE: &str = "view.computer_use";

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

/// Canonical sidebar order for OS Accessibility Computer Use (`builtin.computer_use`).
pub const SIDEBAR_ORDER_COMPUTER_USE: u16 = 58;

/// Canonical sidebar order for Skills and MCP (`builtin.skills`).
pub const SIDEBAR_ORDER_SKILLS: u16 = 60;

/// Canonical sidebar order for Terminal (`builtin.terminal`).
pub const SIDEBAR_ORDER_TERMINAL: u16 = 70;

/// Canonical sidebar order for Swarm (`builtin.swarm`).
pub const SIDEBAR_ORDER_SWARM: u16 = 80;

/// Canonical sidebar order for Peer Interop & Sync (`builtin.peer_bridge`).
pub const SIDEBAR_ORDER_PEER_BRIDGE: u16 = 85;

/// Canonical sidebar order for Plugins Manager (`core.plugins`).
pub const SIDEBAR_ORDER_PLUGINS: u16 = 90;

/// Empty JSON object schema fallback for parameterless tools.
pub const EMPTY_JSON_OBJECT_SCHEMA: &str = r#"{"type":"object","properties":{}}"#;

pub(crate) const EUV_AGENT_HOME_DIR_NAME: &str = ".euv-agent";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_EUV_AGENT_HOME: &str = "EUV_AGENT_HOME";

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

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const PICKER_CMD_OSASCRIPT: &str = "osascript";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const PICKER_ARG_LANG_FLAG: &str = "-l";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const PICKER_ARG_JAVASCRIPT: &str = "JavaScript";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const PICKER_ARG_EXPR_FLAG: &str = "-e";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const PICKER_ARG_END_OPTS: &str = "--";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const PICKER_SCRIPT_MACOS_JXA: &str = "ObjC.import('AppKit'); function run(argv) { var app = $.NSApplication.sharedApplication; app.setActivationPolicy($.NSApplicationActivationPolicyRegular); app.finishLaunching; var panel = $.NSOpenPanel.openPanel; panel.canChooseFiles = false; panel.canChooseDirectories = true; panel.allowsMultipleSelection = false; panel.canCreateDirectories = true; panel.hidesOnDeactivate = false; panel.prompt = $('Select'); panel.message = $('Select Workspace Directory'); if (argv.length > 0 && argv[0].length > 0) { panel.directoryURL = $.NSURL.fileURLWithPath($(argv[0])); } app.activateIgnoringOtherApps(true); panel.makeKeyAndOrderFront(null); if (panel.runModal == $.NSModalResponseOK) { return panel.URL.path.js; } return ''; }";

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const PICKER_SCRIPT_MACOS: &str = "on run argv\ntry\nif (count of argv) > 0 and (item 1 of argv) is not \"\" then\nreturn POSIX path of (choose folder with prompt \"Select Workspace Directory\" default location (POSIX file (item 1 of argv)))\nelse\nreturn POSIX path of (choose folder with prompt \"Select Workspace Directory\")\nend if\non error number -128\nreturn \"\"\nend try\nend run";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const PICKER_CMD_ZENITY: &str = "zenity";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const PICKER_CMD_KDIALOG: &str = "kdialog";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const PICKER_ARG_FILE_SELECTION: &str = "--file-selection";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const PICKER_ARG_DIRECTORY: &str = "--directory";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const PICKER_ARG_GETEXISTINGDIR: &str = "--getexistingdirectory";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const PICKER_TITLE_LINUX: &str = "--title=Select Workspace Directory";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const PICKER_CMD_POWERSHELL: &str = "powershell";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const PICKER_ARG_NO_PROFILE: &str = "-NoProfile";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const PICKER_ARG_STA: &str = "-STA";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const PICKER_ARG_COMMAND: &str = "-Command";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const PICKER_ENV_WINDOWS_INIT_DIR: &str = "EUV_PICKER_INIT_DIR";

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const PICKER_SCRIPT_WINDOWS: &str = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = 'Select Workspace Directory'; if ($env:EUV_PICKER_INIT_DIR) { $d.SelectedPath = $env:EUV_PICKER_INIT_DIR }; if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { Write-Output $d.SelectedPath }";

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "macos", target_os = "linux", target_os = "windows"))
))]
pub(crate) const ERR_PICKER_UNSUPPORTED_PLATFORM: &str =
    "Native folder dialog is unavailable on this platform; enter a directory path directly.";

#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_PICKER_WASM: &str =
    "Native folder dialog is unavailable on WebAssembly; enter a workspace path directly.";

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const ERR_PICKER_LINUX_MISSING: &str =
    "No folder picker found (install zenity or kdialog), or enter a directory path directly.";
