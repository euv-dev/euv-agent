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

/// Structured plugin reply i18n key for generic slash command usage hints.
pub const I18N_PLUGIN_REPLY_USAGE: &str = "plugin_reply.usage";

/// Structured plugin reply i18n key for Command Palette filtered opening.
pub const I18N_PLUGIN_REPLY_PALETTE_OPENED: &str = "plugin_reply.palette_opened";

/// Structured plugin reply i18n key for Computer Use action usage description.
pub const I18N_PLUGIN_REPLY_CU_USAGE_DESC: &str = "plugin_reply.cu_usage_desc";

/// Structured plugin reply i18n key for unknown Computer Use accessibility action.
pub const I18N_PLUGIN_REPLY_CU_UNKNOWN_ACTION: &str = "plugin_reply.cu_unknown_action";

/// Structured plugin reply i18n key for `/status` workspace and permission summary.
pub const I18N_PLUGIN_REPLY_CHAT_STATUS: &str = "plugin_reply.chat_status";

/// Structured plugin reply i18n key for `/new` conversation thread creation.
pub const I18N_PLUGIN_REPLY_CHAT_NEW_THREAD: &str = "plugin_reply.chat_new_thread";

/// Structured plugin reply i18n key for `/compact` context compaction focus.
pub const I18N_PLUGIN_REPLY_CHAT_COMPACT_FOCUS: &str = "plugin_reply.chat_compact_focus";

/// Structured plugin reply i18n key for `/models` active model selection summary.
pub const I18N_PLUGIN_REPLY_MODELS_ACTIVE: &str = "plugin_reply.models_active";

/// Structured plugin reply i18n key for `/effort` reasoning effort update.
pub const I18N_PLUGIN_REPLY_MODELS_EFFORT: &str = "plugin_reply.models_effort";

/// Structured plugin reply i18n key for `/harness` execution harness update.
pub const I18N_PLUGIN_REPLY_MODELS_HARNESS: &str = "plugin_reply.models_harness";

/// Structured plugin reply i18n key for unrecognized permission mode argument.
pub const I18N_PLUGIN_REPLY_PERM_UNKNOWN: &str = "plugin_reply.perm_unknown";

/// Structured plugin reply i18n key for active permission mode confirmation.
pub const I18N_PLUGIN_REPLY_PERM_ACTIVE: &str = "plugin_reply.perm_active";

/// Structured plugin reply i18n key for `/theme` and `/settings` open confirmation.
pub const I18N_PLUGIN_REPLY_THEME_OPENED: &str = "plugin_reply.theme_opened";

/// Structured plugin reply i18n key for DeepSearch usage description.
pub const I18N_PLUGIN_REPLY_DS_USAGE_DESC: &str = "plugin_reply.ds_usage_desc";

/// Structured plugin reply i18n key for `/diff` Git diff viewer confirmation.
pub const I18N_PLUGIN_REPLY_EXPLORER_DIFF: &str = "plugin_reply.explorer_diff";

/// Structured plugin reply i18n key for `/ls` and `/search` explorer target confirmation.
pub const I18N_PLUGIN_REPLY_EXPLORER_TARGET: &str = "plugin_reply.explorer_target";

/// Structured plugin reply i18n key for `/read` code viewer preview confirmation.
pub const I18N_PLUGIN_REPLY_EXPLORER_PREVIEW: &str = "plugin_reply.explorer_preview";

/// Structured plugin reply i18n key for `/edit` scoped edit confirmation.
pub const I18N_PLUGIN_REPLY_EXPLORER_EDIT: &str = "plugin_reply.explorer_edit";

/// Structured plugin reply i18n key for `/recall` zero-match memory summary.
pub const I18N_PLUGIN_REPLY_MEMORY_NO_MATCH: &str = "plugin_reply.memory_no_match";

/// Structured plugin reply i18n key for `/recall` matched memory summary.
pub const I18N_PLUGIN_REPLY_MEMORY_RECALLED: &str = "plugin_reply.memory_recalled";

/// Structured plugin reply i18n key for `/forget` missing memory identifier.
pub const I18N_PLUGIN_REPLY_MEMORY_NOT_FOUND: &str = "plugin_reply.memory_not_found";

/// Structured plugin reply i18n key for `/forget` removed memory summary.
pub const I18N_PLUGIN_REPLY_MEMORY_FORGOT: &str = "plugin_reply.memory_forgot";

/// Structured plugin reply i18n key for `/remember` saved memory confirmation.
pub const I18N_PLUGIN_REPLY_MEMORY_SAVED: &str = "plugin_reply.memory_saved";

/// Structured plugin reply i18n key for `/connect` peer bridge connection confirmation.
pub const I18N_PLUGIN_REPLY_PEER_CONNECTED: &str = "plugin_reply.peer_connected";

/// Structured plugin reply i18n key for `/disconnect` peer bridge confirmation.
pub const I18N_PLUGIN_REPLY_PEER_DISCONNECTED: &str = "plugin_reply.peer_disconnected";

/// Structured plugin reply i18n key for `/peers` peer bridge status summary.
pub const I18N_PLUGIN_REPLY_PEER_STATUS: &str = "plugin_reply.peer_status";

/// Structured plugin reply i18n key for `/replay clear` ledger reset confirmation.
pub const I18N_PLUGIN_REPLY_REPLAY_CLEARED: &str = "plugin_reply.replay_cleared";

/// Structured plugin reply i18n key for `/replay` audit span count summary.
pub const I18N_PLUGIN_REPLY_REPLAY_COUNT: &str = "plugin_reply.replay_count";

/// Structured plugin reply i18n key for `/evals add` recorded eval confirmation.
pub const I18N_PLUGIN_REPLY_REPLAY_EVAL_RECORDED: &str = "plugin_reply.replay_eval_recorded";

/// Structured plugin reply i18n key for `/schedule add` task creation confirmation.
pub const I18N_PLUGIN_REPLY_SCHED_CREATED: &str = "plugin_reply.sched_created";

/// Structured plugin reply i18n key for `/schedules` armed task count summary.
pub const I18N_PLUGIN_REPLY_SCHED_LIST: &str = "plugin_reply.sched_list";

/// Structured plugin reply i18n key for background scheduled task trigger notifications.
pub const I18N_PLUGIN_REPLY_SCHED_TRIGGERED: &str = "plugin_reply.sched_triggered";

/// Structured plugin reply i18n key for `/skills`, `/mcp`, and `/rules` inspector opening.
pub const I18N_PLUGIN_REPLY_SKILLS_OPENED: &str = "plugin_reply.skills_opened";

/// Structured plugin reply i18n key for `/reload` progressive registry reload confirmation.
pub const I18N_PLUGIN_REPLY_SKILLS_RELOADED: &str = "plugin_reply.skills_reloaded";

/// Structured plugin reply i18n key for `/load` or `/unload` missing skill identifier.
pub const I18N_PLUGIN_REPLY_SKILLS_MISSING_ID: &str = "plugin_reply.skills_missing_id";

/// Structured plugin reply i18n key for `/load` or `/unload` processed skill confirmation.
pub const I18N_PLUGIN_REPLY_SKILLS_PROCESSED: &str = "plugin_reply.skills_processed";

/// Structured plugin reply i18n key for `/agent list` configured profiles summary.
pub const I18N_PLUGIN_REPLY_SWARM_PROFILES: &str = "plugin_reply.swarm_profiles";

/// Structured plugin reply i18n key for `/agent add` and `/agent template` profile creation.
pub const I18N_PLUGIN_REPLY_SWARM_ADDED: &str = "plugin_reply.swarm_added";

/// Structured plugin reply i18n key for `/agent collab` multi-agent dispatch confirmation.
pub const I18N_PLUGIN_REPLY_SWARM_COLLAB: &str = "plugin_reply.swarm_collab";

/// Structured plugin reply i18n key for `/agent tasks` tracked async task count.
pub const I18N_PLUGIN_REPLY_SWARM_TASKS: &str = "plugin_reply.swarm_tasks";

/// Structured plugin reply i18n key for `/agent cancel` task cancellation confirmation.
pub const I18N_PLUGIN_REPLY_SWARM_CANCELLED: &str = "plugin_reply.swarm_cancelled";

/// Structured plugin reply i18n key for `/agent cancel` missing or finished task notice.
pub const I18N_PLUGIN_REPLY_SWARM_TASK_NOT_FOUND: &str = "plugin_reply.swarm_task_not_found";

/// Structured plugin reply i18n key for unknown `/agent` subcommand error.
pub const I18N_PLUGIN_REPLY_SWARM_UNKNOWN_SUBCMD: &str = "plugin_reply.swarm_unknown_subcmd";

/// Structured plugin reply i18n key for `/swarm` inline chat dispatch confirmation.
pub const I18N_PLUGIN_REPLY_SWARM_INLINE: &str = "plugin_reply.swarm_inline";

/// Structured plugin reply i18n key for `/run` and `/exec` terminal command queueing.
pub const I18N_PLUGIN_REPLY_TERM_QUEUED: &str = "plugin_reply.term_queued";

/// Structured plugin reply i18n key for `/clone` repository clone queueing.
pub const I18N_PLUGIN_REPLY_TERM_CLONE_QUEUED: &str = "plugin_reply.term_clone_queued";

/// Structured plugin reply i18n key for `/git` command queueing.
pub const I18N_PLUGIN_REPLY_TERM_GIT_QUEUED: &str = "plugin_reply.term_git_queued";

/// Structured plugin reply i18n key for `/speak` TTS error diagnostics.
pub const I18N_PLUGIN_REPLY_VOICE_TTS_FAILED: &str = "plugin_reply.voice_tts_failed";

/// Structured plugin reply i18n key for `/stt` transcription error diagnostics.
pub const I18N_PLUGIN_REPLY_VOICE_STT_FAILED: &str = "plugin_reply.voice_stt_failed";

/// Structured plugin reply i18n key for `/listen start` dictation error diagnostics.
pub const I18N_PLUGIN_REPLY_VOICE_LISTEN_START_FAILED: &str =
    "plugin_reply.voice_listen_start_failed";

/// Structured plugin reply i18n key for `/listen stop` dictation error diagnostics.
pub const I18N_PLUGIN_REPLY_VOICE_LISTEN_STOP_FAILED: &str =
    "plugin_reply.voice_listen_stop_failed";

#[cfg(target_arch = "wasm32")]
pub(crate) const EUV_AGENT_HOME_DIR_NAME: &str = ".euv-agent";
pub(crate) const KEY_WORKSPACE: &str = "Workspace";
pub(crate) const KEY_PERMISSION_MODE: &str = "Permission Mode";
pub(crate) const KEY_ACTIVE_FILE: &str = "Active File";
pub(crate) const VALUE_NONE: &str = "None";
pub(crate) const PERM_LABEL_ASK_ALWAYS: &str = "ask_always";
pub(crate) const PERM_LABEL_PLAN_READ_ONLY: &str = "plan_read_only";
pub(crate) const PERM_LABEL_ACCEPT_EDITS: &str = "accept_edits";
pub(crate) const PERM_LABEL_AUTO_SAFE: &str = "auto_safe";
pub(crate) const PERM_LABEL_YOLO: &str = "yolo";
pub(crate) const I18N_ARG_CMD: &str = "cmd";
pub(crate) const I18N_ARG_WS: &str = "ws";
pub(crate) const I18N_ARG_MODE: &str = "mode";
pub(crate) const I18N_ARG_TARGET: &str = "target";
pub(crate) const I18N_ARG_COUNT: &str = "count";
pub(crate) const I18N_ARG_ID: &str = "id";
pub(crate) const I18N_ARG_TEXT: &str = "text";
pub(crate) const I18N_ARG_NAME: &str = "name";
pub(crate) const I18N_ARG_ROLE: &str = "role";
pub(crate) const I18N_ARG_LABEL: &str = "label";
pub(crate) const I18N_ARG_MODEL: &str = "model";
pub(crate) const I18N_ARG_VALUE: &str = "value";
pub(crate) const I18N_ARG_HARNESS: &str = "harness";
pub(crate) const I18N_ARG_ACTION: &str = "action";
pub(crate) const I18N_ARG_CATEGORY: &str = "category";
pub(crate) const I18N_ARG_STATE: &str = "state";
pub(crate) const I18N_ARG_INTERVAL: &str = "interval";
pub(crate) const I18N_ARG_ERR: &str = "err";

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
