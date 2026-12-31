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

/// Primary action button label inside failed LLM request cards triggering an immediate retry.
pub const BTN_RETRY_REQUEST: &str = "Retry";

/// Status notice shown when `/retry` is triggered without a preceding user prompt to replay.
pub const MSG_RETRY_NO_FAILED_TURN: &str = "No previous user prompt available to retry.";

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

/// Status banner shown while cooperatively cancelling an active LLM stream.
pub const MSG_LLM_STOPPING_STREAM: &str = "Stopping active stream…";

/// Status banner shown immediately after stopping an active LLM turn.
pub const MSG_LLM_STREAM_STOPPED: &str = "Stopped";

/// Default call record output summary applied when an in-flight call is cancelled by the user.
pub const MSG_CALL_CANCELLED_BY_USER: &str = "Cancelled by user.";

/// Fallback diagnostic emitted if the LLM worker channel disconnects before delivering completion.
pub const MSG_LLM_WORKER_DISCONNECTED: &str = "LLM worker thread disconnected unexpectedly.";

/// Diagnostic prefix emitted when a background LLM worker panic is caught safely.
pub const MSG_LLM_WORKER_PANICKED_PREFIX: &str = "LLM worker panicked: ";

/// Fallback panic detail string when a caught panic payload is neither `&str` nor `String`.
pub const MSG_LLM_UNKNOWN_PANIC: &str = "unknown panic payload";

/// Polling interval in milliseconds when background voice recording, playback, or downloads are active.
pub const VOICE_POLL_INTERVAL_MS: u64 = 120;

/// Structured log source label for built-in voice TTS/STT operations.
pub const LOG_SRC_VOICE: &str = "voice";

/// Status notice displayed when live microphone recording begins.
pub const MSG_VOICE_RECORDING_STARTED: &str = "Listening… Release to stop";

/// Status notice displayed while background STT transcription is executing.
pub const MSG_VOICE_TRANSCRIBING: &str = "Transcribing recorded speech…";

/// Status notice displayed after stopping active TTS playback.
pub const MSG_VOICE_STOPPED: &str = "Stopped voice playback.";

/// Status notice displayed when Speak Latest is clicked before any speakable assistant response exists.
pub const MSG_VOICE_NO_REPLY_TO_SPEAK: &str = "No assistant response available to speak yet.";

/// Status notice displayed immediately while TTS speech synthesis is starting.
pub const MSG_VOICE_SPEAKING_STARTING: &str = "Starting voice playback…";

/// Status notice displayed when native voice features are invoked on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub const MSG_VOICE_WASM_UNAVAILABLE: &str =
    "Local native TTS/STT recording is unavailable on WebAssembly.";

/// Trigger label recorded when automatic context compaction runs on threshold overflow.
pub const COMPACT_TRIGGER_AUTO: &str = "auto-threshold";

/// Trigger label recorded when the user runs manual `/compact`.
pub const COMPACT_TRIGGER_MANUAL: &str = "manual";

/// Trigger label recorded when compacting strictly or additionally to flush a pending prompt epoch refresh.
pub const COMPACT_TRIGGER_REFRESH: &str = "refresh";

/// Trigger label recorded when swapping a staged asynchronous background LLM compaction summary at a turn boundary.
pub const COMPACT_TRIGGER_ASYNC: &str = "async-background";

/// Subcommand name for setting automatic compaction occupancy threshold (`/compact threshold <30-95>`).
pub const COMPACT_SUBCMD_THRESHOLD: &str = "threshold";

/// Subcommand name for toggling automatic compaction (`/compact auto <on|off>`).
pub const COMPACT_SUBCMD_AUTO: &str = "auto";

/// Subcommand name for setting preserved recent turns (`/compact keep <2-40>`).
pub const COMPACT_SUBCMD_KEEP: &str = "keep";

/// Subcommand name for setting the active model context window budget (`/compact window <4096-2000000>`).
pub const COMPACT_SUBCMD_WINDOW: &str = "window";

/// Subcommand name for inspecting current context occupancy and compaction settings (`/compact status`).
pub const COMPACT_SUBCMD_STATUS: &str = "status";

/// `/compact` subcommand that atomically flushes pending prompt/skill/MCP refreshes into a new epoch.
pub const COMPACT_SUBCMD_REFRESH: &str = "refresh";

/// Status metric card label showing the active thread's frozen prompt epoch.
pub const METRIC_LABEL_PROMPT_EPOCH: &str = "Prompt Epoch";

/// Heading marker inserted at the top of structured compacted summary messages.
pub const COMPACT_HEADER_MARKER: &str = "[Context Compacted]";

/// Maximum user goal bullet items captured in a compacted summary.
pub const COMPACT_MAX_GOAL_ITEMS: usize = 6;

/// Maximum assistant finding bullet items captured in a compacted summary.
pub const COMPACT_MAX_FINDING_ITEMS: usize = 6;

/// Maximum deduplicated file paths captured in a compacted summary.
pub const COMPACT_MAX_PATH_ITEMS: usize = 12;

/// Maximum command outcome snippets captured in a compacted summary.
pub const COMPACT_MAX_CMD_ITEMS: usize = 4;

/// Maximum UTF-8 characters kept per user goal bullet during compaction.
pub const COMPACT_MAX_GOAL_CHARS: usize = 160;

/// Maximum UTF-8 characters kept per assistant finding bullet during compaction.
pub const COMPACT_MAX_FINDING_CHARS: usize = 180;

/// Model identifier substring selecting the 1M-token Gemini default context window.
pub const COMPACT_MODEL_GEMINI: &str = "gemini";

/// Model identifier substring selecting the 200k-token Claude default context window.
pub const COMPACT_MODEL_CLAUDE: &str = "claude";

/// Default context window budget for Gemini models when no override is configured.
pub const COMPACT_WINDOW_GEMINI: u64 = 1_000_000;

/// Default context window budget for Claude models when no override is configured.
pub const COMPACT_WINDOW_CLAUDE: u64 = 200_000;

/// Fallback default context window budget when model-specific limits are unknown.
pub const COMPACT_WINDOW_DEFAULT: u64 = 128_000;

/// Usage hint returned when `/compact threshold` receives an invalid value.
pub const COMPACT_ERR_THRESHOLD: &str = "Usage: /compact threshold <30-95>";

/// Usage hint returned when `/compact auto` receives an invalid boolean word.
pub const COMPACT_ERR_AUTO: &str = "Usage: /compact auto <on|off>";

/// Usage hint returned when `/compact keep` receives an invalid turn count.
pub const COMPACT_ERR_KEEP: &str = "Usage: /compact keep <2-40>";

/// Usage hint returned when `/compact window` receives an invalid token count.
pub const COMPACT_ERR_WINDOW: &str = "Usage: /compact window <4096-2000000>";

/// Error returned when `/compact window` is run without any active model profile configured.
pub const COMPACT_ERR_WINDOW_NO_MODEL: &str =
    "No active model profile configured; add a model via /models first.";

/// URL scheme prefix excluded when extracting workspace file paths during compaction.
pub const COMPACT_URL_SCHEME_MARKER: &str = "://";

/// Polling interval in milliseconds while background asynchronous sub-agent tasks are active.
pub const SUBAGENT_POLL_INTERVAL_MS: u64 = 120;

/// Sender label recorded when AI Markdown output dynamically dispatches a sub-agent directive.
pub const SUBAGENT_DIRECTIVE_SENDER: &str = "assistant";

/// Slash command trigger configuring or inspecting send dispatch scheduling (`Queue` vs `Interrupt`).
pub const CMD_SENDMODE_TRIGGER: &str = "/sendmode";

/// Slash command trigger retrying the latest failed or selected assistant turn from its preceding user prompt.
pub const CMD_RETRY_TRIGGER: &str = "/retry";

/// Argument word selecting FIFO queued send scheduling while an LLM turn is streaming.
pub const SENDMODE_WORD_QUEUE: &str = "queue";

/// Argument word selecting immediate interrupt send scheduling while an LLM turn is streaming.
pub const SENDMODE_WORD_INTERRUPT: &str = "interrupt";

/// Human-readable label for FIFO queued send dispatch mode.
pub const SENDMODE_LABEL_QUEUE: &str = "Queue";

/// Human-readable label for immediate interrupt send dispatch mode.
pub const SENDMODE_LABEL_INTERRUPT: &str = "Interrupt";

/// Usage hint returned when `/sendmode` receives an unrecognized argument.
pub const SENDMODE_USAGE_ERR: &str = "Usage: /sendmode [queue|interrupt]";

/// Markdown suffix appended when preserving a partial assistant response interrupted by a new prompt.
pub const MSG_INTERRUPTED_SUFFIX: &str = "\n\n*(interrupted)*";

/// Status banner shown when regenerating an assistant turn from the preceding user prompt.
pub const MSG_REGENERATING_TURN: &str = "Regenerating response…";

/// Concise continuation prompt appended when retrying a partially completed turn so the model resumes seamlessly without repeating completed content or re-running finished tools.
pub const RETRY_CONTINUE_FROM_PARTIAL_PROMPT: &str = "Continue seamlessly from where your previous response was interrupted. Reuse all already completed work, reasoning, and tool results above without repeating them or re-running already completed tool calls.";

/// Timeout in seconds waiting for the UI thread to execute a live `ClientControlAction` request.
#[cfg(not(target_arch = "wasm32"))]
pub const CLIENT_CONTROL_TIMEOUT_SECS: u64 = 10;

/// High-frequency 60 Hz (`16ms`) polling interval ONLY while the custom GPU Voice Call overlay is open (0 Hz / 0% idle CPU when closed).
pub const VOICE_CALL_POLL_INTERVAL_MS: u64 = 16;

/// Reduced polling interval (`120ms`) while a Voice Call session is active but minimized to the floating pill without orb animation.
pub const VOICE_CALL_MINIMIZED_POLL_INTERVAL_MS: u64 = 120;

/// Concise voice-call system directive appended during active Voice Calls to minimize LLM TTFT and opening-clause latency.
pub const VOICE_CALL_FAST_SYSTEM_DIRECTIVE: &str = "You are in a live real-time voice call. Reply concisely in natural spoken prose. Deliver the direct answer in the opening short clause (4-15 words) so speech playback begins immediately. Avoid markdown tables, raw URLs, and verbose preambles.";

/// PCM frame length in samples for real-time 16 kHz Voice Call capture (`20ms` = `320` samples).
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_PCM_FRAME_SAMPLES: usize = 320;

/// Minimum captured 16 kHz PCM samples (`0.2s` = `3_200`) required before submitting a finalized utterance to local STT.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_MIN_UTTERANCE_SAMPLES: usize = 3_200;

/// Minimum captured 16 kHz PCM samples (`1.2s` = `19_200`) before firing a non-blocking speculative partial STT preview.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_SPECULATIVE_MIN_SAMPLES: usize = 19_200;

/// Minimum additional 16 kHz PCM samples (`0.8s` = `12_800`) between consecutive speculative partial STT previews.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_SPECULATIVE_STEP_SAMPLES: usize = 12_800;

/// Maximum automatic capture stream reconnect attempts after unexpected PCM read error or pipe EOF.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_MAX_CAPTURE_RECONNECTS: u8 = 3;

/// Maximum automatic capture-thread restarts in `poll_voice_call` when the utterance channel disconnects unexpectedly.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_MAX_SESSION_RESTARTS: u8 = 3;

/// Backoff schedule in milliseconds between voice-call microphone reconnect attempts.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_RECONNECT_BACKOFF_MS: [u64; 3] = [250, 750, 1_500];

/// Diagnostic emitted when a live voice-call PCM capture stream fails or disconnects after exhausting retries.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_ERR_CAPTURE_INTERRUPTED: &str =
    "Microphone audio capture disconnected unexpectedly; tap to retry.";

/// Diagnostic emitted when persisting a captured voice utterance WAV fails.
#[cfg(not(target_arch = "wasm32"))]
pub const VOICE_CALL_ERR_WAV_WRITE_FAILED: &str = "Failed to stage captured voice utterance audio";

/// Polling interval in milliseconds while at least one long-running scheduled task is executing.
pub const SCHEDULE_ACTIVE_POLL_INTERVAL_MS: u64 = 120;

/// Status hint shown when no model profile is configured during an isolated scheduled task run.
pub const MSG_SCHED_NO_MODEL: &str = "No active model profile configured for scheduled task.";

/// Error message returned when a live `ClientControlAction` channel closes before responding.
#[cfg(not(target_arch = "wasm32"))]
pub const ERR_CLIENT_CONTROL_CLOSED: &str =
    "UI client-control bridge disconnected before response.";

/// Error message returned when a live `ClientControlAction` times out awaiting the UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub const ERR_CLIENT_CONTROL_TIMEOUT: &str =
    "Timed out awaiting UI thread client-control execution.";

/// Fallback model label recorded in analytics for local non-LLM scheduled runs.
pub const ANALYTICS_FALLBACK_MODEL_ID: &str = "local-runtime";

/// Fallback thread identifier recorded in analytics for isolated background scheduled runs.
pub const ANALYTICS_SCHED_THREAD_ID: &str = "scheduled-bg";

/// Overlay stack registration label for the custom GPU Voice Call overlay.
pub const SHELL_OVERLAY_VOICE_CALL: &str = "VoiceCallOverlay";

/// Header/modal title for the custom GPU Voice Call overlay.
pub const SHELL_MODAL_VOICE_CALL_TITLE: &str = "Voice Call";

/// Subcommand verb inspecting active Mission Charter and coordination telemetry (`/charter status`).
pub const CHARTER_SUBCMD_STATUS: &str = "status";

/// Subcommand verb resetting the active thread Mission Charter and shared blackboard (`/charter reset`).
pub const CHARTER_SUBCMD_RESET: &str = "reset";

/// Subcommand verb pinning a hard constraint (`/charter pin constraint <text>`).
pub const CHARTER_SUBCMD_PIN: &str = "pin";

/// Secondary keyword following `/charter pin constraint <text>`.
pub const CHARTER_WORD_CONSTRAINT: &str = "constraint";

/// Subcommand verb adding a milestone (`/charter add milestone <title>`).
pub const CHARTER_SUBCMD_ADD: &str = "add";

/// Secondary keyword following `/charter add milestone <title>`.
pub const CHARTER_WORD_MILESTONE: &str = "milestone";

/// Subcommand verb marking a milestone completed (`/charter done <id>`).
pub const CHARTER_SUBCMD_DONE: &str = "done";

/// Subcommand verb setting the active recency focus (`/charter focus <text>`).
pub const CHARTER_SUBCMD_FOCUS: &str = "focus";

/// Subcommand verb recording a settled decision (`/charter decide <text>`).
pub const CHARTER_SUBCMD_DECIDE: &str = "decide";

/// Subcommand verb setting or updating the mission goal (`/charter goal <text>`).
pub const CHARTER_SUBCMD_GOAL: &str = "goal";

/// Structured log source label for societal-rule coordination operations.
pub const LOG_SRC_COORD: &str = "coordination";

/// Usage guidance returned when `/charter` or `/coord` receives missing arguments.
pub const MSG_CHARTER_USAGE: &str = "Usage: `/charter [status | goal <text> | pin constraint <text> | add milestone <title> | done <id> | focus <text> | decide <text> | reset]`";

/// Confirmation message emitted when the active Mission Charter and blackboard are reset.
pub const MSG_CHARTER_RESET_DONE: &str =
    "Reset active thread Mission Charter, blackboard leases/facts, and coordination metrics.";

/// Default role label passed to role resolution for foreground interactive turns.
pub const DEFAULT_MAIN_AGENT_ROLE: &str = "Builder";

/// Synthetic model download tracking key used while installing the portable open-source `sherpa-onnx` runtime.
pub const VOICE_RUNTIME_DOWNLOAD_KEY: &str = "__voice_runtime__";

/// Status notice displayed when a voice model download is already in progress.
#[cfg(not(target_arch = "wasm32"))]
pub const MSG_VOICE_ALREADY_DOWNLOADING: &str = "Voice download already in progress…";

/// Status notice displayed while automatically installing the portable voice runtime before speech.
#[cfg(not(target_arch = "wasm32"))]
pub const MSG_VOICE_AUTO_SETUP: &str =
    "First-time voice setup: installing open-source local model & runtime…";

/// Status notice displayed while fetching remote provider models asynchronously.
pub const MSG_MODEL_FETCHING: &str = "Fetching available models from provider…";

/// Status notice displayed while testing provider connectivity asynchronously.
pub const MSG_MODEL_TESTING: &str = "Testing provider connection…";

/// Reasoning effort keyword selecting provider default reasoning budget.
pub const EFFORT_WORD_DEFAULT: &str = "default";

/// Reasoning effort keyword selecting low reasoning budget.
pub const EFFORT_WORD_LOW: &str = "low";

/// Reasoning effort keyword selecting medium reasoning budget.
pub const EFFORT_WORD_MEDIUM: &str = "medium";

/// Reasoning effort keyword selecting high reasoning budget.
pub const EFFORT_WORD_HIGH: &str = "high";

/// Internal slash trigger used to hydrate initial Memory workbench blocks silently on view open.
pub const CMD_HYDRATE_MEMORY: &str = "/memory";

/// Internal slash trigger used to hydrate initial Replay workbench blocks silently on view open.
pub const CMD_HYDRATE_REPLAY: &str = "/replay";

/// Slash command trigger switching or inspecting the active workspace root directory.
pub const CMD_WORKSPACE_TRIGGER: &str = "/workspace";

/// Short alias slash command trigger for `/workspace`.
pub const CMD_CD_TRIGGER: &str = "/cd";

/// Maximum number of recent workspace directories retained in `~/.euv-agent/workspaces.json`.
pub const MAX_RECENT_WORKSPACES: usize = 8;

/// Local JSON filename storing recent workspace directory history alongside `config.json`.
pub const WORKSPACES_FILE_NAME: &str = "workspaces.json";

/// Status banner shown while the native OS directory picker dialog is open.
#[cfg(not(target_arch = "wasm32"))]
pub const MSG_WORKSPACE_PICKER_OPEN: &str = "Waiting for workspace directory selection…";

/// Error diagnostic returned when switching workspace to an empty path string.
pub const ERR_WORKSPACE_EMPTY_PATH: &str = "Workspace directory path cannot be empty.";

/// Error diagnostic returned on WebAssembly where direct filesystem workspace switching is unavailable.
#[cfg(target_arch = "wasm32")]
pub const ERR_WORKSPACE_WASM_UNSUPPORTED: &str =
    "Local workspace directory switching is unavailable on WebAssembly.";

/// Error diagnostic returned when a workspace directory path contains invalid bytes or cannot be canonicalized.
pub const ERR_WORKSPACE_INVALID_PATH: &str = "Workspace directory path is invalid.";

/// Error diagnostic returned when attempting to switch the active workspace to the filesystem root.
pub const ERR_WORKSPACE_ROOT_FORBIDDEN: &str =
    "Filesystem root cannot be used as the active workspace.";

/// Error diagnostic returned when attempting to switch the active workspace to the bare home directory without explicit allowlisting.
pub const ERR_WORKSPACE_HOME_FORBIDDEN: &str = "Bare home directory cannot be used as the active workspace unless explicitly listed in allowed workspace roots.";

/// Error diagnostic returned when a workspace directory lies outside the configured `allowed_workspace_roots`.
pub const ERR_WORKSPACE_OUTSIDE_ALLOWED_ROOTS: &str =
    "Workspace directory is outside the configured allowed workspace roots.";

/// Error diagnostic returned when an assistant-initiated workspace switch attempts to escape the active workspace root while no allowlist is configured.
pub const ERR_WORKSPACE_LLM_ESCAPE: &str =
    "Assistant-initiated workspace switch must stay inside the active or allowed workspace root.";

/// Error diagnostic returned when a remote command working directory is absolute, traverses `..`, or contains NUL bytes.
pub const ERR_REMOTE_CWD_UNSAFE: &str =
    "Remote command working directory must be a safe workspace-relative path.";

/// Explicit confirmation token required by `/sandbox mode <full_access|disabled> confirm`.
pub const SB_MODE_CONFIRM_TOKEN: &str = "confirm";

/// Persisted preference prefix encoding a comma-separated [`SandboxNetworkPolicy::AllowHosts`] list.
pub const SB_NET_PREFIX_ALLOW_HOSTS: &str = "allow_hosts:";

/// Persisted preference key representing [`SandboxNetworkPolicy::DenyAll`].
pub const SB_NET_KEY_DENY_ALL: &str = "deny_all";

/// Persisted preference key representing [`SandboxNetworkPolicy::LoopbackOnly`].
pub const SB_NET_KEY_LOOPBACK: &str = "loopback_only";

/// Short persisted preference alias representing [`SandboxNetworkPolicy::LoopbackOnly`].
pub const SB_NET_KEY_LOOPBACK_SHORT: &str = "loopback";

/// Persisted preference key representing [`SandboxNetworkPolicy::AllowAll`].
pub const SB_NET_KEY_ALLOW_ALL: &str = "allow_all";

/// Slash command trigger managing the local A2A server and remote A2A peer agents.
pub const CMD_A2A_TRIGGER: &str = "/a2a";

/// Subcommand keyword displaying local A2A server status and registered peers.
pub const A2A_SUBCMD_STATUS: &str = "status";

/// Subcommand keyword starting the local A2A JSON-RPC + SSE server.
pub const A2A_SUBCMD_START: &str = "start";

/// Subcommand keyword stopping the local A2A server.
pub const A2A_SUBCMD_STOP: &str = "stop";

/// Subcommand keyword discovering a remote A2A Agent Card.
pub const A2A_SUBCMD_DISCOVER: &str = "discover";

/// Subcommand keyword registering a named remote A2A peer.
pub const A2A_SUBCMD_ADD: &str = "add";

/// Subcommand keyword sending a task message to a remote A2A peer.
pub const A2A_SUBCMD_SEND: &str = "send";

/// Subcommand keyword listing tasks tracked by the local A2A server.
pub const A2A_SUBCMD_TASKS: &str = "tasks";

/// Log source label recorded for A2A server and client activity.
pub const LOG_SRC_A2A: &str = "a2a";

/// Default bind host prefix prepended when `/a2a start <port>` supplies only a port number.
pub const A2A_LOCALHOST_PREFIX: &str = "127.0.0.1:";

/// Default ping message sent when clicking `Send` on an A2A peer card with an empty draft.
pub const A2A_DEFAULT_PING_MESSAGE: &str = "Hello from Euv Agent — please confirm readiness.";

/// Usage help text shown for `/a2a` when subcommand arguments are invalid.
pub const MSG_A2A_USAGE: &str = "Usage: /a2a [status | start [port|addr] | stop | discover <url> | add <name> <url> | send <peer> <msg> | tasks]";

/// Label indicating the local A2A server is running.
pub const LABEL_A2A_RUNNING: &str = "Running";

/// Label indicating the local A2A server is stopped.
pub const LABEL_A2A_STOPPED: &str = "Stopped";

/// Chat confirmation message when `/a2a stop` stops the local A2A server.
pub const MSG_A2A_SERVER_STOPPED: &str = "Local A2A server stopped.";

/// Chat message shown when `/a2a tasks` finds no local A2A tasks.
pub const MSG_A2A_NO_TASKS: &str = "No tasks recorded on the local A2A server yet.";

/// Status notice displayed while discovering a remote A2A Agent Card asynchronously.
#[cfg(not(target_arch = "wasm32"))]
pub const MSG_A2A_DISCOVERING: &str = "Discovering remote A2A Agent Card…";

/// Status notice displayed while streaming a task to a remote A2A peer asynchronously.
#[cfg(not(target_arch = "wasm32"))]
pub const MSG_A2A_SENDING: &str = "Sending A2A task stream…";

/// Notice displayed on WebAssembly when native A2A networking is invoked.
#[cfg(target_arch = "wasm32")]
pub const ERR_A2A_UI_WASM_UNSUPPORTED: &str =
    "Native A2A TCP server and background HTTP calls are unavailable on WebAssembly.";

/// Cadence in milliseconds for refreshing live ticking elapsed seconds on running sidebar threads.
pub const SIDEBAR_TIMER_TICK_MS: u64 = 1000;

/// Concise sidebar stage hint shown immediately after a thread dispatches a new LLM turn.
pub const THREAD_RUN_HINT_STARTING: &str = "Starting…";

/// Concise sidebar stage hint shown while a thread is streaming model thinking/reasoning tokens.
pub const THREAD_RUN_HINT_THINKING: &str = "Thinking…";

/// Concise sidebar stage hint shown while a thread is streaming assistant reply Markdown tokens.
pub const THREAD_RUN_HINT_STREAMING: &str = "Responding…";

/// Concise sidebar stage hint shown while a thread is paused on an interactive permission approval gate.
pub const THREAD_RUN_HINT_APPROVAL: &str = "Approval required";

/// Local JSON filename storing persisted conversation threads and message history under `~/.euv-agent/`.
pub const THREADS_FILE_NAME: &str = "threads.json";

/// Schema version number persisted inside `~/.euv-agent/threads.json`.
pub const THREADS_BUNDLE_VERSION: u32 = 1;

/// Lightweight polling cadence in milliseconds while unfocused/backgrounded with active LLM turns, downloads, or scheduled work.
pub const BACKGROUND_ACTIVE_POLL_INTERVAL_MS: u32 = 120;

/// Trigger label recorded when emergency overflow compaction executes at or above 95% occupancy.
pub const COMPACT_TRIGGER_OVERFLOW: &str = "overflow-protection";

/// Hard context occupancy overflow threshold percentage (`95%`) forcing automatic compaction even when auto-compact is disabled.
pub const COMPACT_OVERFLOW_PROTECT_PCT: u8 = 95;

/// Minimum preserved recent turns during forced overflow compaction.
pub const COMPACT_MIN_KEEP_TURNS: usize = 2;

/// Status notice shown in Voice Studio while downloading the portable `sherpa-onnx` voice runtime.
#[cfg(not(target_arch = "wasm32"))]
pub const MSG_VOICE_DOWNLOADING_RUNTIME: &str = "Downloading portable sherpa-onnx voice runtime…";

/// Suffix appended when an individually oversized chat message is trimmed during emergency context compaction.
pub const COMPACT_BODY_TRUNCATED_NOTE: &str = "\n… [trimmed for context budget]\n";

/// Status hint shown in Voice Call when Send is tapped before local voice models are installed and no draft exists.
pub const MSG_VOICE_CALL_FLUSH_NO_MODELS: &str =
    "Download voice models or enter text in composer to send.";

/// Status hint shown in Voice Call when Send is tapped while the microphone is muted and no draft exists.
pub const MSG_VOICE_CALL_FLUSH_MUTED: &str =
    "Microphone is muted — unmute to speak or enter text in composer.";

/// Status hint shown in Voice Call when Send is tapped before any speech buffer or draft text is ready.
pub const MSG_VOICE_CALL_FLUSH_EMPTY: &str =
    "Listening… speak clearly or enter text in composer, then tap Send.";

/// Immediate Voice Call status hint shown when the user clicks Download Voice Models.
pub const MSG_VOICE_CALL_DOWNLOADING_MODELS: &str = "Downloading voice models…";

/// Status message shown when locally cached voice models are already present and reused without re-downloading.
pub const MSG_VOICE_CALL_MODELS_REUSED: &str = "Local voice models ready";

/// Slash command trigger attaching a local image or text file to the next user prompt.
pub const CMD_ATTACH_TRIGGER: &str = "/attach";

/// Slash command trigger exporting the active conversation thread to Markdown or JSON.
pub const CMD_EXPORT_TRIGGER: &str = "/export";

/// Log source tag for dynamic live EUV UI rendering and native WebView events.
pub const LOG_SRC_DYNAMIC_UI: &str = "dynamic-ui";

/// Status banner message shown while the native OS file picker dialog is open for attachments.
pub const MSG_ATTACHMENT_PICKER_OPEN: &str = "Choose a file to attach…";

/// Error returned when the native file picker is invoked on WebAssembly targets.
pub const ERR_ATTACHMENT_WASM_UNSUPPORTED: &str =
    "Native file picker is unavailable on WebAssembly — paste text or use desktop/mobile";

/// Error returned when an attachment file path does not exist or cannot be read.
pub const ERR_ATTACHMENT_NOT_FOUND: &str = "Attachment file not found or unreadable";

/// Error returned when an image or text attachment exceeds maximum payload size bounds.
pub const ERR_ATTACHMENT_TOO_LARGE: &str = "Attachment exceeds maximum allowed size";

/// Maximum permitted binary image attachment size in bytes (`4 MiB`).
pub const MAX_ATTACHMENT_IMAGE_BYTES: usize = 4 * 1024 * 1024;

/// Maximum permitted plain-text or source code attachment size in bytes (`128 KiB`).
pub const MAX_ATTACHMENT_TEXT_BYTES: usize = 128 * 1024;

/// Maximum permitted inline base64 payload size in bytes for video, audio, PDF, and binary attachments (`12 MiB`).
pub const MAX_ATTACHMENT_BINARY_INLINE_BYTES: usize = 12 * 1024 * 1024;

/// Persistent cache subdirectory storing binary media pasted from the OS clipboard so tools can inspect pasted files on disk.
pub const PASTED_MEDIA_CACHE_SUBDIR: &str = "cache/pasted";

/// Default title applied to the shared dynamic `EuvWebViewSheet` when omitted.
pub const DEFAULT_SHELL_WEBVIEW_TITLE: &str = "Dynamic WebView";

/// Accessibility label for the composer circular file attachment button.
pub const CHAT_ATTACH_A11Y_BTN: &str = "Attach image or file to prompt";

/// Accessibility label for a removable staged attachment chip in the chat composer toolbar.
pub const CHAT_ATTACH_A11Y_REMOVE: &str = "Remove staged attachment";

/// Millisecond poll cadence while live camera or screen capture is active in the desktop event loop.
pub const VISION_POLL_INTERVAL_MS: u64 = 250;

/// Periodic millisecond refresh interval for updating live camera and screen preview thumbnails while active.
pub const VISION_PREVIEW_REFRESH_INTERVAL_MS: u64 = 2000;

/// Log source tag for live camera and screen share vision events.
pub const LOG_SRC_VISION: &str = "vision";

/// Log source tag for file attachment picker and staging events.
pub const LOG_SRC_ATTACH: &str = "attach";

/// Minimum pointer hold duration in milliseconds before Push-to-Talk microphone recording engages (`180ms`).
pub const PTT_HOLD_ARM_THRESHOLD_MS: u64 = 180;

/// Maximum millisecond window between two root system Back presses to trigger app exit (`2000ms`, aligned with `euv`).
pub const APP_DOUBLE_BACK_EXIT_WINDOW_MS: u64 = 2000;

/// Hold duration in seconds for the in-app root double-back exit toast pill before fading out (`1.72s`, aligned with `euv`).
pub const APP_DOUBLE_BACK_TOAST_HOLD_SECS: f32 = 1.72;

/// Native action bridge command name requesting the OS attachment file picker (`ACTION_OPEN_DOCUMENT` / `UIDocumentPicker`).
pub const NATIVE_ACTION_PICK_ATTACHMENT: &str = "pick_attachment";

/// Native action bridge command name sharing sanitized transcript text via OS share sheet (`ACTION_SEND` / `UIActivityViewController`).
pub const NATIVE_ACTION_SHARE_TEXT: &str = "share_text";

/// Native action bridge command name starting Android `AudioRecord` 16 kHz mono PCM WAV capture (`arg1` carries output WAV path).
pub const NATIVE_ACTION_MIC_RECORD_START: &str = "mic_record_start";

/// Native action bridge command name stopping active Android `AudioRecord` capture and finalizing the WAV header.
pub const NATIVE_ACTION_MIC_RECORD_STOP: &str = "mic_record_stop";

/// Default interactive desktop frame-pacing cap in Hz preventing 100% CPU busy-spinning while input events still wake immediately.
pub const AGENT_DEFAULT_INTERACTIVE_FPS_CAP: u32 = 60;

/// Live filesystem configuration hot-reload polling cadence in milliseconds (`2000ms`).
pub const LIVE_CONFIG_HOT_RELOAD_INTERVAL_MS: u64 = 2_000;

/// Minimum debounce interval in milliseconds between background `threads.json` disk flushes.
pub const THREADS_PERSIST_DEBOUNCE_MS: u64 = 500;

/// Minimum interval in milliseconds between non-blocking voice speaking/recording status checks in the UI frame loop.
pub const VOICE_STATUS_POLL_INTERVAL_MS: u64 = 150;

/// Compact sidebar run hint shown while an approved tool/command is executing on a background worker thread.
pub const THREAD_RUN_HINT_APPROVAL_EXEC: &str = "Executing approved action…";

/// Minimum clamped frame delta in seconds for 60fps Voice Call orb telemetry ticks.
pub const ORB_FRAME_DT_MIN_SECS: f32 = 0.001;

/// Maximum clamped frame delta in seconds for 60fps Voice Call orb telemetry ticks.
pub const ORB_FRAME_DT_MAX_SECS: f32 = 0.100;

/// Default fallback frame delta in seconds (`1 / 60`) when a non-finite or non-positive delta is supplied.
pub const ORB_FRAME_DT_DEFAULT_SECS: f32 = 1.0 / 60.0;

/// Minimum RMS audio energy threshold required to classify the orb telemetry source as active.
pub const ORB_AUDIO_ACTIVE_RMS_THRESHOLD: f32 = 0.015;

/// QR generator mode index for Cross-Device Remote Control (`euv-agent://pair?...`).
pub const QR_GEN_MODE_CONTROL: usize = 0;

/// QR generator mode index for Full Configuration Overwrite (`euv-agent://config-sync?...` or `euv-agent://config-inline?z=...`).
pub const QR_GEN_MODE_CONFIG_SYNC: usize = 1;

/// Maximum inline QR URI byte length that fits comfortably inside a scannable ISO/IEC 18004 QR code.
pub const MAX_INLINE_QR_URI_BYTES: usize = 2_400;

/// Error returned when a remote-controlled PC thread attempts to mutate the Controller's local configuration.
pub const ERR_REMOTE_LOCAL_CONFIG_BLOCKED: &str =
    "Remote PC session cannot modify Controller local configuration.";

/// Default persistent terminal session identifier used for cold-start recovery checkpointing.
pub const DEFAULT_TERMINAL_SESSION_ID: &str = "terminal-default";

/// Default display title for the persistent interactive terminal session checkpoint.
pub const DEFAULT_TERMINAL_SESSION_TITLE: &str = "Terminal";

/// Log source label recorded when restoring cold-start terminal session output lines.
pub const LOG_SRC_RECOVERY: &str = "recovery";

/// Log source label recorded for session snapshot and rollback operations.
pub const LOG_SRC_SNAPSHOT: &str = "snapshot";

/// Log source label recorded for GitHub Release updater operations.
pub const LOG_SRC_UPDATER: &str = "updater";

/// GitHub repository slug queried by the built-in `ReleaseUpdateController`.
pub const AGENT_RELEASE_REPO_SLUG: &str = "euv-dev/euv-agent";

/// Minimum interval in milliseconds between mobile `needs_frame` wakeups driven solely by an active download.
pub const MOBILE_DOWNLOAD_FRAME_THROTTLE_MS: u64 = 200;

/// Deep-link URI targeting the Settings -> Updates tab when clicking an app update notification.
pub const AGENT_DEEP_LINK_UPDATES: &str = "euv-agent://updates";

/// Deep-link URI targeting the Voice Studio view when clicking a voice download or voice alert notification.
pub const AGENT_DEEP_LINK_VOICE: &str = "euv-agent://voice";

/// Deep-link URI targeting the Peer Bridge & Distributed Signaling view when clicking a pairing or relay notification.
pub const AGENT_DEEP_LINK_PEER: &str = "euv-agent://peer";

/// Deep-link URI prefix targeting distributed signaling invite joins (`euv-agent://signal?...`).
pub const AGENT_DEEP_LINK_SIGNAL_PREFIX: &str = "euv-agent://signal";

/// Deep-link URI targeting the main Chat workspace when clicking an assistant notification.
pub const AGENT_DEEP_LINK_CHAT: &str = "euv-agent://chat";

/// Deep-link URI targeting the Settings modal.
pub const AGENT_DEEP_LINK_SETTINGS: &str = "euv-agent://settings";

/// Stable OS notification identifier for background voice model and runtime downloads.
pub const AGENT_VOICE_DOWNLOAD_NOTIFICATION_ID: &str = "euv-agent-voice-dl";

/// Stable OS notification identifier for assistant `send_notification` tool alerts.
pub const AGENT_CHAT_NOTIFICATION_ID: &str = "euv-agent-chat";

/// Stable OS notification identifier for incoming distributed multi-agent signaling relay messages.
pub const AGENT_SIGNAL_NOTIFICATION_ID: &str = "euv-agent-signal";

/// Environment variable overriding the `euv` CLI hot-update server URL.
pub const AGENT_HOT_UPDATE_ENV_URL: &str = "EUV_UPDATE_URL";

/// Environment variable overriding the `euv` CLI hot-update project slug.
pub const AGENT_HOT_UPDATE_ENV_PROJECT: &str = "EUV_UPDATE_PROJECT";

/// Environment variable overriding the `euv` CLI hot-update release channel.
pub const AGENT_HOT_UPDATE_ENV_CHANNEL: &str = "EUV_UPDATE_CHANNEL";

/// Default project slug subscribed to `euv` CLI hot-update push streams.
pub const AGENT_HOT_UPDATE_DEFAULT_PROJECT: &str = "euv-agent";

/// Default release channel subscribed to `euv` CLI hot-update push streams.
pub const AGENT_HOT_UPDATE_DEFAULT_CHANNEL: &str = "dev";

/// Structured log source label for distributed signaling mesh sessions and topology events.
pub const LOG_SRC_SIGNAL: &str = "signal";

/// Structured log source label for `euv` CLI hot-update server notifications and patch reloads.
pub const LOG_SRC_HOT_UPDATE: &str = "hot_update";

/// Maximum recent incoming and outgoing distributed signaling relay entries retained in reactive UI state.
pub const SIGNAL_MAX_RELAY_LOG_ENTRIES: usize = 120;

/// Semantic hot-swap focus target key representing the primary Chat composer input.
pub const HOT_SWAP_FOCUS_COMPOSER: &str = "composer";

/// Canonical wire key for [`OverlayLayer::TabletHistoryDrawer`].
pub const OVERLAY_KEY_TABLET_HISTORY_DRAWER: &str = "tablet_history_drawer";

/// Canonical wire key for [`OverlayLayer::MobileFilesDrawer`].
pub const OVERLAY_KEY_MOBILE_FILES_DRAWER: &str = "mobile_files_drawer";

/// Canonical wire key for [`OverlayLayer::SettingsModal`].
pub const OVERLAY_KEY_SETTINGS_MODAL: &str = "settings_modal";

/// Canonical wire key for [`OverlayLayer::CodeViewer`].
pub const OVERLAY_KEY_CODE_VIEWER: &str = "code_viewer";

/// Canonical wire key for [`OverlayLayer::CommandPalette`].
pub const OVERLAY_KEY_COMMAND_PALETTE: &str = "command_palette";

/// Canonical wire key for [`OverlayLayer::VoiceCallOverlay`].
pub const OVERLAY_KEY_VOICE_CALL_OVERLAY: &str = "voice_call_overlay";

/// Canonical wire key for [`OverlayLayer::ExportModal`].
pub const OVERLAY_KEY_EXPORT_MODAL: &str = "export_modal";

/// Canonical wire key for [`OverlayLayer::AttachModal`].
pub const OVERLAY_KEY_ATTACH_MODAL: &str = "attach_modal";

/// Canonical wire key for [`OverlayLayer::TopologyFullscreenModal`].
pub const OVERLAY_KEY_TOPOLOGY_FULLSCREEN_MODAL: &str = "topology_fullscreen_modal";

/// Canonical wire key for [`OverlayLayer::ChartFullscreenModal`].
pub const OVERLAY_KEY_CHART_FULLSCREEN_MODAL: &str = "chart_fullscreen_modal";

/// Compile-time override version injected via `EUV_BUILD_VERSION` when packaging releases.
pub(crate) const AGENT_BUILD_VERSION_OVERRIDE: Option<&str> = option_env!("EUV_BUILD_VERSION");

/// Compile-time package version derived from `CARGO_PKG_VERSION`.
pub(crate) const AGENT_CARGO_PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Canonical syntax-highlighting language for shell script previews.
pub(crate) const FILE_LANG_BASH: &str = "bash";

/// Canonical syntax-highlighting language for HTML document previews.
pub(crate) const FILE_LANG_HTML: &str = "html";

/// Canonical syntax-highlighting language for JSON document previews.
pub(crate) const FILE_LANG_JSON: &str = "json";

/// Canonical syntax-highlighting language for TOML document previews.
pub(crate) const FILE_LANG_TOML: &str = "toml";

/// Canonical syntax-highlighting language for YAML document previews.
pub(crate) const FILE_LANG_YAML: &str = "yaml";

/// JSON field key `active` inside client-control responses.
pub(crate) const TKEY_ACTIVE: &str = "active";

/// JSON field key `enabled` inside client-control responses.
pub(crate) const TKEY_ENABLED: &str = "enabled";

/// JSON field key `name` inside client-control responses.
pub(crate) const TKEY_NAME: &str = "name";

/// JSON field key `plugin_id` inside client-control responses.
pub(crate) const TKEY_PLUGIN_ID: &str = "plugin_id";

/// JSON field key `task` inside client-control responses.
pub(crate) const TKEY_TASK: &str = "task";

/// JSON field key `task_id` inside client-control responses.
pub(crate) const TKEY_TASK_ID: &str = "task_id";

/// JSON field key `thread_id` inside client-control responses.
pub(crate) const TKEY_THREAD_ID: &str = "thread_id";

/// JSON field key `version` inside `threads.json`.
pub(crate) const TKEY_VERSION: &str = "version";

/// JSON field key `active_thread_id` inside `threads.json`.
pub(crate) const TKEY_ACTIVE_THREAD_ID: &str = "active_thread_id";

/// JSON field key `threads` inside `threads.json`.
pub(crate) const TKEY_THREADS: &str = "threads";

/// JSON field key `created_at` inside `threads.json`.
pub(crate) const TKEY_CREATED_AT: &str = "created_at";

/// JSON field key `updated_at` inside `threads.json`.
pub(crate) const TKEY_UPDATED_AT: &str = "updated_at";

/// JSON field key `title` inside `threads.json`.
pub(crate) const TKEY_TITLE: &str = "title";

/// JSON field key `messages` inside `threads.json`.
pub(crate) const TKEY_MESSAGES: &str = "messages";

/// JSON field key `dynamic_blocks` inside `threads.json`.
pub(crate) const TKEY_DYNAMIC_BLOCKS: &str = "dynamic_blocks";

/// JSON field key `message_blocks` inside `threads.json`.
pub(crate) const TKEY_MESSAGE_BLOCKS: &str = "message_blocks";

/// JSON field key `message_reasonings` inside `threads.json`.
pub(crate) const TKEY_MESSAGE_REASONINGS: &str = "message_reasonings";

/// JSON field key `message_timelines` inside `threads.json`.
pub(crate) const TKEY_MESSAGE_TIMELINES: &str = "message_timelines";

/// JSON field key `call_records` inside `threads.json`.
pub(crate) const TKEY_CALL_RECORDS: &str = "call_records";

/// JSON field key `task_charter` inside `threads.json`.
pub(crate) const TKEY_TASK_CHARTER: &str = "task_charter";

/// JSON field key `coordination_metrics` inside `threads.json`.
pub(crate) const TKEY_COORDINATION_METRICS: &str = "coordination_metrics";

/// JSON field key `last_run_status` inside `threads.json`.
pub(crate) const TKEY_LAST_RUN_STATUS: &str = "last_run_status";

/// JSON field key `last_run_duration_secs` inside `threads.json`.
pub(crate) const TKEY_LAST_RUN_DURATION_SECS: &str = "last_run_duration_secs";

/// JSON field key `queued_prompts` inside `threads.json`.
pub(crate) const TKEY_QUEUED_PROMPTS: &str = "queued_prompts";

/// JSON field key `author` inside persisted chat messages.
pub(crate) const TKEY_AUTHOR: &str = "author";

/// JSON field key `timestamp` inside persisted chat messages.
pub(crate) const TKEY_TIMESTAMP: &str = "timestamp";

/// JSON field key `content` inside persisted chat messages.
pub(crate) const TKEY_CONTENT: &str = "content";

/// JSON field key `token_usage` inside persisted chat messages.
pub(crate) const TKEY_TOKEN_USAGE: &str = "token_usage";

/// JSON field key `citations` inside persisted chat messages.
pub(crate) const TKEY_CITATIONS: &str = "citations";

/// JSON field key `attachments` inside persisted chat messages.
pub(crate) const TKEY_ATTACHMENTS: &str = "attachments";

/// JSON field key `tool_calls` inside persisted chat messages.
pub(crate) const TKEY_TOOL_CALLS: &str = "tool_calls";

/// JSON field key `index` inside persisted citation sources.
pub(crate) const TKEY_INDEX: &str = "index";

/// JSON field key `snippet` inside persisted citation sources.
pub(crate) const TKEY_SNIPPET: &str = "snippet";

/// JSON field key `mime` inside persisted chat attachments.
pub(crate) const TKEY_MIME: &str = "mime";

/// JSON field key `size_label` inside persisted chat attachments.
pub(crate) const TKEY_SIZE_LABEL: &str = "size_label";

/// JSON field key `summary` inside persisted chat tool calls.
pub(crate) const TKEY_SUMMARY: &str = "summary";

/// JSON field key `status` inside persisted chat tool calls.
pub(crate) const TKEY_STATUS: &str = "status";

/// Serialized status token for [`ChatToolStatus::Pending`].
pub(crate) const TVAL_TOOL_PENDING: &str = "pending";

/// Serialized status token for [`ChatToolStatus::Running`].
pub(crate) const TVAL_TOOL_RUNNING: &str = "running";

/// Serialized status token for [`ChatToolStatus::Succeeded`].
pub(crate) const TVAL_TOOL_SUCCEEDED: &str = "succeeded";

/// Serialized status token for [`ChatToolStatus::Failed`].
pub(crate) const TVAL_TOOL_FAILED: &str = "failed";

/// Message identifier prefix stripped when recovering monotonic `next_msg_seq` on startup.
pub(crate) const TURN_MSG_ID_PREFIX: &str = "turn-";

/// Standard RFC 4648 Base64 alphabet used for pure-Rust multimodal attachment encoding.
pub(crate) const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// MIME type for PNG image attachments.
pub(crate) const MIME_IMAGE_PNG: &str = "image/png";

/// MIME type for JPEG image attachments.
pub(crate) const MIME_IMAGE_JPEG: &str = "image/jpeg";

/// MIME type for GIF image attachments.
pub(crate) const MIME_IMAGE_GIF: &str = "image/gif";

/// MIME type for WebP image attachments.
pub(crate) const MIME_IMAGE_WEBP: &str = "image/webp";

/// MIME type for BMP image attachments.
pub(crate) const MIME_IMAGE_BMP: &str = "image/bmp";

/// MIME type for AVIF image attachments.
pub(crate) const MIME_IMAGE_AVIF: &str = "image/avif";

/// MIME type for SVG image attachments.
pub(crate) const MIME_IMAGE_SVG: &str = "image/svg+xml";

/// MIME type for MP4 video attachments.
pub(crate) const MIME_VIDEO_MP4: &str = "video/mp4";

/// MIME type for QuickTime MOV video attachments.
pub(crate) const MIME_VIDEO_QUICKTIME: &str = "video/quicktime";

/// MIME type for WebM video attachments.
pub(crate) const MIME_VIDEO_WEBM: &str = "video/webm";

/// MIME type for Matroska MKV video attachments.
pub(crate) const MIME_VIDEO_MKV: &str = "video/x-matroska";

/// MIME type for AVI video attachments.
pub(crate) const MIME_VIDEO_AVI: &str = "video/x-msvideo";

/// MIME type for MP3 audio attachments.
pub(crate) const MIME_AUDIO_MPEG: &str = "audio/mpeg";

/// MIME type for WAV audio attachments.
pub(crate) const MIME_AUDIO_WAV: &str = "audio/wav";

/// MIME type for M4A/MP4 audio attachments.
pub(crate) const MIME_AUDIO_MP4: &str = "audio/mp4";

/// MIME type for Ogg audio attachments.
pub(crate) const MIME_AUDIO_OGG: &str = "audio/ogg";

/// MIME type for FLAC audio attachments.
pub(crate) const MIME_AUDIO_FLAC: &str = "audio/flac";

/// MIME type for AAC audio attachments.
pub(crate) const MIME_AUDIO_AAC: &str = "audio/aac";

/// MIME type for PDF document attachments.
pub(crate) const MIME_APPLICATION_PDF: &str = "application/pdf";

/// MIME type for JSON text attachments.
pub(crate) const MIME_APPLICATION_JSON: &str = "application/json";

/// MIME type for XML text attachments.
pub(crate) const MIME_APPLICATION_XML: &str = "application/xml";

/// MIME type for unrecognized binary attachments.
pub(crate) const MIME_APPLICATION_OCTET_STREAM: &str = "application/octet-stream";

/// Fallback MIME type for UTF-8 text and source code attachments.
pub(crate) const MIME_TEXT_PLAIN: &str = "text/plain";

/// Lowercase MIME prefix matching image resources.
pub(crate) const MIME_PREFIX_IMAGE: &str = "image/";

/// Lowercase MIME prefix matching video resources.
pub(crate) const MIME_PREFIX_VIDEO: &str = "video/";

/// Lowercase MIME prefix matching audio resources.
pub(crate) const MIME_PREFIX_AUDIO: &str = "audio/";

/// Lowercase MIME prefix matching plain text resources.
pub(crate) const MIME_PREFIX_TEXT: &str = "text/";

/// Lowercase file extension for PNG images.
pub(crate) const EXT_PNG: &str = "png";

/// Lowercase file extension for JPG images.
pub(crate) const EXT_JPG: &str = "jpg";

/// Lowercase file extension for JPEG images.
pub(crate) const EXT_JPEG: &str = "jpeg";

/// Lowercase file extension for GIF images.
pub(crate) const EXT_GIF: &str = "gif";

/// Lowercase file extension for WebP images.
pub(crate) const EXT_WEBP: &str = "webp";

/// Lowercase file extension for BMP images.
pub(crate) const EXT_BMP: &str = "bmp";

/// Lowercase file extension for AVIF images.
pub(crate) const EXT_AVIF: &str = "avif";

/// Lowercase file extension for SVG images.
pub(crate) const EXT_SVG: &str = "svg";

/// Lowercase file extension for MP4 videos.
pub(crate) const EXT_MP4: &str = "mp4";

/// Lowercase file extension for QuickTime MOV videos.
pub(crate) const EXT_MOV: &str = "mov";

/// Lowercase file extension for WebM videos.
pub(crate) const EXT_WEBM: &str = "webm";

/// Lowercase file extension for Matroska MKV videos.
pub(crate) const EXT_MKV: &str = "mkv";

/// Lowercase file extension for AVI videos.
pub(crate) const EXT_AVI: &str = "avi";

/// Lowercase file extension for M4V videos.
pub(crate) const EXT_M4V: &str = "m4v";

/// Lowercase file extension for MP3 audio files.
pub(crate) const EXT_MP3: &str = "mp3";

/// Lowercase file extension for WAV audio files.
pub(crate) const EXT_WAV: &str = "wav";

/// Lowercase file extension for M4A audio files.
pub(crate) const EXT_M4A: &str = "m4a";

/// Lowercase file extension for Ogg audio files.
pub(crate) const EXT_OGG: &str = "ogg";

/// Lowercase file extension for FLAC audio files.
pub(crate) const EXT_FLAC: &str = "flac";

/// Lowercase file extension for AAC audio files.
pub(crate) const EXT_AAC: &str = "aac";

/// Lowercase file extension for PDF documents.
pub(crate) const EXT_PDF: &str = "pdf";

/// Lowercase file extension for ZIP archives.
pub(crate) const EXT_ZIP: &str = "zip";

/// Lowercase file extension for TAR archives.
pub(crate) const EXT_TAR: &str = "tar";

/// Lowercase file extension for GZIP archives.
pub(crate) const EXT_GZ: &str = "gz";

/// Lowercase file extension for macOS disk images.
pub(crate) const EXT_DMG: &str = "dmg";

/// Lowercase file extension for Windows executables.
pub(crate) const EXT_EXE: &str = "exe";

/// Lowercase file extension for raw binary payloads.
pub(crate) const EXT_BIN: &str = "bin";

/// Lowercase file extension for WebAssembly binaries.
pub(crate) const EXT_WASM: &str = "wasm";

/// Lowercase file extension for 7-Zip archives.
pub(crate) const EXT_7Z: &str = "7z";

/// Structured descriptor tag for video attachments.
pub(crate) const ATTACHMENT_KIND_LABEL_VIDEO: &str = "Video";

/// Structured descriptor tag for audio attachments.
pub(crate) const ATTACHMENT_KIND_LABEL_AUDIO: &str = "Audio";

/// Structured descriptor tag for PDF document attachments.
pub(crate) const ATTACHMENT_KIND_LABEL_PDF: &str = "PDF";

/// Structured descriptor tag for generic binary file attachments.
pub(crate) const ATTACHMENT_KIND_LABEL_BINARY: &str = "Binary File";

/// Maximum prefix byte window inspected when classifying unknown file extensions as UTF-8 text versus binary.
pub(crate) const ATTACHMENT_BINARY_SNIFF_BYTES: usize = 8 * 1024;

/// URI scheme prefix for local file paths in `text/uri-list` and pasteboard payloads.
#[cfg(any(test, target_os = "macos", target_os = "linux"))]
pub(crate) const FILE_URI_PREFIX: &str = "file://";

/// Localhost authority prefix stripped from RFC 8089 local file URIs.
#[cfg(any(test, target_os = "macos", target_os = "linux"))]
pub(crate) const FILE_URI_LOCALHOST_PREFIX: &str = "file://localhost";

/// Default display filename used for raw PNG images pasted from the OS clipboard.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) const CLIPBOARD_PASTED_IMAGE_PNG_NAME: &str = "pasted-image.png";

/// Default display filename used for raw JPEG images pasted from the OS clipboard.
#[cfg(any(test, target_os = "macos", target_os = "linux"))]
pub(crate) const CLIPBOARD_PASTED_IMAGE_JPG_NAME: &str = "pasted-image.jpg";

/// Default display filename used for raw WebP images pasted from the Linux clipboard.
#[cfg(any(test, target_os = "linux"))]
pub(crate) const CLIPBOARD_PASTED_IMAGE_WEBP_NAME: &str = "pasted-image.webp";

/// Default display filename used for raw DIB/BMP images pasted from the Windows clipboard.
#[cfg(target_os = "windows")]
pub(crate) const CLIPBOARD_PASTED_IMAGE_BMP_NAME: &str = "pasted-image.bmp";

/// Objective-C class name for `NSPasteboard`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_CLASS_NS_PASTEBOARD: &[u8] = b"NSPasteboard\0";

/// Objective-C class name for `NSString`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_CLASS_NS_STRING: &[u8] = b"NSString\0";

/// Objective-C class name for `NSBitmapImageRep`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_CLASS_NS_BITMAP_IMAGE_REP: &[u8] = b"NSBitmapImageRep\0";

/// Objective-C class name for `NSDictionary`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_CLASS_NS_DICTIONARY: &[u8] = b"NSDictionary\0";

/// Objective-C selector for `+[NSPasteboard generalPasteboard]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_GENERAL_PASTEBOARD: &[u8] = b"generalPasteboard\0";

/// Objective-C selector for `+[NSString stringWithUTF8String:]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_STRING_WITH_UTF8: &[u8] = b"stringWithUTF8String:\0";

/// Objective-C selector for `-[NSPasteboard propertyListForType:]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_PROPERTY_LIST_FOR_TYPE: &[u8] = b"propertyListForType:\0";

/// Objective-C selector for `-[NSPasteboard dataForType:]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_DATA_FOR_TYPE: &[u8] = b"dataForType:\0";

/// Objective-C selector for `-[NSArray count]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_COUNT: &[u8] = b"count\0";

/// Objective-C selector for `-[NSArray objectAtIndex:]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_OBJECT_AT_INDEX: &[u8] = b"objectAtIndex:\0";

/// Objective-C selector for `-[NSString UTF8String]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_UTF8_STRING: &[u8] = b"UTF8String\0";

/// Objective-C selector for `-[NSData bytes]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_BYTES: &[u8] = b"bytes\0";

/// Objective-C selector for `-[NSData length]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_LENGTH: &[u8] = b"length\0";

/// Objective-C selector for `+[NSBitmapImageRep imageRepWithData:]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_IMAGE_REP_WITH_DATA: &[u8] = b"imageRepWithData:\0";

/// Objective-C selector for `-[NSBitmapImageRep representationUsingType:properties:]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_REPRESENTATION_USING_TYPE: &[u8] =
    b"representationUsingType:properties:\0";

/// Objective-C selector for `+[NSDictionary dictionary]`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SEL_DICTIONARY: &[u8] = b"dictionary\0";

/// AppKit pasteboard type carrying copied Finder file path arrays.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_PB_TYPE_FILENAMES: &[u8] = b"NSFilenamesPboardType\0";

/// Uniform Type Identifier carrying copied file URLs on macOS pasteboard.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_PB_TYPE_FILE_URL: &[u8] = b"public.file-url\0";

/// Uniform Type Identifier carrying raw PNG image data on macOS pasteboard.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_PB_TYPE_PNG: &[u8] = b"public.png\0";

/// Uniform Type Identifier carrying raw JPEG image data on macOS pasteboard.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_PB_TYPE_JPEG: &[u8] = b"public.jpeg\0";

/// Uniform Type Identifier carrying raw TIFF image data on macOS pasteboard (converted to PNG).
#[cfg(target_os = "macos")]
pub(crate) const MACOS_PB_TYPE_TIFF: &[u8] = b"public.tiff\0";

/// AppKit `NSBitmapImageFileTypePNG` enum discriminant (`4`).
#[cfg(target_os = "macos")]
pub(crate) const MACOS_NS_BITMAP_IMAGE_FILE_TYPE_PNG: usize = 4;

/// Win32 clipboard format identifier for `CF_DIB` (`8`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_CF_DIB: u32 = 8;

/// Win32 clipboard format identifier for `CF_HDROP` (`15`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_CF_HDROP: u32 = 15;

/// UTF-16 null-terminated registered clipboard format name for `"PNG"` on Windows.
#[cfg(target_os = "windows")]
pub(crate) const WIN_CLIPBOARD_FMT_PNG_UTF16: [u16; 4] = [b'P' as u16, b'N' as u16, b'G' as u16, 0];

/// Win32 `BITMAPFILEHEADER` byte length (`14`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_BMP_FILE_HEADER_SIZE: usize = 14;

/// Minimum Win32 `BITMAPINFOHEADER` byte length (`40`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_BMP_MIN_INFO_HEADER_SIZE: usize = 40;

/// Linux Wayland clipboard reader binary.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_TOOL_WL_PASTE: &str = "wl-paste";

/// Linux X11 clipboard reader binary.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_TOOL_XCLIP: &str = "xclip";

/// CLI flag listing advertised Wayland clipboard MIME targets.
#[cfg(any(all(test, unix), target_os = "linux"))]
pub(crate) const LINUX_ARG_LIST_TYPES: &str = "--list-types";

/// CLI flag selecting an explicit clipboard MIME target.
#[cfg(any(all(test, unix), target_os = "linux"))]
pub(crate) const LINUX_ARG_TYPE_FLAG: &str = "-t";

/// CLI flag selecting an X11 clipboard buffer.
#[cfg(any(all(test, unix), target_os = "linux"))]
pub(crate) const LINUX_ARG_SELECTION: &str = "-selection";

/// X11 clipboard selection name.
#[cfg(any(all(test, unix), target_os = "linux"))]
pub(crate) const LINUX_ARG_CLIPBOARD: &str = "clipboard";

/// X11 MIME target query token.
#[cfg(any(all(test, unix), target_os = "linux"))]
pub(crate) const LINUX_ARG_TARGETS: &str = "TARGETS";

/// X11 output flag for `xclip`.
#[cfg(any(all(test, unix), target_os = "linux"))]
pub(crate) const LINUX_ARG_OUT_FLAG: &str = "-o";

/// Standard freedesktop MIME type for copied file URI lists.
#[cfg(any(test, target_os = "linux"))]
pub(crate) const LINUX_MIME_URI_LIST: &str = "text/uri-list";

/// Export format selector token for JSON conversation export.
pub(crate) const EXPORT_FMT_JSON: &str = "json";

/// Filename prefix for exported conversation artifacts.
#[cfg(any(not(target_arch = "wasm32"), feature = "guest-wasm"))]
pub(crate) const EXPORT_FILE_PREFIX: &str = "euv-agent-export-";

/// Log source tag for sanitized conversation transcript exports.
pub(crate) const LOG_SRC_EXPORT: &str = "export";

/// ISO-like local timestamp format recorded in exported transcript headers.
pub(crate) const EXPORT_TIMESTAMP_FMT: &str = "%Y-%m-%d %H:%M:%S";

/// Canonical exported role tag for user turns.
pub(crate) const EXPORT_ROLE_USER: &str = "user";

/// Canonical exported role tag for assistant turns.
pub(crate) const EXPORT_ROLE_ASSISTANT: &str = "assistant";

/// Canonical exported role tag for system notices.
pub(crate) const EXPORT_ROLE_SYSTEM: &str = "system";

/// Fallback thread identifier when exporting standalone message slices without a thread ID.
/// Legacy Swarm plugin subcommands forwarded to `SwarmPlugin` and runtime RPC management.
pub(crate) const LEGACY_SWARM_RPC_SUBCMDS: [&str; 7] =
    ["add", "kill", "post", "template", "models", "model", "wait"];

/// Maximum UTF-8 characters kept when auto-deriving a Swarm banner title from a task string.
pub(crate) const INLINE_SWARM_TITLE_MAX_CHARS: usize = 44;

/// macOS `osascript` language selector flag.
#[cfg(target_os = "macos")]
pub(crate) const OS_ARG_LANG_FLAG: &str = "-l";

/// macOS `osascript` JXA language identifier.
#[cfg(target_os = "macos")]
pub(crate) const OS_ARG_JAVASCRIPT: &str = "JavaScript";

/// macOS `osascript` script expression flag.
#[cfg(target_os = "macos")]
pub(crate) const OS_ARG_EXPR_FLAG: &str = "-e";

/// POSIX end-of-options separator forwarding initial directory safely into `osascript` `argv`.
#[cfg(target_os = "macos")]
pub(crate) const OS_ARG_END_OPTS: &str = "--";

/// macOS JXA `NSOpenPanel` script allowing selection of either files or directories for chat attachments.
#[cfg(target_os = "macos")]
pub(crate) const OS_SCRIPT_MACOS_JXA_ATTACH: &str = "ObjC.import('AppKit'); function run(argv) { var app = $.NSApplication.sharedApplication; app.setActivationPolicy($.NSApplicationActivationPolicyAccessory); app.activateIgnoringOtherApps(true); var panel = $.NSOpenPanel.openPanel; panel.canChooseFiles = true; panel.canChooseDirectories = true; panel.allowsMultipleSelection = false; panel.prompt = $('Attach'); if (argv.length > 0 && argv[0].length > 0) { panel.directoryURL = $.NSURL.fileURLWithPath($(argv[0])); } if (panel.runModal == $.NSModalResponseOK) { return panel.URL.path.js; } return ''; }";

/// macOS AppleScript fallback when JXA `NSOpenPanel` is unavailable.
#[cfg(target_os = "macos")]
pub(crate) const OS_SCRIPT_MACOS_APPLESCRIPT_ATTACH: &str = "on run argv\ntry\nif (count of argv) > 0 and (item 1 of argv) is not \"\" then\nreturn POSIX path of (choose file default location (POSIX file (item 1 of argv)))\nelse\nreturn POSIX path of (choose file)\nend if\non error number -128\nreturn \"\"\nend try\nend run";

/// Maximum traversal depth when summarizing a selected directory into a chat text attachment.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ATTACHMENT_DIR_MAX_DEPTH: usize = 3;

/// Maximum directory entries listed when summarizing a selected directory into a chat text attachment.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ATTACHMENT_DIR_MAX_ENTRIES: usize = 200;

/// Directory names skipped when summarizing a folder attachment tree.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ATTACHMENT_DIR_SKIP_NAMES: [&str; 3] = [".git", "node_modules", "target"];

/// Fallback basename used when an attached directory path has no UTF-8 final component.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DEFAULT_ATTACHMENT_DIR_NAME: &str = "directory";

/// macOS `osascript` binary name for native file selection dialog.
#[cfg(target_os = "macos")]
pub(crate) const OS_TOOL_OSASCRIPT: &str = "osascript";

/// Linux `zenity` binary name for native file selection dialog.
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
pub(crate) const OS_TOOL_ZENITY: &str = "zenity";

/// Linux KDE `kdialog` binary name used as fallback when `zenity` is unavailable.
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
pub(crate) const OS_TOOL_KDIALOG: &str = "kdialog";

/// Windows `powershell` binary name for native file selection dialog.
#[cfg(target_os = "windows")]
pub(crate) const OS_TOOL_POWERSHELL: &str = "powershell";

/// Fallback filename used when an attached filesystem path has no UTF-8 basename.
pub(crate) const DEFAULT_ATTACHMENT_FILENAME: &str = "attachment";

/// Linux `zenity` flag enabling single file selection mode.
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
pub(crate) const OS_ARG_ZENITY_FILE: &str = "--file-selection";

/// Linux `kdialog` flag enabling single file selection mode.
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
pub(crate) const OS_ARG_KDIALOG_FILE: &str = "--getopenfilename";

/// Windows PowerShell flag skipping profile initialization.
#[cfg(target_os = "windows")]
pub(crate) const OS_ARG_PS_NOPROFILE: &str = "-NoProfile";

/// Windows PowerShell flag specifying inline command text.
#[cfg(target_os = "windows")]
pub(crate) const OS_ARG_PS_COMMAND: &str = "-Command";

/// Windows PowerShell script opening a native `OpenFileDialog`.
#[cfg(target_os = "windows")]
pub(crate) const OS_SCRIPT_PS_PICK_FILE: &str = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; if ($d.ShowDialog() -eq 'OK') { Write-Output $d.FileName }";

/// JSON field key `execution_target` inside `threads.json`.
pub(crate) const TKEY_EXECUTION_TARGET: &str = "execution_target";

/// JSON field key `permission_mode` inside `threads.json`.
pub(crate) const TKEY_PERMISSION_MODE: &str = "permission_mode";

/// JSON field key `chat_execution_mode` inside `threads.json`.
pub(crate) const TKEY_CHAT_EXECUTION_MODE: &str = "chat_execution_mode";

/// JSON field key `composer_draft` inside `threads.json`.
pub(crate) const TKEY_COMPOSER_DRAFT: &str = "composer_draft";

/// JSON field key `workspace_path` inside `threads.json`.
pub(crate) const TKEY_WORKSPACE_PATH: &str = "workspace_path";

/// JSON field key `model_profile_id` inside `threads.json`.
pub(crate) const TKEY_MODEL_PROFILE_ID: &str = "model_profile_id";

/// JSON field key `output_level` inside `threads.json`.
pub(crate) const TKEY_OUTPUT_LEVEL: &str = "output_level";

/// JSON field key `prompt_snapshot` inside `threads.json`.
pub(crate) const TKEY_PROMPT_SNAPSHOT: &str = "prompt_snapshot";

/// JSON field key `parent_thread_id` inside `threads.json`.
pub(crate) const TKEY_PARENT_THREAD_ID: &str = "parent_thread_id";

/// JSON field key `subagent_task_id` inside `threads.json`.
pub(crate) const TKEY_SUBAGENT_TASK_ID: &str = "subagent_task_id";

/// JSON field key `subagent_name` inside `threads.json`.
pub(crate) const TKEY_SUBAGENT_NAME: &str = "subagent_name";

/// Maximum bounded depth of the navigation [`RouteEntry`] history stack for System Back popping.
pub(crate) const ROUTE_STACK_MAX_DEPTH: usize = 32;

/// Maximum recursive traversal depth cap when cascading sub-agent thread hierarchy operations.
pub(crate) const SUBAGENT_TREE_MAX_DEPTH: usize = 16;

/// Markdown body prefix identifying sub-agent completion reports that must never expose Regenerate.
pub(crate) const SUBAGENT_REPORT_BODY_PREFIX: &str = "**Sub-agent";

/// Filename for persistent paired PC profiles stored alongside `config.json`.
pub(crate) const PAIRED_PCS_STORE_FILE_NAME: &str = "paired_pcs.json";

/// Default LAN bind address when starting the PC QR pairing bridge.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PC_BRIDGE_DEFAULT_LAN_BIND: &str = "0.0.0.0:8787";

/// Loopback IPv4 prefix replaced with wildcard bind when hosting a LAN-reachable PC QR bridge.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PC_BRIDGE_LOOPBACK_PREFIX: &str = "127.0.0.1:";

/// Localhost prefix replaced with wildcard bind when hosting a LAN-reachable PC QR bridge.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PC_BRIDGE_LOCALHOST_PREFIX: &str = "localhost:";

/// Wildcard IPv4 host prefix enabling mobile phones on the same Wi-Fi LAN to connect.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PC_BRIDGE_WILDCARD_PREFIX: &str = "0.0.0.0:";

/// Default device identifier fallback when local device info returns an empty ID.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DEFAULT_LOCAL_PC_DEVICE_ID: &str = "euv-pc-local";

/// Prefix for synthetic paired PC identifiers when a claim response returns an empty device ID.
pub(crate) const DEFAULT_PAIRED_PC_ID_PREFIX: &str = "pc-";

/// Default display name for a paired PC when both claim and payload omit a name.
pub(crate) const DEFAULT_PAIRED_PC_NAME: &str = "Paired PC";

/// Hidden `.agents` directory name inside user home storing global skills.
pub(crate) const DOT_AGENTS_DIR_NAME: &str = ".agents";

/// Android app-private sandbox path prefixes wiped on uninstall.
pub(crate) const ANDROID_SANDBOX_PATH_PREFIXES: [&str; 2] = ["/data/user/", "/data/data/"];

/// Android external app-private path marker wiped on uninstall.
pub(crate) const ANDROID_SANDBOX_PATH_MARKER: &str = "/Android/data/";

/// Diagnostic returned when attempting to relocate persistent storage to an empty path.
pub(crate) const ERR_PERSISTENT_HOME_EMPTY: &str = "persistent home path must not be empty";

/// Log source tag for persistent storage lifecycle events.
pub(crate) const LOG_SRC_STORAGE: &str = "storage";

/// Maximum character budget preserved inside command execution [`AgentCallRecord`] outputs (32 KiB).
pub(crate) const COMMAND_CALL_RECORD_OUTPUT_MAX_CHARS: usize = 32_768;

/// Source label assigned to shell command execution [`AgentCallRecord`] cards.
pub(crate) const CALL_SOURCE_SHELL: &str = "shell";

/// Source label assigned to Git repository clone [`AgentCallRecord`] cards.
pub(crate) const CALL_SOURCE_GIT: &str = "git";

/// Source label assigned to direct workspace file write [`AgentCallRecord`] cards.
pub(crate) const CALL_SOURCE_FILE: &str = "file";

/// Identifier prefix assigned to locally recorded shell command [`AgentCallRecord`] entries.
pub(crate) const CALL_ID_PREFIX_CMD: &str = "cmd-exec-";

/// Identifier prefix assigned to locally recorded file write [`AgentCallRecord`] entries.
pub(crate) const CALL_ID_PREFIX_WRITE: &str = "file-write-";

/// Placeholder caption stored when a shell command exits with empty stdout and stderr.
pub(crate) const CMD_CALL_NO_OUTPUT: &str = "(no output)";

/// Lowercase command prefix identifying Git clone invocations for clean card labeling.
pub(crate) const CMD_GIT_CLONE_PREFIX: &str = "git clone ";

/// Top vertical scroll offset threshold (px) below which hidden chrome immediately reveals.
pub(crate) const CHROME_AUTO_HIDE_TOP_REVEAL_Y: f32 = 16.0;

/// Minimum vertical scroll offset (px) required before downward scrolling hides topbar and composer chrome.
pub(crate) const CHROME_AUTO_HIDE_MIN_SCROLL_Y: f32 = 48.0;

/// Accumulated downward scroll delta (px) required to hide topbar and composer chrome (aligned with `euv`).
pub(crate) const CHROME_AUTO_HIDE_DOWN_THRESHOLD: f32 = 16.0;

/// Accumulated upward scroll delta (px) required to reveal hidden topbar and composer chrome (aligned with `euv`).
pub(crate) const CHROME_AUTO_HIDE_UP_THRESHOLD: f32 = 12.0;

/// Minimum vertical scrollable range (`max_scroll_y`) in logical pixels required before auto-hide activates.
pub(crate) const CHROME_AUTO_HIDE_MIN_SCROLLABLE_RANGE_PX: f32 = 120.0;

/// Number of residual downward scroll momentum samples suppressed immediately after programmatic chrome reveal or toggle.
pub(crate) const CHROME_AUTO_HIDE_SUPPRESS_TICKS: u8 = 2;

/// Maximum prefix bytes inspected when probing whether a local file preview is binary.
pub(crate) const STATE_PREVIEW_BINARY_SAMPLE_LEN: usize = 8_192;

/// Denominator (`1 / 10 = 10%`) for non-whitespace control-byte ratio classifying a local preview as binary.
pub(crate) const STATE_PREVIEW_BINARY_CONTROL_RATIO_DEN: usize = 10;

/// Probe filename used to verify write access before committing to an external persistent storage root.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STATE_STORAGE_ACCESS_PROBE_FILE: &str = ".euv-storage-probe.tmp";

/// Tab index selecting the Models configuration panel inside the unified Settings modal.
pub(crate) const SETTINGS_TAB_MODELS_IDX: usize = 1;

/// Standalone MCP configuration filename watched for external live hot-reload edits.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WATCH_MCP_FILE_NAME: &str = "mcp.json";

/// Workspace dot-directory holding project-local `.euv-agent/mcp.json` overrides.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WATCH_WORKSPACE_DOT_DIR: &str = ".euv-agent";

/// Maximum directory recursion depth when fingerprinting watched skill and rule roots.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WATCH_SKILL_DIR_MAX_DEPTH: usize = 6;

/// Maximum filesystem entries collected per watched skill/rule root during hot-reload polling.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WATCH_SKILL_DIR_MAX_ENTRIES: usize = 512;

/// Maximum UTF-8 byte length persisted per tool-call `arguments_json` or `output_text` field inside `threads.json`.
pub(crate) const PERSISTED_CALL_TEXT_MAX_BYTES: usize = 8_192;

/// Heavy non-rule directory basenames skipped during recursive skill/rule hot-reload fingerprinting.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WATCH_SKILL_DIR_SKIP_NAMES: [&str; 10] = [
    ".git",
    "node_modules",
    "target",
    ".venv",
    "__pycache__",
    "dist",
    "build",
    "cache",
    "logs",
    "brain",
];

/// Git metadata directory name used to avoid subprocesses outside repositories.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WORKSPACE_GIT_DIR_NAME: &str = ".git";

/// Git environment variable that explicitly selects a repository metadata directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GIT_DIR_ENV_NAME: &str = "GIT_DIR";

/// Git environment variable that explicitly selects a working tree.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GIT_WORK_TREE_ENV_NAME: &str = "GIT_WORK_TREE";

/// RIFF container header magic bytes for PCM WAV output.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WAV_CHUNK_RIFF: &[u8; 4] = b"RIFF";

/// WAVE format header magic bytes for PCM WAV output.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WAV_FORMAT_WAVE: &[u8; 4] = b"WAVE";

/// Format subchunk header magic bytes for PCM WAV output.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WAV_SUBCHUNK_FMT: &[u8; 4] = b"fmt ";

/// Data subchunk header magic bytes for PCM WAV output.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WAV_SUBCHUNK_DATA: &[u8; 4] = b"data";

/// JSON snapshot key indicating command execution success.
pub(crate) const CC_SNAP_KEY_OK: &str = "ok";
pub(crate) const CC_SNAP_KEY_ID: &str = "id";
pub(crate) const CC_SNAP_KEY_NAME: &str = "name";
pub(crate) const CC_SNAP_KEY_WIRE_API: &str = "wire_api";
pub(crate) const CC_SNAP_KEY_BASE_URL: &str = "base_url";
pub(crate) const CC_SNAP_KEY_MODEL_ID: &str = "model_id";
pub(crate) const CC_SNAP_KEY_HAS_API_KEY: &str = "has_api_key";
pub(crate) const CC_SNAP_KEY_CONTEXT_WINDOW: &str = "context_window";
pub(crate) const CC_SNAP_KEY_REQUEST_PARAMS: &str = "request_params";
pub(crate) const CC_SNAP_KEY_CUSTOM_HEADERS: &str = "custom_headers";
pub(crate) const CC_SNAP_REDACTED_VALUE: &str = "[REDACTED]";
pub(crate) const CC_SNAP_SECRET_HEADER_MARKERS: [&str; 5] =
    ["authorization", "api-key", "apikey", "token", "secret"];
pub(crate) const CC_SNAP_KEY_ACTIVE: &str = "active";
pub(crate) const CC_SNAP_KEY_ENABLED: &str = "enabled";
pub(crate) const CC_SNAP_KEY_LOCKED: &str = "locked";
pub(crate) const CC_SNAP_KEY_TRANSPORT: &str = "transport";
pub(crate) const CC_SNAP_KEY_TARGET: &str = "target";
pub(crate) const CC_SNAP_KEY_ARGS: &str = "args";
pub(crate) const CC_SNAP_KEY_TITLE: &str = "title";
pub(crate) const CC_SNAP_KEY_MESSAGE_COUNT: &str = "message_count";
pub(crate) const CC_SNAP_KEY_PERMISSION_MODE: &str = "permission_mode";
pub(crate) const CC_SNAP_KEY_ENDPOINT_URL: &str = "endpoint_url";
pub(crate) const CC_SNAP_KEY_ONLINE: &str = "online";
pub(crate) const CC_SNAP_KEY_WORKSPACE_NAME: &str = "workspace_name";
pub(crate) const CC_SNAP_KEY_ACTIVE_MODEL: &str = "active_model";
pub(crate) const CC_SNAP_KEY_TIMESTAMP: &str = "timestamp";
pub(crate) const CC_SNAP_KEY_SOURCE: &str = "source";
pub(crate) const CC_SNAP_KEY_MESSAGE: &str = "message";
pub(crate) const CC_SNAP_KEY_ACTIVE_VIEW_ID: &str = "active_view_id";
pub(crate) const CC_SNAP_KEY_ACTIVE_THREAD_ID: &str = "active_thread_id";
pub(crate) const CC_SNAP_KEY_ACTIVE_LOCALE: &str = "active_locale";
pub(crate) const CC_SNAP_KEY_WORKSPACE_PATH: &str = "workspace_path";
pub(crate) const CC_SNAP_KEY_RECENT_WORKSPACES: &str = "recent_workspaces";
pub(crate) const CC_SNAP_KEY_THEME: &str = "theme";
pub(crate) const CC_SNAP_KEY_SCHEME: &str = "scheme";
pub(crate) const CC_SNAP_KEY_MODE: &str = "mode";
pub(crate) const CC_SNAP_KEY_PREFERENCE: &str = "preference";
pub(crate) const CC_SNAP_KEY_CHAT_EXECUTION_MODE: &str = "chat_execution_mode";
pub(crate) const CC_SNAP_KEY_PREFERENCES: &str = "preferences";
pub(crate) const CC_SNAP_KEY_VOICE_CONFIG: &str = "voice_config";
pub(crate) const CC_SNAP_KEY_INSTALLED_VOICE_MODELS: &str = "installed_voice_models";
pub(crate) const CC_SNAP_KEY_MODELS: &str = "models";
pub(crate) const CC_SNAP_KEY_ACTIVE_PROFILE_ID: &str = "active_profile_id";
pub(crate) const CC_SNAP_KEY_PROFILES: &str = "profiles";
pub(crate) const CC_SNAP_KEY_PLUGINS: &str = "plugins";
pub(crate) const CC_SNAP_KEY_MCP_SERVERS: &str = "mcp_servers";
pub(crate) const CC_SNAP_KEY_SKILLS: &str = "skills";
pub(crate) const CC_SNAP_KEY_SCHEDULES: &str = "schedules";
pub(crate) const CC_SNAP_KEY_PAIRED_PCS: &str = "paired_pcs";
pub(crate) const CC_SNAP_KEY_THREADS: &str = "threads";
pub(crate) const CC_SNAP_KEY_LONG_TERM_MEMORY: &str = "long_term_memory";
pub(crate) const CC_SNAP_KEY_ANALYTICS: &str = "analytics";
pub(crate) const CC_SNAP_KEY_TOTAL_TOKENS: &str = "total_tokens";
pub(crate) const CC_SNAP_KEY_TOTAL_TURNS: &str = "total_turns";
pub(crate) const CC_SNAP_KEY_CACHE_HIT_RATE_PCT: &str = "cache_hit_rate_pct";
pub(crate) const CC_SNAP_KEY_AVG_LATENCY_MS: &str = "avg_latency_ms";
pub(crate) const CC_SNAP_KEY_SWARM: &str = "swarm";
pub(crate) const CC_SNAP_KEY_WORKER_COUNT: &str = "worker_count";
pub(crate) const CC_SNAP_KEY_TASK_CHARTER: &str = "task_charter";
pub(crate) const CC_SNAP_KEY_RECENT_LOGS: &str = "recent_logs";
pub(crate) const CC_SNAP_KEY_VOICE_CALL: &str = "voice_call";
pub(crate) const CC_SNAP_KEY_RELEASE_UPDATE: &str = "release_update";
pub(crate) const CC_SNAP_KEY_SANDBOX: &str = "sandbox";
pub(crate) const CC_SNAP_KEY_A2A: &str = "a2a";
pub(crate) const CC_SNAP_KEY_SUBAGENTS: &str = "subagents";
pub(crate) const CC_SNAP_KEY_OP: &str = "op";
pub(crate) const CC_SNAP_KEY_VERSION: &str = "version";
pub(crate) const CC_SNAP_KEY_STATE: &str = "state";
pub(crate) const CC_SNAP_KEY_RUNNING: &str = "running";
pub(crate) const CC_SNAP_KEY_URL: &str = "url";
pub(crate) const CC_SNAP_KEY_PEERS: &str = "peers";
pub(crate) const CC_SNAP_KEY_COUNT: &str = "count";
pub(crate) const CC_SNAP_KEY_CANCELLED: &str = "cancelled";
pub(crate) const CC_SNAP_KEY_MAX_SUBAGENTS: &str = "max_subagents";
pub(crate) const CC_SNAP_KEY_OVERLAY: &str = "overlay";
pub(crate) const CC_SNAP_KEY_AUDIO_ROUTE: &str = "audio_route";
pub(crate) const CC_SNAP_KEY_MUTED: &str = "muted";
pub(crate) const CC_SNAP_KEY_SPEAKER_ENABLED: &str = "speaker_enabled";
pub(crate) const CC_SNAP_KEY_SESSIONS: &str = "sessions";
pub(crate) const CC_OP_STATUS: &str = "status";
pub(crate) const CC_OP_START: &str = "start";
pub(crate) const CC_OP_CYCLE: &str = "cycle";
pub(crate) const CC_OP_WASM: &str = "wasm";
pub(crate) const CC_OVERLAY_VOICE: &str = "voice";
pub(crate) const CC_ERR_MISSING_PATH: &str = "missing `path`";
pub(crate) const CC_ERR_MISSING_ID: &str = "missing `id`";
pub(crate) const CC_ERR_MISSING_OVERLAY: &str = "missing `overlay`";
pub(crate) const CC_SNAP_KEY_ENTRY: &str = "entry";
pub(crate) const CC_SNAP_KEY_ENTRIES: &str = "entries";
pub(crate) const CC_SNAP_KEY_RESULT: &str = "result";
pub(crate) const CC_SNAP_KEY_PROFILE_ID: &str = "profile_id";
pub(crate) const CC_SNAP_KEY_DELETED_PROFILE_ID: &str = "deleted_profile_id";
pub(crate) const CC_SNAP_KEY_THREAD_ID: &str = "thread_id";
pub(crate) const CC_SNAP_KEY_DELETED_THREAD_ID: &str = "deleted_thread_id";
pub(crate) const CC_SNAP_KEY_CHAT_MODE: &str = "chat_mode";
pub(crate) const CC_MEM_KEY_CONTENT: &str = "content";
pub(crate) const CC_MEM_KEY_CATEGORY: &str = "category";
pub(crate) const CC_MEM_KEY_QUERY: &str = "query";
pub(crate) const CC_MEM_DEFAULT_CATEGORY: &str = "fact";
pub(crate) const CC_MEM_WILDCARD_QUERY: &str = "*";
pub(crate) const CC_MEM_WILDCARD_ARGS: &str = r#"{"query":"*"}"#;
pub(crate) const CC_CHAT_MODE_STANDARD: &str = "standard";
pub(crate) const CC_CHAT_MODE_NORMAL: &str = "normal";
pub(crate) const CC_CHAT_MODE_CHAT: &str = "chat";
pub(crate) const CC_CHAT_MODE_SWARM: &str = "swarm";
pub(crate) const CC_CHAT_MODE_GOAL: &str = "goal";
pub(crate) const CC_CHAT_MODE_LOOP: &str = "loop";
pub(crate) const CC_CHAT_MODE_PLAN: &str = "plan";
pub(crate) const SNAPSHOT_ID_PREFIX: &str = "snap-";
pub(crate) const SNAPSHOT_ROLE_USER: &str = "user";
pub(crate) const SNAPSHOT_ROLE_ASSISTANT: &str = "assistant";
pub(crate) const SNAPSHOT_ROLE_SYSTEM: &str = "system";
pub(crate) const UPD_SUBCMD_CHECK: &str = "check";
pub(crate) const UPD_SUBCMD_STATUS: &str = "status";
pub(crate) const UPD_SUBCMD_WASM: &str = "wasm";
pub(crate) const UPD_SUBCMD_INSTALLER: &str = "installer";
pub(crate) const UPD_SUBCMD_INSTALL: &str = "install";
pub(crate) const UPD_SUBCMD_CANCEL: &str = "cancel";
pub(crate) const UPD_SUBCMD_RESTORE: &str = "restore";
pub(crate) const UPD_SUBCMD_ROLLBACK: &str = "rollback";
pub(crate) const PLUG_SUBCMD_LIST: &str = "list";
pub(crate) const PLUG_SUBCMD_ENABLE: &str = "enable";
pub(crate) const PLUG_SUBCMD_DISABLE: &str = "disable";
pub(crate) const LANG_WORD_AUTO: &str = "auto";
pub(crate) const UPDATER_DOWNLOAD_SUBDIR: &str = "updates";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_VAR_EUV_UPDATES_DIR: &str = "EUV_UPDATES_DIR";
#[cfg(test)]
pub(crate) const SNAP_MSG_UNCHANGED: &str = "No changes since the latest snapshot.";
pub(crate) const SB_SUBCMD_STATUS: &str = "status";
pub(crate) const SB_SUBCMD_MODE: &str = "mode";
pub(crate) const SB_SUBCMD_AUDIT: &str = "audit";
pub(crate) const SB_SUBCMD_CHECK: &str = "check";
pub(crate) const SB_SUBCMD_CLEAR: &str = "clear";
pub(crate) const SB_AUDIT_LIMIT: usize = 20;
pub(crate) const ORCH_ID_PREFIX: &str = "wf-";
pub(crate) const ORCH_NODE_PREFIX: &str = "step-";
pub(crate) const ORCH_CMD_PREFIX_SHELL: &str = "cmd:";
pub(crate) const ORCH_PAYLOAD_KEY_COMMAND: &str = "command";
pub(crate) const ORCH_PAYLOAD_KEY_TEXT: &str = "text";
pub(crate) const ORCH_NODE_ARROW: &str = "->";
pub(crate) const ORCH_SUBCMD_STATUS: &str = "status";
pub(crate) const ORCH_SUBCMD_PAUSE: &str = "pause";
pub(crate) const ORCH_SUBCMD_RESUME: &str = "resume";
pub(crate) const ORCH_SUBCMD_RESET: &str = "reset";
pub(crate) const COL_SB_SEQ: &str = "#";
pub(crate) const LOG_SRC_SANDBOX: &str = "sandbox";
pub(crate) const LOG_SRC_ORCHESTRATOR: &str = "orchestrator";
pub(crate) const MEM_CMD_FALLBACK_PREFIX: &str = "/memory";
pub(crate) const LANG_SUPPORTED_LIST: &str =
    "auto, en, zh-CN, zh-TW, ja, ko, es, fr, de, pt, ru, ar";
pub(crate) const ASYNC_COMPACT_HEADER: &str = "[Async Context Compacted]";
pub(crate) const SUBAGENT_BILLING_QUEUE_MAX: usize = 256;
/// Source tag for MCP servers imported from a full-configuration transfer envelope.
pub(crate) const MCP_SOURCE_CONFIG: &str = "config";

/// Whether workspace containment comparisons ignore case on the current host (`true` on macOS and Windows).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SB_STATE_CASE_INSENSITIVE_PATHS: bool =
    cfg!(any(target_os = "macos", target_os = "windows"));

/// Alternate explicit confirmation flag accepted by `/sandbox mode <full_access|disabled> --confirm`.
pub(crate) const SB_MODE_CONFIRM_FLAG: &str = "--confirm";

/// Dynamic action identifier emitted by interactive controls inside hot-updated `.wasm` widgets.
pub(crate) const DYNAMIC_ACTION_WASM_INTERACT: &str = "wasm_interact";

/// JSON field key indicating whether a client control takeover switched the visible center view.
pub(crate) const TKEY_SWITCHED: &str = "switched";

/// Concise status token emitted in parent-thread sub-agent completion handover messages on success.
pub(crate) const SUBAGENT_HANDOVER_STATUS_COMPLETED: &str = "completed";

/// Concise status token emitted in parent-thread sub-agent completion handover messages on failure.
pub(crate) const SUBAGENT_HANDOVER_STATUS_FAILED: &str = "failed";

/// Deep-link scheme prefix accepted by `AgentClientState::navigate_from_deep_link`.
pub(crate) const DEEP_LINK_SCHEME_PREFIX: &str = "euv-agent://";

/// Deep-link target host opening the Settings -> Updates panel.
pub(crate) const DEEP_LINK_HOST_UPDATES: &str = "updates";

/// Deep-link target host opening the Voice Studio view.
pub(crate) const DEEP_LINK_HOST_VOICE: &str = "voice";

/// Deep-link target host opening the Peer Bridge & Distributed Signaling view.
pub(crate) const DEEP_LINK_HOST_PEER: &str = "peer";

/// Deep-link target host opening Distributed Signaling and optionally joining an invite code.
pub(crate) const DEEP_LINK_HOST_SIGNAL: &str = "signal";

/// Deep-link target host opening the primary Chat view.
pub(crate) const DEEP_LINK_HOST_CHAT: &str = "chat";

/// Deep-link target host opening the Settings modal.
pub(crate) const DEEP_LINK_HOST_SETTINGS: &str = "settings";

/// Client-control operation inspecting distributed signaling mesh state.
pub(crate) const CC_SIG_OP_STATUS: &str = "status";

/// Client-control operation probing signaling server REST `/api/signal/v1/health`.
pub(crate) const CC_SIG_OP_HEALTH: &str = "health";

/// Client-control operation updating the signaling server base URL.
pub(crate) const CC_SIG_OP_SET_SERVER: &str = "set_server";

/// Client-control operation creating a new distributed signaling network.
pub(crate) const CC_SIG_OP_CREATE: &str = "create";

/// Client-control operation joining an existing distributed signaling network.
pub(crate) const CC_SIG_OP_JOIN: &str = "join";

/// Client-control operation reconnecting to a previously persisted signaling network.
pub(crate) const CC_SIG_OP_RECONNECT: &str = "reconnect";

/// Client-control operation minting an additional invite code on the active network.
pub(crate) const CC_SIG_OP_INVITE: &str = "create_invite";

/// Client-control operation requesting an updated topology snapshot from the server.
pub(crate) const CC_SIG_OP_TOPOLOGY: &str = "topology";

/// Client-control operation sending a unicast, role-targeted, or broadcast relay payload.
pub(crate) const CC_SIG_OP_RELAY: &str = "relay";

/// Client-control operation removing a remote node from the active network.
pub(crate) const CC_SIG_OP_KICK: &str = "kick";

/// Client-control operation leaving the active signaling network cleanly.
pub(crate) const CC_SIG_OP_LEAVE: &str = "leave";

/// Client-control operation closing the active signaling network for all members.
pub(crate) const CC_SIG_OP_CLOSE: &str = "close";

/// Client-control operation listing persisted signaling networks.
pub(crate) const CC_SIG_OP_SAVED: &str = "saved_networks";

/// JSON key indicating whether a distributed signaling WebSocket session is connected.
pub(crate) const CC_SIG_KEY_CONNECTED: &str = "connected";

/// JSON key carrying the configured signaling server base URL.
pub(crate) const CC_SIG_KEY_SERVER_URL: &str = "server_url";

/// JSON key carrying the active distributed signaling network identifier.
pub(crate) const CC_SIG_KEY_NETWORK_ID: &str = "network_id";

/// JSON key carrying the active distributed signaling network name.
pub(crate) const CC_SIG_KEY_NETWORK_NAME: &str = "network_name";

/// JSON key carrying the active invite join code.
pub(crate) const CC_SIG_KEY_JOIN_CODE: &str = "join_code";

/// JSON key carrying the active topology mode wire label.
pub(crate) const CC_SIG_KEY_TOPOLOGY_MODE: &str = "topology_mode";

/// JSON key carrying the local node identifier inside the signaling network.
pub(crate) const CC_SIG_KEY_NODE_ID: &str = "node_id";

/// JSON key carrying the local node role wire label.
pub(crate) const CC_SIG_KEY_ROLE: &str = "role";

/// JSON key carrying the number of nodes in the active topology snapshot.
pub(crate) const CC_SIG_KEY_NODE_COUNT: &str = "node_count";

/// JSON key carrying the number of edges in the active topology snapshot.
pub(crate) const CC_SIG_KEY_EDGE_COUNT: &str = "edge_count";

/// JSON key carrying serialized topology nodes.
pub(crate) const CC_SIG_KEY_NODES: &str = "nodes";

/// JSON key carrying serialized topology edges.
pub(crate) const CC_SIG_KEY_EDGES: &str = "edges";

/// JSON key carrying the latest shareable `euv-agent://signal?...` QR URI.
pub(crate) const CC_SIG_KEY_QR_URI: &str = "qr_uri";

/// JSON key carrying persisted signaling network profiles.
pub(crate) const CC_SIG_KEY_SAVED_NETWORKS: &str = "saved_networks";

/// JSON key carrying recent distributed relay log entries.
pub(crate) const CC_SIG_KEY_RELAY_LOG: &str = "relay_log";

/// Error returned when `set_server` omits `server_url`.
pub(crate) const CC_SIG_ERR_MISSING_SERVER: &str = "signal_mesh set_server requires `server_url`";

/// Error returned when `join` omits `join_code`.
pub(crate) const CC_SIG_ERR_MISSING_JOIN_CODE: &str = "signal_mesh join requires `join_code`";

/// Error returned when `kick` omits `target_node_id`.
pub(crate) const CC_SIG_ERR_MISSING_TARGET_NODE: &str =
    "signal_mesh kick requires `target_node_id`";

/// Error returned when `relay` omits `message`.
pub(crate) const CC_SIG_ERR_MISSING_MESSAGE: &str = "signal_mesh relay requires `message`";

/// Error returned when a signaling command requires an active session but none is connected.
pub(crate) const CC_SIG_ERR_NOT_CONNECTED: &str =
    "Not connected to a distributed signaling network.";

/// Error returned when `reconnect` cannot locate a saved network profile.
pub(crate) const CC_SIG_ERR_NO_SAVED_NETWORK: &str =
    "No saved distributed signaling network found.";

/// Error returned when a signaling server URL is empty or lacks `http://`, `https://`, `ws://`, or `wss://`.
pub(crate) const CC_SIG_ERR_INVALID_SERVER: &str =
    "Signaling server URL must start with http://, https://, ws://, or wss://.";

/// Error returned when a signaling network create/join command is attempted on an unsupported guest target.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const CC_SIG_ERR_GUEST_UNSUPPORTED: &str =
    "Distributed signaling connections are managed by the host runtime.";

/// OS notification title emitted during voice model or runtime downloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_NOTIFY_TITLE_VOICE_DL: &str = "euv-agent Voice Download";

/// OS notification title emitted when a voice model or runtime download finishes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_NOTIFY_TITLE_VOICE_READY: &str = "euv-agent Voice Ready";

/// OS notification title emitted when a voice model or runtime download fails.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_NOTIFY_TITLE_VOICE_ERR: &str = "euv-agent Voice Download Failed";

/// OS notification title emitted when a distributed signaling relay message arrives.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_NOTIFY_TITLE_RELAY: &str = "euv-agent Mesh Relay";

/// Default network name used when creating a distributed signaling network without an explicit title.
pub(crate) const SIGNAL_DEFAULT_NETWORK_NAME: &str = "Euv Agent Mesh";

/// Local JSON file storing saved distributed signaling network memberships alongside `config.json`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SIGNAL_STORE_FILE_NAME: &str = "signal_networks.json";

/// Relay log direction tag for locally transmitted messages.
pub(crate) const SIGNAL_DIR_OUTGOING: &str = "out";

/// Relay log direction tag for remote incoming messages.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_DIR_INCOMING: &str = "in";

/// Initial idle status string shown for the CLI hot-update client subscription.
pub(crate) const HOT_UPDATE_STATUS_IDLE: &str = "Idle";

/// Prefix shown when the CLI hot-update SSE client connects to a matching server URL.
pub(crate) const HOT_UPDATE_STATUS_CONNECTED_PREFIX: &str = "Connected: ";

/// Prefix shown after a CLI hot-update release event activates dynamically.
pub(crate) const HOT_UPDATE_STATUS_APPLIED_PREFIX: &str = "Hot-updated: ";

/// Prefix shown when the CLI hot-update SSE client reports an HMAC, network, or protocol error.
pub(crate) const HOT_UPDATE_STATUS_ERROR_PREFIX: &str = "Error: ";

/// Prefix shown when a previously live CLI hot-update SSE stream drops for a server URL.
pub(crate) const HOT_UPDATE_STATUS_DISCONNECTED_PREFIX: &str = "Disconnected: ";

/// Status caption shown when the CLI hot-update SSE stream disconnects without an explicit URL.
pub(crate) const HOT_UPDATE_STATUS_DISCONNECTED: &str = "Disconnected";

/// Fallback human-readable device name advertised when joining a distributed signaling network.
pub(crate) const SIGNAL_DEFAULT_DEVICE_NAME_FALLBACK: &str = "Euv Agent Node";

/// Default peer capability tags advertised when connecting to a distributed signaling network.
pub(crate) const SIGNAL_DEFAULT_CAPABILITIES: [&str; 3] = ["chat", "tools", "relay"];

/// Relay payload JSON key carrying the human-readable message text.
pub(crate) const SIGNAL_PAYLOAD_KEY_TEXT: &str = "text";

/// Relay payload JSON key carrying the sender display name.
pub(crate) const SIGNAL_PAYLOAD_KEY_SENDER: &str = "sender";

/// Status label shown while a distributed signaling WebSocket handshake is connecting.
pub(crate) const SIGNAL_STATUS_CONNECTING: &str = "Connecting to signaling server…";

/// Status label shown after cleanly disconnecting from a distributed signaling network.
pub(crate) const SIGNAL_STATUS_DISCONNECTED: &str = "Disconnected from signaling network.";

/// Scheme prefix accepted for HTTP signaling server URLs.
pub(crate) const SIGNAL_SCHEME_HTTP: &str = "http://";

/// Scheme prefix accepted for HTTPS signaling server URLs.
pub(crate) const SIGNAL_SCHEME_HTTPS: &str = "https://";

/// Scheme prefix accepted for plaintext WebSocket signaling server URLs.
pub(crate) const SIGNAL_SCHEME_WS: &str = "ws://";

/// Scheme prefix accepted for TLS WebSocket signaling server URLs.
pub(crate) const SIGNAL_SCHEME_WSS: &str = "wss://";

/// Default route scope wire value for unicast relay messages.
pub(crate) const SIGNAL_SCOPE_UNICAST: &str = "unicast";

/// Default route scope wire value for role-filtered relay messages.
pub(crate) const SIGNAL_SCOPE_ROLE: &str = "role";

/// Default route scope wire value for network-wide broadcast relay messages.
pub(crate) const SIGNAL_SCOPE_BROADCAST: &str = "broadcast";

/// Fallback platform string advertised on WebAssembly when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_WEB: &str = "web";

/// Fallback platform string advertised on macOS when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_MACOS: &str = "macos";

/// Fallback platform string advertised on Linux when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_LINUX: &str = "linux";

/// Fallback platform string advertised on Windows when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_WINDOWS: &str = "windows";

/// Fallback platform string advertised on Android when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_ANDROID: &str = "android";

/// Fallback platform string advertised on iOS when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_IOS: &str = "ios";

/// Fallback platform string advertised on iPadOS when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_IPADOS: &str = "ipados";

/// Fallback platform string advertised on HarmonyOS when joining a signaling network.
pub(crate) const SIGNAL_PLATFORM_HARMONYOS: &str = "harmonyos";

/// Default maximum uses assigned to newly created distributed signaling invite codes.
pub(crate) const SIGNAL_DEFAULT_INVITE_MAX_USES: u32 = 16;

/// Default invite expiration lifetime in seconds (24 hours).
pub(crate) const SIGNAL_DEFAULT_INVITE_TTL_SECS: u64 = 86_400;

/// Environment variable supplying the HMAC-SHA256 verification key for `euv` CLI hot-update feeds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const AGENT_HOT_UPDATE_ENV_SIGNING_KEY: &str = "EUV_UPDATE_SIGNING_KEY";

/// Legacy environment variable fallback supplying the HMAC-SHA256 verification key for `euv` CLI hot-update feeds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const AGENT_HOT_UPDATE_ENV_SIGNING_KEY_LEGACY: &str = "EUV_OTA_SIGNING_KEY";

/// Environment variable overriding the HTTP forward proxy URL used by `euv` CLI hot-update feeds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const AGENT_HOT_UPDATE_ENV_PROXY_URL: &str = "EUV_PROXY_URL";

/// Standard HTTPS proxy environment variable fallback respected by `euv` CLI hot-update feeds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const AGENT_HOT_UPDATE_ENV_HTTPS_PROXY: &str = "HTTPS_PROXY";

/// Standard HTTP proxy environment variable fallback respected by `euv` CLI hot-update feeds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const AGENT_HOT_UPDATE_ENV_HTTP_PROXY: &str = "HTTP_PROXY";

/// Environment variable overriding the persistent on-device cache directory for `euv` CLI hot-update blobs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const AGENT_HOT_UPDATE_ENV_CACHE_DIR: &str = "EUV_UPDATE_CACHE_DIR";

/// Default fallback manifest polling interval in seconds for `euv` CLI hot-update subscriptions.
pub(crate) const AGENT_HOT_UPDATE_POLL_FALLBACK_SECS: u64 = 15;

/// Default local development HMAC verification key used when `EUV_UPDATE_SIGNING_KEY` and `EUV_OTA_SIGNING_KEY` are unset.
pub(crate) const AGENT_HOT_UPDATE_DEFAULT_VERIFY_KEY: &str = "euv-dev-ota-key-2026";

/// Error returned when a signaling server URL is empty before creating or joining a network.
pub(crate) const CC_SIG_ERR_EMPTY_JOIN_INPUT: &str =
    "Enter a join code (XXXX-XXXX) or euv-agent://signal?... invite URI.";

/// Label used when a distributed relay targets all members in the network.
pub(crate) const SIGNAL_TARGET_BROADCAST_LABEL: &str = "broadcast";

/// Label used when a distributed relay targets all hub nodes in the network.
pub(crate) const SIGNAL_TARGET_HUB_LABEL: &str = "hub";

/// Label used when a distributed relay targets nodes matching a role.
pub(crate) const SIGNAL_TARGET_ROLE_PREFIX: &str = "role:";

/// Status prefix shown when connected to a distributed signaling network.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_CONNECTED_PREFIX: &str = "Connected to ";

/// Status prefix shown when a peer node joins the active signaling network.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_NODE_JOINED_PREFIX: &str = "Node joined: ";

/// Status prefix shown when a peer node leaves the active signaling network.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_NODE_LEFT_PREFIX: &str = "Node left: ";

/// Status prefix shown when a new distributed invite code is minted.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_INVITE_PREFIX: &str = "New invite code: ";

/// Status prefix shown when a distributed signaling network is closed by its hub.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_CLOSED_PREFIX: &str = "Network closed: ";

/// Status prefix shown when a signaling error arrives from the server or transport.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_ERROR_PREFIX: &str = "Signaling error: ";

/// Desktop right-edge scrollbar gutter clearance in logical pixels (`14.0px`, clearing `euv-core`'s hovered overlay scrollbar strip with comfortable breathing room).
pub(crate) const DESKTOP_SCROLLBAR_GUTTER_PX: f32 = 14.0;

/// Compact/narrow-viewport right-edge scrollbar gutter clearance in logical pixels (`12.0px`, keeping right-aligned avatars and bubbles clear of vertical overlay scrollbars).
pub(crate) const COMPACT_SCROLLBAR_GUTTER_PX: f32 = 12.0;

/// Machine-readable signaling server error code indicating an `Auth` reconnect targeted a pruned or unknown `node_id`.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_ERR_CODE_NODE_NOT_FOUND: &str = "NODE_NOT_FOUND";

/// Status prefix shown when a peer node transitions online or reconnects cleanly in the signaling network.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_NODE_ONLINE_PREFIX: &str = "Node online: ";

/// Status prefix shown when a peer node drops into offline reconnect grace in the signaling network.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_NODE_OFFLINE_PREFIX: &str = "Node offline: ";

/// Status prefix shown when a peer node updates its metadata inside the signaling network.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_NODE_UPDATED_PREFIX: &str = "Node updated: ";

/// Status notice emitted while automatically falling back from a `NODE_NOT_FOUND` auth failure to saved invite rejoin.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const SIGNAL_STATUS_RECONNECT_FALLBACK: &str =
    "Rejoining signaling network via saved invite…";

/// Live status caption displayed while connecting asynchronously to a remote peer bridge endpoint.
pub(crate) const PEER_STATUS_CONNECTING: &str = "Connecting…";

/// Live status prefix displayed when connected to a remote peer bridge endpoint.
pub(crate) const PEER_STATUS_CONNECTED_PREFIX: &str = "Connected: ";

/// Live status caption displayed when no legacy remote peer bridge connection is active.
pub(crate) const PEER_STATUS_DISCONNECTED: &str = "Disconnected";

/// Live status prefix displayed when a remote peer bridge handshake fails.
pub(crate) const PEER_STATUS_ERROR_PREFIX: &str = "Error: ";

/// Diagnostic error returned when an async workspace tree refresh cannot find the paired remote PC.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PAIRED_PC_NOT_FOUND_EN: &str = "Paired remote PC not found";

/// Virtual home path enabling persistent host-bridged key-value storage inside `guest-wasm`.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const GUEST_STORAGE_HOME_DIR: &str = "guest-storage";

/// Namespaced `KeyValueStore` prefix isolating `euv-agent` host-bridged guest storage keys.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const GUEST_KV_NAMESPACE: &str = "euv_agent";

/// Structured key storing the redacted unified [`ClientConfigBundle`] JSON inside guest storage.
pub(crate) const GUEST_KV_KEY_BUNDLE: &str = "bundle_v1";

/// Structured key storing the serialized [`PersistedThreadsBundle`] JSON inside guest storage.
pub(crate) const GUEST_KV_KEY_THREADS: &str = "threads_v1";

/// Structured key storing the full [`SecretVaultStore`] JSON index inside guest storage.
pub(crate) const GUEST_KV_KEY_SECRETS_VAULT: &str = "secrets_v1";

/// Structured key prefix storing individual named secrets (`euv_agent:secret:<name>`) inside guest storage.
pub(crate) const GUEST_KV_KEY_SECRET_PREFIX: &str = "secret:";

/// Structured key storing the serialized [`PairedPcStore`] JSON inside guest storage.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const GUEST_KV_KEY_PAIRED_PCS: &str = "paired_pcs_v1";

/// HTTP `GET` method tag serialized inside guest-to-host HTTP request envelopes.
pub(crate) const GUEST_HTTP_METHOD_GET: &str = "GET";

/// HTTP `POST` method tag serialized inside guest-to-host HTTP request envelopes.
pub(crate) const GUEST_HTTP_METHOD_POST: &str = "POST";

/// JSON field key `method` in guest-to-host HTTP request envelopes.
pub(crate) const GUEST_HTTP_FIELD_METHOD: &str = "method";

/// JSON field key `url` in guest-to-host HTTP request envelopes.
pub(crate) const GUEST_HTTP_FIELD_URL: &str = "url";

/// JSON field key `headers` in guest-to-host HTTP request envelopes.
pub(crate) const GUEST_HTTP_FIELD_HEADERS: &str = "headers";

/// JSON field key `body` in guest-to-host HTTP request envelopes.
pub(crate) const GUEST_HTTP_FIELD_BODY: &str = "body";

/// Diagnostic returned when the host bridge rejects or lacks an active HTTP handler for a guest request.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const GUEST_ERR_HOST_HTTP_UNAVAILABLE: &str =
    "Host HTTP bridge unavailable for guest WASM request";

/// Diagnostic returned when a guest-bridged HTTP provider call finishes with an empty body.
pub(crate) const GUEST_ERR_HTTP_EMPTY_RESPONSE: &str = "Empty HTTP response from upstream provider";

/// Diagnostic returned when a guest-bridged model probe succeeds with a formatted latency summary.
pub(crate) const GUEST_PROBE_CONNECTED_LABEL: &str = "Connected to";

/// Execution target token identifying the local workspace runtime.
pub(crate) const CC_TARGET_LOCAL: &str = "local";

/// Execution target prefix routing a new thread to a paired remote PC (`remote:<pc_id>`).
pub(crate) const CC_TARGET_REMOTE_PREFIX: &str = "remote:";

/// Snapshot control operation listing active-thread snapshots.
pub(crate) const CC_SNAP_OP_LIST: &str = "list";

/// Snapshot control operation capturing a new active-thread snapshot.
pub(crate) const CC_SNAP_OP_CREATE: &str = "create";

/// Snapshot control operation restoring an active-thread snapshot.
pub(crate) const CC_SNAP_OP_RESTORE: &str = "restore";

/// Snapshot control operation deleting an active-thread snapshot.
pub(crate) const CC_SNAP_OP_DELETE: &str = "delete";

/// JSON response key carrying snapshot summary arrays.
pub(crate) const CC_SNAP_KEY_SNAPSHOTS: &str = "snapshots";

/// JSON response key carrying a single snapshot summary.
pub(crate) const CC_SNAP_KEY_SNAPSHOT: &str = "snapshot";

/// JSON response key indicating whether a new snapshot was written vs deduplicated.
pub(crate) const CC_SNAP_KEY_CREATED: &str = "created";

/// JSON response key carrying the resolved thread execution target string.
pub(crate) const CC_SNAP_KEY_EXECUTION_TARGET: &str = "execution_target";

/// JSON response key carrying the effective compaction verbatim keep ratio percentage.
pub(crate) const CC_SNAP_KEY_KEEP_RATIO_PCT: &str = "keep_ratio_pct";

/// JSON response key indicating an asynchronous background operation was started.
pub(crate) const CC_SNAP_KEY_STARTED: &str = "started";

/// JSON response key indicating whether a target artifact or peer was removed.
pub(crate) const CC_SNAP_KEY_REMOVED: &str = "removed";

/// JSON response key reporting whether live camera capture is active.
pub(crate) const CC_SNAP_KEY_CAMERA_ACTIVE: &str = "camera_active";

/// JSON response key reporting whether live screen share is active.
pub(crate) const CC_SNAP_KEY_SCREEN_SHARE_ACTIVE: &str = "screen_share_active";

/// JSON response key reporting staged composer attachment count.
pub(crate) const CC_SNAP_KEY_ATTACHMENTS: &str = "attachments";

/// JSON response key reporting attached filename.
pub(crate) const CC_SNAP_KEY_FILENAME: &str = "filename";

/// Models admin operation fetching upstream model catalogs asynchronously.
pub(crate) const CC_MODELS_OP_FETCH: &str = "fetch_models";

/// Models admin operation testing upstream provider connectivity asynchronously.
pub(crate) const CC_MODELS_OP_TEST: &str = "test_connection";

/// Voice call control operation launching asynchronous local voice model installation.
pub(crate) const CC_VOICE_OP_INSTALL_MODEL: &str = "install_model";

/// Voice call control operation deleting locally downloaded voice model weights.
pub(crate) const CC_VOICE_OP_DELETE_MODEL: &str = "delete_model";

/// Voice call control operation toggling live camera vision capture.
pub(crate) const CC_VOICE_OP_TOGGLE_CAMERA: &str = "toggle_camera";

/// Voice call control operation toggling live screen share vision capture.
pub(crate) const CC_VOICE_OP_TOGGLE_SCREEN_SHARE: &str = "toggle_screen_share";

/// Peer/A2A control operation pairing a remote PC from a pairing URI asynchronously.
pub(crate) const CC_PEER_OP_PAIR_URI: &str = "pair_uri";

/// Peer/A2A control operation removing a saved paired remote PC profile.
pub(crate) const CC_PEER_OP_REMOVE_PEER: &str = "remove_peer";

/// Session control operation retrying a failed or interrupted assistant turn.
pub(crate) const CC_SESS_OP_RETRY: &str = "retry";

/// Session control operation regenerating a previous assistant turn.
pub(crate) const CC_SESS_OP_REGENERATE: &str = "regenerate";

/// Session control operation attaching a local file to the active composer draft.
pub(crate) const CC_SESS_OP_ATTACH_FILE: &str = "attach_file";

/// Extensions control operation pinning a plugin view shortcut in the sidebar.
pub(crate) const CC_EXT_OP_PIN_SIDEBAR: &str = "pin_sidebar";

/// Extensions control operation unpinning a plugin view shortcut from the sidebar.
pub(crate) const CC_EXT_OP_UNPIN_SIDEBAR: &str = "unpin_sidebar";

/// Extensions control operation uninstalling an external dynamic plugin.
pub(crate) const CC_EXT_OP_UNINSTALL_PLUGIN: &str = "uninstall_plugin";

/// Extensions control operation installing a managed `.agents` skill from Markdown content or URL.
pub(crate) const CC_EXT_OP_INSTALL_SKILL: &str = "install_skill";

/// Extensions control operation uninstalling a managed `.agents` skill.
pub(crate) const CC_EXT_OP_UNINSTALL_SKILL: &str = "uninstall_skill";

/// Managed `.agents` skill scope keyword selecting `~/.agents/skills/`.
pub(crate) const CC_SCOPE_GLOBAL: &str = "global";

/// Managed `.agents` skill scope keyword selecting `<workspace>/.agents/skills/`.
pub(crate) const CC_SCOPE_WORKSPACE: &str = "workspace";

/// JSON response key exposing the latest asynchronous signaling health probe result.
pub(crate) const CC_SIG_KEY_LAST_HEALTH: &str = "last_health";

/// JSON response key indicating an asynchronous signaling health probe was launched.
pub(crate) const CC_SIG_KEY_PROBING: &str = "probing";

/// Status notice prefix emitted when an asynchronous signaling health probe succeeds.
pub(crate) const SIGNAL_HEALTH_OK_PREFIX: &str = "Signaling healthy: ";

/// Status notice prefix emitted when an asynchronous signaling health probe fails.
pub(crate) const SIGNAL_HEALTH_ERR_PREFIX: &str = "Signaling health error: ";

/// Error returned when a voice model operation omits `model_id`.
pub(crate) const CC_ERR_MISSING_MODEL_ID: &str = "missing `model_id`";

/// Error returned when `pair_uri` omits `uri`.
pub(crate) const CC_ERR_MISSING_URI: &str = "missing `uri`";

/// Error returned when `regenerate` has no `message_id` and no messages in the active thread.
pub(crate) const CC_ERR_MISSING_MESSAGE_ID: &str = "missing `message_id`";

/// Error returned when `peer` control omits `peer_id`.
pub(crate) const CC_ERR_MISSING_PEER_ID: &str = "missing `peer_id`";

/// Error returned when `client_snapshot` `delete` omits `selector`.
pub(crate) const CC_ERR_MISSING_SELECTOR: &str = "missing `selector`";

/// Error returned when `install_skill` omits both `content` and `url`.
pub(crate) const CC_ERR_INSTALL_SKILL_INPUT: &str =
    "client_extensions install_skill requires `content` or `url`";

/// Error returned when remote `install_skill` by URL is invoked on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const CC_ERR_INSTALL_SKILL_WASM: &str =
    "remote skill URL download is unavailable on WebAssembly";

/// Notice emitted when async signaling health probe is requested inside `guest-wasm`.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const CC_NOTICE_SIGNAL_HEALTH_GUEST: &str =
    "Signaling health probe queued (unavailable inside guest-wasm)";

/// Diagnostic emitted when connecting a legacy raw TCP peer bridge on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const CC_ERR_REMOTE_PEER_WASM: &str =
    "use QR/URI pairing to connect a remote PC on WebAssembly";

/// Fallback default skill slug used when local `install_skill` omits `id`.
pub(crate) const CC_DEFAULT_SKILL_SLUG: &str = "custom-skill";

/// Source URL tag recorded for locally authored skills installed via `client_extensions`.
pub(crate) const CC_LOCAL_SKILL_SOURCE_TAG: &str = "local://client_extensions";
