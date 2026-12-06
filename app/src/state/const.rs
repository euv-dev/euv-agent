/// Route path for the main Agent Chat and Dynamic UI workspace.
pub const ROUTE_CHAT: &str = "/";

/// Route path for the Code Explorer, Preview, Editor, and Git Clone workspace.
pub const ROUTE_EXPLORER: &str = "/explorer";

/// Route path for the Permission/YOLO Command Execution Console.
pub const ROUTE_TERMINAL: &str = "/terminal";

/// Route path for the Antigravity Swarm Control Center.
pub const ROUTE_SWARM: &str = "/swarm";

/// Route path for the 3-Tier Progressive Rules and Skills Inspector.
pub const ROUTE_PROGRESSIVE: &str = "/progressive";

/// Route path for PC-Mobile Interop, Permission Policy, and Theme Settings.
pub const ROUTE_SETTINGS: &str = "/settings";

/// Brand name displayed in the `EuvAppShell` topbar and drawer.
pub const APP_BRAND_NAME: &str = "euv-agent";

/// Native window title for desktop platforms.
pub const APP_WINDOW_TITLE: &str = "euv-agent — Cross-Platform Agent Client";

/// Default desktop window logical width in pixels.
pub const APP_DEFAULT_WIDTH: u32 = 1440;

/// Default desktop window logical height in pixels.
pub const APP_DEFAULT_HEIGHT: u32 = 900;

/// Minimum host viewport dimension supporting compact mobile and wearable tests.
pub const APP_MIN_VIEWPORT_DIM: u32 = 320;

/// Maximum structured execution log rows kept in `EuvLogViewer`.
pub const MAX_CLIENT_LOG_ENTRIES: usize = 2000;

/// Author label for human user turns in chat.
pub const CHAT_AUTHOR_USER: &str = "You";

/// Author label for runtime system feedback turns in chat.
pub const CHAT_AUTHOR_CLIENT: &str = "Agent Client";

/// Log source tag for command execution events.
pub const LOG_SRC_EXEC: &str = "exec";

/// Log source tag for git repository operations.
pub const LOG_SRC_GIT: &str = "git";

/// Log source tag for progressive loader events.
pub const LOG_SRC_PROGRESSIVE: &str = "progressive";

/// Log source tag for Antigravity Swarm events.
pub const LOG_SRC_SWARM: &str = "swarm";

/// Log source tag for PC-Mobile peer interop events.
pub const LOG_SRC_PEER: &str = "peer";

/// Log source tag for permission and YOLO policy events.
pub const LOG_SRC_POLICY: &str = "policy";

/// Default peer pairing token placeholder shown in Settings before customization.
pub const DEFAULT_PAIRING_TOKEN: &str = "euv-pair-local";

/// Default peer bridge URL placeholder shown in Settings.
pub const DEFAULT_PEER_ENDPOINT: &str = "http://127.0.0.1:47890";

/// Default sidebar section label for core workspaces.
pub const NAV_SEC_WORKSPACE: &str = "Workspace";

/// Default sidebar section label for agent orchestration and rules.
pub const NAV_SEC_AGENT: &str = "Agent Runtime";

/// Default sidebar section label for configuration and interop.
pub const NAV_SEC_SYSTEM: &str = "System";

/// Navigation label for the Chat route.
pub const NAV_LABEL_CHAT: &str = "Chat";

/// Navigation label for the Code Explorer route.
pub const NAV_LABEL_EXPLORER: &str = "Code";

/// Navigation label for the Terminal route.
pub const NAV_LABEL_TERMINAL: &str = "Exec";

/// Navigation label for the Swarm route.
pub const NAV_LABEL_SWARM: &str = "Swarm";

/// Navigation label for the Progressive Rules route.
pub const NAV_LABEL_PROGRESSIVE: &str = "Rules";

/// Navigation label for the Settings route.
pub const NAV_LABEL_SETTINGS: &str = "Settings";

/// Compact icon tag for Chat in mobile bottom navigation.
pub const BNAV_ICON_CHAT: &str = "AI";

/// Compact icon tag for Code Explorer in mobile bottom navigation.
pub const BNAV_ICON_EXPLORER: &str = "FS";

/// Compact icon tag for Command Console in mobile bottom navigation.
pub const BNAV_ICON_TERMINAL: &str = "SH";

/// Compact icon tag for Swarm Console in mobile bottom navigation.
pub const BNAV_ICON_SWARM: &str = "SW";

/// Compact icon tag for Progressive Rules in mobile bottom navigation.
pub const BNAV_ICON_PROGRESSIVE: &str = "RL";

/// Label displayed when execution target is the local device.
pub const TARGET_LABEL_LOCAL: &str = "Local";

/// Label displayed when execution target is the paired remote PC/Mobile peer.
pub const TARGET_LABEL_REMOTE: &str = "Remote Peer";

/// Default notice shown when switching to remote peer before connecting.
pub const MSG_REMOTE_NOT_CONNECTED: &str = "Remote peer not connected; configure endpoint and token in Settings or run /connect <url> <token>";

/// Status line for peer bridge inactive state.
pub const STATUS_BRIDGE_STOPPED: &str = "Stopped";

/// Default status banner for freshly started agent sessions.
pub const STATUS_READY: &str = "Ready · 0 built-in skills · 0 built-in prompts";

/// Message role tag for user turns.
pub const MSG_ROLE_USER: &str = "user";

/// Message role tag for assistant turns.
pub const MSG_ROLE_ASSISTANT: &str = "assistant";

/// Message role tag for system status turns.
pub const MSG_ROLE_SYSTEM: &str = "system";

/// Label for dynamic approval gate card heading.
pub const GATE_TITLE_APPROVAL: &str = "Permission Gate";

/// Default heading for dynamic status metric grid card.
pub const DYN_TITLE_STATUS: &str = "Runtime Status";

/// Default heading for dynamic command reference table.
pub const DYN_TITLE_HELP: &str = "Mainstream Agent Commands";

/// Default heading for dynamic progressive disclosure summary.
pub const DYN_TITLE_PROGRESSIVE: &str = "Local Skills & Rules";

/// Dynamic card heading for read-only local MCP server inspection.
pub const DYN_TITLE_MCP: &str = "Local MCP Servers";

/// Default heading for dynamic swarm summary card.
pub const DYN_TITLE_SWARM: &str = "Antigravity Swarm";

/// Default heading for dynamic code preview card.
pub const DYN_TITLE_CODE_PREVIEW: &str = "Code Preview";

/// Default heading for dynamic file diff card.
pub const DYN_TITLE_FILE_DIFF: &str = "Workspace Diff";

/// Default label for dynamic metric showing built-in counts.
pub const METRIC_LABEL_BUILTINS: &str = "Built-in Skills/Prompts";

/// Default value string confirming zero built-ins.
pub const METRIC_VALUE_ZERO_BUILTINS: &str = "0 / 0";

/// Default caption confirming strict progressive external loading.
pub const METRIC_CAPTION_PROGRESSIVE: &str = "100% external progressive";

/// Default label for dynamic metric showing permission posture.
pub const METRIC_LABEL_PERMISSION: &str = "Permission Mode";

/// Default label for dynamic metric showing progressive Tier 0/1/2 counts.
pub const METRIC_LABEL_RULES: &str = "Discovered / Loaded";

/// Default label for dynamic metric showing peer interop status.
pub const METRIC_LABEL_PEER: &str = "PC <-> Mobile Peer";

/// Dynamic table column title for Command.
pub const COL_COMMAND: &str = "Command";

/// Dynamic table column title for Usage.
pub const COL_USAGE: &str = "Usage";

/// Dynamic table column title for Category.
pub const COL_CATEGORY: &str = "Category";

/// Dynamic table column title for Mainstream Alignment.
pub const COL_MAINSTREAM: &str = "Mainstream";

/// Title for dynamic diff old version header.
pub const DIFF_HEADER_BEFORE: &str = "Before";

/// Title for dynamic diff new version header.
pub const DIFF_HEADER_AFTER: &str = "After";

/// Prompt string returned when no workspace files are found.
pub const MSG_EMPTY_WORKSPACE: &str = "No workspace files indexed yet";

/// Confirmation message emitted after `/compact`.
pub const MSG_COMPACT_DONE: &str = "Compacted older turns from active thread.";

/// Confirmation message emitted after `/reload`.
pub const MSG_RELOAD_DONE: &str = "Rescanned external agent rule and skill directories.";

/// Confirmation message emitted after `/disconnect`.
pub const MSG_PEER_DISCONNECTED: &str = "Disconnected from remote peer; target set to Local.";

/// Minimum logical viewport width in pixels for the 3-pane Desktop Codex layout.
pub const VIEWPORT_DESKTOP_MIN_PX: f32 = 1024.0;

/// Minimum logical viewport width in pixels for the 2-pane Tablet layout.
pub const VIEWPORT_TABLET_MIN_PX: f32 = 768.0;

/// Width in logical pixels of the left Conversation History pane on Desktop viewports.
pub const LEFT_HISTORY_WIDTH_PX: f32 = 252.0;

/// Width in logical pixels of the right Code Tree pane on Desktop viewports.
pub const RIGHT_TREE_WIDTH_DESKTOP_PX: f32 = 320.0;

/// Width in logical pixels of the right Code Tree pane on Tablet viewports.
pub const RIGHT_TREE_WIDTH_TABLET_PX: f32 = 276.0;

/// Maximum logical reading width in pixels for the centered Codex chat lane.
pub const CENTER_READING_MAX_WIDTH_PX: f32 = 840.0;

/// Maximum indentation steps applied in the right Code Tree so deep filenames never truncate.
pub const CODE_TREE_MAX_INDENT_DEPTH: usize = 6;

/// Horizontal pixel indentation per directory depth level in the right Code Tree.
pub const CODE_TREE_INDENT_STEP_PX: f32 = 12.0;

/// Default title assigned to a freshly created empty conversation thread.
pub const DEFAULT_THREAD_TITLE: &str = "New Conversation";

/// Identifier prefix used for generated conversation thread IDs.
pub const DEFAULT_THREAD_ID_PREFIX: &str = "thread-";

/// Maximum character count preserved when deriving a thread title from its first user prompt.
pub const THREAD_TITLE_MAX_CHARS: usize = 32;

/// Mobile bottom bar tab identifier for Conversation History.
pub const MOBILE_TAB_HISTORY: &str = "history";

/// Mobile bottom bar tab identifier for Agent Chat.
pub const MOBILE_TAB_CHAT: &str = "chat";

/// Mobile bottom bar tab identifier for Workbench Tools.
pub const MOBILE_TAB_TOOLS: &str = "tools";

/// Log source tag for custom model configuration and upstream LLM API turns.
pub const LOG_SRC_MODEL: &str = "model";

/// Composer fallback label shown when no custom model profile has been configured yet.
pub const MODEL_UNCONFIGURED_LABEL: &str = "Configure Model (/models)";

/// Callout title shown when user sends a prompt without any custom model configured.
pub const MSG_NO_MODEL_TITLE: &str = "No Custom Model Configured";

/// Callout description prompting the user to add an API provider and model ID.
pub const MSG_NO_MODEL_DESC: &str = "Run `/model set <base_url> <model_id> [api_key] [openai|responses|anthropic|gemini]` or `/models` to configure your model endpoint.";

/// Action button label inside the missing-model callout card.
pub const BTN_CONFIGURE_MODEL_NOW: &str = "Configure Model";

/// Title for dynamic execution trace card displaying LLM steps and tool calls.
pub const DYN_TITLE_LLM_TRACE: &str = "Agent Execution Trace";

/// Callout title shown when an upstream LLM HTTP request returns an error.
pub const MSG_LLM_ERROR_TITLE: &str = "Model Request Failed";

/// Log source tag for scheduled task triggers and persistence.
pub const LOG_SRC_SCHED: &str = "schedule";

/// Local JSON file storing persisted recurring scheduled agent tasks under `~/.euv-agent/`.
pub const SCHEDULE_FILE_NAME: &str = "schedules.json";

/// Identifier prefix allocated for newly created scheduled agent tasks.
pub const SCHEDULE_ID_PREFIX: &str = "sched-";

/// Last-run caption displayed before a scheduled task has executed for the first time.
pub const SCHEDULE_LAST_RUN_NEVER: &str = "Never";

/// Status label for an armed recurring scheduled task awaiting its next trigger.
pub const SCHEDULE_STATUS_ARMED: &str = "Armed";

/// Status label for a paused scheduled task.
pub const SCHEDULE_STATUS_PAUSED: &str = "Paused";

/// Status label recorded when a scheduled task runs automatically on schedule.
pub const SCHEDULE_STATUS_EXECUTED: &str = "Ran on schedule";

/// Status label recorded when a scheduled task is triggered manually via Run Now.
pub const SCHEDULE_STATUS_TRIGGERED: &str = "Triggered manually";

/// Preset interval durations in seconds offered by the Scheduled Tasks creation form (`1m`, `5m`, `15m`, `30m`, `1h`).
pub const SCHEDULE_INTERVAL_PRESETS_SECS: [u64; 5] = [60, 300, 900, 1800, 3600];

/// Display labels corresponding to `SCHEDULE_INTERVAL_PRESETS_SECS`.
pub const SCHEDULE_INTERVAL_LABELS: [&str; 5] = ["1m", "5m", "15m", "30m", "1h"];

/// Log source tag for microkernel plugin registry and dynamic import events.
pub const LOG_SRC_PLUGIN: &str = "plugin";

/// Log source tag for persisted user customization preferences.
pub const LOG_SRC_PREFS: &str = "preferences";

/// Isolated subdirectory name storing session config during headless test runs.
pub const HEADLESS_SESSION_CONFIG_DIR: &str = ".euv-agent-session";

/// Slash trigger opening the Plugins Manager view.
pub const CMD_PLUGINS_TRIGGER: &str = "/plugins";

/// Alternate slash trigger opening the Plugins Manager view.
pub const CMD_PLUGIN_TRIGGER: &str = "/plugin";

/// Slash trigger opening the unified `Cmd+K` Command Palette overlay.
pub const CMD_PALETTE_TRIGGER: &str = "/palette";

/// Slash trigger prefix enabling a disabled optional plugin directly from chat.
pub const CMD_PLUGIN_ENABLE_SUBCMD: &str = "enable";

/// Slash trigger prefix disabling an optional plugin directly from chat.
pub const CMD_PLUGIN_DISABLE_SUBCMD: &str = "disable";

/// Callout heading displayed when a user invokes a command owned by a disabled optional plugin.
pub const MSG_PLUGIN_DISABLED_TITLE: &str = "Plugin Disabled";

/// Action button label for enabling a disabled optional plugin inline.
pub const BTN_ENABLE_PLUGIN_NOW: &str = "Enable Plugin";

/// Notice shown after resetting user preferences to defaults.
pub const MSG_PREFS_RESET_DONE: &str = "Reset appearance and layout preferences to defaults.";

/// Fallback notice shown when a plugin slash command produces no output.
pub const MSG_PLUGIN_CMD_EMPTY: &str = "Plugin command completed.";

/// Notice shown after successfully importing a dynamic plugin.
pub const MSG_PLUGIN_IMPORT_OK: &str = "Imported and enabled dynamic plugin";

/// Notice shown after successfully hot-reloading a dynamic plugin.
pub const MSG_PLUGIN_RELOAD_OK: &str = "Hot-reloaded external plugin";

/// Notice shown after uninstalling an external dynamic plugin.
pub const MSG_PLUGIN_UNINSTALL_OK: &str = "Uninstalled external plugin";

/// Prefix for plugin slash command enable actions (`"/plugin enable "` ).
pub const CMD_PLUGIN_ENABLE_PREFIX: &str = "/plugin enable ";

/// Status verb used when a plugin is enabled.
pub const PLUGIN_VERB_ENABLED: &str = "Enabled";

/// Status verb used when a plugin is disabled.
pub const PLUGIN_VERB_DISABLED: &str = "Disabled";

/// Notice displayed when `/palette` is invoked while the Command Palette plugin is disabled.
pub const MSG_PALETTE_DISABLED: &str = "Command Palette plugin is currently disabled.";
