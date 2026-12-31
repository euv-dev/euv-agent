/// Tool name listing all local conversation threads.
pub const TOOL_CLIENT_LIST_THREADS: &str = "client_list_threads";

/// Tool name reading messages from a specific conversation thread.
pub const TOOL_CLIENT_READ_THREAD: &str = "client_read_thread";

/// Tool name switching to and taking over another conversation thread.
pub const TOOL_CLIENT_TAKEOVER_THREAD: &str = "client_takeover_thread";

/// Tool name creating a new conversation thread.
pub const TOOL_CLIENT_CREATE_THREAD: &str = "client_create_thread";

/// Tool name listing all agent-managed scheduled tasks.
pub const TOOL_CLIENT_SCHEDULE_LIST: &str = "client_schedule_list";

/// Tool name creating a new agent-managed recurring scheduled task.
pub const TOOL_CLIENT_SCHEDULE_CREATE: &str = "client_schedule_create";

/// Tool name updating an existing agent-managed scheduled task.
pub const TOOL_CLIENT_SCHEDULE_UPDATE: &str = "client_schedule_update";

/// Tool name deleting an agent-managed scheduled task.
pub const TOOL_CLIENT_SCHEDULE_DELETE: &str = "client_schedule_delete";

/// Tool name immediately running an agent-managed scheduled task.
pub const TOOL_CLIENT_SCHEDULE_RUN_NOW: &str = "client_schedule_run_now";

/// Tool name switching client design scheme or light/dark theme mode.
pub const TOOL_CLIENT_SET_THEME: &str = "client_set_theme";

/// Tool name updating persisted UI, layout, compaction, and persona preferences.
pub const TOOL_CLIENT_UPDATE_PREFERENCES: &str = "client_update_preferences";

/// Tool name navigating the active center view in the client.
pub const TOOL_CLIENT_SWITCH_VIEW: &str = "client_switch_view";

/// Tool name opening a workspace file in preview or diff mode inside Code Explorer.
pub const TOOL_CLIENT_OPEN_FILE: &str = "client_open_file";

/// Tool name opening or closing the left or right workbench pane.
pub const TOOL_CLIENT_TOGGLE_PANE: &str = "client_toggle_pane";

/// Tool name listing installed client plugins and their enabled state.
pub const TOOL_CLIENT_LIST_PLUGINS: &str = "client_list_plugins";

/// Tool name enabling or disabling an optional client plugin.
pub const TOOL_CLIENT_TOGGLE_PLUGIN: &str = "client_toggle_plugin";

/// Tool name importing an external declarative `plugin.json` manifest.
pub const TOOL_CLIENT_IMPORT_PLUGIN_JSON: &str = "client_import_plugin_json";

/// Tool name listing configured LLM provider profiles and active model selection.
pub const TOOL_CLIENT_LIST_MODELS: &str = "client_list_models";

/// Tool name selecting the active configured LLM model profile.
pub const TOOL_CLIENT_SELECT_MODEL: &str = "client_select_model";

/// Tool name switching the active client execution permission posture.
pub const TOOL_CLIENT_SET_PERMISSION_MODE: &str = "client_set_permission_mode";

/// Tool name compacting the active conversation context window.
pub const TOOL_CLIENT_COMPACT_CONTEXT: &str = "client_compact_context";

/// Tool name speaking text aloud through the client TTS engine.
pub const TOOL_CLIENT_VOICE_SPEAK: &str = "client_voice_speak";

/// Tool name stopping active client TTS playback.
pub const TOOL_CLIENT_VOICE_STOP: &str = "client_voice_stop";

/// Tool name updating client TTS/STT voice settings.
pub const TOOL_CLIENT_VOICE_CONFIG: &str = "client_voice_config";

/// Tool name switching the live UI language across `auto` and all 11 supported locales.
pub const TOOL_CLIENT_SET_LOCALE: &str = "client_set_locale";

/// Tool name exporting the privacy-redacted full conversation transcript as Markdown or JSON.
pub const TOOL_CLIENT_EXPORT_THREAD: &str = "client_export_thread";

/// Tool name returning a complete JSON snapshot of all user-visible client settings, models, memory, plugins, MCP, skills, schedules, analytics, and state.
pub const TOOL_CLIENT_GET_SNAPSHOT: &str = "client_get_snapshot";

/// Tool name persisting a long-term memory entry directly from conversation and refreshing the live Memory view.
pub const TOOL_CLIENT_MEMORY_REMEMBER: &str = "client_memory_remember";

/// Tool name searching or listing all persisted long-term memory entries.
pub const TOOL_CLIENT_MEMORY_RECALL: &str = "client_memory_recall";

/// Tool name removing a persisted long-term memory entry by identifier (or `"all"`).
pub const TOOL_CLIENT_MEMORY_FORGET: &str = "client_memory_forget";

/// Tool name creating or updating a configured LLM provider profile.
pub const TOOL_CLIENT_UPSERT_MODEL: &str = "client_upsert_model";

/// Tool name deleting a configured LLM provider profile by identifier.
pub const TOOL_CLIENT_DELETE_MODEL: &str = "client_delete_model";

/// Tool name renaming an existing conversation thread.
pub const TOOL_CLIENT_RENAME_THREAD: &str = "client_rename_thread";

/// Tool name deleting a conversation thread by identifier.
pub const TOOL_CLIENT_DELETE_THREAD: &str = "client_delete_thread";

/// Tool name switching the active workspace root directory.
pub const TOOL_CLIENT_SET_WORKSPACE: &str = "client_set_workspace";

/// Tool name switching the active thread inline chat execution mode (`standard`, `swarm`, `goal`, `loop`, or `plan`).
pub const TOOL_CLIENT_SET_CHAT_MODE: &str = "client_set_chat_mode";

/// Tool name updating the active task charter goal, constraints, or acceptance criteria.
pub const TOOL_CLIENT_UPDATE_CHARTER: &str = "client_update_charter";

/// Tool name controlling live real-time voice calls (start, end, mute, speaker, minimize, restore, audio route, endpointing, interrupt, flush, status).
pub const TOOL_CLIENT_VOICE_CALL: &str = "client_voice_call";

/// Tool name controlling dynamic WASM and installer application updates (status, check, download, cancel, install, rollback, restore_builtin, set_auto_install).
pub const TOOL_CLIENT_UPDATE: &str = "client_update";

/// Tool name inspecting or configuring the local execution sandbox (status, set_mode, read/write/denied paths, network policy, clear_audit).
pub const TOOL_CLIENT_SANDBOX: &str = "client_sandbox";

/// Tool name controlling PC-mobile Peer Host and A2A server/peer registry (status, start/stop peer host, disconnect/probe peer, start/stop A2A server, add/remove/refresh A2A peers).
pub const TOOL_CLIENT_PEER_A2A: &str = "client_peer_a2a";

/// Tool name controlling active session turns, logs, and sub-agent concurrency (status, cancel_turn, clear_logs, list_subagents, set_max_subagents).
pub const TOOL_CLIENT_SESSION_CONTROL: &str = "client_session_control";

/// Tool name controlling loaded skills, MCP servers, and plugin snapshots (list_skills, load_skill, unload_skill, list_mcp, probe_mcp, probe_all_mcp, refresh_plugins).
pub const TOOL_CLIENT_EXTENSIONS: &str = "client_extensions";

/// Tool name controlling client overlays, modals, and Settings tabs (status, open_settings, close_settings, open_overlay, close_overlay, toggle_overlay, pop_overlay).
pub const TOOL_CLIENT_UI: &str = "client_ui";

/// Tool name controlling distributed multi-agent signaling pairing, topology inspection, invite minting, and addressed relay/broadcast (`create`, `join`, `status`, `topology`, `create_invite`, `relay`, `kick`, `leave`, `close`, `set_server`).
pub const TOOL_CLIENT_SIGNAL_MESH: &str = "client_signal_mesh";

/// Tool name controlling active-thread point-in-time session snapshots (`create`, `list`, `restore`, `delete`).
pub const TOOL_CLIENT_SNAPSHOT: &str = "client_snapshot";

/// Tool name running upstream LLM provider discovery or connectivity checks (`fetch_models`, `test_connection`).
pub const TOOL_CLIENT_MODELS_ADMIN: &str = "client_models_admin";

/// Canonical export format keyword for Markdown.
pub const CLIENT_EXPORT_FORMAT_MD: &str = "md";

/// Alternate export format keyword for Markdown.
pub const CLIENT_EXPORT_FORMAT_MARKDOWN: &str = "markdown";

/// Canonical export format keyword for JSON.
pub const CLIENT_EXPORT_FORMAT_JSON: &str = "json";

/// Canonical theme mode toggle keyword accepted by `client_set_theme`.
pub const THEME_MODE_TOGGLE: &str = "toggle";

/// Canonical pane identifier for the left sidebar pane.
pub const CLIENT_PANE_LEFT: &str = "left";

/// Canonical pane identifier for the right Code Explorer pane.
pub const CLIENT_PANE_RIGHT: &str = "right";

/// Canonical file open mode for standard preview.
pub const CLIENT_FILE_MODE_PREVIEW: &str = "preview";

/// Canonical file open mode for line diff inspection.
pub const CLIENT_FILE_MODE_DIFF: &str = "diff";

pub(crate) const CC_KEY_THREAD_ID: &str = "thread_id";
pub(crate) const CC_KEY_LAST_N: &str = "last_n";
pub(crate) const CC_KEY_HANDOFF_MESSAGE: &str = "handoff_message";
pub(crate) const CC_KEY_SWITCH_VIEW: &str = "switch_view";
pub(crate) const CC_KEY_TITLE: &str = "title";
pub(crate) const CC_KEY_INITIAL_MESSAGE: &str = "initial_message";
pub(crate) const CC_KEY_TASK_ID: &str = "task_id";
pub(crate) const CC_KEY_NAME: &str = "name";
pub(crate) const CC_KEY_PROMPT: &str = "prompt";
pub(crate) const CC_KEY_INTERVAL_SECS: &str = "interval_secs";
pub(crate) const CC_KEY_ENABLED: &str = "enabled";
pub(crate) const CC_KEY_SCHEME: &str = "scheme";
pub(crate) const CC_KEY_MODE: &str = "mode";
pub(crate) const CC_KEY_DENSITY: &str = "density";
pub(crate) const CC_KEY_CORNER_RADIUS: &str = "corner_radius";
pub(crate) const CC_KEY_FONT_SCALE: &str = "font_scale";
pub(crate) const CC_KEY_READING_LANE_WIDTH: &str = "reading_lane_width";
pub(crate) const CC_KEY_SIDEBAR_WIDTH_PX: &str = "sidebar_width_px";
pub(crate) const CC_KEY_AUTO_COMPACT_ENABLED: &str = "auto_compact_enabled";
pub(crate) const CC_KEY_AUTO_COMPACT_THRESHOLD_PCT: &str = "auto_compact_threshold_pct";
pub(crate) const CC_KEY_AUTO_COMPACT_KEEP_RATIO_PCT: &str = "auto_compact_keep_ratio_pct";
pub(crate) const CC_KEY_MAX_TOOL_CALLS: &str = "max_tool_calls";
pub(crate) const CC_KEY_CUSTOM_SYSTEM_PERSONA: &str = "custom_system_persona";
pub(crate) const CC_KEY_VIEW_ID: &str = "view_id";
pub(crate) const CC_KEY_PATH: &str = "path";
pub(crate) const CC_KEY_PANE: &str = "pane";
pub(crate) const CC_KEY_OPEN: &str = "open";
pub(crate) const CC_KEY_PLUGIN_ID: &str = "plugin_id";
pub(crate) const CC_KEY_MANIFEST_JSON: &str = "manifest_json";
pub(crate) const CC_KEY_PROFILE_ID: &str = "profile_id";
pub(crate) const CC_KEY_KEEP_RATIO_PCT: &str = "keep_ratio_pct";
pub(crate) const CC_KEY_TEXT: &str = "text";
pub(crate) const CC_KEY_ACTIVE_TTS_MODEL_ID: &str = "active_tts_model_id";
pub(crate) const CC_KEY_ACTIVE_STT_MODEL_ID: &str = "active_stt_model_id";
pub(crate) const CC_KEY_TTS_RATE: &str = "tts_rate";
pub(crate) const CC_KEY_STT_LANGUAGE: &str = "stt_language";
pub(crate) const CC_KEY_AUTO_SPEAK_REPLIES: &str = "auto_speak_replies";
pub(crate) const CC_KEY_AUTO_SUBMIT_DICTATION: &str = "auto_submit_dictation";
pub(crate) const CC_KEY_LOCALE: &str = "locale";
pub(crate) const CC_KEY_FORMAT: &str = "format";
pub(crate) const CC_KEY_CONTENT: &str = "content";
pub(crate) const CC_KEY_CATEGORY: &str = "category";
pub(crate) const CC_KEY_QUERY: &str = "query";
pub(crate) const CC_KEY_ID: &str = "id";
pub(crate) const CC_KEY_WIRE_API: &str = "wire_api";
pub(crate) const CC_KEY_BASE_URL: &str = "base_url";
pub(crate) const CC_KEY_MODEL_ID: &str = "model_id";
pub(crate) const CC_KEY_API_KEY: &str = "api_key";
pub(crate) const CC_KEY_CONTEXT_WINDOW: &str = "context_window";
pub(crate) const CC_KEY_REQUEST_PARAMS: &str = "request_params";
pub(crate) const CC_KEY_CUSTOM_HEADERS: &str = "custom_headers";
pub(crate) const CC_KEY_SET_ACTIVE: &str = "set_active";
pub(crate) const CC_KEY_OBJECTIVE: &str = "objective";
pub(crate) const CC_KEY_GOAL: &str = "goal";
pub(crate) const CC_KEY_CONSTRAINTS: &str = "constraints";
pub(crate) const CC_KEY_ACCEPTANCE_CRITERIA: &str = "acceptance_criteria";
pub(crate) const CC_KEY_AUTO_HIDE_CHROME_ON_SCROLL: &str = "auto_hide_chrome_on_scroll";
pub(crate) const CC_KEY_DESIGN_SCHEME: &str = "design_scheme";
pub(crate) const CC_KEY_THEME_MODE: &str = "theme_mode";
pub(crate) const CC_KEY_UI_LOCALE: &str = "ui_locale";
pub(crate) const CC_KEY_OUTPUT_LEVEL: &str = "output_level";
pub(crate) const CC_KEY_OP: &str = "op";
pub(crate) const CC_KEY_AUDIO_ROUTE: &str = "audio_route";
pub(crate) const CC_KEY_ENDPOINTING_MODE: &str = "endpointing_mode";
pub(crate) const CC_KEY_KIND: &str = "kind";
pub(crate) const CC_KEY_AUTO_INSTALL: &str = "auto_install";
pub(crate) const CC_KEY_NETWORK_POLICY: &str = "network_policy";
pub(crate) const CC_KEY_CONFIRMED: &str = "confirmed";
pub(crate) const CC_KEY_BIND_ADDR: &str = "bind_addr";
pub(crate) const CC_KEY_TOKEN: &str = "token";
pub(crate) const CC_KEY_PEER_ID: &str = "peer_id";
pub(crate) const CC_KEY_PEER_NAME: &str = "peer_name";
pub(crate) const CC_KEY_PEER_URL: &str = "peer_url";
pub(crate) const CC_KEY_MAX_SUBAGENTS: &str = "max_subagents";
pub(crate) const CC_KEY_OVERLAY: &str = "overlay";
pub(crate) const CC_KEY_SETTINGS_TAB: &str = "settings_tab";
pub(crate) const CC_KEY_SERVER_URL: &str = "server_url";
pub(crate) const CC_KEY_TOPOLOGY_MODE: &str = "topology_mode";
pub(crate) const CC_KEY_NETWORK_NAME: &str = "network_name";
pub(crate) const CC_KEY_ROLE: &str = "role";
pub(crate) const CC_KEY_MAX_NODES: &str = "max_nodes";
pub(crate) const CC_KEY_JOIN_CODE: &str = "join_code";
pub(crate) const CC_KEY_SCOPE: &str = "scope";
pub(crate) const CC_KEY_TARGET_NODE_ID: &str = "target_node_id";
pub(crate) const CC_KEY_TARGET_ROLE: &str = "target_role";
pub(crate) const CC_KEY_MESSAGE: &str = "message";
pub(crate) const CC_KEY_LABEL: &str = "label";
pub(crate) const CC_KEY_SELECTOR: &str = "selector";
pub(crate) const CC_KEY_URL: &str = "url";
pub(crate) const CC_KEY_URI: &str = "uri";
pub(crate) const CC_KEY_EXECUTION_TARGET: &str = "execution_target";
pub(crate) const CC_KEY_MESSAGE_ID: &str = "message_id";
pub(crate) const CC_KEY_REDUCED_MOTION: &str = "reduced_motion";
pub(crate) const CC_KEY_SEND_DISPATCH_MODE: &str = "send_dispatch_mode";
pub(crate) const CC_KEY_DEFAULT_LEFT_PANE_OPEN: &str = "default_left_pane_open";
pub(crate) const CC_KEY_DEFAULT_RIGHT_PANE_OPEN: &str = "default_right_pane_open";
pub(crate) const CC_KEY_ALLOWED_WORKSPACE_ROOTS: &str = "allowed_workspace_roots";
pub(crate) const CC_KEY_SANDBOX_REQUIRE_OS_ISOLATION: &str = "sandbox_require_os_isolation";
pub(crate) const CC_KEY_HOT_UPDATE_URL: &str = "hot_update_url";
pub(crate) const CC_KEY_HOT_UPDATE_PROJECT: &str = "hot_update_project";
pub(crate) const CC_KEY_HOT_UPDATE_CHANNEL: &str = "hot_update_channel";
pub(crate) const CC_DISPATCH_QUEUE: &str = "queue";
pub(crate) const CC_DISPATCH_INTERRUPT: &str = "interrupt";
pub(crate) const CC_OUTPUT_LEVEL_AI_ONLY: &str = "ai_only";
pub(crate) const CC_OUTPUT_LEVEL_AI_ONLY_DASH: &str = "ai-only";
pub(crate) const CC_OUTPUT_LEVEL_TOOL_CALLS: &str = "tool_calls";
pub(crate) const CC_OUTPUT_LEVEL_TOOL_CALLS_DASH: &str = "tool-calls";
pub(crate) const CC_OUTPUT_LEVEL_FULL_PROCESS: &str = "full_process";
pub(crate) const CC_OUTPUT_LEVEL_FULL_PROCESS_DASH: &str = "full-process";
pub(crate) const CC_OUTPUT_LEVEL_FULL: &str = "full";
pub(crate) const CC_DENSITY_COMPACT: &str = "compact";
pub(crate) const CC_DENSITY_COMFORTABLE: &str = "comfortable";
pub(crate) const CC_DENSITY_SPACIOUS: &str = "spacious";
pub(crate) const CC_RADIUS_SHARP: &str = "sharp";
pub(crate) const CC_RADIUS_BALANCED: &str = "balanced";
pub(crate) const CC_RADIUS_ROUNDED: &str = "rounded";
pub(crate) const CC_FONT_SCALE_90: &str = "scale90";
pub(crate) const CC_FONT_SCALE_90_SNAKE: &str = "scale_90";
pub(crate) const CC_FONT_SCALE_90_NUM: &str = "90";
pub(crate) const CC_FONT_SCALE_90_FACTOR: &str = "0.9";
pub(crate) const CC_FONT_SCALE_100: &str = "scale100";
pub(crate) const CC_FONT_SCALE_100_SNAKE: &str = "scale_100";
pub(crate) const CC_FONT_SCALE_100_NUM: &str = "100";
pub(crate) const CC_FONT_SCALE_100_FACTOR: &str = "1.0";
pub(crate) const CC_FONT_SCALE_110: &str = "scale110";
pub(crate) const CC_FONT_SCALE_110_SNAKE: &str = "scale_110";
pub(crate) const CC_FONT_SCALE_110_NUM: &str = "110";
pub(crate) const CC_FONT_SCALE_110_FACTOR: &str = "1.1";
pub(crate) const CC_LANE_NARROW: &str = "narrow";
pub(crate) const CC_LANE_STANDARD: &str = "standard";
pub(crate) const CC_LANE_WIDE: &str = "wide";
pub(crate) const CC_LANE_FULL: &str = "full";
pub(crate) const CC_ERR_INVALID_JSON_OBJECT: &str =
    "client control tool arguments must be a JSON object";
pub(crate) const CC_ERR_THEME_EMPTY: &str =
    "client_set_theme requires at least one of `scheme` or `mode`";
pub(crate) const CC_ERR_INTERVAL_POSITIVE: &str = "interval_secs must be a positive integer (>= 1)";
pub(crate) const CC_ERR_INVALID_TTS_RATE: &str = "tts_rate must be a finite positive number";
pub(crate) const CC_BRIDGE_DEBUG_LABEL: &str = "ClientControlBridge";
